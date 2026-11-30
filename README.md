# KinDrive

Portable Autonomous AI Coding Agent.

KinDrive lives on a USB drive and turns (almost) any computer into an AI-assisted
workspace. Connect the drive, run `START`, and press **Ctrl+K** (Windows/Linux) or
**Cmd+K** (macOS) to open the Spotlight-style interface.

## Repository layout

```
KinDrive/
  README.md          <- you are here
  START.bat / .ps1   <- build (if needed) and launch
  Code/              <- all source code (Rust workspace)
    crates/          <- kin_core, kin_runtime, ..., kin_drive
    Cargo.toml
    launchers/       <- per-OS launch scripts
    scripts/         <- download_model, flash_usb, setup
```

The USB runtime tree (models, memory, config, ...) is created on first run under
a portable root (e.g. `D:\KinDrive`) and is NOT part of this repository.

## Quick start

```sh
# Windows
START.bat

# Linux/macOS
./START.ps1   # or: cd Code && cargo build --release && ./target/release/kindrive
```

First run builds the binary and downloads the default model (Qwen2.5-Coder-7B).

## Windows Defender false positive

KinDrive is an unsigned binary that can execute shell commands and write files, so
Windows Defender's ML heuristic may flag it as `Trojan:Win32/Bearfoos.A!ml`.
This is a **false positive**.

To avoid it entirely, build locally (recommended, which is what `START` does).

If Defender blocks a prebuilt binary, add an exclusion (as Administrator):

```powershell
Add-MpPreference -ExclusionPath "D:\KinDrive"
```

## First-run setup (manual)

```powershell
# Windows
.\\Code\\setup.ps1

# Linux/macOS
./Code/setup.sh
```

## Models

KinDrive runs GGUF models via llama.cpp. Place a `.gguf` in `models/` and set
`model_file` in `config/kindrive.toml`.

Recommended: Qwen2.5-Coder-7B-Instruct (Q4_K_M, ~4.7 GB).

Note on Ornith 1.5: no 9B GGUF exists publicly (only MLX for Mac and 122B GGUF),
so KinDrive defaults to a configurable model.

## License

MIT