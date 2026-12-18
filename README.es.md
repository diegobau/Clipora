<p align="center"><img src="docs/media/banner.png" alt="Clipora" width="900"></p>
<p align="center">
  <a href="https://github.com/diegobau/Clipora/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/diegobau/Clipora/ci.yml?label=Windows%20CI" alt="CI de Windows"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="Licencia MIT"></a>
  <a href="https://github.com/diegobau/Clipora/releases"><img src="https://img.shields.io/github/v/release/diegobau/Clipora?include_prereleases&label=release" alt="Última versión o versión preliminar"></a>
  <a href="https://github.com/diegobau/Clipora/stargazers"><img src="https://img.shields.io/github/stars/diegobau/Clipora" alt="Estrellas en GitHub"></a>
  <img src="https://img.shields.io/badge/platform-Windows-blue" alt="Windows">
  <img src="https://img.shields.io/badge/Rust-orange?logo=rust" alt="Rust">
  <img src="https://img.shields.io/badge/Tauri-2-blue?logo=tauri" alt="Tauri 2">
  <img src="https://img.shields.io/badge/React-blue?logo=react" alt="React">
  <img src="https://img.shields.io/badge/TypeScript-blue?logo=typescript" alt="TypeScript">
</p>
<p align="center"><strong>Capture. Hang. Drag. Create.</strong><br>Your clipboard, brought to life.</p>
<p align="center">Clipora convierte capturas e imágenes del portapapeles en una bandeja flotante local.<br>Captura, recupera y arrastra imágenes a tu flujo de trabajo, sin cuentas ni servicios en la nube.</p>
<p align="center"><a href="https://github.com/diegobau/Clipora/releases">Descargar</a> · <a href="#funciones">Funciones</a> · <a href="#instalación">Instalar</a> · <a href="docs/ARCHITECTURE.md">Documentación</a></p>
<p align="center"><a href="README.md">English</a> · <strong>Español</strong></p>

> **Alpha de Windows `0.1.0-alpha.1`** · Gratis y de código abierto (MIT) · Creado por Digital Tres. macOS y Linux están planificados, pero no disponibles. No es una versión estable 1.0.

## Por qué Clipora

- **Tendedero:** mantén imágenes visibles en una cuerda flotante y recorre el historial a lo ancho de la pantalla.
- **Arrastre nativo:** arrastra una imagen como archivo a aplicaciones compatibles; no es un arrastre HTML simulado.
- **Local primero:** las imágenes y el historial permanecen en tu dispositivo; el monitoreo requiere consentimiento.

## Tendedero

<p align="center"><img src="docs/media/clothesline-full.png" alt="Historial del tendedero a ancho completo" width="900"></p>
<p align="center"><img src="docs/media/clothesline-mode.png" alt="Tendedero compacto" width="520"></p>
<p align="center"><img src="docs/media/clipboard-workflow.gif" alt="Llegada de imágenes al tendedero en la demostración" width="800"></p>

Arrastra la cuerda o usa la rueda para recorrer el historial a ancho completo; la animación completa añade inercia, caídas y una curva según las dimensiones de la imagen. Haz doble clic en una imagen para abrir el visor. Elige animaciones completas, reducidas o ninguna en Configuración. El material del arrastre nativo (`drag-and-drop.gif`) está pendiente.

## Tres modos visuales

| Clásico | Lista | Tendedero |
| --- | --- | --- |
| <img src="docs/media/classic-mode.png" alt="Modo clásico" width="280"> | <img src="docs/media/list-mode.png" alt="Modo lista" width="280"> | <img src="docs/media/clothesline-mode.png" alt="Modo tendedero" width="280"> |
| Tarjetas compactas | Lista vertical densa | Fotos en una cuerda, con historial a ancho completo |

## Temas, configuración y visor

