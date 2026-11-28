# Testing the app on a real Windows PC

Version 0.2.0 previews pictures, PDF, text, video and audio. The build machine opens each of these, presses Space, Right and Esc in a File Explorer window, types a space while renaming, and installs and uninstalls the app. It cannot judge how it feels, hear sound, or try your files and your PC, so everything below still needs testing by hand.

## Before you start

- Quit an older QuickPeek (tray icon → **Exit**) and close `qp-probe`.
- Exit PowerToys Peek, QuickLook and Seer if installed.
- The programs are unsigned, so Windows SmartScreen or antivirus software may warn about them.

## Get it

On GitHub, open **Actions** → the latest successful **CI** run on `main` → artifact `quickpeek-windows-x64` (sign-in required) and unzip it. It holds:

| File | Use |
|---|---|
| `QuickPeek_…-setup.exe` | Installer, for your user only. Recommended |
| `QuickPeek.exe` | The program by itself, nothing to install |
| `SHA256SUMS.txt` | Compare with the command below |

```powershell
Get-FileHash .\*.exe -Algorithm SHA256
```

Start QuickPeek normally, not "as administrator". A welcome window appears, and an icon is added to the system tray. To quit: tray icon → right-click → **Exit**.

## Checklist

| # | Do this | Expected | Pass? |
|---|---|---|---|
| 1 | Select a file in File Explorer, press Space | The preview opens; Explorer keeps the keyboard | |
| 2 | Press Space again; open again and press Esc | The preview closes | |
| 3 | With it open, press Left and Right | Previous or next file, in the folder's order | |
| 4 | With it open, click another file, and use Up and Down | The preview follows | |
| 5 | F2 to rename a file and type a name with spaces | Spaces are typed; no preview | |
| 6 | Type in the search box, the address bar, Notepad and a browser | Nothing is lost | |
| 7 | Type `my file` quickly in the file list | No preview opens at the space | |
| 8 | Try two windows, several tabs, and the Desktop | Always the file you selected | |
| 9 | Picture: wheel, drag, double-click, rotate | Zoom, move, actual size, rotate | |
| 10 | PDF with many pages, and one with Bengali text: scroll, Ctrl+wheel | All pages appear and are readable | |
| 11 | Text, Markdown, CSV, JSON and a large log, some with Bengali text | Readable; "Show text" switches the layout | |
| 12 | MP4, MKV, MOV and WebM videos | Picture and sound; a clear message if one cannot play | |
| 13 | MP3, M4A, WAV, FLAC, OGG | They play and can be paused and moved through | |
| 14 | Close a playing preview, or move to another file | The sound stops at once | |
| 15 | With the preview clicked, press Space, Esc, arrows, I, O | Close, close, change file, details, open | |
| 16 | A folder, a zip file, an AVI, a password-protected PDF | An information card, no crash | |
| 17 | Bengali, emoji and spaced names; a very large picture and video | Displayed correctly | |
| 18 | Rename or delete a file right after previewing it | Windows does not say it is in use | |
| 19 | On a second monitor or with display scaling | The window is centred and sharp | |
| 20 | Turn **Spacebar shortcut** off in the tray menu | Space behaves normally | |
| 21 | Turn on **Start with Windows**, then sign out and in | The tray icon appears, with no window | |
| 22 | Uninstall from Windows Settings → Apps | The program and its start-up entry are gone | |
| 23 | Leave it running through sleep and unlock | Space still works | |

Rows 5, 6 and 7 matter most: if typing is ever disturbed, stop and report it.

## Report back

Send the row numbers that failed with a short description. The log is in `%LOCALAPPDATA%\io.github.sm02roman-boop.quickpeek\logs\QuickPeek.log`; it does not record file names at the normal level.

## Not in this build

TIFF; syntax colouring; PDF text selection; audio tags and cover art; fullscreen; Open With; settings window, theme choice and remembering the window size.
