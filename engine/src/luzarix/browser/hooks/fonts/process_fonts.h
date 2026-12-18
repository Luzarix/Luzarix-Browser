// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_HOOKS_FONTS_PROCESS_FONTS_H_
#define LUZARIX_BROWSER_HOOKS_FONTS_PROCESS_FONTS_H_

#include <string>
#include <vector>

namespace luzarix::hooks {

class FontFilter;

// The fonts of each renderer process (row 12). A renderer process serves one
// browser context, so its fonts are its context's: the browser component
// sets them when the process is about to launch, before it can ask for a
// font; the font services ask with the process id on any thread.

// |families| (the model's list, which lives as long as the host) or nullptr
// for the host's own fonts.
void SetProcessFonts(int process_id, const std::vector<std::string>* families);

// nullptr: the process sees the host's fonts. Filters live as long as the
// host.
const FontFilter* FontFilterOfProcess(int process_id);

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_FONTS_PROCESS_FONTS_H_
