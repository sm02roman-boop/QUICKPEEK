# Presses real keys in a real File Explorer window on the build machine:
# open, change file, close, and typing a space while renaming.
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\smoke-common.ps1"
$app = Resolve-Path 'target\release\QuickPeek.exe'
$probe = Resolve-Path 'target\release\qp-probe.exe'
$work = (New-Item -ItemType Directory -Force 'smoke-explorer').FullName
$folder = (New-Item -ItemType Directory -Force (Join-Path $work 'qp files')).FullName
New-Picture (Join-Path $folder 'a first.png') 640 480
New-Picture (Join-Path $folder 'b second.png') 300 500

$space = [byte]0x20; $escape = [byte]0x1B; $right = [byte]0x27; $f2 = [byte]0x71
# Longer than the pause that tells typing apart from a shortcut.
function Wait-Quiet { Start-Sleep -Milliseconds 1500 }

Remove-Log
$process = Start-Process -FilePath $app -ArgumentList '--startup' -PassThru
$watcher = $null
try {
    Wait-Log 'interface ready'
    # Started after the app, so it sees each key first and records the focus.
    $watcher = Start-Process -FilePath $probe -ArgumentList '--log', "`"$work\probe.log`"" -PassThru -NoNewWindow `
        -RedirectStandardOutput "$work\probe.out" -RedirectStandardError "$work\probe.err"

    Start-Process explorer.exe "/select,`"$folder\a first.png`""
    $explorer = $null
    $until = (Get-Date).AddSeconds(30)
    while (-not $explorer -and (Get-Date) -lt $until) {
        Start-Sleep -Milliseconds 500
        $explorer = [Win]::Of(0) | Where-Object { $_.Class -eq 'CabinetWClass' -and $_.Visible -and $_.Title -like '*qp files*' } | Select-Object -First 1
    }
    if (-not $explorer) { throw 'File Explorer did not open the folder' }
    Start-Sleep -Seconds 3
    [Win]::Activate($explorer.Handle)
    Start-Sleep -Seconds 1
    if ([Win]::GetForegroundWindow() -ne $explorer.Handle) { throw "File Explorer is not in front, but: $([Win]::Foreground().Class)" }
    Wait-Quiet

    # Windows' own account of the window, independent of QuickPeek.
    $shell = New-Object -ComObject Shell.Application
    function Get-View {
        $found = $shell.Windows() | Where-Object { $_.HWND -eq [int64]$explorer.Handle } | Select-Object -First 1
        if (-not $found) { throw 'the shell does not list the Explorer window' }
        $found.Document
    }
    function Show-View($when) {
        $view = Get-View
        $names = @($view.SelectedItems() | ForEach-Object { $_.Name })
        Write-Host "$when : folder '$($view.Folder.Self.Path)', $($view.Folder.Items().Count) items, selected: $($names -join ', ')"
        $names.Count
    }
    "Windows $([Environment]::OSVersion.Version)"
    $before = Show-View 'as opened'

    if ($before -eq 0) {
        'Space with nothing selected stays quiet'
        Set-LogMark
        [Win]::Press($space, $false)
        Start-Sleep -Seconds 2
        if (Test-Log '[WARN]') { throw 'pressing Space produced a warning' }
        if (Test-Log 'presenting') { throw 'a preview opened with nothing selected' }
    }

    # Opening a folder does not always select the file asked for.
    $until = (Get-Date).AddSeconds(20)
    do {
        $view = Get-View
        $item = $view.Folder.ParseName('a first.png')
        if ($item) {
            # Select it, deselect the others, show it and give it the focus.
            $view.SelectItem($item, 1 + 4 + 8 + 16)
        }
        Start-Sleep -Seconds 1
        $count = Show-View 'after selecting'
    } until ($count -eq 1 -or (Get-Date) -gt $until)
    if ($count -ne 1) { throw 'this machine could not select a file in File Explorer' }
    Wait-Quiet

    'Space opens the selected file'
    Set-LogMark
    [Win]::Press($space, $false)
    Wait-Log 'preview ready 640x480' 15
    Wait-PreviewVisible $process $true | Out-Null
    if ([Win]::GetForegroundWindow() -ne $explorer.Handle) { throw 'the preview took the keyboard from File Explorer' }

    'Right shows the next file'
    Set-LogMark
    [Win]::Press($right, $true)
    Wait-Log 'preview ready 300x500' 15

    'Esc closes'
    Set-LogMark
    [Win]::Press($escape, $false)
    Wait-Log 'preview hidden' 15
    Wait-PreviewVisible $process $false | Out-Null

    'Space opens and closes'
    Wait-Quiet
    Set-LogMark
    [Win]::Press($space, $false)
    Wait-Log 'preview ready 300x500' 15
    Wait-Quiet
    [Win]::Press($space, $false)
    Wait-Log 'preview hidden' 15
    Wait-PreviewVisible $process $false | Out-Null

    'Space while renaming is typed, not taken'
    Wait-Quiet
    [Win]::Press($f2, $false)
    Wait-Quiet
    Set-LogMark
    # F2 selects the name without its extension, so these keys replace it.
    [Win]::Press([byte]0x58, $false)
    Wait-Quiet
    [Win]::Press($space, $false)
    [Win]::Press([byte]0x59, $false)
    Start-Sleep -Seconds 2
    if (Test-Log 'presenting') { throw 'a preview opened while renaming' }
    [Win]::Press([byte]0x0D, $false)
    $renamed = Join-Path $folder 'x y.png'
    $until = (Get-Date).AddSeconds(10)
    while (-not (Test-Path -LiteralPath $renamed) -and (Get-Date) -lt $until) { Start-Sleep -Milliseconds 300 }
    if (-not (Test-Path -LiteralPath $renamed)) { throw "the space was not typed; files: $((Get-ChildItem $folder).Name -join ', ')" }

    Assert-NoErrors
    'explorer smoke test passed'
} catch {
    Save-Screen (Join-Path $work 'screen.png')
    "front window: $([Win]::Foreground().Class) '$([Win]::Foreground().Title)'"
    throw
} finally {
    if ($watcher -and -not $watcher.HasExited) { Stop-Process -Id $watcher.Id -Force; $watcher.WaitForExit() }
    '--- focus seen by qp-probe ---'
    Get-Content "$work\probe.log" -ErrorAction SilentlyContinue
    '--- log ---'; Get-LogLines
    if (-not $process.HasExited) { Stop-Process -Id $process.Id -Force }
}
