# Clipora

Clipora es una aplicación local para capturar y organizar imágenes del portapapeles, creada con Rust, Tauri 2 y React. El nombre es provisional. Actualmente solo está implementado Windows; Linux y macOS son trabajo futuro. ShareX es una referencia de comportamiento, no una fuente de código ni recursos.

## Funciones

- Captura de región propia con **Ctrl+Shift+4** y copia opcional al capturar.
- **Ctrl+Shift+5** muestra u oculta solo el tendedero de ancho completo. Cambia o desactiva este atajo en Configuración → Sistema; «Restablecer» recupera el predeterminado.
- Monitoreo de imágenes del portapapeles y almacenamiento local del historial.
- Estantes flotantes **Clásico**, **Lista** y **Tendedero**; tendedero de historial de ancho completo con desplazamiento.
- Visor de imágenes, acciones de copia y guardado, y ventana de configuración independiente.

Las funciones y la interacción real con otras aplicaciones dependen de Windows; no todas las combinaciones de monitores, DPI y aplicaciones están verificadas. No se promete captura de contenido protegido ni conversión HDR correcta. El destino debe aceptar el arrastre nativo de archivos.

## Requisitos y ejecución en Windows

Se ha usado Windows 11 x64. Instala Node.js 22.12 o una versión compatible posterior, Rust estable para `x86_64-pc-windows-msvc`, Visual Studio Build Tools con desarrollo de escritorio C++ y Windows SDK, y WebView2 Runtime. Consulta los [requisitos de Tauri](https://v2.tauri.app/start/prerequisites/).

```powershell
npm ci
npm run tauri dev
```

Para compilar el ejecutable de producción sin instalador:

```powershell
npx tauri build --no-bundle
.\src-tauri\target\release\clipora.exe
```

La compilación sin bundle no se ha vuelto a verificar para esta preparación del repositorio. La configuración actual tiene `bundle.active: false`: no configura ni produce un instalador NSIS. No hay instalador publicado. Las dependencias de desarrollo se descargan al preparar el proyecto.

Activa el inicio automático solo desde el ejecutable de producción instalado o de release, nunca desde una compilación debug: Windows registra la ruta del ejecutable actual y una ruta debug puede depender del servidor de desarrollo.

## Privacidad y límites

La aplicación está diseñada para uso local, sin telemetría, cuenta ni subida a servicios de red. Las imágenes, miniaturas y metadatos SQLite se guardan en el directorio local de datos de la aplicación (normalmente bajo `%LOCALAPPDATA%\app.clipora.desktop`). La configuración y el historial pueden contener información sensible. Las descargas de herramientas y dependencias de compilación sí necesitan red. La exclusión del estante en capturas depende de Windows y no es una garantía.

El historial a pantalla completa filtra por días sin borrar archivos y muestra hasta las 500 capturas más recientes. El cierre de una foto en el tendedero solo la oculta; eliminar una captura solicita confirmación e intenta eliminar los archivos locales, pero actualmente los fallos de eliminación de archivos no se notifican. Consulta [WINDOWS_POC.md](docs/WINDOWS_POC.md) para verificaciones y limitaciones pendientes.

## Pruebas

```powershell
npm test
npm run typecheck
npm run build
cargo test --locked --manifest-path crates/clipora-core/Cargo.toml
cargo test --locked --manifest-path crates/clipora-platform/Cargo.toml
cargo test --locked --manifest-path src-tauri/Cargo.toml
```

## Hoja de ruta

- **Linux:** implementar primero X11; estudiar Wayland mediante portales, sujetos a permisos y limitaciones del compositor. Todavía no está implementado ni verificado.
- **macOS:** implementar el backend y gestionar permisos de captura y accesibilidad, firma y notarización antes de distribuir. Todavía no está implementado ni verificado.
- El usuario dispone de máquinas Mac y Linux para pruebas futuras; esto no implica soporte actual.

## English summary

Clipora is a local-first Windows screenshot and clipboard-image utility with configurable shelves, a full-width history clothesline, an image viewer and settings. Linux and macOS are future work, not supported today. The project does not use telemetry or a mandatory network service at runtime. Build prerequisites and commands are listed above; the current Tauri configuration disables installer bundling. See [licensing](docs/LICENSING.md) and the [preliminary dependency inventory](docs/THIRD_PARTY_LICENSES.md) before redistribution.
