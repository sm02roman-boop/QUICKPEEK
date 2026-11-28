# Windows test VM on the development Mac

Chosen 2026-11-28: run Windows 11 x64 in a virtual machine on the Intel Mac. **These steps have not been executed yet.** Menu labels may differ slightly.

## Host check (observed)

Mac mini (2018), 6-core Intel i5, 16 GB RAM, macOS 15.8.3, hardware virtualisation available, about 130 GB free disk, no VM software installed.

## Virtual machine software

| | VMware Fusion Pro 26H1 | VirtualBox 7.2.22 |
|---|---|---|
| Cost | Free, no licence key | Free |
| Download | Needs a Broadcom Support Portal account | Direct, 150 MB |
| 3D acceleration on an Intel Mac | DirectX 11 ([VMware](https://www.vmware.com/products/desktop-hypervisor/workstation-and-fusion)) | Not supported ([changelog](https://www.virtualbox.org/wiki/Changelog)) |

**Recommendation: VMware Fusion Pro.** QuickPeek renders its whole interface in WebView2 and plays video, so a guest without 3D acceleration would give misleading results. Use VirtualBox only if a Broadcom account is not acceptable.

## Windows image

| Option | Cost | Catch |
|---|---|---|
| [Windows 11 Enterprise evaluation](https://www.microsoft.com/en-us/evalcenter/evaluate-windows-11-enterprise) (26H2, x64) | Free for 90 days | Registration; aimed at IT professionals evaluating for an organisation; Microsoft says it needs a Microsoft account sign-in. After expiry the PC shuts down every hour |
| [Windows 11 ISO](https://www.microsoft.com/en-us/software-download/windows11) (x64, multi-edition) with your own licence | Licence price | Permanent. Activation needs a valid product key |

Use the retail ISO if you already own a licence. Otherwise the evaluation covers the validation spike, if its terms fit your use. Read the terms before accepting.

## Steps you do yourself

These involve accounts, licence terms and passwords.

1. Create or sign in to a Broadcom account, download **VMware Fusion Pro** for Mac, install it and approve the macOS permission prompts.
2. Download the Windows 11 **x64** ISO (not Arm64).
3. Create a new VM from the ISO:

| Setting | Value |
|---|---|
| Processors | 4 |
| Memory | 8 GB |
| Disk | 80 GB, growable |
| 3D acceleration | On |
| TPM | Add when Fusion asks; it sets up encryption with a password you keep |

4. Install Windows, then install **VMware Tools**.

Close memory-hungry Mac apps while the VM runs: 8 GB goes to Windows, 8 GB remains for macOS.

## Developer tools inside Windows

Run in PowerShell inside the VM. Each installer shows its own terms.

```powershell
winget install --id Git.Git -e
```

```powershell
winget install --id OpenJS.NodeJS.LTS -e
```

```powershell
winget install --id Microsoft.VisualStudio.BuildTools -e --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

```powershell
winget install --id Rustlang.Rustup -e
```

Restart the terminal, then check. WebView2 ships with Windows 11 ([Tauri prerequisites](https://v2.tauri.app/start/prerequisites/)).

```powershell
git --version; node -v; npm -v; rustc --version; cargo --version
```

```powershell
git clone https://github.com/sm02roman-boop/QUICKPEEK.git C:\dev\QUICKPEEK
```

Take a VM snapshot at this point.

## Working method

Recommended: run Claude Code **inside the VM**, opened on `C:\dev\QUICKPEEK`. It can build and run directly, with no push needed for every test. A new session starts without chat history, so `TASKS.md`, `DECISIONS.md` and `docs/` are the handover.

Do not build from a Mac shared folder; clone onto the Windows disk.

## What a VM cannot prove

| Area | In the VM |
|---|---|
| Explorer selection, tabs, keyboard hook, typing safety | Valid |
| Installer and uninstall | Valid |
| Video decoding performance and codec behaviour tied to the GPU | Not representative |
| Open latency, memory and CPU budgets | Indicative only |
| Multiple monitors, mixed DPI | Limited |

Before any public release, repeat the rows that are not valid on a physical Windows PC.
