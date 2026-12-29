# Installer, archives and updates of the program

One installer brings the whole program for the current user, without administrator rights: the manager, the service
`lbd`, the command line `lbctl` and the MCP server `lb-mcp`. They carry one version (`ci/program_version.py`) and are
updated together. Engines are not part of it: the service downloads them itself ([engines.md](../reference/engines.md)).
Two [archives](#archives) hold the same programs without an installer.

## Where things are

| What | Folder |
|---|---|
| The program | `%LOCALAPPDATA%\Programs\Luzarix Browser` |
| Profiles, settings, engines | `%LOCALAPPDATA%\Luzarix Browser` (or `LB_DATA_DIR`) |

The installer is Tauri's NSIS template with the additions of `apps/manager/src-tauri/installer/hooks.nsh`. The first of
them is the program's folder: Tauri's default one is the folder of the profiles.

The window of the manager is drawn by Microsoft's WebView2, which every updated Windows 10 and 11 has. Where it is
missing (a clean Windows Sandbox, some servers) the installer downloads it, and says so when there is no internet. The
texts of the installer are `installer/English.nsh` and `installer/Russian.nsh`: copies of Tauri's with that one message
changed, to be compared with Tauri's own when `@tauri-apps/cli` is updated.

Nothing else has to be there. The programs carry the Visual C++ runtime in themselves, because a clean Windows has none,
and the service loads Media Foundation only for a video stream, because Windows Server and the "N" editions come without
it (`ci/program_libraries.py` ends a build whose programs need either to start).

## Archives

| File | Contents | Guide |
|---|---|---|
| `Luzarix-Browser-<version>-portable.zip` | The manager as `Luzarix Browser.exe`, `lbd`, `lbctl`, `lb-mcp` | [portable.md](../guides/portable.md) |
| `Luzarix-Browser-<version>-cli.zip` | `lbd`, `lbctl`, `lb-mcp` | [command-line.md](../guides/command-line.md) |

`ci/program_archives.py` packs the programs of the installer into them, byte for byte. What makes a copy portable is no
other build but the folder `Luzarix Browser Data` beside the programs
([ADR 0028](adr/0028-archives-beside-the-installer.md)): every program looks for it, takes it for the data folder and
the copy's own endpoint from its path. A copy without `uninstall.exe` beside it is one that no installer knows; the
manager then updates it from the archive of the new version.

## Opened files

Files `*.lbprofile` ([transfer.md](../reference/transfer.md)) open in the manager, which shows the import with the file
chosen.

## Updates

The manager asks for `updates.json` of the latest release 15 seconds after it starts and every six hours; the service
reads the engines from the same document ([engines.md](../reference/engines.md#channel)). The request carries the program's version and nothing else about the computer or the person. What happens with a
newer version is chosen in Settings:

| Choice | A newer version is |
|---|---|
| Install automatically (default) | downloaded, checked, and installed when the manager closes |
| Ask first | announced; downloaded on request |
| Do not look | looked for only by the button in Settings |

An installer is accepted only with a signature of the update key, and only when it was signed for the version announced:
a forged answer cannot offer an older release under a new number. The key is derived from the release seed that signs
engines; its public half stands in `ci/program_key.py` and goes into the program when a release is built. Every other
build has no key and looks for no updates. Before the seed is replaced, one more version signed with the old one has to
carry the new public key: installed programs know only the key they were built with.

A downloaded installer can be checked by hand with [minisign](https://jedisct1.github.io/minisign/) and the public key of
the published versions:

```powershell
$updates = "https://github.com/Luzarix/Luzarix-Browser/releases/latest/download/updates.json"
$signature = (Invoke-RestMethod $updates).platforms."windows-x86_64".signature
[IO.File]::WriteAllBytes("$PWD\setup.minisig", [Convert]::FromBase64String($signature))
minisign -V -P RWSGzp/sxvZC9S80XqFYpRn3hDRCoHJ6fo8EbWKyGu18xXfRI75pW0Ow -m <installer> -x setup.minisig
```

**A copy without an installer** finds its archive in `updates.json` under `windows-x86_64-portable`, signed as the
installer is. When the manager closes it unpacks the archive beside the programs, renames each old program and moves the
new one to its place; when one cannot be moved, all go back. The folder of the data is left alone. The `cli` archive has
no manager and is not updated by itself.

**Icons.** An update leaves the shortcuts as they are; they show the icon of the program they open. Windows remembers
that icon by the program's path, so the installer tells it that the shortcuts and the icons have changed (`hooks.nsh`),
and a manager updated from an archive does it at its first start (`lb_platform::shell`).

**Running profiles go on.** Windows does not replace a program that runs, but lets it be renamed. The installer renames
a running `lbd`, `lbctl` or `lb-mcp` to `<name>.<n>.old` and puts the new one in its place; a later installation deletes
the old files. The older service keeps the profiles it started. When the manager starts, it asks an older service to
end as soon as no profile runs, and the next connection starts the installed one.

## Without a certificate

The installer and the programs carry no certificate that Windows knows. The signature of the updates is another thing:
the program checks it, Windows does not. Two parts of Windows look at certificates:

- **SmartScreen** warns about an unknown publisher when a downloaded installer is opened. "More info", then "Run
  anyway" goes on.
- **Smart App Control**, on some computers with Windows 11, blocks every unsigned program that Microsoft does not know
  yet, and has no exception for a single program. Where it is on, Luzarix Browser cannot be installed. Settings says
  whether it is on: Windows Security, App & browser control.

## Removing it

The uninstaller stops the running profiles with their data saved, ends the service and deletes the program. The folder
of the profiles stays: installing again brings them back.

## Building it

`python ci/program_build.py --out <folder>` builds the installer and the archives. The workflow `program-build` does it on
GitHub and tries the result there. `ci/program_try.py`: install, start, update from an older version while its service
runs, remove. `ci/program_try_archives.py`: start from a disk formatted as a USB stick, beside another copy, leave
nothing outside, move to another disk, update. The scripts install and start programs for the current user, so they
refuse to run outside a GitHub job.

`LICENSE.txt`, `NOTICE.txt` and `THIRD-PARTY.txt` lie beside the programs, in the archives too. The last one is written by
`ci/third_party.py` in every build: the licence of every crate and every package that is built in.

The icons are those of [`brand/`](../../brand/README.md) while the folder is there; the last lines of the build say which
were taken. A manager built by hand has the neutral ones. To see it with the others, set `LB_ICONS` to the full path of
`brand/manager` before the page is built.

How a version comes out: [ci.md](ci.md#a-release). The version stands in the manifests of the service and of the manager
(`python ci/program_version.py`); the release writes it there.
