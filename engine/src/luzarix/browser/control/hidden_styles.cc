// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/hidden_styles.h"

#include <utility>

#include "base/functional/callback_helpers.h"
#include "content/public/browser/render_frame_host.h"
#include "content/public/browser/web_contents.h"
#include "mojo/public/cpp/bindings/associated_remote.h"
#include "third_party/blink/public/common/associated_interfaces/associated_interface_provider.h"

namespace luzarix::control {

namespace {

constexpr char kReadSize[] = "document.documentElement?.offsetWidth";

}  // namespace

HiddenStyles::HiddenStyles() = default;

HiddenStyles::~HiddenStyles() = default;

void HiddenStyles::Update(content::WebContents& page) {
  frames_.Clear();
  page.GetPrimaryMainFrame()->ForEachRenderFrameHost(
      [this](content::RenderFrameHost* frame) {
        if (!frame->IsRenderFrameLive()) {
          return;
        }
        mojo::AssociatedRemote<mojom::PageScript> script;
        frame->GetRemoteAssociatedInterfaces()->GetInterface(&script);
        script->Evaluate(kReadSize, mojom::ScriptWorld::kIsolated,
                         /*await_promise=*/false, base::DoNothing());
        frames_.Add(std::move(script));
      });
}

}  // namespace luzarix::control
