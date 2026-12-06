// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_DEV_DEV_DRIVER_H_
#define LUZARIX_BROWSER_DEV_DEV_DRIVER_H_

namespace luzarix::dev {

// A development aid for engine checks before the control channel exists:
// --luzarix-dev-actions=<file.json> runs a list of steps on the browser's
// windows once the browser has started; --luzarix-dev-output=<folder>
// receives pictures of the browser's own windows. Steps:
//
//   {"wait_ms": 500}
//   {"click": [x, y], "button": "left" | "right"}  CSS pixels of the shown page
//   {"key": "Escape" | "Enter" | "Down"}           to the focused window
//   {"snapshot": "name"}  every shown window: <name>-<n>.png and <name>.json
//   {"frames": "Local\luzarix-browser-frames-x", "fps": 60}  the shown page
//                         into a frame ring until the process ends;
//                         "textures": true adds the ring's GPU textures
//
// Input enters each window host's event sink, the way native input does.
// Official builds ignore the switches.
void StartDevDriverIfAsked();

}  // namespace luzarix::dev

#endif  // LUZARIX_BROWSER_DEV_DEV_DRIVER_H_
