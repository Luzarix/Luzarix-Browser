// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_PAGE_CALL_H_
#define LUZARIX_BROWSER_CONTROL_PAGE_CALL_H_

#include "base/memory/raw_ptr.h"
#include "base/memory/raw_ref.h"
#include "base/values.h"
#include "luzarix/browser/control/context_registry.h"

namespace content {
class WebContents;
}

namespace luzarix::control {

// One page-level call of `lbc/1`: the context and the page its params name.
struct PageCall {
  raw_ref<ContextRegistry> registry;
  raw_ref<OpenContext> ctx;
  raw_ptr<content::WebContents> page;
  raw_ref<const base::DictValue> params;
  RpcReplyCallback reply;
  RpcErrorCallback fail;
};

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_PAGE_CALL_H_
