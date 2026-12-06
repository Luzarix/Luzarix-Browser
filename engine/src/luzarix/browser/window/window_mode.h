// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_WINDOW_WINDOW_MODE_H_
#define LUZARIX_BROWSER_WINDOW_WINDOW_MODE_H_

namespace luzarix::window {

// How the windows of a browser process are shown (plan §7.1).
enum class WindowMode {
  // Ordinary windows on the desktop.
  kVisible,
  // The same browser windows without a desktop window: the window manager
  // never shows them, the browser believes them visible and focused, and their
  // pictures go to API clients only.
  kOffscreen,
};

// The switch that selects the mode: --luzarix-window=visible|offscreen.
inline constexpr char kWindowSwitch[] = "luzarix-window";
inline constexpr char kOffscreenValue[] = "offscreen";
// The refresh rate of the model's screen in Hz: --luzarix-refresh-rate=60.
// Until the control channel delivers the device model, the launcher passes it.
inline constexpr char kRefreshRateSwitch[] = "luzarix-refresh-rate";

// The mode of this process, read once from its command line; visible when the
// switch is absent or has another value.
WindowMode CurrentWindowMode();

// True in offscreen mode. The hooks in ui/ ask this.
bool IsOffscreen();

// The refresh rate offscreen windows draw at: the switch, else 60 Hz; values
// outside 24-360 Hz fall back to 60.
int ModelRefreshRate();

}  // namespace luzarix::window

#endif  // LUZARIX_BROWSER_WINDOW_WINDOW_MODE_H_
