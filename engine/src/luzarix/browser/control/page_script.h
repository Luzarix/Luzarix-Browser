// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_PAGE_SCRIPT_H_
#define LUZARIX_BROWSER_CONTROL_PAGE_SCRIPT_H_

#include <string>

#include "base/functional/callback.h"
#include "base/time/time.h"
#include "base/values.h"

namespace content {
class WebContents;
}

namespace luzarix::control {

// Evaluates |expression| in |contents|'s primary main frame, optionally waiting
// for a returned promise, and passes `{value, type, exception?}` to |done|: as
// soon as the renderer has it, after |timeout| at the latest. When
// |isolated_world| is true, nothing touches the page's own JavaScript world.
void EvaluateInPage(content::WebContents* contents,
                    const std::string& expression,
                    bool isolated_world,
                    bool await_promise,
                    base::TimeDelta timeout,
                    base::OnceCallback<void(base::DictValue)> done);

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_PAGE_SCRIPT_H_
