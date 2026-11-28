# QUICKPEEK

Spacebar file preview for Windows File Explorer, inspired by macOS Quick Look. Planned stack: Rust, Tauri 2, React, TypeScript, Tailwind CSS.

> **Status: design phase.** There is no application code, build or download yet. Nothing here has been run on Windows.

## Intended behaviour

Select a file in File Explorer, press **Space** to preview it, press **Space** or **Esc** to close, and use **Left / Right** to move between files.

## Documents

| Document | Contents |
|---|---|
| [Product requirements](docs/PRD.md) | Scope, keyboard behaviour, performance targets, existing alternatives |
| [Architecture](docs/ARCHITECTURE.md) | Modules, Explorer integration, security |
| [Technical decisions](docs/TECHNICAL-DECISIONS.md) | Environment, backend choices, dependencies, risks |
| [Roadmap](docs/ROADMAP.md) | Phases, exit gates, test matrix |
| [Tasks](TASKS.md) | Current progress |
| [Decision log](DECISIONS.md) | Accepted and proposed decisions |
| [Changelog](CHANGELOG.md) | Changes |

## Looking for a tool today?

[PowerToys Peek](https://learn.microsoft.com/en-us/windows/powertoys/peek) and [QuickLook](https://github.com/QL-Win/QuickLook) already provide Spacebar previews on Windows.
