// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_CONTINUITY_PROBE_H_
#define LUZARIX_BROWSER_CONTROL_CONTINUITY_PROBE_H_

namespace luzarix::control {

// What the continuity digest's probe page reads (in an isolated world): the
// surfaces a site can recognise a profile by, each group hashed afterwards.
inline constexpr char kSurfaceDigestScript[] = R"JS((async () => {
  const nav = navigator;
  const ch = nav.userAgentData ? await nav.userAgentData.getHighEntropyValues(
    ["architecture", "bitness", "model", "platformVersion", "fullVersionList",
     "wow64", "formFactors"]) : null;
  const gl = document.createElement("canvas").getContext("webgl2") ||
             document.createElement("canvas").getContext("webgl");
  const dbg = gl && gl.getExtension("WEBGL_debug_renderer_info");
  const cv = document.createElement("canvas");
  cv.width = 160; cv.height = 40;
  const c2 = cv.getContext("2d");
  c2.font = "14px Arial"; c2.fillStyle = "#c50"; c2.fillRect(10, 4, 50, 18);
  c2.fillStyle = "#058"; c2.fillText("Luzarix continuity", 4, 24);
  return {
    navigator: { ua: nav.userAgent, platform: nav.platform,
      cores: nav.hardwareConcurrency, mem: nav.deviceMemory, ch },
    locale: { lang: nav.language, langs: [...nav.languages],
      tz: Intl.DateTimeFormat().resolvedOptions().timeZone },
    screen: { w: screen.width, h: screen.height, aw: screen.availWidth,
      ah: screen.availHeight, depth: screen.colorDepth, dpr: devicePixelRatio },
    webgl: gl ? {
      vendor: gl.getParameter(dbg ? dbg.UNMASKED_VENDOR_WEBGL : gl.VENDOR),
      renderer: gl.getParameter(dbg ? dbg.UNMASKED_RENDERER_WEBGL : gl.RENDERER)
    } : null,
    canvas: cv.toDataURL()
  };
})())JS";

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_CONTINUITY_PROBE_H_
