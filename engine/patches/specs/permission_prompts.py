"""The anchored edits of `40-window/permission-prompts.patch`: a permission request of an offscreen window is asked as
in a window on the screen. Chrome denies every request on a headless screen at once: a page sees "denied" where a
person's browser waits, and no `dialog.opened` can tell an application of the question."""

PATCH = "luzarix/40-window/permission-prompts.patch"

EDITS = {
    "components/permissions/permission_request_manager.cc": [
        ("  if (display::Screen::Get()->IsHeadless()) {\n    request->PermissionDenied();\n    return;\n  }\n\n", ""),
    ],
}
