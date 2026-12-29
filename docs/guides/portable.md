# Portable copy

The archive `Luzarix-Browser-<version>-portable.zip` of the
[latest release](https://github.com/Luzarix/Luzarix-Browser/releases/latest) is the whole program without an installer.
Unpack it anywhere you may write, on a USB stick too, and open `Luzarix Browser.exe`. There is no entry in the start
menu, and `.lbprofile` files do not open by a double click: drop them onto the window.

## Where the data are

Everything is kept in the folder `Luzarix Browser Data` beside the program: profiles, proxies, settings, the browser
engine, the files of the connection to Tor. An installed Luzarix Browser and other portable copies are not touched; they can all be open at once.

**Whoever has this folder has your profiles with their signed-in sites.** The installed program ties its passwords and
keys to your Windows account. A portable copy cannot do that, since it has to open on another computer. Keep it on an
encrypted disk, or move single profiles in a protected file instead ([transfer](transfer.md)).

To unpack the program without making it portable, delete `Luzarix Browser Data` before the first start. The data are then
in `%LOCALAPPDATA%\Luzarix Browser`, as with the installed program, and are shared with it.

## Take it to another disk or computer

1. Stop the profiles and close the manager. The service ends about ten seconds later.
2. Move or copy the whole folder `Luzarix Browser`.

The same profile open in two copies at once is one visitor in two places, and sites may flag its account. A profile
claims a graphics card of the computer it was made on. On a computer with a card of another family sites can see that the
two do not fit; **Check…** in the menu of a profile says so.

To move existing profiles from the installed program, close both and copy what is in `%LOCALAPPDATA%\Luzarix Browser`
into `Luzarix Browser Data`. Do it as the same Windows user on the same computer: the first start of the copy releases
the passwords and keys from the account.

## Updates

They work as in the installed program: the manager downloads a new version and puts it in place when it closes. Your data
folder is not touched.

## If the window does not open

The window is drawn by Microsoft's WebView2, which updated Windows 10 and 11 have. Where it is missing the program says
so and opens Microsoft's page to download it. Windows' warning about an unknown publisher is explained in
[First steps](first-steps.md#install).
