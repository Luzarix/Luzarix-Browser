// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// Row 4: screen.*, devicePixelRatio, the window's outer bounds, screen.isExtended and the CSS device features
// (windows only: workers have no screen).

(self.LUZARIX_PROBES ||= {}).screen = async () => {
  if (!self.screen || !self.matchMedia) {
    return null;
  }
  const media = (query) => matchMedia(query).matches;
  return {
    width: screen.width, height: screen.height, avail_width: screen.availWidth, avail_height: screen.availHeight,
    avail_left: screen.availLeft, avail_top: screen.availTop, color_depth: screen.colorDepth,
    pixel_depth: screen.pixelDepth, dpr: devicePixelRatio, is_extended: screen.isExtended,
    orientation: screen.orientation ? screen.orientation.type : null,
    outer_width: outerWidth, outer_height: outerHeight, screen_x: screenX, screen_y: screenY,
    // The CSS side of the same values: a page may ask either.
    device_width: media(`(device-width: ${screen.width}px)`), device_height: media(`(device-height: ${screen.height}px)`),
    resolution: media(`(resolution: ${devicePixelRatio}dppx)`), color_bits: media(`(color: ${screen.colorDepth / 3})`),
  };
};
