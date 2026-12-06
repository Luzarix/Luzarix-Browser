# 10-profile

Profiles: their data key, later their place outside the host's user data folder and the delivery of the device model
through the `BrowserContext`.

| Patch | Hook | Calls |
|---|---|---|
| `data-key-provider.patch` | `BrowserProcessImpl::PreMainMessageLoopRun()`, before Chrome's key providers | `luzarix::profile::AddDataKeyProvider()`: the profile's data key (tag `l10`, precedence 20) encrypts cookies and passwords |
