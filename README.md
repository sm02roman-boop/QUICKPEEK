# QUICKPEEK

Spacebar file preview for Windows File Explorer, inspired by macOS Quick Look. Planned stack: Rust, Tauri 2, React, TypeScript, Tailwind CSS.

> **Status: early development.** The core library and a diagnostic tool (`qp-probe`) exist, with unit tests for the platform-independent logic. There is no app or release yet. The code builds and its unit tests pass on Windows in CI; Explorer integration has not been tried on a real desktop.

## Intended behaviour

Select a file in File Explorer, press **Space** to preview it, press **Space** or **Esc** to close, and use **Left / Right** to move between files.

## Development

Requires Rust 1.90 or newer.

```bash
cargo test
```

## Documents

| Document | Contents |
|---|---|
| [Product requirements](docs/PRD.md) | Scope, keyboard behaviour, performance targets, existing alternatives |
| [Architecture](docs/ARCHITECTURE.md) | Modules, Explorer integration, security |
| [Technical decisions](docs/TECHNICAL-DECISIONS.md) | Environment, backend choices, dependencies, risks |
| [Roadmap](docs/ROADMAP.md) | Phases, exit gates, test matrix |
| [Windows VM setup](docs/WINDOWS-VM.md) | Test environment on a Mac |
| [Explorer spike](docs/SPIKE.md) | How to run `qp-probe` and what to check |
| [Tasks](TASKS.md) | Current progress |
| [Decision log](DECISIONS.md) | Accepted and proposed decisions |
| [Changelog](CHANGELOG.md) | Changes |

## Looking for a tool today?

[PowerToys Peek](https://learn.microsoft.com/en-us/windows/powertoys/peek) and [QuickLook](https://github.com/QL-Win/QuickLook) already provide Spacebar previews on Windows.
