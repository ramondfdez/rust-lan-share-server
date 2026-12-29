//! HTML rendering for the directory listing shown to remote devices.

pub struct Entry {
    pub name: String,
    pub is_dir: bool,
    pub size: u64,
}

pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

fn encode_path(segments: &[&str]) -> String {
    let mut href = String::from("/");
    for segment in segments {
        href.push_str(&urlencoding::encode(segment));
        href.push('/');
    }
    href
}

pub fn render_listing(request_path: &str, entries: &[Entry]) -> String {
    let segments: Vec<&str> = request_path.split('/').filter(|s| !s.is_empty()).collect();

    let mut crumbs = String::from(r#"<a href="/">Inicio</a>"#);
    for (index, segment) in segments.iter().enumerate() {
        crumbs.push_str(r#"<span class="sep">/</span>"#);
        crumbs.push_str(&format!(
            r#"<a href="{}">{}</a>"#,
            encode_path(&segments[..=index]),
            escape(segment)
        ));
    }

    let mut rows = String::new();
    if !segments.is_empty() {
        let parent = encode_path(&segments[..segments.len() - 1]);
        rows.push_str(&format!(
            r#"<a class="row" href="{parent}"><span class="icon dir">{FOLDER}</span><span class="name">..</span><span class="meta">Carpeta superior</span></a>"#
        ));
    }
    for entry in entries {
        let mut target = segments.clone();
        target.push(&entry.name);
        let href = encode_path(&target);
        let (href, class, icon, meta) = if entry.is_dir {
            (href, "dir", FOLDER, "Carpeta".to_string())
        } else {
            (
                href.trim_end_matches('/').to_string(),
                "file",
                FILE,
                human_size(entry.size),
            )
        };
        rows.push_str(&format!(
            r#"<a class="row" href="{href}"><span class="icon {class}">{icon}</span><span class="name">{}</span><span class="meta">{meta}</span></a>"#,
            escape(&entry.name)
        ));
    }
    if entries.is_empty() {
        rows.push_str(r#"<div class="empty">Esta carpeta está vacía</div>"#);
    }

    let title = escape(segments.last().copied().unwrap_or("LAN Share"));
    let summary = format!("{} elementos · solo lectura", entries.len());

    format!(
        r#"<!doctype html>
<html lang="es">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title} · LAN Share</title>
<style>{STYLE}</style>
</head>
<body>
<main>
<header>
<div class="brand"><span class="logo">{LOGO}</span><span>LAN Share</span></div>
<nav class="crumbs">{crumbs}</nav>
<p class="summary">{summary}</p>
</header>
<section class="list">{rows}</section>
<footer>Compartido con LAN Share</footer>
</main>
</body>
</html>"#
    )
}

const FOLDER: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/></svg>"#;
const FILE: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8z"/><path d="M14 3v5h5"/></svg>"#;
const LOGO: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="6" cy="12" r="2.4"/><circle cx="18" cy="6" r="2.4"/><circle cx="18" cy="18" r="2.4"/><path d="M8.2 11l7.6-4M8.2 13l7.6 4"/></svg>"#;

const STYLE: &str = r#"
:root{color-scheme:light dark;--bg:#f5f6fa;--card:#fff;--text:#0f172a;--muted:#64748b;--line:#e5e7ef;--accent:#4f46e5;--hover:#f1f2fb}
@media(prefers-color-scheme:dark){:root{--bg:#0b1020;--card:#131a2e;--text:#e8ecf8;--muted:#8d98b5;--line:#232c47;--accent:#818cf8;--hover:#1a2340}}
*{box-sizing:border-box}
body{margin:0;background:var(--bg);color:var(--text);font:15px/1.5 -apple-system,BlinkMacSystemFont,"Segoe UI",Roboto,sans-serif}
main{max-width:820px;margin:0 auto;padding:40px 20px 24px}
header{margin-bottom:22px}
.brand{display:flex;align-items:center;gap:10px;font-weight:700;font-size:18px}
.logo{width:32px;height:32px;display:grid;place-items:center;border-radius:9px;color:#fff;background:linear-gradient(135deg,#6366f1,#8b5cf6)}
.logo svg{width:18px;height:18px}
.crumbs{margin-top:18px;display:flex;flex-wrap:wrap;align-items:center;gap:6px;font-size:22px;font-weight:650;letter-spacing:-.01em}
.crumbs a{color:var(--text);text-decoration:none}.crumbs a:hover{color:var(--accent)}
.sep{color:var(--muted);font-weight:400}
.summary{margin:4px 0 0;color:var(--muted);font-size:13px}
.list{background:var(--card);border:1px solid var(--line);border-radius:16px;overflow:hidden;box-shadow:0 1px 2px rgba(15,23,42,.04)}
.row{display:flex;align-items:center;gap:14px;padding:13px 18px;color:inherit;text-decoration:none;border-top:1px solid var(--line)}
.row:first-child{border-top:0}.row:hover{background:var(--hover)}
.icon{width:36px;height:36px;border-radius:10px;display:grid;place-items:center;flex:none}
.icon svg{width:19px;height:19px}
.icon.dir{background:rgba(99,102,241,.14);color:var(--accent)}
.icon.file{background:rgba(100,116,139,.14);color:var(--muted)}
.name{flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-weight:550}
.meta{color:var(--muted);font-size:13px;flex:none}
.empty{padding:48px 20px;text-align:center;color:var(--muted)}
footer{margin-top:22px;text-align:center;color:var(--muted);font-size:12px}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_file_names() {
        let html = render_listing(
            "",
            &[Entry {
                name: "<script>alert(1)</script>".into(),
                is_dir: false,
                size: 1,
            }],
        );
        assert!(!html.contains("<script>alert"));
        assert!(html.contains("&lt;script&gt;"));
    }

    #[test]
    fn formats_sizes() {
        assert_eq!(human_size(512), "512 B");
        assert_eq!(human_size(1536), "1.5 KB");
    }
}
