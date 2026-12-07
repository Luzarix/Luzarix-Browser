// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
//
// No JavaScript-visible trace (plan §2.4): the functions behind the surfaces stay native, getters stay on the
// prototypes, navigator has no own properties. Values come from the engine's C++, so these hold by construction;
// the probe proves it in every context.

(self.LUZARIX_PROBES ||= {}).integrity = async () => {
  const native = (fn, name) =>
    typeof fn === 'function' && Function.prototype.toString.call(fn) === `function ${name}() { [native code] }`;
  const getter = (proto, property) => {
    const descriptor = Object.getOwnPropertyDescriptor(proto, property);
    return descriptor ? descriptor.get : undefined;
  };
  const navigatorPrototype = Object.getPrototypeOf(navigator);
  const checks = {
    navigator_own_properties: Object.getOwnPropertyNames(navigator).length,
    hardware_concurrency_getter: native(getter(navigatorPrototype, 'hardwareConcurrency'), 'get hardwareConcurrency'),
    user_agent_getter: native(getter(navigatorPrototype, 'userAgent'), 'get userAgent'),
    platform_getter: native(getter(navigatorPrototype, 'platform'), 'get platform'),
    get_timezone_offset: native(Date.prototype.getTimezoneOffset, 'getTimezoneOffset'),
    resolved_options: native(Intl.DateTimeFormat.prototype.resolvedOptions, 'resolvedOptions'),
  };
  if (self.NavigatorUAData) {
    checks.get_high_entropy_values = native(NavigatorUAData.prototype.getHighEntropyValues, 'getHighEntropyValues');
  }
  if (self.WebGLRenderingContext) {
    checks.get_parameter = native(WebGLRenderingContext.prototype.getParameter, 'getParameter');
  }
  if (self.OffscreenCanvas) {
    checks.convert_to_blob = native(OffscreenCanvas.prototype.convertToBlob, 'convertToBlob');
    checks.offscreen_get_image_data = native(OffscreenCanvasRenderingContext2D.prototype.getImageData, 'getImageData');
  }
  if (self.document) {
    checks.to_data_url = native(HTMLCanvasElement.prototype.toDataURL, 'toDataURL');
    checks.to_blob = native(HTMLCanvasElement.prototype.toBlob, 'toBlob');
    checks.get_image_data = native(CanvasRenderingContext2D.prototype.getImageData, 'getImageData');
  }
  return checks;
};
