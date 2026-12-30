# Changelog

What changes in each version of Luzarix Browser. An installed program updates itself.

## Unreleased

## 0.1.4 - 2026-12-30

### Fixed

- The portable version opens profiles through Tor from a USB stick with FAT32 or exFAT too.
- The very first start of a profile no longer ends with an error on a slow disk or a busy computer.
- Stop ends a profile at once while its browser is still starting.

## 0.1.3 - 2026-12-29

### New

- A profile can go to the internet through the Tor network, with a country of your choice. Clock and languages follow the exit.
- A button gives a running profile that goes through Tor another address, without a restart.
- The command line, the API and the MCP server know Tor too: `profiles create --tor`, `profiles change-exit`, `tor countries`.
- The browser and the manager have icons of their own: one window for the browser, several for the manager.

## 0.1.2 - 2026-12-29

### New

- A portable version: unpack it, on a USB stick too, and open it. Profiles, settings and the engine stay in its folder.
- The browser without the manager for developers: the service, the command line and the MCP server in one archive.
- On the command line `profiles start --wait` comes back when the profile runs, and `profiles cdp` prints the address for Playwright and Puppeteer.

### Improved

- A profile that a program works in is active and in sight for its pages, also when its window is behind others or minimised. The program you use yourself keeps the focus and stays in front.
- The manager's window is dragged by its title and by everything else in its title bar that is no button.
- The title bar no longer shows the version of the service.
- English has the flag it has on the Luzarix site.
- Closing a dialog brings the keyboard back to the button that opened it, and Space presses the button in focus.

## 0.1.1 - 2026-12-28

### New

- Folders in the list of profiles: create, rename and delete them, and drag profiles into them.
- Progress of the browser engine's download. A profile started meanwhile opens by itself when it is done.
- Messages of the manager can be copied.

### Improved

- Certificate and notification lists are kept as current as in Google Chrome.
- Sites with keys built into Google Chrome are held to them, as there.
- Protected video no longer tells a site which program plays it before a video plays.
- Windows that a page opens get the size and place Google Chrome gives them.
- The client libraries find the installed program by themselves.

## 0.1.0 - 2026-12-28

### New

- First public version: a manager for browser profiles, each with its own fingerprint, cookies, storage and proxy.
- Fingerprints are set in the browser engine itself, Chromium 159. No scripts are added to pages.
- HTTP and SOCKS proxies, with a check of the address, the country and the delay.
- Profiles move to another computer in an encrypted file, with their signed-in sites.
- A local API with clients for Python, TypeScript, Go and Rust, support for Playwright and Puppeteer, and an MCP server.
- The program and the browser engine update themselves.
