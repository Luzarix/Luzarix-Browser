// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include <dwrite.h>
#include <dwrite_3.h>
#include <wrl/client.h>

#include <algorithm>
#include <array>
#include <string>
#include <vector>

#include "base/no_destructor.h"
#include "base/strings/utf_string_conversions.h"
#include "luzarix/browser/hooks/fonts/font_file_index.h"
#include "luzarix/core/fonts/font_names.h"
#include "ui/gfx/win/direct_write.h"

namespace luzarix::hooks {

namespace {

using Microsoft::WRL::ComPtr;

// The names a file's faces are matched by: the family DirectWrite groups
// them in, the typographic family (name ID 16) and the Win32 family (ID 1).
constexpr std::array<DWRITE_FONT_PROPERTY_ID, 3> kFamilyProperties = {
    DWRITE_FONT_PROPERTY_ID_WEIGHT_STRETCH_STYLE_FAMILY_NAME,
    DWRITE_FONT_PROPERTY_ID_TYPOGRAPHIC_FAMILY_NAME,
    DWRITE_FONT_PROPERTY_ID_WIN32_FAMILY_NAME};

// The names local() and queryLocalFonts() find a face by.
constexpr std::array<DWRITE_FONT_PROPERTY_ID, 2> kUniqueProperties = {
    DWRITE_FONT_PROPERTY_ID_POSTSCRIPT_NAME, DWRITE_FONT_PROPERTY_ID_FULL_NAME};

// Every locale's string of |property| of the font at |index|, folded.
void AppendProperty(IDWriteFontSet* set,
                    UINT32 index,
                    DWRITE_FONT_PROPERTY_ID property,
                    std::vector<std::string>& out) {
  BOOL exists = FALSE;
  ComPtr<IDWriteLocalizedStrings> strings;
  if (FAILED(set->GetPropertyValues(index, property, &exists, &strings)) ||
      !exists || !strings) {
    return;
  }
  std::wstring text;
  for (UINT32 i = 0; i < strings->GetCount(); ++i) {
    UINT32 length = 0;
    if (FAILED(strings->GetStringLength(i, &length))) {
      continue;
    }
    text.assign(length + 1, L'\0');
    if (FAILED(strings->GetString(i, text.data(), length + 1))) {
      continue;
    }
    text.resize(length);
    out.push_back(core::FoldFontName(base::WideToUTF8(text)));
  }
}

// The folded path of a font in a local file; empty for other loaders (fonts
// Windows downloads on demand).
std::string LocalPath(IDWriteFontFaceReference* face) {
  ComPtr<IDWriteFontFile> file;
  ComPtr<IDWriteFontFileLoader> loader;
  ComPtr<IDWriteLocalFontFileLoader> local;
  const void* key = nullptr;
  UINT32 key_size = 0;
  if (FAILED(face->GetFontFile(&file)) || FAILED(file->GetLoader(&loader)) ||
      FAILED(loader.As(&local)) ||
      FAILED(file->GetReferenceKey(&key, &key_size))) {
    return std::string();
  }
  UINT32 length = 0;
  if (FAILED(local->GetFilePathLengthFromKey(key, key_size, &length))) {
    return std::string();
  }
  std::wstring path(length + 1, L'\0');
  if (FAILED(local->GetFilePathFromKey(key, key_size, path.data(),
                                       length + 1))) {
    return std::string();
  }
  path.resize(length);
  return FoldFontPath(base::WideToUTF8(path));
}

void IndexFont(IDWriteFontSet* set, UINT32 index, FontFileIndex& out) {
  ComPtr<IDWriteFontFaceReference> face;
  if (FAILED(set->GetFontFaceReference(index, &face))) {
    return;
  }
  const std::string path = LocalPath(face.Get());
  if (path.empty()) {
    return;
  }
  std::vector<std::string>& names = out.names_by_file[path];
  for (const DWRITE_FONT_PROPERTY_ID property : kFamilyProperties) {
    AppendProperty(set, index, property, names);
  }
  std::vector<std::string> unique_names;
  for (const DWRITE_FONT_PROPERTY_ID property : kUniqueProperties) {
    AppendProperty(set, index, property, unique_names);
  }
  for (const std::string& name : unique_names) {
    out.file_by_unique_name.emplace(name, path);
  }
}

FontFileIndex BuildIndex() {
  FontFileIndex index;
  ComPtr<IDWriteFactory> factory;
  gfx::win::CreateDWriteFactory(&factory);
  ComPtr<IDWriteFactory3> factory3;
  ComPtr<IDWriteFontSet> set;
  if (!factory || FAILED(factory.As(&factory3)) ||
      FAILED(factory3->GetSystemFontSet(&set))) {
    return index;
  }
  const UINT32 count = set->GetFontCount();
  for (UINT32 i = 0; i < count; ++i) {
    IndexFont(set.Get(), i, index);
  }
  for (auto& [path, names] : index.names_by_file) {
    std::sort(names.begin(), names.end());
    names.erase(std::unique(names.begin(), names.end()), names.end());
  }
  return index;
}

}  // namespace

const FontFileIndex& HostFontFiles() {
  static const base::NoDestructor<FontFileIndex> index(BuildIndex());
  return *index;
}

}  // namespace luzarix::hooks
