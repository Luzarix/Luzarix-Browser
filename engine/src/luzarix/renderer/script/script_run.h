// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_RENDERER_SCRIPT_SCRIPT_RUN_H_
#define LUZARIX_RENDERER_SCRIPT_SCRIPT_RUN_H_

#include <string>

#include "base/functional/callback.h"
#include "luzarix/common/mojom/page_script.mojom.h"
#include "v8/include/v8-forward.h"

namespace luzarix::renderer {

using ScriptDone = base::OnceCallback<void(mojom::ScriptOutcomePtr)>;

// Runs |expression| in |context| and passes what became of it to |done|: as
// soon as it has run, or, for a promise with |await_promise|, as soon as the
// promise has settled or no longer can.
//
// The page is not involved: the script does not go through `eval`, which a
// page's policy may forbid (and report) and a page may replace; what it throws
// is no error event; it leaves nothing behind but what it does itself.
void RunScript(v8::Isolate* isolate,
               v8::Local<v8::Context> context,
               const std::string& expression,
               bool await_promise,
               ScriptDone done);

}  // namespace luzarix::renderer

#endif  // LUZARIX_RENDERER_SCRIPT_SCRIPT_RUN_H_
