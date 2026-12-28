# Installer and updates of the program

One installer brings the whole program for the current user, without administrator rights: the manager, the service
`lbd`, the command line `lbctl` and the MCP server `lb-mcp`. They carry one version (`ci/program_version.py`) and are
updated together. Engines are not part of it: the service downloads them itself ([engines.md](../reference/engines.md)).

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

Files `*.lbprofile` ([transfer.md](../reference/transfer.md)) open in the manager, which shows the import with the file
chosen.

## Updates

The manager asks for `latest.json` of the rolling release `program-channel` 15 seconds after it starts and every six
hours. The request carries the program's version and nothing else about the computer or the person. What happens with a
newer version is chosen in Settings:

| Choice | A newer version is |
|---|---|
| Install automatically (default) | downloaded, checked, and installed when the manager closes |
| Ask first | announced; downloaded on request |
| Do not look | looked for only by the button in Settings |

An installer is accepted only with a signature of the update key, and only when it was signed for the version announced:
a forged answer cannot offer an older release under a new number. The key is derived from the release seed that signs
engines (`ci/program_key.py`); its public half goes into the program when it is built. A build without the seed has no
key and looks for no updates. Before the seed is replaced, one more version signed with the old one has to carry the new
public key: installed programs know only the key they were built with.

A downloaded installer can be checked by hand with [minisign](https://jedisct1.github.io/minisign/) and the public key of
the published versions:

```powershell
$channel = "https://github.com/Luzarix/Luzarix-Browser/releases/download/program-channel/latest.json"
$signature = (Invoke-RestMethod $channel).platforms."windows-x86_64".signature
[IO.File]::WriteAllBytes("$PWD\setup.minisig", [Convert]::FromBase64String($signature))
minisign -V -P RWSGzp/sxvZC9S80XqFYpRn3hDRCoHJ6fo8EbWKyGu18xXfRI75pW0Ow -m <installer> -x setup.minisig
```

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

`python ci/program_build.py --out <folder>` builds the installer and, when `LB_RELEASE_SEED` is set, `latest.json`. The
workflow `program-build` ([ci.md](ci.md)) does it on GitHub and tries the result there with `ci/program_try.py`:
install, start, update from an older version while its service runs, remove. The script installs programs for the
current user, so it refuses to run outside a GitHub job.

A new version: `python ci/program_version.py set <version>`, write what is in it into `docs/releases/<version>.md`,
commit, then run `program-build` with `publish`. It signs and publishes only when `LB_PUBLISH_RELEASES` is `true`. The
release becomes the latest one of the repository; the engine and the two channels are releases beside it. An engine has
to be published first ([ci.md](ci.md)): without one an installed program has nothing to start.
