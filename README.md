# LAN Share

Aplicación de escritorio para compartir una carpeta en tu red local, en modo
solo lectura. Es la evolución en Rust del proyecto original
[`lan-share-server`](https://github.com/ramondfdez/lan-share-server).

## Características

- Ventana nativa de macOS (Tauri 2) con tema claro/oscuro automático.
- Selección de carpeta con el diálogo del sistema.
- Dirección compartible con botones de copiar y abrir, y **código QR** para el móvil.
- Actividad en vivo: peticiones, dispositivos conectados y datos servidos.
- Visibilidad configurable: red local o solo este equipo.
- Servidor HTTP asíncrono (`axum` + `tokio`) con streaming de archivos.
- Página de exploración moderna para los dispositivos remotos.

## Seguridad

- Solo lectura: no existen rutas de escritura.
- Protección contra `..` y contra enlaces simbólicos que salgan de la carpeta.
- Los archivos y carpetas ocultos (`.algo`) no se listan ni se sirven.
- Sin autenticación ni cifrado: úsalo solo en redes de confianza.

## Ejecutar

```sh
cargo run -p lan-share-app
```

## Estructura

- `crates/lan-share-server`: núcleo HTTP reutilizable, sin dependencias de UI.
- `crates/lan-share-app`: aplicación Tauri (`src/` backend, `ui/` interfaz).

La interfaz son archivos estáticos (`ui/`) sin paso de compilación. Si abres
`ui/index.html` en un navegador, funciona con un backend de demostración.

## Validación

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets
cargo test --workspace
```

## Siguientes pasos

1. Empaquetar `.app`/`.dmg` (`cargo install tauri-cli`, `cargo tauri build`; falta generar `.icns`).
2. Token de acceso opcional y persistencia de ajustes.
3. Soporte de `Range` para reanudar descargas y seekear vídeo.
4. Windows y Linux.