| Oscuro | Claro |
| --- | --- |
| <img src="docs/media/dark-theme.png" alt="Tema oscuro" width="420"> | <img src="docs/media/light-theme.png" alt="Tema claro" width="420"> |

| Configuración | Visor |
| --- | --- |
| <img src="docs/media/settings.png" alt="Configuración" width="420"> | <img src="docs/media/viewer.png" alt="Visor de imágenes" width="420"> |

Estas imágenes muestran la interfaz React real con datos ficticios y un entorno simulado; no son grabaciones de ventanas nativas. El banner es una ilustración. Consulta el [origen del material](docs/media/README.md).

## Funciones

- Captura una región de pantalla y, opcionalmente, copia automáticamente las capturas de Clipora.
- Monitorea **imágenes** del portapapeles con consentimiento y conserva un historial local.
- Elige Clásico, Lista o Tendedero; recorre el historial a ancho completo arrastrando la cuerda o desplazándote.
- Copia, guarda, fija, cierra, elimina con confirmación y arrastra imágenes a aplicaciones compatibles.
- Visualiza imágenes con zoom y navegación; ábrelas en la ventana principal.
- Usa el icono de bandeja del sistema, el inicio automático opcional y los temas del sistema, oscuro o claro.

## Instalación

### Windows: alpha portable

