// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// Row 23: navigator.maxTouchPoints, the pointer / hover media features and touch events (windows only).

(self.LUZARIX_PROBES ||= {}).touch = async () => {
  if (!self.matchMedia) {
    return null;
  }
  const first = (feature, values) => values.find((value) => matchMedia(`(${feature}: ${value})`).matches) ?? null;
  const all = (feature, values) => values.filter((value) => matchMedia(`(${feature}: ${value})`).matches);
  return {
    max_touch_points: navigator.maxTouchPoints,
    pointer: first('pointer', ['fine', 'coarse', 'none']),
    any_pointer: all('any-pointer', ['fine', 'coarse', 'none']),
    hover: first('hover', ['hover', 'none']),
    any_hover: all('any-hover', ['hover', 'none']),
    touch_events: 'ontouchstart' in self,
  };
};
