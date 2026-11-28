# Installs, starts and uninstalls QuickPeek silently on the build machine.
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\smoke-common.ps1"
$setup = Get-ChildItem 'target\release\bundle\nsis\*-setup.exe' | Select-Object -First 1
if (-not $setup) { throw 'there is no installer' }
$folder = Join-Path $env:LOCALAPPDATA 'QuickPeek'
$app = Join-Path $folder 'QuickPeek.exe'
$shortcut = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\QuickPeek.lnk'
$run = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
function Get-RunEntry { (Get-ItemProperty $run -Name QuickPeek -ErrorAction SilentlyContinue).QuickPeek }

function Install {
    $installer = Start-Process -FilePath $setup.FullName -ArgumentList '/S' -PassThru
    if (-not $installer.WaitForExit(120000)) { $installer.Kill(); throw 'the installer did not finish' }
    if ($installer.ExitCode -ne 0) { throw "the installer failed with code $($installer.ExitCode)" }
}

Install
$notices = Join-Path $folder 'THIRD-PARTY-NOTICES.txt'
foreach ($path in $app, $notices, (Join-Path $folder 'uninstall.exe'), $shortcut) {
    if (-not (Test-Path -LiteralPath $path)) { throw "missing after install: $path" }
}

Remove-Log
$process = Start-Process -FilePath $app -ArgumentList '--startup' -PassThru
try {
    Wait-Log 'interface ready'
    Assert-NoErrors
} finally {
    if (-not $process.HasExited) { Stop-Process -Id $process.Id -Force; $process.WaitForExit() }
}

# What the tray choice writes. Installing again must keep it.
Set-ItemProperty $run -Name QuickPeek -Value "`"$app`" --startup"
Install
if (-not (Get-RunEntry)) { throw 'installing again removed the start-up choice' }

Start-Process -FilePath (Join-Path $folder 'uninstall.exe') -ArgumentList '/S' -Wait
# The uninstaller continues from a copy of itself after the first process ends.
$until = (Get-Date).AddSeconds(60)
while (((Test-Path -LiteralPath $app) -or (Get-RunEntry)) -and (Get-Date) -lt $until) { Start-Sleep -Milliseconds 500 }
if (Test-Path -LiteralPath $app) { throw 'the program remains after uninstalling' }
if (Get-RunEntry) { throw 'the start-up entry remains after uninstalling' }
if (Test-Path -LiteralPath $shortcut) { throw 'the Start menu shortcut remains' }
"installer smoke test passed: $($setup.Name)"
