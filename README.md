<p align="center">
  <img src="Code/assets/banner.jpg" alt="KinDrive" width="100%" />
</p>

<h1 align="center">KinDrive</h1>

<p align="center">
  <strong>Your AI. Your Drive. Your Workspace.</strong><br/>
  Agente de programación autónomo, portable y local. Vive en una memoria USB.
</p>

<p align="center">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-1.85%2B-orange?logo=rust" />
  <img alt="Tauri" src="https://img.shields.io/badge/Tauri-2.x-24C8DB?logo=tauri" />
  <img alt="React" src="https://img.shields.io/badge/React-18-61DAFB?logo=react" />
  <img alt="License" src="https://img.shields.io/badge/license-MIT-blue" />
  <img alt="Platforms" src="https://img.shields.io/badge/platforms-Windows%20%7C%20macOS%20%7C%20Linux-lightgrey" />
</p>

---

KinDrive convierte una USB normal en un entorno de trabajo con IA. Conectas la
unidad, abres el launcher de tu sistema, y ya tienes un agente que **entiende
proyectos, escribe código, ejecuta comandos, corre tests y recuerda el contexto**
— sin IDE, sin Electron y sin depender de la nube.

- **IA local** con `llama.cpp` (GGUF), CPU o GPU.
- **Interfaz nativa** en Rust + Tauri + React (~14 MB, sin Chromium embebido).
- **Portable**: todo (modelos, memoria, config) vive en la USB.
- **Seguro por diseño**: permisos por operación, bloqueo de secretos, auditoría.
- **Lee tus archivos**: PDF, Excel, Word, texto, imágenes (OCR).
- **OpenRouter opcional** si quieres modelos remotos con tu propia API key.

---

## <img src="https://api.iconify.design/lucide/list.svg?color=%234d9fff&amp;width=22" width="22" /> Tabla de contenidos

