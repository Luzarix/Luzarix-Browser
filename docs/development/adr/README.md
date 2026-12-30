# Architecture decision records

One file per decision: `NNNN-short-name.md` with Status, Date, Context, Decision, Consequences. A decision that
changes a contract or the architecture gets a new record; accepted records are not rewritten — a later record
supersedes them.

| ADR | Decision |
|---|---|
| [0000](0000-principles.md) | Principles: Chromium fork, full emulation, one service, contracts first, closed network, lossless profile transfer, small modules, free builds |
| [0001](0001-texture-frames-lfr-1-1.md) | Texture frames follow the emulator's `lfr` 1.1: features bit, texture block, named textures and fence, texture consumers; no handle duplication |
| [0002](0002-offscreen-window-host.md) | Offscreen windows: the browser's own windows cloaked (headless window classes only), screens from the model, BeginFrames at the model's refresh rate |
| [0003](0003-texture-creator.md) | The engine's browser process creates the shared textures and the fence of a frame ring; readers open them by name |
| [0004](0004-process-model.md) | Process model: `isolated` by default, `pooled` (N ≤ 8) as an option after its prerequisites; engines start with `--do-not-de-elevate` |
| [0005](0005-quic-through-the-gateway.md) | Superseded by 0006. No QUIC through the gateway until a transparent mode exists; WebRTC UDP goes through the relay |
| [0006](0006-transparent-network-mode.md) | Transparent network mode: no proxy config in the engine, sockets through the gateway, Chrome's DNS client via the gateway's DNS endpoint — HTTP/3 like a real Chrome |
| [0007](0007-device-model-delivery.md) | Device model delivery: per browser context, over the channel-associated `luzarix.mojom.RendererModel` before any frame, into Chromium's own mechanisms (user agent, time zone) wherever they exist |
| [0008](0008-host-start-settings.md) | What a host needs before its first context comes with its start: own user data folder, window mode, the network route in the environment; model values only in `contexts.open` |
| [0009](0009-locked-fields.md) | Fields the user fixed in a profile (`locks` in `lbp/1` and `profiles.update`) survive a regeneration; only tools that regenerate a model read them |
| [0010](0010-text-rendering-instead-of-noise.md) | Profiles differ in how their system draws text (`device.text_rendering`: smoothing, pixel structure, the ClearType tuner's contrast and gamma), applied where Chrome reads the system's settings; no noise after rendering |
| [0011](0011-built-in-ai-as-the-claimed-hardware-has-it.md) | Chrome's built-in AI answers as the claimed hardware would: the language model "downloadable" or "not eligible" by Chrome's thresholds and never there, the language detector and the translator real |
| [0012](0012-graphics-driver-settings.md) | Profiles on one GPU differ in WebGL by the anisotropic filtering an NVIDIA driver forces (`device.graphics_driver`, rare, the driver's default otherwise), applied to the samplers of the whole host; multisampling, dithering, LOD bias and quality settings stay Chrome's |
| [0013](0013-extensions-of-a-profile.md) | Extensions go in through Chrome's own installer, their files are kept once in a library, an id without a key is the profile's own; `start.extensions` is the list of what is on, changes to a stopped profile wait in its folder |
| [0014](0014-remote-access.md) | The API over the network: off by default, a WebSocket with a token, a pinned self-signed certificate beyond loopback, allowed origins only; calls that need this computer are refused (`local_only`) |
| [0015](0015-cards-of-the-host-s-generation.md) | Profiles claim different graphics cards of the computer's own architecture, at most a fifth faster and with no more memory; a recorded GPU set stands for its sister cards |
| [0016](0016-the-extension-every-chrome-has.md) | "Google Docs Offline", which every Google Chrome has and any page can ask for, is fetched by the service once and laid into a profile before its first start; an imported profile gets the service's own copy |
| [0017](0017-the-computers-own-card.md) | The service reads the computer's own graphics card with an engine nobody sees, as a page would; profiles claim it or a card of its architecture, and its set goes with a profile to another computer |
| [0018](0018-every-profile-a-computer-of-its-own.md) | Sites tie visits together by a few values: the generator gives every profile a pair of graphics card, processors and screen no other has, and profiles behind one address other numbers of processors, as long as there are any |
| [0019](0019-a-new-chrome-is-compared-before-it-reaches-profiles.md) | A new Chrome is compared with the last one, in the source and beside Google's own build; every change a site can see needs a written answer before a release; profiles get a new engine step by step, and a release can be taken back |
| [0020](0020-a-dense-hour-instead-of-a-day.md) | Before a release: every failure case with 100 starts and stops, then 70 dense minutes with 120 profiles, instead of 24 hours |
| [0021](0021-an-engine-download-can-be-ended.md) | `engines.cancel_install` ends the download of an engine that runs now; the leaving of a client does not, because others may wait for the same one |
| [0022](0022-a-visible-window-has-the-profile-s-screen.md) | Pages of a window on the desktop see the profile's screen too: the generator draws one the monitor can be, the service starts the host at its scale, the engine tells pages of it and keeps the window to it |
| [0023](0023-folders-are-kept-by-themselves.md) | The service keeps the folders (name, colour) in a list of its own; `meta.folder` stays a name, compared without case; renaming and deleting a folder take its profiles along in one call |
| [0024](0024-a-start-waits-for-its-engine.md) | A profile started before the first engine has arrived waits for it (`starting` with `waiting_for`) and opens by itself; `engines.install_state` says where the installation stands |
| [0025](0025-one-release-for-a-version.md) | A version is one release on GitHub with the installer, its engine and `updates.json`, which the program and the service both read; its text is a section of `CHANGELOG.md` |
| [0026](0026-a-licence-request-waits-for-media.md) | A page gets a Widevine licence request once an element with the keys has something to play; the request names the program and its missing signature, and some sites ask for it only to learn that |
| [0027](0027-a-program-works-in-a-window-in-sight.md) | While a program works in a profile its windows on the desktop are in sight and one of them is active, for the browser and every page, whatever covers them; the desktop's own focus stays with the user. A person's press gives the windows back to the desktop |
| [0028](0028-archives-beside-the-installer.md) | The program also comes as two archives; a folder `Luzarix Browser Data` beside the programs makes a copy portable: its data, its service, its keys and its updates are its own |
| [0029](0029-profiles-go-through-tor.md) | A profile can go through the Tor network: the client is part of the service, each profile has one circuit of its own, the exit's place gives the clock and languages before the engine starts, and nothing ever goes around it |
