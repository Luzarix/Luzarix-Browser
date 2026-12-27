"""The anchored edits of `graphics/webgl-parameters.patch` (rows 8 and 34): every WebGL limit, extension and shader
precision follows the model's GPU set, never above the real GPU, and validation enforces the reported limits.
Reading points of Fury 0031 (BSD-3-Clause); the limits are lowered where Blink reads them, so getParameter() and
validation see the same number."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))
from anchored import include_after  # noqa: E402

PATCH = "luzarix/20-fingerprint/graphics/webgl-parameters.patch"

BASE = "third_party/blink/renderer/modules/webgl/webgl_rendering_context_base.cc"
WEBGL2 = "third_party/blink/renderer/modules/webgl/webgl2_rendering_context_base.cc"
OURS = "luzarix/renderer/fingerprint/graphics/webgl_parameters.h"
NOTE = "// Luzarix: the limits of the device model's GPU set (rows 8, 34).\n"


def lowered(anchor: str, variable: str, pname: str, indent: str = "  ") -> tuple[str, str]:
    """`anchor` (a read of the real limit into `variable`) followed by the limit of the set."""
    return anchor, (anchor + indent + NOTE + f"{indent}{variable} =\n"
                    f"{indent}    luzarix::fingerprint::WebGlIntLimit(IsWebGL2(), {pname},\n"
                    f"{indent}                                        {variable});\n")


def after(anchor: str, call: str) -> tuple[str, str]:
    """`anchor` followed by one call of ours on the value Chrome read."""
    return anchor, anchor + "  " + NOTE + call


def attribute_checked(call: str, name: str) -> tuple[str, str]:
    """`call` (a vertex attribute value set by index, which Blink leaves to the GPU process and so to the real GPU's
    count) after the index is checked against the set's `MAX_VERTEX_ATTRIBS`."""
    return call, ("  // Luzarix: the attribute count of the device model's GPU set (row 34).\n"
                  "  if (index >= max_vertex_attribs_) {\n"
                  f"    SynthesizeGLError(GL_INVALID_VALUE, \"{name}\", \"index out of range\");\n"
                  "    return;\n"
                  "  }\n" + call)


VERTEX_ATTRIB_CALLS = [
    ("  ContextGL()->VertexAttrib1f(index, v0);\n", "vertexAttrib1f"),
    ("  ContextGL()->VertexAttrib1fv(index, v.data());\n", "vertexAttrib1fv"),
    ("  ContextGL()->VertexAttrib2f(index, v0, v1);\n", "vertexAttrib2f"),
    ("  ContextGL()->VertexAttrib2fv(index, v.data());\n", "vertexAttrib2fv"),
    ("  ContextGL()->VertexAttrib3f(index, v0, v1, v2);\n", "vertexAttrib3f"),
    ("  ContextGL()->VertexAttrib3fv(index, v.data());\n", "vertexAttrib3fv"),
    ("  ContextGL()->VertexAttrib4f(index, v0, v1, v2, v3);\n", "vertexAttrib4f"),
    ("  ContextGL()->VertexAttrib4fv(index, v.data());\n", "vertexAttrib4fv"),
]
VERTEX_ATTRIB_I_CALLS = [
    ("  ContextGL()->VertexAttribI4i(index, x, y, z, w);\n", "vertexAttribI4i"),
    ("  ContextGL()->VertexAttribI4iv(index, v.data());\n", "vertexAttribI4iv"),
    ("  ContextGL()->VertexAttribI4ui(index, x, y, z, w);\n", "vertexAttribI4ui"),
    ("  ContextGL()->VertexAttribI4uiv(index, v.data());\n", "vertexAttribI4uiv"),
]


