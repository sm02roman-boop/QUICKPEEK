# Explorer validation spike (`qp-probe`)

Purpose: prove on real Windows that QuickPeek can tell **when** Space is meant for a file and **which** file is selected. Until this passes, the design in `ARCHITECTURE.md` section 3 is unproven.

State on 2026-11-28: `qp-probe` builds on a GitHub Windows runner, where its unit tests pass and it starts and installs its hooks. **It has never been tried against a real Explorer window**, so expect to find problems.

## Before you start

- Run it inside the Windows VM (`WINDOWS-VM.md`). With the downloaded program, the developer tools in that guide are not needed for this spike.
- Exit PowerToys Peek, QuickLook and Seer if installed.
- Use a normal terminal, **not** "Run as administrator".
- Antivirus software may question a program that installs a keyboard hook.
- The log contains the **names and paths of selected files**. Test in a folder with nothing private.

## Get the program

**Download (no developer tools needed).** Get `qp-probe.exe` from the [release](https://github.com/sm02roman-boop/QUICKPEEK/releases/tag/qp-probe-v0.1.0). For a newer build, on GitHub open **Actions** → the latest successful **CI** run on `main` → artifact `qp-probe-windows-x64`. You must be signed in to GitHub, and artifacts expire (90 days by default). Unzip it.

The program is unsigned, so Windows SmartScreen may warn about it. Run it only if it came from this repository's own Releases or Actions page and its hash matches `qp-probe.exe.sha256`:

```powershell
Get-FileHash .\qp-probe.exe -Algorithm SHA256
```

**Or build it yourself** inside the VM, from the repository folder:

```powershell
cargo test -p qp-core -p qp-win
```

```powershell
cargo build --release -p qp-win
```

The result is `target\release\qp-probe.exe`. The commands below assume the program is in the current folder.

## Test files

```powershell
New-Item -ItemType Directory -Force C:\qp-test | Out-Null; "a.txt","b with spaces.txt","ছবি পরীক্ষা.txt","emoji 📷.txt","z.txt" | ForEach-Object { Set-Content -LiteralPath (Join-Path C:\qp-test $_) -Value test }
```

## Run 1: observe only

Every key still reaches Windows.

```powershell
.\qp-probe.exe --watch --log observe.log
```

Space also toggles a pretend preview, so that Esc and the arrows are evaluated. Press Space again to turn it off. Run `winver` and note the build number.

| # | Do this | Expected in the log | Pass? |
|---|---|---|---|
| 1 | Select a file, press Space, in Details, List, Icons and Tiles views | `file list: yes`, `would be intercepted`, correct path | |
| 2 | Check both selection methods | Note which of `IFolderView` and `DataObject` returns the right path | |
| 3 | Select several files, press Space | Correct selected count | |
| 4 | F2 to rename, press Space | `passed through: focus is not the file list` | |
| 5 | Press Space in the address bar and in the search box | Passed through | |
| 6 | Press Space with focus in the navigation pane | Passed through | |
| 7 | Type `my report` quickly in the file list | The Space passes: `typing detected` | |
| 8 | Two windows, each with several tabs; switch and press Space | Always the visible tab's file; `view: ActiveTab` | |
| 9 | Select a file on the Desktop, press Space | `view: desktop`, correct path | |
| 10 | Repeat in Home, Gallery, search results, a Library | Record the focus chain even if it fails | |
| 11 | Inside a zip file, and on a connected phone | `not a file-system item`, no crash | |
| 12 | Bengali, emoji and spaced names; a path over 260 characters | Exact path | |
| 13 | Click and arrow between files | Note which `event:` lines appear for each change | |
| 14 | Note the `found in N ms` values | Typical and worst value | |

## Run 2: act

Space, Esc, Left and Right are now **intercepted** in the file list. If anything misbehaves, click the terminal and press Ctrl+C; the hook goes away with the program.

```powershell
.\qp-probe.exe --act --log act.log
```

| # | Do this | Expected | Pass? |
|---|---|---|---|
| 15 | Press Space on a selected file | Explorer does not react | |
| 16 | Then Left and Right, in each view, sorted by name, date and size | Selection moves in the order shown and stops at the ends | |
| 17 | Hold Right | Moves repeatedly, without lag | |
| 18 | Esc, then arrows | Arrows behave normally again | |
| 19 | Type in rename, address bar, search, Notepad, a browser | Nothing is lost | |
| 20 | Sleep and resume; lock and unlock; leave it running overnight | Space is still reported | |

## Report back

Send `observe.log`, `act.log`, the `winver` build number and the filled tables.

**Pass:** rows 1, 4–9, 15, 16 and 19 all pass. A failure in row 19 or rows 4–7 blocks everything else, because it means QuickPeek would eat keys while you type.
