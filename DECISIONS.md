# Decision log

Short record. Reasoning is in `docs/TECHNICAL-DECISIONS.md` and `docs/ARCHITECTURE.md`. "Proposed" becomes "Accepted" when the owner confirms or the validating test passes.

| ID | Date | Decision | Status |
|---|---|---|---|
| D1 | 2026-11-28 | Tauri 2, Rust, React, TypeScript, Tailwind | Accepted (brief) |
| D2 | 2026-11-28 | Cargo workspace: `qp-core` (portable), `qp-win` (all unsafe), `src-tauri` | Proposed |
| D3 | 2026-11-28 | Low-level keyboard hook with allow-list, fail open | Proposed, needs spike |
| D4 | 2026-11-28 | Selection via Shell COM; Windows 11 active tab via `ShellTabWindowClass` | Proposed, needs spike |
| D5 | 2026-11-28 | Preview window shown without activation | Proposed, needs spike |
| D6 | 2026-11-28 | Tokenised `qp` protocol instead of broad asset scope | Proposed, needs throughput test |
| D7 | 2026-11-28 | pdf.js, CodeMirror 6, `image`, `lofty` | Proposed |
| D8 | 2026-11-28 | Video: WebView2 first; LGPL libmpv optional after spike and approval | Proposed |
| D9 | 2026-11-28 | No GPL dependencies or copied GPL code | Proposed |
| D10 | 2026-11-28 | Windows 11 primary, Windows 10 22H2 best effort | Proposed |
| D11 | 2026-11-28 | Explorer spike before preview engine | Proposed |
| D12 | 2026-11-28 | Windows testing in a VM on the development Mac | Accepted (owner) |
| D13 | 2026-11-28 | VMware Fusion Pro as the VM software | Proposed |
| D14 | 2026-11-28 | After testing passes, compile the Windows `.exe` and publish it to GitHub | Accepted (owner) |
| D15 | 2026-11-28 | Publish the `.exe` as a GitHub Release asset; never commit binaries into git history | Proposed |
| D16 | 2026-11-28 | About screen credit: "Made with Love ❤️ by Roman" | Accepted (owner confirmed the wording) |
| D17 | 2026-11-28 | While a preview is visible, re-read the Explorer selection every 200 ms; nothing while hidden | Accepted for 0.1.0, revisit with events |
| D18 | 2026-11-28 | PDF with pdf.js (legacy build, no document scripting), Markdown with react-markdown and remark-gfm; replaces the PDF and text parts of D7 | Accepted (owner approved the packages) |
| D19 | 2026-11-28 | Text viewer and CSV, JSON handling are our own code; no CodeMirror, so no syntax colouring yet. No audio tags (`lofty`) yet | Accepted for 0.2.0 |
| D20 | 2026-11-28 | Start with Windows through the user's `Run` registry key with our own small code, not the autostart plugin: no new dependency | Accepted for 0.2.0 |
| D21 | 2026-11-28 | NSIS installer, per user, built by CI | Accepted (owner approved) |
| D22 | 2026-11-28 | Release 0.2.0 before testing on a real PC and before choosing a repository licence; both are stated in the release notes. Replaces the testing condition of D14 for this release | Accepted (owner asked; risk stated) |
| D23 | 2026-11-28 | pdf.js's Liberation fonts (GPL) are not bundled; installed fonts are used | Accepted (follows D9) |
