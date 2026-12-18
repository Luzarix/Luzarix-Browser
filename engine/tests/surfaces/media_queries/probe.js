// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// Row 24: the preference and display media features (windows only: workers have no matchMedia).

(self.LUZARIX_PROBES ||= {}).media_queries = async () => {
  if (!self.matchMedia) {
    return null;
  }
  const first = (feature, values) => values.find((value) => matchMedia(`(${feature}: ${value})`).matches) ?? null;
  return {
    color_scheme: first('prefers-color-scheme', ['dark', 'light']),
    reduced_motion: first('prefers-reduced-motion', ['reduce', 'no-preference']),
    reduced_transparency: first('prefers-reduced-transparency', ['reduce', 'no-preference']),
    contrast: first('prefers-contrast', ['more', 'less', 'custom', 'no-preference']),
    forced_colors: first('forced-colors', ['active', 'none']),
    inverted_colors: first('inverted-colors', ['inverted', 'none']),
    // The widest gamut that matches.
    color_gamut: first('color-gamut', ['rec2020', 'p3', 'srgb']),
    dynamic_range: first('dynamic-range', ['high', 'standard']),
    video_dynamic_range: first('video-dynamic-range', ['high', 'standard']),
  };
};