EDITS = {
    BASE: [
        include_after("third_party/blink/renderer/modules/webgl/webgl_rendering_context_base.h", OURS),
        ("  context_provider->ContextGL()->GetIntegerv(GL_MAX_VIEWPORT_DIMS,\n"
         "                                             max_viewport_dims_.data());\n",
         "  context_provider->ContextGL()->GetIntegerv(GL_MAX_VIEWPORT_DIMS,\n"
         "                                             max_viewport_dims_.data());\n"
         "  " + NOTE +
         "  luzarix::fingerprint::WebGlIntLimits(IsWebGL2(), GL_MAX_VIEWPORT_DIMS,\n"
         "                                       max_viewport_dims_);\n"),
        lowered("                           &num_combined_texture_image_units);\n",
                "num_combined_texture_image_units", "GL_MAX_COMBINED_TEXTURE_IMAGE_UNITS"),
        lowered("  ContextGL()->GetIntegerv(GL_MAX_VERTEX_ATTRIBS, &num_vertex_attribs);\n",
                "num_vertex_attribs", "GL_MAX_VERTEX_ATTRIBS"),
        lowered("  ContextGL()->GetIntegerv(GL_MAX_TEXTURE_SIZE, &max_texture_size_);\n",
                "max_texture_size_", "GL_MAX_TEXTURE_SIZE"),
        lowered("                           &max_cube_map_texture_size_);\n",
                "max_cube_map_texture_size_", "GL_MAX_CUBE_MAP_TEXTURE_SIZE"),
        lowered("    ContextGL()->GetIntegerv(GL_MAX_3D_TEXTURE_SIZE, &max3d_texture_size_);\n",
                "max3d_texture_size_", "GL_MAX_3D_TEXTURE_SIZE", "    "),
        lowered("                             &max_array_texture_layers_);\n",
                "max_array_texture_layers_", "GL_MAX_ARRAY_TEXTURE_LAYERS", "    "),
        lowered("  ContextGL()->GetIntegerv(GL_MAX_RENDERBUFFER_SIZE, &max_renderbuffer_size_);\n",
                "max_renderbuffer_size_", "GL_MAX_RENDERBUFFER_SIZE"),
        ("  // WEBGL_draw_buffers requires MAX_COLOR_ATTACHMENTS >= MAX_DRAW_BUFFERS.\n"
         "  return std::min(max_draw_buffers_, max_color_attachments_);\n",
         "  // WEBGL_draw_buffers requires MAX_COLOR_ATTACHMENTS >= MAX_DRAW_BUFFERS.\n"
         "  " + NOTE +
         "  return std::min(luzarix::fingerprint::WebGlIntLimit(\n"
         "                      IsWebGL2(), GL_MAX_DRAW_BUFFERS_EXT, max_draw_buffers_),\n"
         "                  luzarix::fingerprint::WebGlIntLimit(\n"
         "                      IsWebGL2(), GL_MAX_COLOR_ATTACHMENTS_EXT,\n"
         "                      max_color_attachments_));\n"),
        ("                             &max_color_attachments_);\n"
         "  return max_color_attachments_;\n",
         "                             &max_color_attachments_);\n"
         "  " + NOTE +
         "  return luzarix::fingerprint::WebGlIntLimit(\n"
         "      IsWebGL2(), GL_MAX_COLOR_ATTACHMENTS_EXT, max_color_attachments_);\n"),
        after("  GLfloat value = 0;\n"
              "  if (!isContextLost()) {\n"
              "    ContextGL()->GetFloatv(pname, &value);\n"
              "  }\n",
              "  value = luzarix::fingerprint::WebGlFloatLimit(IsWebGL2(), pname, value);\n"),
        ("    ContextGL()->GetIntegerv(pname, &value);\n"
         "    switch (pname) {\n",
         "    ContextGL()->GetIntegerv(pname, &value);\n"
         "    " + NOTE +
         "    value = luzarix::fingerprint::WebGlIntLimit(IsWebGL2(), pname, value);\n"
         "    switch (pname) {\n"),
        after("  GLint64 value = 0;\n"
              "  if (!isContextLost())\n"
              "    ContextGL()->GetInteger64v(pname, &value);\n",
              "  value = luzarix::fingerprint::WebGlInt64Limit(IsWebGL2(), pname, value);\n"),
        after("    ContextGL()->GetFloatv(pname, value.data());\n",
              "  luzarix::fingerprint::WebGlFloatLimits(IsWebGL2(), pname, value);\n"),
        after("    ContextGL()->GetIntegerv(pname, value.data());\n",
              "  luzarix::fingerprint::WebGlIntLimits(IsWebGL2(), pname, value);\n"),
        ("  if (disabled_extensions_.Contains(String(tracker->ExtensionName())))\n"
         "    return false;\n",
         "  if (disabled_extensions_.Contains(String(tracker->ExtensionName())))\n"
         "    return false;\n"
         "  // Luzarix: an extension outside the device model's GPU set is\n"
         "  // unavailable (rows 8, 34).\n"
         "  if (!luzarix::fingerprint::WebGlExtensionOn(IsWebGL2(),\n"
         "                                              tracker->ExtensionName())) {\n"
         "    return false;\n"
         "  }\n"),
        after("  ContextGL()->GetShaderPrecisionFormat(shader_type, precision_type, range,\n"
              "                                        &precision);\n",
              "  luzarix::fingerprint::WebGlShaderPrecision(IsWebGL2(), shader_type,\n"
              "                                             precision_type, range[0],\n"
              "                                             range[1], precision);\n"),
        # Blink checks only that a renderbuffer size is not negative and leaves the rest to the real GPU.
        ("  if (!ValidateSize(function_name, width, height))\n"
         "    return;\n"
         "  RenderbufferStorageImpl(target, 0, internalformat, width, height,\n",
         "  if (!ValidateSize(function_name, width, height))\n"
         "    return;\n"
         "  " + NOTE +
         "  if (width > max_renderbuffer_size_ || height > max_renderbuffer_size_) {\n"
         "    SynthesizeGLError(GL_INVALID_VALUE, function_name,\n"
         "                      \"dimensions too large\");\n"
         "    return;\n"
         "  }\n"
         "  RenderbufferStorageImpl(target, 0, internalformat, width, height,\n"),
        *(attribute_checked(call, name) for call, name in VERTEX_ATTRIB_CALLS),
    ],
    WEBGL2: [
        *(attribute_checked(call, name) for call, name in VERTEX_ATTRIB_I_CALLS),
        include_after("third_party/blink/renderer/modules/webgl/webgl2_rendering_context_base.h", OURS),
        lowered("                           &num_combined_texture_image_units);\n",
                "num_combined_texture_image_units", "GL_MAX_COMBINED_TEXTURE_IMAGE_UNITS"),
        lowered("                           &max_transform_feedback_separate_attribs_);\n",
                "max_transform_feedback_separate_attribs_", "GL_MAX_TRANSFORM_FEEDBACK_SEPARATE_ATTRIBS"),
        lowered("                           &max_uniform_buffer_bindings);\n",
                "max_uniform_buffer_bindings", "GL_MAX_UNIFORM_BUFFER_BINDINGS"),
        # WebGL 2 has a reader of its own for the 64-bit limits, beside the one of the base class.
        after("  GLint64 value = 0;\n"
              "  if (!isContextLost())\n"
              "    ContextGL()->GetInteger64v(pname, &value);\n",
              "  value = luzarix::fingerprint::WebGlInt64Limit(IsWebGL2(), pname, value);\n"),
        ("      return WebGLAny(script_state, DOMInt32Array::Create(values));\n",
         "      // Luzarix: no more samples than the device model's GPU set claims\n"
         "      // (row 34).\n"
         "      return WebGLAny(script_state,\n"
         "                      DOMInt32Array::Create(\n"
         "                          luzarix::fingerprint::WebGlSampleCounts(values)));\n"),
        ("    const char* function_name) {\n"
         "  if (!samples) {\n",
         "    const char* function_name) {\n"
         "  // Luzarix: no more samples than the device model's GPU set claims\n"
         "  // (row 34).\n"
         "  if (!luzarix::fingerprint::WebGlWithinLimit(/*webgl2=*/true, GL_MAX_SAMPLES,\n"
         "                                              samples)) {\n"
         "    SynthesizeGLError(GL_INVALID_OPERATION, function_name,\n"
         "                      \"samples out of range\");\n"
         "    return;\n"
         "  }\n"
         "  if (!samples) {\n"),
    ],
}
