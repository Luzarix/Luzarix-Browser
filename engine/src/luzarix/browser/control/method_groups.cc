// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/method_groups.h"

#include <algorithm>
#include <iterator>

#include "luzarix/browser/control/cdp_connections.h"
#include "luzarix/browser/control/clipboard_handlers.h"
#include "luzarix/browser/control/data_handlers.h"
#include "luzarix/browser/control/dialog_handlers.h"
#include "luzarix/browser/control/download_handlers.h"
#include "luzarix/browser/control/element_handlers.h"
#include "luzarix/browser/control/extension_handlers.h"
#include "luzarix/browser/control/frames_handlers.h"
#include "luzarix/browser/control/input_handlers.h"
#include "luzarix/browser/control/network_log.h"
#include "luzarix/browser/control/network_rules.h"
#include "luzarix/browser/control/page_handlers.h"
#include "luzarix/browser/control/permission_handlers.h"
#include "luzarix/browser/control/tracer_handlers.h"

namespace luzarix::control {

namespace {

constexpr MethodGroup kGroups[] = {
    {&IsInputMethod, &DispatchInputMethod},
    {&IsClipboardMethod, &DispatchClipboardMethod},
    {&IsDataMethod, &DispatchDataMethod},
    {&IsDialogMethod, &DispatchDialogMethod},
    {&IsDownloadMethod, &DispatchDownloadMethod},
    {&IsPermissionMethod, &DispatchPermissionMethod},
    {&IsNetworkLogMethod, &DispatchNetworkLogMethod},
    {&IsNetworkRulesMethod, &DispatchNetworkRulesMethod},
    {&IsExtensionMethod, &DispatchExtensionMethod},
    {&IsFramesMethod, &DispatchFramesMethod},
    {&IsElementMethod, &DispatchElementMethod},
    {&IsTracerMethod, &DispatchTracerMethod},
    {&IsPageMethod, &DispatchPageMethod},
    {&IsCdpMethod, &DispatchCdpMethod},
};

}  // namespace

const MethodGroup* GroupOf(std::string_view method) {
  const auto* group = std::ranges::find_if(
      kGroups, [&method](const MethodGroup& g) { return g.serves(method); });
  return group == std::end(kGroups) ? nullptr : group;
}

}  // namespace luzarix::control
