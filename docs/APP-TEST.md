# Testing the app on a real Windows PC

The first build previews **pictures only**. The build machine has confirmed that it starts, installs its keyboard hook and displays a picture. It has no person using File Explorer, so everything below still needs testing by hand.

## Before you start

- Close `qp-probe` if it is running.
- Exit PowerToys Peek, QuickLook and Seer if installed.
- Start QuickPeek normally, not "as administrator".
- The program is unsigned, so Windows SmartScreen or antivirus software may warn about it.

## Get it

On GitHub, open **Actions** → the latest successful **CI** run → artifact `quickpeek-windows-x64` (sign-in required). Unzip it, compare the hash, then run `QuickPeek.exe`.

```powershell
Get-FileHash .\QuickPeek.exe -Algorithm SHA256
```

A welcome window appears, and an icon is added to the system tray. To quit: tray icon → right-click → **Exit**.

## Checklist

| # | Do this | Expected | Pass? |
|---|---|---|---|
| 1 | Select a picture in File Explorer, press Space | The preview opens; Explorer keeps the keyboard | |
| 2 | Press Space again; open again and press Esc | The preview closes | |
| 3 | With it open, press Left and Right | Previous or next file, in the folder's order | |
| 4 | With it open, click another file, and use Up and Down | The preview follows | |
| 5 | F2 to rename a file and type a name with spaces | Spaces are typed; no preview | |
| 6 | Type in the search box, the address bar, Notepad and a browser | Nothing is lost | |
| 7 | Type `my file` quickly in the file list | No preview opens at the space | |
| 8 | Try two windows, several tabs, and the Desktop | Always the file you selected | |
| 9 | Click inside the preview: wheel, drag, double-click, rotate | Zoom, move, actual size, rotate | |
| 10 | With the preview clicked, press Space, Esc, arrows, I, O | Close, close, change file, details, open | |
| 11 | Preview a folder, a PDF and a zip entry | An information card, no crash | |
| 12 | Bengali, emoji and spaced names; a very large picture | Displayed correctly | |
| 13 | Rename or delete a file right after previewing it | Windows does not say it is in use | |
| 14 | On a second monitor or with display scaling | The window is centred and sharp | |
| 15 | Turn **Spacebar shortcut** off in the tray menu | Space behaves normally | |
| 16 | Leave it running through sleep and unlock | Space still works | |

Rows 5, 6 and 7 matter most: if typing is ever disturbed, stop and report it.

## Report back

Send the row numbers that failed with a short description. The log is in `%LOCALAPPDATA%\io.github.sm02roman-boop.quickpeek\logs\QuickPeek.log`; it does not record file names at the normal level.

## Not in this build

PDF, text, video, audio and TIFF previews; fullscreen; Open With; remembering the window size; start with Windows; an installer.
