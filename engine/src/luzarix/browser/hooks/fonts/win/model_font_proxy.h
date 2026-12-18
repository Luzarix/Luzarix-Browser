// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_HOOKS_FONTS_WIN_MODEL_FONT_PROXY_H_
#define LUZARIX_BROWSER_HOOKS_FONTS_WIN_MODEL_FONT_PROXY_H_

#include "base/functional/callback.h"
#include "mojo/public/cpp/bindings/pending_receiver.h"
#include "third_party/blink/public/mojom/dwrite_font_proxy/dwrite_font_proxy.mojom.h"

namespace luzarix::hooks {

using FontProxyBinder = base::RepeatingCallback<void(
    mojo::PendingReceiver<blink::mojom::DWriteFontProxy>)>;

// The DirectWrite font proxy of a renderer process (row 12). Since Chromium
// 159 a Windows renderer uses it only for CSS local() (MatchUniqueFont); the
// proxy of a process with a model's font list finds only the faces of the
// model's device, by name or for a character. |chrome| binds Chrome's own
// proxy, which answers everything else.
FontProxyBinder ModelFontProxyBinder(int process_id, FontProxyBinder chrome);

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_FONTS_WIN_MODEL_FONT_PROXY_H_
