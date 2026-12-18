# Posts a click and a key press to a live view's screen window (window messages, never the real mouse): the top window
# whose title starts with <Title>, its child of class LuzarixBrowserScreen, a left click at (X, Y) of it, then the A key.
param([Parameter(Mandatory)][string]$Title, [int]$X = 120, [int]$Y = 90)
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class LbWindows {
    delegate bool EnumProc(IntPtr hwnd, IntPtr data);
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc proc, IntPtr data);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowTextW(IntPtr hwnd, StringBuilder text, int size);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindowExW(IntPtr parent, IntPtr after, string cls, string title);
    [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr hwnd, uint message, IntPtr wparam, IntPtr lparam);
    public static IntPtr TopStartingWith(string prefix) {
        IntPtr found = IntPtr.Zero;
        EnumWindows((hwnd, data) => {
            var text = new StringBuilder(512);
            GetWindowTextW(hwnd, text, text.Capacity);
            if (text.ToString().StartsWith(prefix)) { found = hwnd; return false; }
            return true;
        }, IntPtr.Zero);
        return found;
    }
}
'@
$top = [LbWindows]::TopStartingWith($Title)
if ($top -eq [IntPtr]::Zero) { throw "no window whose title starts with $Title" }
$screen = [LbWindows]::FindWindowExW($top, [IntPtr]::Zero, 'LuzarixBrowserScreen', $null)
if ($screen -eq [IntPtr]::Zero) { throw 'no screen window in it' }
$point = [IntPtr](($Y -shl 16) -bor $X)
$keyDown = [IntPtr](1 -bor (0x1e -shl 16))
$keyUp = [IntPtr](1 -bor (0x1e -shl 16) -bor (3 -shl 30))
foreach ($message in @(@(0x0200, 0, $point), @(0x0201, 1, $point), @(0x0202, 0, $point), @(0x0100, 0x41, $keyDown), @(0x0101, 0x41, $keyUp))) {
    [void][LbWindows]::PostMessageW($screen, [uint32]$message[0], [IntPtr]$message[1], $message[2])
    Start-Sleep -Milliseconds 60
}
'posted'
