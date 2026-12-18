// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/hooks/fonts/process_fonts.h"

#include <map>
#include <memory>

#include "base/functional/bind.h"
#include "base/no_destructor.h"
#include "base/synchronization/lock.h"
#include "base/task/thread_pool.h"
#include "luzarix/browser/hooks/fonts/font_file_index.h"
#include "luzarix/browser/hooks/fonts/font_filter.h"

namespace luzarix::hooks {

namespace {

struct ProcessFontTable {
  base::Lock lock;
  // One filter per model list, kept for the host's lifetime.
  std::map<const std::vector<std::string>*, std::unique_ptr<FontFilter>>
      filters;
  std::map<int, const FontFilter*> by_process;
};

ProcessFontTable& Table() {
  static base::NoDestructor<ProcessFontTable> table;
  return *table;
}

}  // namespace

void SetProcessFonts(int process_id, const std::vector<std::string>* families) {
  ProcessFontTable& table = Table();
  base::AutoLock guard(table.lock);
  if (!families || families->empty()) {
    table.by_process.erase(process_id);
    return;
  }
  std::unique_ptr<FontFilter>& filter = table.filters[families];
  if (!filter) {
    filter = std::make_unique<FontFilter>(*families);
    // The host's font index is built once, ahead of the first font a
    // renderer asks for.
    base::ThreadPool::PostTask(
        FROM_HERE, {base::MayBlock(), base::TaskPriority::USER_VISIBLE},
        base::BindOnce([] { HostFontFiles(); }));
  }
  table.by_process[process_id] = filter.get();
}

const FontFilter* FontFilterOfProcess(int process_id) {
  ProcessFontTable& table = Table();
  base::AutoLock guard(table.lock);
  const auto found = table.by_process.find(process_id);
  return found == table.by_process.end() ? nullptr : found->second;
}

}  // namespace luzarix::hooks
