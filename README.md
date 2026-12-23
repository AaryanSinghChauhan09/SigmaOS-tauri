# SigmaOS-tauri

Tauri desktop webview application runtime for SigmaOS

## Overview
- **Category**: `platform`
- **Repository**: [AaryanSinghChauhan09/SigmaOS-tauri](https://github.com/AaryanSinghChauhan09/SigmaOS-tauri)
- **License**: GPL-3.0-or-later
- **Release Model**: Rolling release (`0.1.0`, no release tags)

## Architecture & Principles
- `#![forbid(unsafe_code)]` enforced
- Structured error handling via `thiserror`
- Deterministic Arrange-Act-Assert unit tests
- Environment-variable configuration only (no hardcoded credentials)

## Commands

```sh
usage: sigmaos-tauri <command> [args]
commands:
  info                        toolchain status
  apps [dir...]               discover Tauri apps (default search dirs)
  dev <app-dir> [args...]     cargo tauri dev in app dir
  build <app-dir> [args...]   cargo tauri build in app dir
  tauri [args...]             passthrough to cargo-tauri
```

Run `sigmaos-tauri` with no arguments for usage.

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-system](https://github.com/AaryanSinghChauhan09/SigmaOS-system) — Base system orchestration, process supervision, and resource management
