# Starts the built app on a Windows build machine and checks that every viewer
# displays its kind of file. Keys in File Explorer are tested separately.
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\smoke-common.ps1"
$app = Resolve-Path 'target\release\QuickPeek.exe'
$work = (New-Item -ItemType Directory -Force 'smoke-app').FullName
Copy-Item tests\fixtures\* $work -Force
Set-Content (Join-Path $work 'old clip.avi') 'not a real video'
$first = Join-Path $work 'first picture.png'
$second = Join-Path $work 'second.png'
New-Picture $first 640 480
New-Picture $second 300 500

# A second start must hand its file to the running copy and exit.
function Send-File($file) {
    Set-LogMark
    $other = Start-Process -FilePath $app -ArgumentList "`"$file`"" -PassThru
    if (-not $other.WaitForExit(15000)) { $other.Kill(); throw 'a second copy kept running' }
}

Remove-Log
$process = Start-Process -FilePath $app -ArgumentList "`"$first`"" -PassThru
try {
    Wait-Log 'keyboard hook starting'
    Wait-Log 'interface ready'
    Wait-Log 'preview ready 640x480'
    $preview = Wait-PreviewVisible $process $true
    "preview window: $($preview.Width) x $($preview.Height)"
    if ($preview.Width -lt 400 -or $preview.Height -lt 300) { throw 'the preview window is too small' }
    Assert-Crimson $process 'picture'

    Send-File $second
    Wait-Log 'preview ready 300x500'

    Send-File (Join-Path $work 'pages.pdf')
    Wait-Log 'presenting Pdf'
    Wait-Log 'preview ready 720x636'
    Assert-Crimson $process 'PDF'

    Send-File (Join-Path $work 'clip.mp4')
    Wait-Log 'presenting Video'
    Wait-Log 'preview ready 640x360'
    Assert-Crimson $process 'MP4 video'
    # A previewed file must stay free to rename.
    Rename-Item (Join-Path $work 'clip.mp4') 'renamed.mp4'

    Send-File (Join-Path $work 'clip.webm')
    Wait-Log 'preview ready 480x270'
    Assert-Crimson $process 'WebM video'

    Send-File (Join-Path $work 'tone.wav')
    Wait-Log 'presenting Audio'
    Wait-Log 'preview ready 520x300'

    foreach ($name in 'notes.md', 'table.csv', 'data.json') {
        Send-File (Join-Path $work $name)
        Wait-Log 'presenting Text'
        Wait-Log 'preview ready 860x636'
    }

    Send-File (Join-Path $work 'old clip.avi')
    Wait-Log 'presenting File'

    if ($process.HasExited) { throw "QuickPeek stopped on its own (code $($process.ExitCode))" }
    Assert-NoErrors
    $failed = Get-LogLines | Where-Object { $_.Contains('preview content request failed') }
    if ($failed) { throw 'a file could not be served' }
} catch {
    Save-Screen (Join-Path $work 'screen.png')
    throw
} finally {
    '--- log ---'; Get-LogLines
    if (-not $process.HasExited) { Stop-Process -Id $process.Id -Force; $process.WaitForExit() }
}

# Started by Windows at sign-in, it stays in the tray.
Remove-Log
$process = Start-Process -FilePath $app -ArgumentList '--startup' -PassThru
try {
    Wait-Log 'interface ready'
    Start-Sleep -Seconds 3
    $window = Get-PreviewWindow $process
    if ($window -and $window.Visible) { throw 'a window appeared at sign-in' }
    if ($process.HasExited) { throw 'QuickPeek did not stay running' }
    Assert-NoErrors
    'app smoke test passed'
} finally {
    if (-not $process.HasExited) { Stop-Process -Id $process.Id -Force }
}
