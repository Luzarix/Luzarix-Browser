# 70-tracer

The page model (`lbt/1`, `docs/reference/tracer.md`): the browser reads Chromium's own Annotated Page Content of every frame
(`//luzarix/browser/tracer`), the tracer helper of each render frame (`//luzarix/renderer/tracer`, C++ only) adds
what it leaves out — tag, attributes, shadow tree, selectors.

| Patch | Hook | Calls |
|---|---|---|
| `node-tree-info.patch` | new public Blink API `third_party/blink/public/web/web_node_tree_info.h`: `GetShadowTreeKind()` (open / closed author shadow tree of a node), `GetElementAttributes()`, `FindElements()` (CSS through open and closed shadow trees, XPath), `GetDocumentVersions()` (Blink's own DOM and style counters, for `tracer.watch`) | used by `//luzarix/renderer/tracer` |
