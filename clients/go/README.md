# luzarixbrowser — Go client of Luzarix Browser

Talks to the per-user service `lbd` over the local API `lba/1` ([`docs/reference/api.md`](../../docs/reference/api.md)).
Go 1.24 or newer; Windows (named pipe, `go-winio`) and macOS (Unix socket).

```
go get github.com/Luzarix/Luzarix-Browser/clients/go@main
```

```go
import lb "github.com/Luzarix/Luzarix-Browser/clients/go/luzarixbrowser"

client, err := lb.Connect(ctx, lb.Options{Client: "my-app/1.0", Events: []string{"profile.*", "page.*"}, StartService: true})
if err != nil { /* lb.ErrServiceUnavailable: no service answers and none could be started */ }
defer client.Close()

var created struct{ Profile struct{ ID, Name string } }
err = client.Call(ctx, lb.MethodProfilesCreate, map[string]any{"meta": map[string]any{"name": "Shop"}}, &created)
err = client.Call(ctx, lb.MethodProfilesStart, map[string]any{"profile": "Shop"}, nil)
for event := range client.Events() { /* event.Name == lb.EventProfileState … event.Decode(&payload) */ }
```

- **Calls** take any value that marshals to the method's params and decode the `result` into any value; they are safe
  from any goroutine (answers are matched by id). `CallWithID` adds a `request_id`.
- **Errors**: an error answer is an `*lb.APIError` (`Kind`, `Code`, `Retryable`, `Detail`); branch with
  `lb.IsKind(err, lb.KindNotFound)` or `errors.Is(err, &lb.APIError{Kind: lb.KindConflict})`. A dead connection is
  `lb.ErrClosed`.
- **Names**: `methods.go` holds a constant per method and event of the API, generated from
  `docs/reference/api.schema.json` (`go run ./tools/generate`, which also writes `api`; `-check` in CI), so a misspelt
  name does not compile.
- **The service starts on demand** (`StartService: true`; `lbd` from `LB_LBD`, the PATH or the installed
  program); `LB_API_ENDPOINT` names another endpoint. `LB_LBD` with the `lbd` of a
  [portable copy](../../docs/guides/portable.md) means the service of that copy.
- **Frames** of a page, straight from shared memory (Windows): `ring, err := lb.OpenFrameRing(delivery.Name)`, then
  `ring.Read(ctx, &frame)` waits for the next picture (B, G, R, X) and reports the rectangles that changed; see
  [`docs/reference/frames.md`](../../docs/reference/frames.md) and `examples/saveframes`. Texture frames (`kind:
  "texture"`, D3D11 shared textures) are not read by this library.
- **Typed params and results**: package `luzarixbrowser/api` (generated from the schema) has a struct for every params,
  result and event payload and a typed name per method:
  `info, err := api.Call(ctx, client, api.MethodProfilesGet, api.ProfileTarget{Profile: "Shop"})`. Optional members
  are left out when zero; they are pointers where zero and absent differ. Unions of several forms are `any`, with a
  struct or constant per form.

Until the module has versions of its own, `@main` takes the current state of the repository.

## Tests

```
cargo build --workspace    # in service/: lbd and the fake engine
go test ./...              # in clients/go: a real lbd on its own data folder and endpoint
```
