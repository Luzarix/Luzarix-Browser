# service

The Rust workspace: the per-user service `lbd`, the command line `lbctl`, the client library and the crates under
them. Ranks and code rules: `code-rules.toml` (checked by `ci/check_code_rules.py`).

## Run

```
cargo build --workspace
target/debug/lbctl profiles create "Shop-EU-014" --tag eu --country DE   # generated model for Germany
target/debug/lbctl fingerprint generate --like-host                   # this computer's model
target/debug/lbctl fingerprint catalog --kind gpu
target/debug/lbctl profiles list
target/debug/lbctl profiles start Shop-EU-014
target/debug/lbctl profiles stop Shop-EU-014
target/debug/lbctl --json service info
target/debug/lbctl engines install --dev-path <engine work root>/<version>/src/out/dev
target/debug/lbctl engines list
target/debug/lbctl transfer identity                       # my recipient code lbr1…
target/debug/lbctl profiles export Shop-EU-014 --for lbr1… -o shop.lbprofile
target/debug/lbctl profiles import-preview shop.lbprofile
target/debug/lbctl profiles import shop.lbprofile
target/debug/lbctl pages navigate Shop-EU-014 https://example.com --wait load
target/debug/lbctl input click Shop-EU-014 640 360        # natural move, then the click
target/debug/lbctl input text Shop-EU-014 "Hello"         # key by key with a typist's rhythm
target/debug/lbctl pages screenshot Shop-EU-014 --file shot.png
target/debug/lbctl tracer snapshot Shop-EU-014 --text     # one line per actionable element (docs/reference/tracer.md)
target/debug/lbctl tracer query Shop-EU-014 --role button --name "Sign in"
target/debug/lbctl element click Shop-EU-014 f0:n10       # a node reference, or --css / --text / --role
target/debug/lbctl element type Shop-EU-014 --css "#email" --input ann@example.com
target/debug/lbctl stream start Shop-EU-014 --fps 30      # H.264 for WebCodecs at the printed ws:// URL
target/debug/lb-parity collect Shop-EU-014 --out offscreen.json    # signals read in an isolated world
target/debug/lb-parity diff visible.json offscreen.json --markdown parity.md   # exit code 1 on a difference
```

`lbctl` starts `lbd` when no service answers (and waits up to 10 s for it). One `lbd` runs per user: a second copy
exits at once. `lbd` exits on `service.shutdown`, or after the quiet period of the `idle_exit_minutes` setting
(0 = never) with no client connected and no profile running. Every `lbctl` command is one API call; `--json` prints
the answer as it is (`docs/reference/api.md`).

## Environment

| Variable | Effect |
|---|---|
| `LB_DATA_DIR` | The data folder (default: `Luzarix Browser Data` beside `lbd` when it is there, else `%LOCALAPPDATA%\Luzarix Browser`, `~/Library/Application Support/Luzarix Browser`). |
| `LB_API_ENDPOINT` | Another API endpoint (a second service for development, tests). |
| `LB_LBD` | The `lbd` executable a client starts (default: `lbd` next to the client). |
| `LB_ENGINE_EXECUTABLE` | One engine executable for every profile (development: the local build or `lb-fake-engine`). |
| `LB_ENGINE_CHANNEL` | Another address of `updates.json`; its engines still need the signature of a built-in release key. |
| `LB_QUIET_SECONDS` | The quiet period in seconds (overrides the setting; tests). |
| `LB_LOG` | Log filter (`info`, `lb_service=debug`, ...). |

The data folder also holds `lbd.lock` (the single-instance lock), `lbd.pid` (the process id of the running copy) and
`logs/`.

## Tests

`cargo test --workspace` after `cargo build --workspace`: the command-line tests in
`tests/lb-fake-engine/tests/command_line.rs` run the built `lbd` and `lbctl` against fake-engine hosts.
