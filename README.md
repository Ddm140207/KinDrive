# KinDrive

Portable Autonomous AI Coding Agent.

KinDrive lives on a USB drive and turns (almost) any computer into an AI-assisted
workspace. Connect the drive, run the launcher for your OS, and press **Ctrl+K**
(Windows/Linux) or **Cmd+K** (macOS) to open the Spotlight-style interface.

## Status

Phase 1 (Portable Foundation) + partial Phase 2-5 implemented in Rust. Local LLM
inference is supported via a `llama-cli` subprocess adapter (place the binary in
`runtime/` and a GGUF model in `models/`). A no-op fallback keeps the agent
usable for file/project tasks without a model. An optional remote OpenAI-compatible
provider can be enabled via config + `KINDRIVE_API_KEY`.

## Layout (on the USB drive)

```
KinDrive/
  launchers/   windows/ macos/ linux/
  runtime/     kindrive binaries + optional llama-cli
  models/      GGUF models
  engine/
  memory/      SQLite database (kindrive.db)
  projects/
  tools/
  cache/
  config/      kindrive.toml
  logs/
  backups/
```

## Build

Requires Rust 1.85+.

```sh
cargo build --release
```

The binary is `target/release/kindrive` (or `kindrive.exe` on Windows).

## Run

```sh
# Initialize a portable tree
kindrive init --root /path/to/KinDrive

# Show capabilities
kindrive info

# Headless one-shot task
kindrive task "Summarize this project" --project /path/to/project

# Interactive UI (default)
kindrive
```

## Tests

```sh
cargo test --workspace
```

## Architecture

See `docs/architecture.md`.

## Models

KinDrive runs GGUF models via llama.cpp (CPU + optional GPU). Place a `.gguf` file in
`models/` and set `model_file` in `config/kindrive.toml`.

Recommended open-weights models (GGUF available on Hugging Face):

- **Qwen2.5-Coder-7B-Instruct** (Q4_K_M, ~4.5 GB) — best balance for coding.
- **DeepSeek-Coder-V2-Lite-Instruct** (Q4, ~9 GB) — stronger, needs more RAM.
- **Phi-3.5-mini-instruct** (Q4, ~2.5 GB) — small/fast for low-RAM machines.

Use `scripts/download_model.ps1` / `scripts/download_model.sh` to fetch a GGUF.

### Note on Ornith 1.5

The prompt's first candidate, `ornith-ai/Ornith-1.5-9B`, is published by DeepReinforce
as **MLX** weights (Apple Silicon only) and as a 122B GGUF. There is currently **no
9B GGUF** suitable for llama.cpp, so KinDrive cannot run Ornith 9B on Windows/Linux
or via its GGUF backend today. The 122B GGUF exceeds a 64 GB USB budget. KinDrive
therefore defaults to a configurable model and keeps Ornith as a future backend
candidate (an MLX adapter for macOS is a possible future addition).

## Windows Defender false positive

KinDrive is an unsigned binary that can execute shell commands and write files, so
Windows Defender's ML heuristic may flag it as `Trojan:Win32/Bearfoos.A!ml`.
This is a **false positive**.

To avoid it entirely, build locally (recommended):

```sh
cargo build --release
```

Binaries compiled on your own machine are not flagged. If you use a prebuilt binary
and Defender blocks it, add an exclusion for the KinDrive folder:

PowerShell (as Administrator):
```powershell
Add-MpPreference -ExclusionPath "D:\KinDrive"
```

Or via Windows Security → Virus & threat protection → Manage settings → Exclusions.

We also submit releases to Microsoft for analysis; until then, local builds are the
safest option.

## First-run setup (recommended flow)

Instead of copying a prebuilt binary, run the bootstrap wizard on the target
machine. It installs Rust if needed, builds KinDrive locally, downloads the model,
prepares the USB tree, and launches:

Windows:
```powershell
.\\setup.ps1
```

Linux/macOS:
```sh
./setup.sh
```

After the first run, the USB is self-contained: just run the launcher and press
Ctrl+K / Cmd+K.

## License

MIT
