# QUICKPEEK

Spacebar file preview for Windows File Explorer, inspired by macOS Quick Look. Planned stack: Rust, Tauri 2, React, TypeScript, Tailwind CSS.

> **Status: early development.** The platform-independent core library exists with unit tests. There is no app, build or download yet, and nothing has been run on Windows.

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
| [Tasks](TASKS.md) | Current progress |
| [Decision log](DECISIONS.md) | Accepted and proposed decisions |
| [Changelog](CHANGELOG.md) | Changes |

## Looking for a tool today?

[PowerToys Peek](https://learn.microsoft.com/en-us/windows/powertoys/peek) and [QuickLook](https://github.com/QL-Win/QuickLook) already provide Spacebar previews on Windows.
