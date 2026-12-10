// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// Row 22: the keyboard layout map of the model (windows only: workers have no navigator.keyboard).

(self.LUZARIX_PROBES ||= {}).keyboard = async () => {
  if (!self.navigator.keyboard || !navigator.keyboard.getLayoutMap) {
    return null;
  }
  const map = await navigator.keyboard.getLayoutMap();
  const keys = ['KeyQ', 'KeyW', 'KeyY', 'KeyZ', 'Semicolon', 'Quote', 'BracketLeft', 'Backquote', 'Digit1', 'Slash'];
  return {size: map.size, keys: Object.fromEntries(keys.map((code) => [code, map.get(code) ?? null]))};
};
