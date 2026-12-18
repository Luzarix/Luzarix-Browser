// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/hooks/fonts/local_fonts.h"

#include <utility>

#include "base/functional/bind.h"
#include "base/memory/read_only_shared_memory_region.h"
#include "base/task/thread_pool.h"
#include "luzarix/browser/hooks/fonts/font_filter.h"
#include "luzarix/browser/hooks/fonts/process_fonts.h"
#include "third_party/blink/public/common/font_access/font_enumeration_table.pb.h"

namespace luzarix::hooks {

namespace {

using blink::mojom::FontEnumerationStatus;

// Chrome's table without the faces of hidden files; invalid on failure.
base::ReadOnlySharedMemoryRegion KeepInstalled(
    const FontFilter* filter,
    base::ReadOnlySharedMemoryRegion region) {
  const base::ReadOnlySharedMemoryMapping mapping = region.Map();
  blink::FontEnumerationTable table;
  if (!mapping.IsValid() ||
      !table.ParseFromArray(mapping.data(), static_cast<int>(mapping.size()))) {
    return base::ReadOnlySharedMemoryRegion();
  }
  blink::FontEnumerationTable kept;
  for (const blink::FontEnumerationTable_FontData& font : table.fonts()) {
    if (filter->AllowsUniqueFont(font.postscript_name())) {
      *kept.add_fonts() = font;
    }
  }
  base::MappedReadOnlyRegion out =
      base::ReadOnlySharedMemoryRegion::Create(kept.ByteSizeLong());
  if (!out.IsValid() ||
      !kept.SerializeToArray(out.mapping.data(),
                             static_cast<int>(out.mapping.size()))) {
    return base::ReadOnlySharedMemoryRegion();
  }
  return std::move(out.region);
}

void Answer(LocalFontsCallback callback,
            base::ReadOnlySharedMemoryRegion region) {
  const FontEnumerationStatus status = region.IsValid()
                                           ? FontEnumerationStatus::kOk
                                           : FontEnumerationStatus::kUnexpectedError;
  std::move(callback).Run(status, std::move(region));
}

void FilterThenAnswer(const FontFilter* filter,
                      LocalFontsCallback callback,
                      FontEnumerationStatus status,
                      base::ReadOnlySharedMemoryRegion region) {
  if (status != FontEnumerationStatus::kOk || !region.IsValid()) {
    std::move(callback).Run(status, std::move(region));
    return;
  }
  // The first look-up builds the host's font index: off the UI thread.
  base::ThreadPool::PostTaskAndReplyWithResult(
      FROM_HERE, {base::MayBlock(), base::TaskPriority::USER_VISIBLE},
      base::BindOnce(&KeepInstalled, base::Unretained(filter),
                     std::move(region)),
      base::BindOnce(&Answer, std::move(callback)));
}

}  // namespace

LocalFontsCallback ModelLocalFonts(int process_id,
                                   LocalFontsCallback callback) {
  const FontFilter* filter = FontFilterOfProcess(process_id);
  if (!filter) {
    return callback;
  }
  return base::BindOnce(&FilterThenAnswer, base::Unretained(filter),
                        std::move(callback));
}

}  // namespace luzarix::hooks
