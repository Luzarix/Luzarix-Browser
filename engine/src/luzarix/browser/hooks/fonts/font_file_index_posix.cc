// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "base/no_destructor.h"
#include "luzarix/browser/hooks/fonts/font_file_index.h"

namespace luzarix::hooks {

// No index until the macOS port: every font stays the host's.
const FontFileIndex& HostFontFiles() {
  static const base::NoDestructor<FontFileIndex> index;
  return *index;
}

}  // namespace luzarix::hooks
