use std::{
    future::Future,
    net::SocketAddr,
    path::{Component, Path, PathBuf},
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

use anyhow::Result;
use axum::{
    Router,
    body::Body,
    extract::{ConnectInfo, Path as AxumPath, Request, State},
    http::{HeaderValue, StatusCode, header},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::get,
};
use serde::Serialize;
use tokio::net::TcpListener;

mod page;

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum EventKind {
    Directory,
    File,
    Error,
}

#[derive(Debug, Clone, Serialize)]
pub struct RequestEvent {
    pub timestamp_ms: u64,
    pub client: String,
    pub path: String,
    pub status: u16,
    pub bytes: u64,
    pub kind: EventKind,
}

pub type Observer = Arc<dyn Fn(RequestEvent) + Send + Sync>;

#[derive(Clone)]
struct ServerState {
    root: Arc<PathBuf>,
    observer: Option<Observer>,
}

#[derive(Clone)]
pub struct ShareServer {
    root: PathBuf,
    observer: Option<Observer>,
}

impl ShareServer {
    pub fn new(root: impl Into<PathBuf>) -> Result<Self> {
        let root = std::fs::canonicalize(root.into())?;
        if !root.is_dir() {
            anyhow::bail!("shared path is not a directory: {}", root.display());
        }
        Ok(Self {
            root,
            observer: None,
        })
    }

    pub fn with_observer(mut self, observer: Observer) -> Self {
        self.observer = Some(observer);
        self
    }

    pub fn router(&self) -> Router {
        let state = ServerState {
            root: Arc::new(self.root.clone()),
            observer: self.observer.clone(),
        };
        Router::new()
            .route("/", get(index))
            .route("/{*path}", get(file))
            .layer(middleware::from_fn_with_state(state.clone(), track))
            .with_state(state)
    }

    /// Serves until `shutdown` resolves, then stops accepting connections.
    pub async fn serve(
        self,
        listener: TcpListener,
        shutdown: impl Future<Output = ()> + Send + 'static,
    ) -> Result<()> {
        axum::serve(
            listener,
            self.router()
                .into_make_service_with_connect_info::<SocketAddr>(),
        )
        .with_graceful_shutdown(shutdown)
        .await?;
        Ok(())
    }
}

async fn track(
    State(state): State<ServerState>,
    ConnectInfo(client): ConnectInfo<SocketAddr>,
    request: Request,
    next: Next,
) -> Response {
    let raw_path = request.uri().path().to_owned();
    let mut response = next.run(request).await;
    response.headers_mut().insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );

    if let Some(observer) = &state.observer {
        if raw_path != "/favicon.ico" {
            let status = response.status();
            let kind = if !status.is_success() {
                EventKind::Error
            } else {
                response
                    .extensions()
                    .get::<EventKind>()
                    .copied()
                    .unwrap_or(EventKind::File)
            };
            let bytes = response
                .headers()
                .get(header::CONTENT_LENGTH)
                .and_then(|value| value.to_str().ok())
                .and_then(|value| value.parse().ok())
                .unwrap_or(0);
            observer(RequestEvent {
                timestamp_ms: SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_or(0, |d| d.as_millis() as u64),
                client: client.ip().to_string(),
                path: urlencoding::decode(&raw_path)
                    .map_or(raw_path.clone(), |decoded| decoded.into_owned()),
                status: status.as_u16(),
                bytes,
                kind,
            });
        }
    }
    response
}

async fn index(State(state): State<ServerState>) -> Response {
    resolve(&state.root, "").await
}

async fn file(State(state): State<ServerState>, AxumPath(path): AxumPath<String>) -> Response {
    resolve(&state.root, &path).await
}

