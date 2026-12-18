"""The anchored edits of `noise/webgl-readback.patch` (row 8): the profile's WebGL noise on what readPixels() returns
(RGBA / UNSIGNED_BYTE into client memory with default row packing), the readback point of Fury 0031 (BSD-3-Clause)."""

PATCH = "luzarix/20-fingerprint/noise/webgl-readback.patch"

BASE = "third_party/blink/renderer/modules/webgl/webgl_rendering_context_base.cc"
READ = "    ContextGL()->ReadPixels(x, y, width, height, format, type, data);\n  }\n"
# The include goes after the include list: the line after the file's own header carries
# graphics/webgl-parameters.patch.
NAMESPACE = "namespace blink {\n\nbool WebGLRenderingContextBase::webgl_context_limits_initialized_"

EDITS = {
    BASE: [
        (NAMESPACE,
         '#include "luzarix/renderer/fingerprint/noise/webgl_readback.h"  // Luzarix\n\n' + NAMESPACE),
        (READ,
         READ +
         "  // Luzarix: the profile's WebGL noise on the pixels read (row 8).\n"
         "  if (format == GL_RGBA && type == GL_UNSIGNED_BYTE) {\n"
         "    const WebGLImageConversion::PixelStoreParams pack =\n"
         "        GetPackPixelStoreParams();\n"
         "    if (!pack.row_length && !pack.skip_pixels && !pack.skip_rows) {\n"
         "      luzarix::fingerprint::NoiseWebGlPixels(x, y, width, height,\n"
         "                                             pack.alignment, data,\n"
         "                                             buffer_size.ValueOrDie());\n"
         "    }\n"
         "  }\n"),
    ],
}
