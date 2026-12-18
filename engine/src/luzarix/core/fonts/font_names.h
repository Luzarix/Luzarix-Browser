// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_FONTS_FONT_NAMES_H_
#define LUZARIX_CORE_FONTS_FONT_NAMES_H_

#include <string>
#include <string_view>
#include <vector>

namespace luzarix::core {

// A font name as fonts are matched: ASCII letters lowercased, surrounding
// spaces removed ("  Segoe UI " -> "segoe ui"). Other characters stay as they
// are, so localized names compare exactly.
std::string FoldFontName(std::string_view name);

// Whether |name| is one of the families Blink asks for by name as its last
// resort on Windows (Chromium's kLastResortFontNames): a page whose fonts all
// fail still renders with one of these, so they are never hidden.
bool IsLastResortFamily(std::string_view name);

// The font families of a device model (row 12): the model's font set and the
// user's own fonts. Decides font by font file, because the families of a
// catalogue set are the names of their files: a file is installed on the
// model's device when one of the names of its faces is listed. That covers
// the families a file brings along (Yu Gothic UI in the file of Yu Gothic,
// MS PGothic in the file of MS Gothic, Segoe UI Semibold whose typographic
// family is Segoe UI) and nothing of other files (Arial Narrow is not Arial).
class FontNameSet {
 public:
  explicit FontNameSet(const std::vector<std::string>& families);
  FontNameSet(const FontNameSet&);
  FontNameSet& operator=(const FontNameSet&);
  ~FontNameSet();

  bool empty() const { return folded_.empty(); }

  // Whether |family| is listed, in any case.
  bool Contains(std::string_view family) const;

  // Whether a font file whose faces carry |names| (family, typographic
  // family and Win32 family names, any locale) is installed on the model's
  // device: one of them listed, or a last-resort family.
  bool AllowsFile(const std::vector<std::string>& names) const;

 private:
  // Folded, sorted, without duplicates.
  std::vector<std::string> folded_;
};

}  // namespace luzarix::core

#endif  // LUZARIX_CORE_FONTS_FONT_NAMES_H_
