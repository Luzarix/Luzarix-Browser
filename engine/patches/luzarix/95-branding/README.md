# 95-branding

Product name, icons and the about page of Luzarix Browser. Not in the series yet: the reference engine build is
clean ungoogled-chromium, so test tools can be checked before any patch exists.

When the series gets it, the patch replaces `chrome/app/theme/chromium/BRANDING` with the values below and the
product icons with the neutral placeholders of `icons/` (final icons come with the first release).

| Key | Value |
|---|---|
| `COMPANY_FULLNAME` | `Luzarix Browser Authors` |
| `COMPANY_SHORTNAME` | `Luzarix` |
| `PRODUCT_FULLNAME` | `Luzarix Browser` |
| `PRODUCT_SHORTNAME` | `Luzarix Browser` |
| `PRODUCT_INSTALLER_FULLNAME` | `Luzarix Browser Installer` |
| `PRODUCT_INSTALLER_SHORTNAME` | `Luzarix Browser Installer` |
| `COPYRIGHT` | `Copyright @LASTCHANGE_YEAR@ The Luzarix Browser Authors and The Chromium Authors. All rights reserved.` |
| `MAC_BUNDLE_ID` | `org.luzarix.browser` |
| `MAC_CREATOR_CODE` | `Cr24` |
| `MAC_TEAM_ID` | (empty) |

The user agent and Client Hints are not branding: they always claim Google Chrome (`docs/reference/surfaces.md`, rows 1–2).
