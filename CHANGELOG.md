# Changelog

All notable changes to QuickPeek.

## [Unreleased]

### Added
- Phase 1 documents: PRD, architecture, technical decisions, roadmap, task list, decision log.
- Windows VM setup guide.
- `qp-win` crate and the `qp-probe` diagnostic tool for the Explorer spike, with instructions in `docs/SPIKE.md` (not yet tried against a real Explorer window).
- GitHub Actions workflow: lint, test and build on Windows, minimum Rust check, `qp-probe.exe` artifact.
- `qp-core` library: file classification, Space/Esc/arrow interception rules, HTTP range handling and settings storage, with unit tests.
