// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_INPUT_IME_INPUT_H_
#define LUZARIX_BROWSER_INPUT_IME_INPUT_H_

#include <optional>
#include <string>

#include "luzarix/browser/input/key_mapping.h"

namespace content {
class RenderWidgetHostView;
}

namespace ui {
class InputMethod;
}

namespace luzarix::input {

// What an input method makes of a key press.
struct ImeStep {
  // Text the press commits, in place of the composition.
  std::optional<std::u16string> commit;
  // The composition after the press.
  std::optional<std::u16string> composition;
  // The page gets the key itself too.
  bool passes = false;
};

// The input method's part of a key, as ui::TSFTextStore plays it: a key
// pressed or released while the page has a composition, or taken by the method
// (|ime|), first comes to the page as "Process"; then the text changes.
void ProcessKeyDown(ui::InputMethod* input_method,
                    const MappedKey& key,
                    int flags,
                    const ImeStep* ime);
void ProcessKeyUp(ui::InputMethod* input_method,
                  const MappedKey& key,
                  int flags);

// The composition shown while typing, then the committed text, without a key.
void ComposeText(content::RenderWidgetHostView* view,
                 const std::u16string& text);
void CommitText(content::RenderWidgetHostView* view,
                const std::u16string& text);

}  // namespace luzarix::input

#endif  // LUZARIX_BROWSER_INPUT_IME_INPUT_H_
