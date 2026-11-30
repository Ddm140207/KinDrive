# KinDrive Architecture

## Crates

- `kin_core`: shared types, errors, config schema, identifiers, events, tasks.
- `kin_platform`: OS/arch detection, portable paths, capability probing.
- `kin_config`: portable initialization and config load/save.
- `kin_memory`: SQLite + FTS5 persistent memory.
- `kin_security`: permissions, path guard, audit, backup.
- `kin_tools`: tool broker and concrete tools.
- `kin_context`: project context engine.
- `kin_inference`: inference abstraction and backends.
- `kin_planner`: planning structures.
- `kin_agent`: autonomous agent loop.
- `kin_hotkey`: global hotkey registration.
- `kin_ui`: native egui interface.
- `kin_runtime`: lifecycle and service wiring.
- `kin_drive`: binary entry point / CLI.

## Agent loop

Understand -> Explore -> Plan -> Execute -> Test -> Evaluate -> Iterate -> Deliver.

## Security

Read allowed within authorized roots (or anywhere non-sensitive in minimal mode).
Write/execute require authorized roots. Sensitive paths (.env, keys, system dirs)
are blocked by default. Audit log persisted via kin_memory.

## Persistence

All state lives under the portable root on the USB drive. SQLite uses WAL mode
with checkpoint on shutdown for crash resilience.
