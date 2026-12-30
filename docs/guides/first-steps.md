# First steps

For people who use Luzarix Browser through its manager. To control profiles from a program, start with the
[quick start](quickstart.md).

## Install

You need Windows 10 or 11 on a 64-bit PC and about 2 GB of free space.

1. Download `Luzarix-Browser-<version>-setup.exe` from the
   [latest release](https://github.com/Luzarix/Luzarix-Browser/releases/latest) and run it. It installs for the current
   Windows user and needs no administrator rights.
2. **Windows warns about an unknown publisher.** The installer is not signed with a certificate that Windows trusts yet.
   Choose "More info", then "Run anyway".
3. **If Windows blocks the installer** without a "Run anyway" button, Smart App Control is switched on. It blocks
   unsigned programs and has no exception for a single one, so Luzarix Browser cannot be installed on that computer for
   now. You find the setting in Windows Security under "App & browser control".

There is also a [portable copy](portable.md): an archive to unpack, which keeps everything in its own folder.

After the installation the manager opens and downloads the browser engine (about 210 MB). The title bar shows how far it
is; point at it for the details. You can go on meanwhile: a profile you start now waits and opens by itself. Google's
Widevine module for protected video is downloaded the first time it is needed.

## Create a profile

1. In **Profiles**, choose **New profile**.
2. Give it a name and, if you use one, a proxy. Set **Country** to the country of the proxy: language, fonts and voices
   follow it.
3. The right side shows the fingerprint. **Regenerate** draws another device. A value you lock stays as it is.
4. Choose **Create**, then start the profile with the button in its row.

**Many profiles** creates several at once, each with its own fingerprint. Paste the proxies one per line; they are given
out in turn.

A profile without a proxy or [Tor](proxies.md#tor-instead-of-a-proxy) shows sites the address of your computer. Several profiles behind one address can be
recognised as one person's.

## Keep profiles in folders

The plus beside **Folders** makes a folder. Drag a profile onto it, or select several and drag them together; **Move to
folder** in the menu of a profile does the same. The menu of a folder (the three dots, or a right click) renames it, gives
it a colour, starts or stops all its profiles, and deletes it. The profiles of a deleted folder stay, without a folder.

## Add proxies

In **Proxies**, choose **Add proxies** and enter one by hand or paste a list. These forms are understood:

```
socks5://user:password@host:port
host:port:user:password
host:port
```

**Check** shows the exit's address and country, the delay and whether the proxy carries UDP. "Home-like" means that
sites see an ordinary home connection. Without UDP, HTTP/3 is off and calls in the browser may not work.

**Check…** in the menu of a profile looks at the profile and its proxy together and lists what may stand out.

## Move a profile to another computer

1. On the new computer, open **Settings → This computer** and copy **My recipient code**.
2. On the old one, stop the profile and choose **Transfer…** in its menu. Enter the recipient code (or protect the file
   with a password) and choose **Save the file**. The file appears in the Downloads folder.
3. Take the `.lbprofile` file to the new computer and drop it onto the manager's window.

Cookies and site data always travel, so signed-in sites stay signed in. With **Hand over**, the profile stops working on
the old computer until you reclaim it. With **Send a copy**, it works on both; using both at the same time may get
accounts flagged.

## Updates

The program looks for new versions of itself and of the engine and installs them. A running profile is not interrupted:
it gets the new engine at its next start. **Settings** has the choices "Automatic", "Ask me" and "Off".

## Uninstall

Remove "Luzarix Browser" in the Windows settings under "Installed apps". Running profiles are stopped and saved first.
The profiles stay in `%LOCALAPPDATA%\Luzarix Browser`; delete this folder if you do not need them any more.

## If something does not work

| What you see | What to do |
|---|---|
| "The service is not reachable" | Choose **Try again**. If it stays, restart the manager |
| A profile does not start behind its proxy | Open **Proxies** and choose **Check**. A profile does not start while its proxy gives no answer |
| A site shows a wrong time zone or country | Choose the proxy's country in the profile, or lock the right values in its fingerprint |
| Starts become slow with many profiles | Every open profile takes graphics memory: about 40 fill a card with 6 GB |

Anything else: [open an issue](https://github.com/Luzarix/Luzarix-Browser/issues). Leave out passwords, proxies and
profile files.