async fn resolve(root: &Path, request_path: &str) -> Response {
    let relative = Path::new(request_path);
    for component in relative.components() {
        match component {
            Component::Normal(name) if name.to_string_lossy().starts_with('.') => {
                return StatusCode::NOT_FOUND.into_response();
            }
            Component::Normal(_) | Component::CurDir => {}
            _ => return StatusCode::BAD_REQUEST.into_response(),
        }
    }

    let Ok(canonical) = tokio::fs::canonicalize(root.join(relative)).await else {
        return StatusCode::NOT_FOUND.into_response();
    };
    if !canonical.starts_with(root) {
        return StatusCode::FORBIDDEN.into_response();
    }

    match tokio::fs::metadata(&canonical).await {
        Ok(metadata) if metadata.is_dir() => directory_listing(&canonical, request_path).await,
        Ok(metadata) if metadata.is_file() => file_response(&canonical, metadata.len()).await,
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn file_response(path: &Path, len: u64) -> Response {
    let Ok(file) = tokio::fs::File::open(path).await else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let mime = mime_guess::from_path(path).first_or_octet_stream();
    let mut response = Response::new(Body::from_stream(tokio_util::io::ReaderStream::new(file)));
    let headers = response.headers_mut();
    if let Ok(value) = HeaderValue::from_str(mime.as_ref()) {
        headers.insert(header::CONTENT_TYPE, value);
    }
    headers.insert(header::CONTENT_LENGTH, HeaderValue::from(len));
    response.extensions_mut().insert(EventKind::File);
    response
}

async fn directory_listing(path: &Path, request_path: &str) -> Response {
    let Ok(mut reader) = tokio::fs::read_dir(path).await else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let mut entries = Vec::new();
    while let Ok(Some(entry)) = reader.next_entry().await {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let Ok(metadata) = tokio::fs::metadata(entry.path()).await else {
            continue;
        };
        entries.push(page::Entry {
            name,
            is_dir: metadata.is_dir(),
            size: metadata.len(),
        });
    }
    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    let mut response = Html(page::render_listing(request_path, &entries)).into_response();
    response.extensions_mut().insert(EventKind::Directory);
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    struct Fixture {
        _dir: tempfile::TempDir,
        _outside: tempfile::TempDir,
        addr: SocketAddr,
    }

    async fn start() -> Fixture {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("hello.txt"), "hola").unwrap();
        std::fs::write(dir.path().join(".secret"), "no").unwrap();
        std::fs::create_dir(dir.path().join("docs")).unwrap();
        std::fs::write(dir.path().join("docs/a b.txt"), "espacio").unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(outside.path().join("out.txt"), "fuera").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(outside.path(), dir.path().join("escape")).unwrap();

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = ShareServer::new(dir.path()).unwrap();
        tokio::spawn(server.serve(listener, std::future::pending()));
        Fixture {
            _dir: dir,
            _outside: outside,
            addr,
        }
    }

    async fn get(addr: SocketAddr, path: &str) -> (u16, String) {
        let mut stream = tokio::net::TcpStream::connect(addr).await.unwrap();
        let request = format!("GET {path} HTTP/1.1\r\nHost: test\r\nConnection: close\r\n\r\n");
        stream.write_all(request.as_bytes()).await.unwrap();
        let mut raw = String::new();
        stream.read_to_string(&mut raw).await.unwrap();
        let status = raw.split_whitespace().nth(1).unwrap().parse().unwrap();
        (status, raw)
    }

    #[tokio::test]
    async fn lists_and_downloads() {
        let fixture = start().await;
        let (status, body) = get(fixture.addr, "/").await;
        assert_eq!(status, 200);
        assert!(body.contains("hello.txt") && body.contains("docs"));
        assert!(!body.contains(".secret"));

        let (status, body) = get(fixture.addr, "/docs/a%20b.txt").await;
        assert_eq!(status, 200);
        assert!(body.ends_with("espacio"));
    }

    #[tokio::test]
    async fn blocks_traversal_hidden_and_symlink_escape() {
        let fixture = start().await;
        assert_eq!(get(fixture.addr, "/..%2f..%2fetc/passwd").await.0, 400);
        assert_eq!(get(fixture.addr, "/.secret").await.0, 404);
        #[cfg(unix)]
        assert_eq!(get(fixture.addr, "/escape/out.txt").await.0, 403);
    }
}
