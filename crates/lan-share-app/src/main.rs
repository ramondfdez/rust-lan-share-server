#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{
    net::{IpAddr, Ipv4Addr, SocketAddr},
    path::PathBuf,
    sync::Arc,
    time::Duration,
};

use lan_share_server::ShareServer;
use qrcode::{QrCode, render::svg};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State, async_runtime};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;
use tokio::{net::TcpListener, sync::oneshot};

struct Running {
    directory: String,
    port: u16,
    lan: bool,
    url: String,
    stop: oneshot::Sender<()>,
    task: async_runtime::JoinHandle<()>,
}

#[derive(Default)]
struct AppState(tokio::sync::Mutex<Option<Running>>);

#[derive(Serialize, Clone)]
struct ServerInfo {
    running: bool,
    directory: Option<String>,
    port: Option<u16>,
    lan: bool,
    url: Option<String>,
    local_ip: String,
}

fn local_ip() -> IpAddr {
    local_ip_address::local_ip().unwrap_or(IpAddr::V4(Ipv4Addr::LOCALHOST))
}

fn info(running: Option<&Running>) -> ServerInfo {
    ServerInfo {
        running: running.is_some(),
        directory: running.map(|r| r.directory.clone()),
        port: running.map(|r| r.port),
        lan: running.is_none_or(|r| r.lan),
        url: running.map(|r| r.url.clone()),
        local_ip: local_ip().to_string(),
    }
}

#[tauri::command]
async fn server_info(state: State<'_, AppState>) -> Result<ServerInfo, String> {
    Ok(info(state.0.lock().await.as_ref()))
}

#[tauri::command]
async fn pick_folder(app: AppHandle) -> Option<String> {
    app.dialog()
        .file()
        .blocking_pick_folder()
        .and_then(|path| path.into_path().ok())
        .map(|path: PathBuf| path.to_string_lossy().into_owned())
}

#[tauri::command]
async fn check_reachable(state: State<'_, AppState>) -> Result<bool, String> {
    let target = {
        let guard = state.0.lock().await;
        match guard.as_ref() {
            Some(running) if running.lan => running
                .url
                .trim_start_matches("http://")
                .trim_end_matches('/')
                .to_string(),
            _ => return Ok(true),
        }
    };
    let attempt = tokio::time::timeout(
        std::time::Duration::from_millis(1500),
        tokio::net::TcpStream::connect(target),
    )
    .await;
    Ok(matches!(attempt, Ok(Ok(_))))
}

#[tauri::command]
async fn start_server(
    app: AppHandle,
    state: State<'_, AppState>,
    directory: String,
    port: u16,
    lan: bool,
) -> Result<ServerInfo, String> {
    let mut guard = state.0.lock().await;
    if guard.is_some() {
        return Err("El servidor ya está en marcha.".into());
    }
    if directory.trim().is_empty() {
        return Err("Elige primero la carpeta que quieres compartir.".into());
    }
    if port < 1024 {
        return Err("Usa un puerto entre 1024 y 65535.".into());
    }

    let emitter = app.clone();
    let server = ShareServer::new(&directory)
        .map_err(|_| "No se puede acceder a la carpeta seleccionada.".to_string())?
        .with_observer(Arc::new(move |event| {
            emitter.emit("share://request", event).ok();
        }));

    let bind_ip = if lan {
        IpAddr::V4(Ipv4Addr::UNSPECIFIED)
    } else {
        IpAddr::V4(Ipv4Addr::LOCALHOST)
    };
    let listener = TcpListener::bind(SocketAddr::new(bind_ip, port))
        .await
        .map_err(|error| match error.kind() {
            std::io::ErrorKind::AddrInUse => {
                format!("El puerto {port} ya está en uso. Prueba con otro.")
            }
            _ => format!("No se pudo abrir el puerto {port}: {error}"),
        })?;

    let host = if lan { local_ip() } else { bind_ip };
    let url = format!("http://{host}:{port}/");
    let (stop, stopped) = oneshot::channel::<()>();
    let task = async_runtime::spawn(async move {
        let shutdown = async {
            stopped.await.ok();
        };
        server.serve(listener, shutdown).await.ok();
    });

    let running = Running {
        directory,
        port,
        lan,
        url,
        stop,
        task,
    };
    let snapshot = info(Some(&running));
    *guard = Some(running);
    Ok(snapshot)
}

#[tauri::command]
async fn stop_server(state: State<'_, AppState>) -> Result<ServerInfo, String> {
    if let Some(running) = state.0.lock().await.take() {
        running.stop.send(()).ok();
        // Active downloads may keep the graceful shutdown open; don't block the UI on them.
        tokio::time::timeout(Duration::from_secs(2), running.task)
            .await
            .ok();
    }
    Ok(info(None))
}

#[tauri::command]
fn qr_svg(text: String) -> Result<String, String> {
    let code = QrCode::new(text.as_bytes()).map_err(|error| error.to_string())?;
    Ok(code
        .render::<svg::Color>()
        .quiet_zone(false)
        .min_dimensions(220, 220)
        .dark_color(svg::Color("#111827"))
        .light_color(svg::Color("#ffffff"))
        .build())
}

#[tauri::command]
fn open_url(app: AppHandle, url: String) -> Result<(), String> {
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|error| error.to_string())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            server_info,
            pick_folder,
            start_server,
            check_reachable,
            stop_server,
            qr_svg,
            open_url
        ])
        .build(tauri::generate_context!())
        .expect("error while building LAN Share")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                if let Some(state) = app.try_state::<AppState>() {
                    if let Some(running) = state.0.blocking_lock().take() {
                        running.stop.send(()).ok();
                    }
                }
            }
        });
}
