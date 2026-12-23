"""The anchored edits of `70-tracer/select-options.patch`: a disabled option of a list says so. The renderer reads it
(`AIPageContentSelectOption::disabled`) and the message has a field for it, but Chrome does not copy it."""

PATCH = "luzarix/70-tracer/select-options.patch"

EDITS = {
    "components/optimization_guide/content/browser/page_content_proto_util.cc": [
        ("    proto_select_option->set_is_selected(select_option->is_selected);\n",
         "    proto_select_option->set_is_selected(select_option->is_selected);\n"
         "    proto_select_option->set_is_disabled(select_option->disabled);  // Luzarix\n"),
    ],
}
