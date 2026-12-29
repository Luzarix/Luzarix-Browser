# Playwright and Puppeteer

A running profile can be driven by any client of the Chrome DevTools Protocol. The service opens a WebSocket on
127.0.0.1 with a secret in its path; the browser itself listens on no port and starts without automation switches.
The endpoint is off by default and closes when the profile stops.

Turn it on for a running profile with `automation.cdp.enable` (`lbctl profiles cdp <profile>`), or for every start of the profile with its setting
`automation.cdp` (the URL is then `cdp_url` of `profiles.get`). In the manager: the profile's settings, "Chrome
DevTools Protocol".

## Playwright

```python
from luzarix_browser import Client
from playwright.sync_api import sync_playwright

with Client.connect(events=["profile.state"]) as browser, sync_playwright() as playwright:
    browser.profiles.start(profile="Shop")
    browser.wait_event("profile.state", lambda p: p.get("status") == "running")
    url = browser.automation.cdp.enable(profile="Shop")["ws_url"]
    chromium = playwright.chromium.connect_over_cdp(url)
    page = chromium.contexts[0].pages[0]
    page.goto("https://example.com/")
    print(page.title())
    chromium.close()  # disconnects; the profile keeps running
```

`contexts[0]` is the profile: its cookies, its tabs. `new_context()` makes an empty private context with the same
device model and the same way to the network.

## Puppeteer

```js
import puppeteer from "puppeteer-core";

const browser = await puppeteer.connect({browserWSEndpoint: url, defaultViewport: null});
const [page] = await browser.pages();
await page.goto("https://example.com/");
await browser.disconnect();
```

`browser.close()` of Puppeteer asks the browser to close: the service stops the profile, with its data flushed.

## What a page can notice

The engine hides that a client is connected: `navigator.webdriver` is false, and nothing a page logs tells it that
somebody listens. What the client does inside the page is up to your script:

- Keep the profile's window: `defaultViewport: null` in Puppeteer, no `viewport`, `user_agent`, `locale` or
  `timezone_id` for a new context in Playwright. An override contradicts the device model.
- `page.evaluate` runs in the page's own world, where a careful page sees the call in a stack or through functions it
  replaced. Locators and `page.fill` work in a world of their own.
- `expose_function` and `expose_binding` add a name to the page's `window`.
- A click of Playwright or Puppeteer jumps to its target and lasts no time. The clicks, typing and scrolling of the
  native API ([`lba/1`](../reference/api.md), `element.*` and `input.*`) follow a person's pace; both can drive the same
  profile at once.

For many profiles or careful sites prefer the native API.

## Sites without HTTPS

Chrome asks its user before it loads a public site that has no HTTPS. The question is Chrome's own dialog, so
`page.goto` fails with `ERR_BLOCKED_BY_CLIENT`. Answer it once with the native API; the profile remembers the site:

```python
browser.dialogs.answer(profile="Shop", accept=True)
page.goto("http://plain.example.com/")
```
