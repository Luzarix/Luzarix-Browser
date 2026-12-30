# 95-branding

The icons of Luzarix Browser in the engine. No patch: `engine/build/apply.py` puts the files of
[`brand/engine/`](../../../../brand/README.md) in the place of Chromium's (`engine/build/brand_icons.py`), keeps the
originals and gives them back when the folder is gone. An icon that a new Chromium has no longer, or has elsewhere,
stops the build with its name.

The name stays `Chromium` everywhere: `chrome/app/theme/chromium/BRANDING` is not changed, nor any text.

## What is replaced, and who can see it

The rule: **a site can see none of these files.** Nothing a site could load or measure is replaced.

| Files | Where they show | Why no site reads them |
|---|---|---|
| `win/chromium.ico` | windows, taskbar, Alt+Tab, `chrome.exe` | a resource of `chrome.exe` and `chrome.dll`, read by Windows; `package.py` looks for it in both |
| `win/tiles/*` | nowhere: only Chromium's own installer uses them | not in the package |
| `product_logo_16`, `product_logo_32` | tabs of the browser's own pages, its task manager, choosing what to share | drawn by the browser process; `chrome://theme` answers the browser's own pages only |
| `product_logo_{16,24,64,128}` | the small sign on shortcuts of installed web apps | written into files of Windows |
| `product_logo_256` | the media panel of Windows when a page names no picture | handed to Windows; the page gets no answer |
| `product_logo_48` | nothing on Windows | |
| `product_logo_name_22*` | the dialog of a payment request | drawn by the browser process |
| `product_logo.svg`, `product_logo_animation.svg` | the first run, the choice of a profile and of a search engine | pages of the browser (`chrome://`) |
| `components/resources/…/product_logo*` | `chrome://version` | a page of the browser |
| `product.icon`, `product_refresh.icon`, `chrome_product.icon`, `product_old.icon`, `product_chrome_refresh_old.icon` | the address bar on the browser's own pages, its menu, bars and messages | drawn by the browser process |
| `chrome_logo_dark.svg` | the head of the browser's own pages in the dark theme | a page of the browser |

What keeps sites out of `chrome://` (Chromium 159):

- `ChildProcessSecurityPolicyImpl::CanRequestURL` refuses `chrome://` to the process of a site, and Blink shows such an
  address to no other origin: a picture, a frame or a `fetch()` of `chrome://resources/…` and `chrome://theme/…` fails
  before any file is looked for, with the same error whether the file exists or not.
- `ChromeContentBrowserClient` gives an ordinary extension only the hosts of favicons, extension icons and app icons;
  `chrome://resources` and `chrome://theme` go to extensions built into the browser.

What remains is what a person shows: a site that is given a window or the screen to share sees the browser as it looks.

## What stays Chromium's on purpose

- **`favicon_product.png`**, the favicon of `chrome://version`. An extension with the permission `favicon` reads the
  favicons of the browser's own pages (`_favicon/?pageUrl=chrome://version`), and one that lists `_favicon/*` in its
  `web_accessible_resources` hands them to any site.
- Everything a page can bring onto itself: the pictures of error pages and warnings, of the media controls, of the PDF
  viewer, the broken picture, the default favicon, the default icon of an extension. None of them shows the product.
- The icons of documents and PDF files, of installed apps, of a window without history; those of Linux, macOS and
  ChromeOS.

A file added to the list needs the same answer first: which code reads it, and whether that code answers a site or an
ordinary extension.
