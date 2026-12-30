# The icons of Luzarix Browser

These pictures have a licence of their own ([LICENSE](LICENSE)); the rest of the repository does not depend on them.

| Folder | Goes into | Taken by |
|---|---|---|
| `manager/` | the manager, its installer and uninstaller | `ci/program_build.py`; `manager-ui.yml` for the pictures of the README |
| `engine/` | the browser; each file has the path of the Chromium file it replaces | `engine/build/apply.py` |

Every build takes them while this folder is there. A missing file, an empty one and one that nobody uses stop the build
(`ci/brand.py`).

**A fork deletes this folder** and puts its own name and icons in place. Without it the manager has the plain grey window
of `apps/manager/src-tauri/icons/`, and the browser keeps Chromium's icons.

A manager built by hand (`npm run app:try`, `cargo build`) always has the neutral icons.