- [Quick start](#-quick-start)
- [Estructura de la USB](#-estructura-de-la-usb)
- [Características](#-características)
- [Modelos](#-modelos)
- [Documentos y OCR](#-documentos-y-ocr)
- [OpenRouter](#-openrouter)
- [Seguridad](#-seguridad)
- [Rendimiento](#-rendimiento)
- [Compilar desde código](#-compilar-desde-código)
- [Solución de problemas](#-solución-de-problemas)
- [Roadmap](#-roadmap)
- [Licencia](#-licencia)

---

## <img src="https://api.iconify.design/lucide/rocket.svg?color=%234d9fff&amp;width=22" width="22" /> Quick start

1. Conecta la USB.
2. Entra a la carpeta **`LAUNCHERS`**.
3. Doble clic en el archivo de tu sistema operativo:

| Sistema | Archivo | Notas |
|---|---|---|
| **Windows** | `WINDOWS_START.bat` | Doble clic |
| **macOS** | `MAC_START.command` | Doble clic. Si macOS lo bloquea: `chmod +x MAC_START.command` y volver a abrir |
| **Linux** | `LINUX_START.sh` | `chmod +x LINUX_START.sh && ./LINUX_START.sh` |

4. Espera a que cargue el modelo (la primera vez tarda).
5. Presiona **Ctrl + K** (Windows/Linux) o **Cmd + K** (macOS) y escribe.

> [!IMPORTANT]
> Los binarios son **por plataforma**. Un `.exe` de Windows no corre en macOS ni
> Linux. En macOS/Linux, el launcher compila desde el código la primera vez
> (necesitas Rust: <https://rustup.rs>). Después abre al instante.
>
> Nunca ejecutes `WINDOWS_START.bat` en macOS/Linux.

---

## <img src="https://api.iconify.design/lucide/folder-tree.svg?color=%234d9fff&amp;width=22" width="22" /> Estructura de la USB

```
KinDrive/
├── README.md
├── LAUNCHERS/
│   ├── WINDOWS_START.bat
│   ├── MAC_START.command
│   └── LINUX_START.sh
├── Code/                 # código fuente (Rust + Tauri/React)
└── KinDriveData/         # datos portables (se crea al primer arranque)
    ├── models/           # modelos GGUF + modelos OCR
    ├── runtime/          # binarios de llama.cpp
    ├── config/           # kindrive.toml
    ├── memory/           # SQLite (conversaciones, tareas)
    ├── projects/         # espacio de trabajo
    ├── logs/  cache/  backups/
```

`KinDriveData/` **no** está en el repositorio: se genera en tu USB y contiene
tus modelos y tu memoria.

---

## <img src="https://api.iconify.design/lucide/sparkles.svg?color=%234d9fff&amp;width=22" width="22" /> Características

| Área | Qué hace |
|---|---|
| **Chat** | Interfaz tipo Spotlight, limpia, con temas claro/oscuro y logo adaptativo |
| **Agente autónomo** | Ciclo Understand → Explore → Plan → Execute → Test → Evaluate → Iterate → Deliver |
| **Herramientas** | Leer/escribir archivos, buscar, terminal, git, ejecutar tests, listar proyectos |
| **Actividad en vivo** | Panel que muestra cada paso del agente mientras trabaja |
| **Memoria** | SQLite + FTS5: conversaciones, preferencias, proyectos, tareas, auditoría |
| **Contexto** | Indexación de proyectos respetando `.gitignore`, detección de lenguajes y entry points |
| **Documentos** | PDF (Markdown con layout), Excel, Word, texto |
| **OCR** | Imágenes → texto con descarga de modelos bajo demanda |
| **Multi-modelo** | Qwen, Nemotron y los `.gguf` que pongas en `models/` |
| **OpenRouter** | Pega tu API key y usa Claude, GPT, Gemini, Llama, DeepSeek… |
| **Hotkey global** | Ctrl + K / Cmd + K |
| **Portable** | Cero instalación en el host; todo en la USB |

---

## <img src="https://api.iconify.design/lucide/cpu.svg?color=%234d9fff&amp;width=22" width="22" /> Modelos

KinDrive ejecuta modelos **GGUF** con `llama.cpp`.

| Modelo | Tamaño Q4 | Ideal para |
|---|---|---|
| **Qwen2.5-Coder-7B** (default) | ~4.4 GB | Código, refactors, tareas de agente |
| **Nemotron-3.5-Bolt-E4B** | ~4.7 GB | Chat rápido, tool use, conversación |
| *Tu propio `.gguf`* | — | Cualquier modelo compatible con llama.cpp |

- Cambia de modelo en **Settings → Model**.
- Para añadir uno nuevo: copia el `.gguf` a `KinDriveData/models/` y refresca.
- El modelo se carga **una sola vez** en un `llama-server` persistente, oculto
  en segundo plano. Los mensajes siguientes son rápidos.

### KinCat.V1 (roadmap)
Un modelo ligero tipo "daily driver". Mezclar pesos de Qwen y Nemotron no es
posible (arquitecturas distintas), así que KinCat se plantea como:
1. **MoE a nivel de agente** (ya soportado: elige el modelo según la tarea).
2. **Destilación** a un modelo de ~1.5B para PCs muy modestas.

Ver [`Code/docs/kincat_v1.md`](Code/docs/kincat_v1.md).

---

## <img src="https://api.iconify.design/lucide/file-text.svg?color=%234d9fff&amp;width=22" width="22" /> Documentos y OCR

| Formato | Soporte | Detalle |
|---|---|---|
| PDF | Sí, Markdown con layout | `pdf-inspector` (headings, tablas, columnas) + fallback `pdf-extract` |
| Excel `.xlsx/.xls/.ods/.xlsb` | Sí, tabla Markdown + TSV | `calamine` |
| Word `.docx` | Sí, texto + Markdown | `zip` + `quick-xml` |
| Texto / código | Sí | Lectura UTF-8 |
| Imágenes `.png/.jpg/...` | Sí, OCR | `ocrs` (pure Rust); modelos se descargan al primer uso (~20 MB) |
| PDF escaneado | Detectado | Avisa que necesita OCR (render de páginas pendiente) |

**Flujo OCR:** si adjuntas una imagen y faltan los modelos, KinDrive te pregunta
si quieres descargarlos, los baja a `KinDriveData/models/ocr/` y reintenta.
Después funciona **offline**.

Ver [`Code/docs/extraction.md`](Code/docs/extraction.md).

---

## <img src="https://api.iconify.design/lucide/globe.svg?color=%234d9fff&amp;width=22" width="22" /> OpenRouter

1. Ve a **Settings → Remote provider**.
2. Pega tu API key (`sk-or-...`).
3. Elige base URL (`https://openrouter.ai/api/v1`) y modelo.
4. Activa **Enabled**.

Cuando está activo, KinDrive usa el proveedor remoto; si lo desactivas, vuelve
al modelo local. La conexión remota **nunca** es obligatoria.

---

## <img src="https://api.iconify.design/lucide/shield-check.svg?color=%234d9fff&amp;width=22" width="22" /> Seguridad

- **Lectura**: permitida dentro de las raíces autorizadas.
- **Escritura/ejecución**: solo dentro del proyecto autorizado.
- **Rutas sensibles** (`.env`, claves, `.ssh`, sistema) bloqueadas por defecto.
- **Backups** automáticos antes de sobrescribir archivos.
- **Auditoría** de cada operación en SQLite.
- Al elegir un proyecto con el selector de carpeta, esa carpeta se autoriza
  explícitamente para las herramientas.

---

## <img src="https://api.iconify.design/lucide/gauge.svg?color=%234d9fff&amp;width=22" width="22" /> Rendimiento

Objetivos de ingeniería (no garantías universales):

| Métrica | Objetivo |
|---|---|
| Arranque del runtime | < 2 s (sin cargar modelo) |
| UI responsiva | Sí, durante inferencia |
| Modelo cargado una vez | Sí (`llama-server` persistente) |
| Indexación | Incremental |
| Cancelación | Inmediata cuando es posible |

El modelo domina RAM/VRAM. La UI es ligera (~14 MB de binario).

---

## <img src="https://api.iconify.design/lucide/wrench.svg?color=%234d9fff&amp;width=22" width="22" /> Compilar desde código

Requisitos: Rust 1.85+ y, para el frontend, Node 18+ (solo si cambias la UI).

```bash
cd Code

# Frontend (solo si modificaste la UI)
cd kin-tauri && npm install && npm run build && cd ..

# Binario de escritorio (embebe la UI)
cargo build --release -p kindrive
```

Salida: `Code/target/release/kindrive` (`kindrive.exe` en Windows).

También hay un CLI:

```bash
cargo build --release -p kin_drive
kindrive-cli chat "hola"
kindrive-cli task "resume el proyecto" --project ./mi-proyecto
```

---

## <img src="https://api.iconify.design/lucide/alert-triangle.svg?color=%234d9fff&amp;width=22" width="22" /> Solución de problemas

### Windows Defender lo marca como virus
Es un **falso positivo** (binario sin firmar que ejecuta comandos). Compila
localmente o añade una exclusión (como Administrador):

```powershell
Add-MpPreference -ExclusionPath "D:\KinDrive"
```

### macOS: "no se puede abrir porque es de un desarrollador no identificado"
Clic derecho → **Abrir**, o en Terminal:

```bash
cd /Volumes/KinDrive/LAUNCHERS
chmod +x MAC_START.command
./MAC_START.command
```

### La ventana muestra "localhost refused to connect"
Era un build sin la feature `custom-protocol` (usaba el servidor de desarrollo).
Ya está corregido: `cargo build --release -p kindrive` embebe la UI. Si ves ese
error, borra `Code/target/release/` y vuelve a compilar.

### No aparece la consola / se queda cargando
El modelo se carga en segundo plano. La primera respuesta tarda; después es
rápido. Puedes comprobar el servidor en `http://127.0.0.1:9123/health`.

### La USB no se detecta
Asegúrate de que está montada y que `KinDriveData/` existe. En macOS el volumen
suele estar en `/Volumes/KinDrive`.

---

## <img src="https://api.iconify.design/lucide/map.svg?color=%234d9fff&amp;width=22" width="22" /> Roadmap

- [x] Runtime portable + configuración
- [x] UI nativa (Tauri + React) con temas y logo adaptativo
- [x] Inferencia local (`llama-server` persistente)
- [x] Agente autónomo con actividad en vivo
- [x] Memoria persistente (SQLite + FTS5)
- [x] Extracción PDF/Excel/Word
- [x] OCR de imágenes con descarga bajo demanda
- [x] Proveedor OpenRouter
- [ ] OCR para PDF escaneado (render de páginas)
- [ ] `oar-ocr` (español completo + tablas)
- [ ] KinCat.V1
- [ ] Builds precompilados multiplataforma (CI)

---

## <img src="https://api.iconify.design/lucide/users.svg?color=%234d9fff&amp;width=22" width="22" /> Contribuir

Contribuciones bienvenidas. Abre un issue o un PR. Para cambios grandes,
describe primero la propuesta.

---

## <img src="https://api.iconify.design/lucide/scale.svg?color=%234d9fff&amp;width=22" width="22" /> Licencia

MIT. Consulta el archivo [`LICENSE`](LICENSE).

---

<p align="center">
  <sub>Hecho por la comunidad KinDrive · Your AI. Your Drive. Your Workspace.</sub>
</p>
