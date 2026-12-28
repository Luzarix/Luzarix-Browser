# 70-tracer

The page model (`lbt/1`, `docs/reference/tracer.md`): the browser reads Chromium's own Annotated Page Content of every frame
(`//luzarix/browser/tracer`), the tracer helper of each render frame (`//luzarix/renderer/tracer`, C++ only) adds
what it leaves out — tag, attributes, shadow tree, selectors.

| Patch | Hook | Calls |
|---|---|---|
| `node-tree-info.patch` | new public Blink API `third_party/blink/public/web/web_node_tree_info.h`: `GetShadowTreeKind()` (open / closed author shadow tree of a node), `GetElementAttributes()`, `FindElements()` (CSS through open and closed shadow trees, XPath), `GetDocumentVersions()` (Blink's own DOM and style counters, for `tracer.watch`) | used by `//luzarix/renderer/tracer` |
| `select-options.patch` | `ConvertFormControlData()` of `page_content_proto_util.cc` | nothing of ours: a disabled option of a list says so (the renderer reads it, Chrome does not copy it into the message). Written from `engine/patches/specs/select_options.py`; check `engine/build/elements_check.py` |
