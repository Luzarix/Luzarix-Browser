"""The anchored edits of `graphics/webgl-renderer-strings.patch` (row 8): UNMASKED_VENDOR_WEBGL and
UNMASKED_RENDERER_WEBGL of the model's GPU set. Chrome asks the GPU process for both every time, about a tenth of a
millisecond; an answer taken from memory comes hundreds of times sooner, and pages measure that. So the driver is asked
as Chrome asks it, and only then is its answer replaced."""

PATCH = "luzarix/20-fingerprint/graphics/webgl-renderer-strings.patch"

BASE = "third_party/blink/renderer/modules/webgl/webgl_rendering_context_base.cc"
INCLUDE = '#include "third_party/blink/renderer/modules/webgl/webgl_debug_renderer_info.h"\n'


def answered(case: str, variable: str, function: str, name: str) -> tuple[str, str]:
    """The answer to one of the two questions, after the driver has been asked for `name`."""
    anchor = (f"    case WebGLDebugRendererInfo::{case}:\n"
              "      if (ExtensionEnabled(kWebGLDebugRendererInfoName)) {\n")
    return anchor, (anchor +
                    "        // Luzarix: the GPU set of the device model (row 8). The driver is\n"
                    "        // asked all the same: the answer takes as long as Chrome's does.\n"
                    f"        if (std::optional<std::string> {variable} =\n"
                    f"                luzarix::fingerprint::{function}()) {{\n"
                    f"          ContextGL()->GetString({name});\n"
                    f"          return WebGLAny(script_state, String::FromUtf8(*{variable}));\n"
                    "        }\n")


EDITS = {
    BASE: [
        (INCLUDE, INCLUDE + '#include "luzarix/renderer/fingerprint/graphics/webgl_strings.h"\n'),
        answered("kUnmaskedRendererWebgl", "renderer", "WebGlUnmaskedRenderer", "GL_RENDERER"),
        answered("kUnmaskedVendorWebgl", "vendor", "WebGlUnmaskedVendor", "GL_VENDOR"),
    ],
}
