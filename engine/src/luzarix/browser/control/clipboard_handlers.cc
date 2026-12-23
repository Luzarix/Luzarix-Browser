// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/clipboard_handlers.h"

#include <optional>
#include <string>
#include <utility>

#include "base/functional/bind.h"
#include "base/strings/utf_string_conversions.h"
#include "components/headless/clipboard/headless_clipboard.h"
#include "luzarix/browser/window/window_mode.h"
#include "ui/base/clipboard/clipboard.h"
#include "ui/base/clipboard/clipboard_buffer.h"
#include "ui/base/clipboard/scoped_clipboard_writer.h"
#include "url/gurl.h"

namespace luzarix::control {

namespace {

constexpr std::string_view kGet = "clipboard.get";
constexpr std::string_view kSet = "clipboard.set";

void SetIfAny(base::DictValue& out,
              std::string_view key,
              const std::u16string& value) {
  if (!value.empty()) {
    out.Set(key, base::UTF16ToUTF8(value));
  }
}

void OnHtml(base::DictValue out,
            RpcReplyCallback reply,
            std::u16string markup,
            GURL source,
            uint32_t fragment_start,
            uint32_t fragment_end) {
  // The copied part; the platform may wrap it in a whole document.
  if (fragment_start <= fragment_end && fragment_end <= markup.size()) {
    markup = markup.substr(fragment_start, fragment_end - fragment_start);
  }
  SetIfAny(out, "html", markup);
  std::move(reply).Run(std::move(out));
}

void OnText(RpcReplyCallback reply, std::u16string text) {
  base::DictValue out;
  SetIfAny(out, "text", text);
  ui::Clipboard::GetForCurrentThread()->ReadHTML(
      ui::ClipboardBuffer::kCopyPaste, std::nullopt,
      base::BindOnce(&OnHtml, std::move(out), std::move(reply)));
}

void Set(const base::DictValue& params, RpcReplyCallback reply) {
  // The writer replaces the content when it goes out of scope; empty content
  // clears the clipboard.
  const base::DictValue* content = params.FindDict("content");
  const std::string* text = content ? content->FindString("text") : nullptr;
  const std::string* html = content ? content->FindString("html") : nullptr;
  if (!text && !html) {
    ui::Clipboard::GetForCurrentThread()->Clear(
        ui::ClipboardBuffer::kCopyPaste);
  } else {
    ui::ScopedClipboardWriter writer(ui::ClipboardBuffer::kCopyPaste);
    if (text) {
      writer.WriteText(base::UTF8ToUTF16(*text));
    }
    if (html) {
      writer.WriteHTML(base::UTF8ToUTF16(*html), std::string());
    }
  }
  std::move(reply).Run(base::DictValue());
}

}  // namespace

void SetUpHostClipboard() {
  if (window::IsOffscreen()) {
    headless::SetHeadlessClipboardForCurrentThread();
  }
}

bool IsClipboardMethod(std::string_view method) {
  return method == kGet || method == kSet;
}

void DispatchClipboardMethod(ContextRegistry& registry,
                             std::string_view method,
                             const base::DictValue& params,
                             RpcReplyCallback reply,
                             RpcErrorCallback fail) {
  const std::string* profile = params.FindString("profile");
  if (!profile || !registry.Find(*profile)) {
    std::move(fail).Run("not_found", "unknown context");
    return;
  }
  if (method == kSet) {
    Set(params, std::move(reply));
    return;
  }
  ui::Clipboard::GetForCurrentThread()->ReadText(
      ui::ClipboardBuffer::kCopyPaste, std::nullopt,
      base::BindOnce(&OnText, std::move(reply)));
}

}  // namespace luzarix::control