Cuando se publiquen, descarga el ZIP portable y `SHA256SUMS.txt` desde [Releases](https://github.com/diegobau/Clipora/releases). El ejecutable alpha no está firmado; Windows SmartScreen puede advertirte. Después de verificar la descarga y decidir confiar en ella, selecciona **Más información → Ejecutar de todas formas**. Compara el hash del ZIP con la suma publicada en PowerShell:

```powershell
Get-FileHash .\clipora-windows.zip -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

Los hashes deben coincidir. Una suma por sí sola no autentica al autor si ambos archivos fueron sustituidos. Extrae el ZIP y ejecuta `clipora.exe`. El flujo de release genera artefactos de compilación; no garantiza una publicación. Actualmente no hay un instalador configurado.

### Compilar desde el código fuente

En Windows instala Node.js 22.12 o una versión compatible posterior, Rust estable para `x86_64-pc-windows-msvc`, Visual Studio Build Tools con desarrollo de escritorio C++ y Windows SDK, y WebView2 Runtime. Consulta los [requisitos de Tauri](https://v2.tauri.app/start/prerequisites/).

```powershell
npm ci
npm run tauri dev
```

Para obtener un ejecutable de producción sin instalador:

```powershell
npx tauri build --no-bundle
.\src-tauri\target\release\clipora.exe
```

Activa el inicio automático solo desde un ejecutable de producción, no de depuración: Windows registra la ruta del ejecutable actual. La compilación descarga dependencias.

## Atajos de teclado

| Atajo | Acción |
| --- | --- |
| Ctrl+Shift+4 | Iniciar captura de región (sujeto a disponibilidad del atajo). |
| Ctrl+Shift+5 | Mostrar u ocultar el tendedero a ancho completo; configurable o desactivable en Configuración → Sistema. |
| Esc | Cerrar el visor de imágenes. |
| Flecha izquierda / derecha | Navegar entre imágenes en el visor. |
| Win+Shift+S | La herramienta Recortes de Windows sigue funcionando; Clipora no la intercepta. |

## Configuración

Configuración ofrece estilo y posición de la bandeja, posición y margen vertical del tendedero completo, días de historial, cantidad visible, duración o permanencia indefinida, opacidad y nivel de animación. También permite elegir tema, autorizar o pausar el monitoreo, activar copia al capturar e inicio automático, y cambiar o desactivar el atajo del tendedero. La bandeja está excluida de las capturas de pantalla de forma predeterminada; activa «Permitir que Clipora aparezca en capturas y grabaciones de pantalla» para que la bandeja de Clipora aparezca en capturas y grabaciones. Filtrar el historial no elimina archivos. La vista de historial de la bandeja ordena y filtra las capturas por su fecha de creación (`created_at`) y tiene un límite de 500. Al volver a copiar una imagen antigua, se deduplica y conserva su fecha de creación original.

## Privacidad

Clipora no tiene funciones de red: no hay telemetría, cuentas ni subidas. La política de seguridad de contenido de la aplicación solo permite IPC local; esto se basa en el código fuente y las dependencias directas: consulta [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). El monitoreo comienza solo con consentimiento y puede pausarse o revocarse. Se respetan las marcas de exclusión del portapapeles de Windows en la medida de lo posible; no garantizan que no haya exposición. La opción de visibilidad de la bandeja solo cambia la exclusión de la propia ventana de la bandeja de Clipora; Windows o las herramientas de captura pueden imponer limitaciones y no es una garantía de privacidad. Imágenes, miniaturas, configuración y metadatos SQLite se guardan localmente, normalmente en `%LOCALAPPDATA%\app.clipora.desktop`, y pueden contener información sensible. Actualmente no se notifican fallos al eliminar archivos; borrar no equivale a un borrado forense. La descarga de herramientas y dependencias requiere conexión.

## Arquitectura

```mermaid
flowchart TB
  UI[Interfaz React + TypeScript] -->|IPC validado| Host[src-tauri: ciclo de vida, almacenamiento, bandeja]
  Host --> Core[crates/clipora-core: geometría y contratos]
  Host --> Platform[crates/clipora-platform: integración nativa Windows]
  Platform --> Core
```

Consulta la [arquitectura](docs/ARCHITECTURE.md), la [verificación de Windows](docs/WINDOWS_POC.md), las [licencias](docs/LICENSING.md) y el [registro de cambios](CHANGELOG.md).

## Tecnologías

Rust · Tauri 2 · React · TypeScript · SQLite · API nativas de Windows

## Contribuir

Consulta [CONTRIBUTING.md](CONTRIBUTING.md) para preparar el entorno, ejecutar pruebas y contribuir. Ideas para una primera contribución: mejorar la documentación, añadir pruebas deterministas de interfaz o ayudar con la accesibilidad. Usa datos ficticios.

## Hoja de ruta

- Instalador de Windows y más validación nativa.
- Linux: primero X11, después investigar portales de Wayland y límites de los compositores.
- Backend de macOS y permisos de la plataforma.
- Internacionalización (i18n).
- Posibles ideas para el editor: redimensionar, recortar y quitar el fondo.

Son planes o ideas, no funciones disponibles ni compromisos con fecha.

## Limitaciones conocidas

- La interfaz de la aplicación está actualmente **solo en español**; se planea i18n.
- Los ejecutables no están firmados; Windows puede mostrar advertencias de SmartScreen.
- El texto de las tarjetas del modo Clásico puede quedar recortado. La exclusión de ventanas durante la captura no está garantizada; la bandeja puede mostrarse en capturas si se activa la opción en Configuración.
- Con Win+Shift+S, en nuestras pruebas la notificación de Recortes de Windows puede aparecer antes que la bandeja; el tiempo depende de tu sistema.
- Solo se incorporan imágenes del portapapeles, no texto. La aplicación de destino debe aceptar archivos.
- Falta verificar más combinaciones de DPI, monitores y aplicaciones reales; no se garantiza captura de contenido protegido ni conversión HDR.
- Las imágenes de la interfaz en este README usan datos ficticios y un entorno simulado, no grabaciones de ventanas nativas; falta grabar el arrastre nativo.

## Créditos

Creado por Digital Tres. [ShareX](https://getsharex.com/) sirvió únicamente como referencia de comportamiento; la política del proyecto es no copiar código ni recursos de ShareX (consulta [docs/LICENSING.md](docs/LICENSING.md)).

## Licencia

[MIT](LICENSE).

Si Clipora mejora tu flujo de trabajo, considera darle una estrella al repositorio.
