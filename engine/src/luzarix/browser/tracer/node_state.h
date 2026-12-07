// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_TRACER_NODE_STATE_H_
#define LUZARIX_BROWSER_TRACER_NODE_STATE_H_

#include <string>

#include "base/values.h"
#include "luzarix/browser/tracer/content_tree.h"
#include "luzarix/common/mojom/tracer.mojom.h"

namespace luzarix::tracer {

// An attribute the frame helper reported; empty when absent.
std::string DetailAttribute(const mojom::NodeDetails* details,
                            const std::string& name);

// "input_password", "select_one", ... of a form control; empty otherwise.
std::string ControlType(const optimization_guide::proto::ContentAttributes& attributes);

// The lbt/1 state of a node (value, checked, disabled, focused, ...).
base::DictValue NodeState(const TreeNode& node,
                          const mojom::NodeDetails* details,
                          bool focused);

// The actions a node accepts (click, type, select, ...).
base::ListValue NodeActions(
    const optimization_guide::proto::ContentAttributes& attributes,
    const std::string& role);

}  // namespace luzarix::tracer

#endif  // LUZARIX_BROWSER_TRACER_NODE_STATE_H_
