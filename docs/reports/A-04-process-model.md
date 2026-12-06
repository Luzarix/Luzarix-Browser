# A-04 — Process model: `isolated` vs `pooled`, the profile's data key

| | |
|---|---|
| Question | What does a profile cost in each process model (memory, start), how far does a crash reach, what links profiles of one host, and can a profile carry its own data key so that its folder moves without re-encryption? |
| Method | Local engine build (Chromium 158.0.8127.107), offscreen (A-01), owner's PC (i5-9400F, 32 GB). `engine/build/process_model.py` (4 profiles, private working set of every process of the group, time to the page's first report), `crash_radius.py` (3 pooled profiles with heartbeats; renderer, GPU process, browser process ended in turn), `profile_key_check.py` (cookie written under a data key, folder copied, opened with the same key, no key, another key). Pooled = profiles of one user data folder (`--profile-directory`), later ones handed over to the running browser process. |
| Date | 2026-12-06 |
| Verdict | **go**: the data key works (`10-profile`); default model **`isolated`**, `pooled` an option with N ≤ 8 once its prerequisites exist — ADR [0004](../adr/0004-process-model.md). |

## Memory and start (4 profiles)

| Page | `isolated` per profile (target) | `pooled` per added profile (target) | Processes |
|---|---|---|---|
| about:blank-like page | **153–160 MB** (≤ 180) | **60–82 MB** (≤ 90) | isolated 8 per profile; pooled 16 for 4 |
| typical stand-in (3000 elements, canvas, 200 k objects) | **203–206 MB** (≤ 350) | **96–131 MB** (≤ 250) | same |

Cold start to the page's first report: 1.06–1.41 s (≤ 1.2 s for a blank page: met; typical page included). Pooled
start 0.6–1.2 s includes launching a chrome.exe that hands over to the running browser; the product opens a context
over `lbc/1` without a process start — measured again when that exists (target ≤ 400 ms).

## Crash blast radius (pooled, 3 profiles)

| Ended | Profiles still running |
|---|---|
| one renderer (the first one ended was a spare renderer: nothing stopped) | **2 of 3** — exactly the profile of that renderer stopped |
| the GPU process | 3 of 3 pages run, but **every profile lost its WebGL context at the same moment** |
| the browser process | 0 of 3 |

In `isolated` every profile has its own process tree: any ended process reaches one profile.

## The profile's data key

`luzarix::profile::DataKeyProvider` (`10-profile/data-key-provider.patch`, hook in
`BrowserProcessImpl::PreMainMessageLoopRun()`) registers the profile's 32-byte key as an `os_crypt_async` key
provider of precedence 20, above Chrome's DPAPI (10) and app-bound (15) providers: new values are encrypted with it
(tag `l10`), values from before still decrypt with Chrome's keys. Result (`profile_key_check.py`):

| Run | `document.cookie` |
|---|---|
| original folder, key K, cookie set | `lzx=<token>`; stored value starts with **`l10`** |
| copy in another folder, key K | **`lzx=<token>`** |
| copy, no key | empty |
| copy, another key | empty |

Until `lbc/1` exists the key arrives in the variable `LUZARIX_DATA_KEY`, read once and removed from the environment
(production: `contexts.open {data_key}`).

**Found on the way — elevation relaunch.** Started from an elevated process, chrome.exe relaunches itself
de-elevated through the shell and exits; the relaunched browser gets the shell's environment, not the caller's. That
was the "hand-over" seen since G0, and it would drop the `lbc/1` channel name and token too: `lb-launcher` must pass
`--do-not-de-elevate` (or the service must never start engines elevated). Checks here pass the switch.

## What links profiles of one host (pooled)

| Shared | Risk | Answer |
|---|---|---|
| GPU process | simultaneous context loss and GPU timing across profiles (above); one GPU memory pool | isolated by default |
| `GrShaderCache`, `ShaderCache` under the host's user data folder (`ChromeContentBrowserClient::GetShaderDiskCacheDirectory`) | shader compile timing shows what another profile already compiled | per-profile directories in pooled hosts (hook there) |
| `Local State` (DPAPI / app-bound keys, variations seed, profile list) | none visible to pages; it must not carry profile data | data key per profile; no per-profile state in `Local State` |
| network process (one per host) | connection pools and HTTP caches are per `NetworkContext`; the host resolver manager is process-wide | names never resolved locally (closed network, A-05) |
| `display::Screen`, window mode, the data key source | process-wide today (A-01, this spike) | per-context in pooled hosts (B4-01, B2) |

## Not done in this spike (hooks found, production work)

- **Profile folder outside the host's user data folder** (pooled): `ProfileManager::IsAllowedProfilePath()` demands
  `path.DirName() == user_data_dir()`; `ProfileAttributesStorage` assumes the same. Isolated hosts need nothing:
  each profile's `user-data/` is its host's user data folder.
- **Secure Preferences MAC by the profile key**: the MACs use `GenerateDeviceId()`
  (`services/preferences/tracked/pref_hash_store_impl.cc`), a machine id — on another computer tracked preferences
  would reset. Hook: derive the device id from the data key when one is delivered.
- **Restore session by default**: `prefs::kRestoreOnStartup` (`chrome/browser/prefs/session_startup_pref.cc`)
  registered with "last session" — one line, with the profile defaults of B2.
- **Per-context data key in pooled hosts**: `os_crypt_async` is process-wide; the cookie encryptor of a profile comes
  from `ProfileNetworkContextService` (`cookie_encryption_provider`) — a per-profile encryptor goes there.

## Files

- Engine: `engine/src/luzarix/browser/profile/data_key_provider.*`, patch `10-profile/data-key-provider.patch`.
- Checks: `engine/build/process_model.py`, `crash_radius.py`, `profile_key_check.py`; `engine_session.Session`
  takes extra environment variables and can keep its profile folder.
