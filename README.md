# KinDrive

Portable Autonomous AI Coding Agent.

KinDrive lives on a USB drive and turns (almost) any computer into an AI-assisted
workspace. Connect the drive, run **START**, and press **Ctrl+K** (Windows/Linux)
or **Cmd+K** (macOS) to open the Spotlight-style interface.

## Repository layout

```
KinDrive/
  README.md
  START.bat        <- Windows (double-click)
  START.command    <- macOS (double-click)
  START.sh         <- Linux (./START.sh)
  Code/            <- all source code (Rust + Tauri/React)
  KinDriveData/    <- portable runtime data (models, memory, config)
```

`KinDriveData/` is created on first run and is **not** part of the repository.
The USB root is intentionally minimal: README, the three START launchers, and
the two folders.

## Platform support

| OS | Launcher | Binary |
|---|---|---|
| Windows x64 | `START.bat` | `Code/target/release/kindrive.exe` |
| macOS (Apple Silicon / Intel) | `START.command` | `Code/target/release/kindrive` |
| Linux x64 | `START.sh` | `Code/target/release/kindrive` |

Binaries are **per-platform**. A Windows `.exe` cannot run on macOS or Linux.
On macOS/Linux, `START` builds the binary from source the first time (requires
Rust from https://rustup.rs). After that it launches instantly.

> **macOS note:** double-click `START.command`. If macOS blocks it, run
> `chmod +x START.command` once in Terminal, or run `bash START.command`.
> Do **not** run `START.bat` on macOS/Linux — it is a Windows-only script.

## First run

1. Connect the USB.
2. Run the launcher for your OS.
3. The first launch builds the app and downloads/sets up the model.
4. Press **Ctrl+K** / **Cmd+K** to focus the chat.

The default model is Qwen2.5-Coder-7B; Nemotron-3.5-Bolt-E4B is available as an
alternative. Change it in **Settings**.

## Features

- Spotlight-style chat UI (Tauri + React, no Electron).
- Autonomous agent mode with live activity (tools: files, search, terminal, git, tests).
- Local inference via persistent `llama-server` (model loaded once, runs in background).
- Persistent memory (SQLite + FTS5).
- Security: per-operation permissions, sensitive-path blocking, audit log, backups.
- Document extraction: PDF (layout-aware Markdown), Excel, Word, plain text.
- OCR for images (on-demand model download).
- Optional OpenRouter provider (paste your API key in Settings).

## Windows Defender false positive

KinDrive is an unsigned binary that can execute shell commands and write files,
so Windows Defender's ML heuristic may flag it. This is a **false positive**.
Building locally avoids it. If needed, add an exclusion for the KinDrive folder
(as Administrator):

```powershell
Add-MpPreference -ExclusionPath "D:\KinDrive"
```

## Build from source

```sh
cd Code
cargo build --release -p kindrive
```

The binary is `Code/target/release/kindrive` (`kindrive.exe` on Windows).

## License

MIT
