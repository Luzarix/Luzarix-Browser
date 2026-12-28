# Drags with the computer's own mouse from (X, Y) of the screen, in pixels, by (Right, Down). Only for the desktop of a
# GitHub runner: Windows moves a window by its title with no other mouse.
param([Parameter(Mandatory)][int]$X, [Parameter(Mandatory)][int]$Y, [int]$Right = 120, [int]$Down = 60)
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class LbMouse {
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags, int dx, int dy, uint data, UIntPtr extra);
}
'@
$leftDown, $leftUp, $steps = 2, 4, 10
[void][LbMouse]::SetProcessDPIAware()
[void][LbMouse]::SetCursorPos($X, $Y)
Start-Sleep -Milliseconds 200
[LbMouse]::mouse_event($leftDown, 0, 0, 0, [UIntPtr]::Zero)
# The window hears of the press from its page first.
Start-Sleep -Milliseconds 500
foreach ($step in 1..$steps) {
    [void][LbMouse]::SetCursorPos($X + $Right * $step / $steps, $Y + $Down * $step / $steps)
    Start-Sleep -Milliseconds 40
}
[LbMouse]::mouse_event($leftUp, 0, 0, 0, [UIntPtr]::Zero)
Start-Sleep -Milliseconds 300
