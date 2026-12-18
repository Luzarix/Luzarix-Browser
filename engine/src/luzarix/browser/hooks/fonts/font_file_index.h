// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_HOOKS_FONTS_FONT_FILE_INDEX_H_
#define LUZARIX_BROWSER_HOOKS_FONTS_FONT_FILE_INDEX_H_

#include <map>
#include <string>
#include <vector>

namespace luzarix::hooks {

// The host's installed font files and the names of their faces, as the
// system font manager knows them. Paths and names are folded
// (core::FoldFontName; paths ASCII-lowercased).
struct FontFileIndex {
  FontFileIndex();
  FontFileIndex(FontFileIndex&&);
  FontFileIndex& operator=(FontFileIndex&&);
  ~FontFileIndex();

  // Each file: the family, typographic family and Win32 family names of its
  // faces, in every locale.
  std::map<std::string, std::vector<std::string>> names_by_file;
  // PostScript and full names of each face (what local() and
  // queryLocalFonts() name a face by): the file the face is in.
  std::map<std::string, std::string> file_by_unique_name;
};

// Built once, on the first call, from the system font collection (blocking:
// call on a thread that may block). Empty where the platform has no index:
// the fonts then stay the host's.
const FontFileIndex& HostFontFiles();

// A font file path as the index keys it.
std::string FoldFontPath(const std::string& utf8_path);

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_FONTS_FONT_FILE_INDEX_H_
