# Starts the built app on a Windows build machine and checks that the interface
# loads, the keyboard hook installs and a picture is served and displayed.
# Space in a real Explorer window cannot be tested here.
$ErrorActionPreference = 'Stop'
$app = Resolve-Path 'target\release\QuickPeek.exe'
$work = New-Item -ItemType Directory -Force 'smoke-app'

Add-Type -AssemblyName System.Drawing
function New-Picture($path, $width, $height) {
    $bitmap = New-Object System.Drawing.Bitmap $width, $height
    $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
    $graphics.Clear([System.Drawing.Color]::FromArgb(220, 20, 60))
    $bitmap.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
    $graphics.Dispose()
    $bitmap.Dispose()
}
$first = Join-Path $work 'first picture.png'
$second = Join-Path $work 'second.png'
New-Picture $first 640 480
New-Picture $second 300 500

Add-Type @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
public class WindowInfo {
    public string Title; public string Class; public bool Visible;
    public int Left, Top, Width, Height;
}
public static class Win {
    [StructLayout(LayoutKind.Sequential)] struct Rect { public int Left, Top, Right, Bottom; }
    delegate bool EnumProc(IntPtr window, IntPtr data);
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc callback, IntPtr data);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr window, StringBuilder text, int max);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr window, StringBuilder text, int max);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr window);
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr window, out Rect rect);

    // Every top-level window that belongs to one process.
    public static List<WindowInfo> Of(int processId) {
        var found = new List<WindowInfo>();
        EnumWindows((window, data) => {
            uint owner;
            GetWindowThreadProcessId(window, out owner);
            if (owner == processId) {
                var title = new StringBuilder(256);
                var cls = new StringBuilder(256);
                GetWindowText(window, title, 256);
                GetClassName(window, cls, 256);
                Rect r;
                GetWindowRect(window, out r);
                found.Add(new WindowInfo {
                    Title = title.ToString(), Class = cls.ToString(), Visible = IsWindowVisible(window),
                    Left = r.Left, Top = r.Top, Width = r.Right - r.Left, Height = r.Bottom - r.Top });
            }
            return true;
        }, IntPtr.Zero);
        return found;
    }
}
'@

function Find-Log {
    Get-ChildItem -Path $env:LOCALAPPDATA -Filter 'QuickPeek.log' -Recurse -ErrorAction SilentlyContinue |
        Where-Object { $_.FullName -like '*quickpeek*' } | Select-Object -First 1
}
function Wait-Log($pattern, $seconds) {
    $until = (Get-Date).AddSeconds($seconds)
    while ((Get-Date) -lt $until) {
        $log = Find-Log
        if ($log -and (Select-String -Path $log.FullName -Pattern $pattern -SimpleMatch -Quiet)) { return }
        Start-Sleep -Milliseconds 500
    }
    throw "the log never showed: $pattern"
}

$old = Find-Log
if ($old) { Remove-Item $old.FullName }

$process = Start-Process -FilePath $app -ArgumentList "`"$first`"" -PassThru
try {
    Wait-Log 'keyboard hook starting' 30
    Wait-Log 'interface ready' 30
    Wait-Log 'preview ready 640x480' 30
    Start-Sleep -Seconds 2

    $windows = [Win]::Of($process.Id)
    '--- windows of the app ---'
    $windows | ForEach-Object { "$($_.Class) '$($_.Title)' visible=$($_.Visible) $($_.Width) x $($_.Height) at $($_.Left),$($_.Top)" }
    $preview = $windows | Where-Object { $_.Title -eq 'QuickPeek' -and $_.Width -gt 100 } | Select-Object -First 1
    if (-not $preview) { throw 'there is no preview window' }
    if (-not $preview.Visible) { throw 'the preview window is hidden' }
    $width = $preview.Width
    $height = $preview.Height
    if ($width -lt 400 -or $height -lt 300) { throw 'the preview window is too small' }

    # Informative only: some build machines cannot capture their screen.
    try {
        $shot = New-Object System.Drawing.Bitmap 1, 1
        $graphics = [System.Drawing.Graphics]::FromImage($shot)
        $point = New-Object System.Drawing.Point ([int]($preview.Left + $width / 2)), ([int]($preview.Top + $height / 2))
        $graphics.CopyFromScreen($point, [System.Drawing.Point]::Empty, (New-Object System.Drawing.Size 1, 1))
        $pixel = $shot.GetPixel(0, 0)
        "centre pixel: R=$($pixel.R) G=$($pixel.G) B=$($pixel.B) (the picture is R=220 G=20 B=60)"
    } catch {
        "screen capture not available: $($_.Exception.Message)"
    }

    # A second start must hand its file to the running copy and exit.
    $other = Start-Process -FilePath $app -ArgumentList "`"$second`"" -PassThru
    if (-not $other.WaitForExit(15000)) { $other.Kill(); throw 'a second copy kept running' }
    Wait-Log 'preview ready 300x500' 30

    if ($process.HasExited) { throw "QuickPeek stopped on its own (code $($process.ExitCode))" }
    $log = Find-Log
    if (Select-String -Path $log.FullName -Pattern '[ERROR]' -SimpleMatch -Quiet) { throw 'the log contains errors' }
    'app smoke test passed'
} finally {
    $log = Find-Log
    if ($log) { '--- log ---'; Get-Content $log.FullName }
    if (-not $process.HasExited) { Stop-Process -Id $process.Id -Force }
}
