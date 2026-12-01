# KinDrive

Portable Autonomous AI Coding Agent.

KinDrive lives on a USB drive and turns (almost) any computer into an AI-assisted
workspace. Connect the drive, open the **LAUNCHERS** folder, run the launcher for
your OS, and press **Ctrl+K** (Windows/Linux) or **Cmd+K** (macOS) to open the chat.

## Repository layout

```
KinDrive/
  README.md
  LAUNCHERS/
    WINDOWS_START.bat    <- Windows (double-click)
    MAC_START.command    <- macOS (double-click)
    LINUX_START.sh       <- Linux (./LINUX_START.sh)
  Code/                  <- all source code (Rust + Tauri/React)
  KinDriveData/          <- portable runtime data (models, memory, config)
```

`KinDriveData/` is created on first run and is **not** part of the repository.
The USB root is intentionally minimal: README, LAUNCHERS, and two folders.

## Which launcher do I use?

| Your OS | Run this (inside `LAUNCHERS/`) |
|---|---|
| **Windows** | `WINDOWS_START.bat` (double-click) |
| **macOS** | `MAC_START.command` (double-click) |
| **Linux** | `LINUX_START.sh` |

Binaries are **per-platform**. A Windows `.exe` cannot run on macOS or Linux.
On macOS/Linux, the launcher builds the binary from source the first time
(requires Rust from https://rustup.rs). After that it launches instantly.

> **macOS note:** double-click `MAC_START.command`. If macOS blocks it, run
> `chmod +x MAC_START.command` once in Terminal, or `bash MAC_START.command`.
> Never run `WINDOWS_START.bat` on macOS/Linux.

## First run

1. Connect the USB.
2. Open `LAUNCHERS/` and run the file for your OS.
3. The first launch builds the app and sets up the model.
4. Press **Ctrl+K** / **Cmd+K** to focus the chat.

Default model: Qwen2.5-Coder-7B. Alternative: Nemotron-3.5-Bolt-E4B.
Switch models in **Settings**.

## Features

- Spotlight-style chat UI (Tauri + React, no Electron).
- Autonomous agent mode with live activity (files, search, terminal, git, tests).
- Local inference via persistent `llama-server` (model loaded once, runs hidden in background).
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
