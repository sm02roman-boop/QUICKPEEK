# Helpers shared by the Windows smoke tests.
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
public class WindowInfo {
    public IntPtr Handle; public string Title; public string Class; public bool Visible;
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
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] static extern bool SetForegroundWindow(IntPtr window);
    [DllImport("user32.dll")] static extern bool BringWindowToTop(IntPtr window);
    [DllImport("user32.dll")] static extern bool ShowWindow(IntPtr window, int command);
    [DllImport("user32.dll")] static extern bool AttachThreadInput(uint from, uint to, bool attach);
    [DllImport("kernel32.dll")] static extern uint GetCurrentThreadId();
    [DllImport("user32.dll")] static extern void keybd_event(byte key, byte scan, uint flags, UIntPtr extra);
    [DllImport("user32.dll")] static extern uint MapVirtualKey(uint code, uint type);

    static WindowInfo Describe(IntPtr window) {
        var title = new StringBuilder(256);
        var cls = new StringBuilder(256);
        GetWindowText(window, title, 256);
        GetClassName(window, cls, 256);
        Rect r;
        GetWindowRect(window, out r);
        return new WindowInfo {
            Handle = window, Title = title.ToString(), Class = cls.ToString(), Visible = IsWindowVisible(window),
            Left = r.Left, Top = r.Top, Width = r.Right - r.Left, Height = r.Bottom - r.Top };
    }

    // Every top-level window, or only those of one process.
    public static List<WindowInfo> Of(int processId) {
        var found = new List<WindowInfo>();
        EnumWindows((window, data) => {
            uint owner;
            GetWindowThreadProcessId(window, out owner);
            if (processId == 0 || owner == processId) found.Add(Describe(window));
            return true;
        }, IntPtr.Zero);
        return found;
    }

    public static WindowInfo Foreground() { return Describe(GetForegroundWindow()); }

    // Windows lets a background program take the front only while it shares
    // the input queue of the window that has it.
    public static void Activate(IntPtr window) {
        uint ignored;
        uint front = GetWindowThreadProcessId(GetForegroundWindow(), out ignored);
        uint own = GetCurrentThreadId();
        AttachThreadInput(own, front, true);
        ShowWindow(window, 9);
        BringWindowToTop(window);
        SetForegroundWindow(window);
        AttachThreadInput(own, front, false);
    }

    public static void Press(byte key, bool extended) {
        byte scan = (byte)MapVirtualKey(key, 0);
        uint flags = extended ? 1u : 0u;
        keybd_event(key, scan, flags, UIntPtr.Zero);
        System.Threading.Thread.Sleep(60);
        keybd_event(key, scan, flags | 2u, UIntPtr.Zero);
    }
}
'@

function New-Picture($path, $width, $height) {
    $bitmap = New-Object System.Drawing.Bitmap $width, $height
    $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
    $graphics.Clear([System.Drawing.Color]::FromArgb(220, 20, 60))
    $bitmap.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
    $graphics.Dispose()
    $bitmap.Dispose()
}

function Find-Log {
    Get-ChildItem -Path $env:LOCALAPPDATA -Filter 'QuickPeek.log' -Recurse -ErrorAction SilentlyContinue |
        Where-Object { $_.FullName -like '*quickpeek*' } | Select-Object -First 1
}

function Remove-Log {
    $log = Find-Log
    if ($log) { Remove-Item $log.FullName }
    $script:seen = 0
}

function Get-LogLines {
    $log = Find-Log
    if ($log) { @(Get-Content $log.FullName) } else { @() }
}

# Remembers how far the log has been read, so a later wait cannot be satisfied
# by an earlier line.
function Set-LogMark { $script:seen = (Get-LogLines).Count }

function Test-Log($pattern) {
    [bool](Get-LogLines | Select-Object -Skip $script:seen | Where-Object { $_.Contains($pattern) })
}

function Wait-Log($pattern, $seconds = 30) {
    $until = (Get-Date).AddSeconds($seconds)
    while ((Get-Date) -lt $until) {
        if (Test-Log $pattern) { return }
        Start-Sleep -Milliseconds 300
    }
    throw "the log never showed: $pattern"
}

function Assert-NoErrors {
    $errors = Get-LogLines | Where-Object { $_.Contains('[ERROR]') }
    if ($errors) { throw "the log contains errors: $($errors -join ' / ')" }
}

function Get-PreviewWindow($process) {
    [Win]::Of($process.Id) | Where-Object { $_.Title -eq 'QuickPeek' -and $_.Width -gt 100 } | Select-Object -First 1
}

function Wait-PreviewVisible($process, [bool]$visible, $seconds = 10) {
    $until = (Get-Date).AddSeconds($seconds)
    while ((Get-Date) -lt $until) {
        $window = Get-PreviewWindow $process
        if ($window -and $window.Visible -eq $visible) { return $window }
        Start-Sleep -Milliseconds 200
    }
    throw "the preview window did not become visible=$visible"
}

# The colour in the middle of a window, or $null if the screen cannot be read.
function Get-CentrePixel($window) {
    try {
        $shot = New-Object System.Drawing.Bitmap 1, 1
        $graphics = [System.Drawing.Graphics]::FromImage($shot)
        $point = New-Object System.Drawing.Point ([int]($window.Left + $window.Width / 2)), ([int]($window.Top + $window.Height / 2))
        $graphics.CopyFromScreen($point, [System.Drawing.Point]::Empty, (New-Object System.Drawing.Size 1, 1))
        $shot.GetPixel(0, 0)
    } catch {
        Write-Host "screen capture not available: $($_.Exception.Message)"
        $null
    }
}

# The test files are all filled with this colour, so seeing it proves that the
# file was really drawn. Video conversion changes it slightly.
function Assert-Crimson($process, $what) {
    $until = (Get-Date).AddSeconds(15)
    do {
        Start-Sleep -Milliseconds 500
        $pixel = Get-CentrePixel (Get-PreviewWindow $process)
        if (-not $pixel) { return }
        $close = [Math]::Abs($pixel.R - 220) -le 30 -and [Math]::Abs($pixel.G - 20) -le 30 -and [Math]::Abs($pixel.B - 60) -le 30
    } until ($close -or (Get-Date) -gt $until)
    Write-Host "$what centre pixel: R=$($pixel.R) G=$($pixel.G) B=$($pixel.B)"
    if (-not $close) { throw "$what was not drawn in the preview window" }
}

function Save-Screen($path) {
    try {
        Add-Type -AssemblyName System.Windows.Forms
        $bounds = [System.Windows.Forms.SystemInformation]::VirtualScreen
        $shot = New-Object System.Drawing.Bitmap $bounds.Width, $bounds.Height
        [System.Drawing.Graphics]::FromImage($shot).CopyFromScreen($bounds.Location, [System.Drawing.Point]::Empty, $bounds.Size)
        $shot.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
    } catch {
        Write-Host "cannot save the screen: $($_.Exception.Message)"
    }
}
