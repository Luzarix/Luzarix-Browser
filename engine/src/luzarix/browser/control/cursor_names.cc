// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/cursor_names.h"

#include "base/containers/fixed_flat_map.h"

namespace luzarix::control {

namespace {

using ui::mojom::CursorType;

// Blink shows `all-scroll` of a style as `move`; the panning cursors are those
// of the middle button's scrolling.
constexpr auto kNames = base::MakeFixedFlatMap<CursorType, std::string_view>({
    {CursorType::kCross, "crosshair"},
    {CursorType::kHand, "pointer"},
    {CursorType::kIBeam, "text"},
    {CursorType::kWait, "wait"},
    {CursorType::kHelp, "help"},
    {CursorType::kEastResize, "e-resize"},
    {CursorType::kNorthResize, "n-resize"},
    {CursorType::kNorthEastResize, "ne-resize"},
    {CursorType::kNorthWestResize, "nw-resize"},
    {CursorType::kSouthResize, "s-resize"},
    {CursorType::kSouthEastResize, "se-resize"},
    {CursorType::kSouthWestResize, "sw-resize"},
    {CursorType::kWestResize, "w-resize"},
    {CursorType::kNorthSouthResize, "ns-resize"},
    {CursorType::kEastWestResize, "ew-resize"},
    {CursorType::kNorthEastSouthWestResize, "nesw-resize"},
    {CursorType::kNorthWestSouthEastResize, "nwse-resize"},
    {CursorType::kColumnResize, "col-resize"},
    {CursorType::kRowResize, "row-resize"},
    {CursorType::kMiddlePanning, "all-scroll"},
    {CursorType::kEastPanning, "all-scroll"},
    {CursorType::kNorthPanning, "all-scroll"},
    {CursorType::kNorthEastPanning, "all-scroll"},
    {CursorType::kNorthWestPanning, "all-scroll"},
    {CursorType::kSouthPanning, "all-scroll"},
    {CursorType::kSouthEastPanning, "all-scroll"},
    {CursorType::kSouthWestPanning, "all-scroll"},
    {CursorType::kWestPanning, "all-scroll"},
    {CursorType::kMiddlePanningVertical, "all-scroll"},
    {CursorType::kMiddlePanningHorizontal, "all-scroll"},
    {CursorType::kMove, "move"},
    {CursorType::kVerticalText, "vertical-text"},
    {CursorType::kCell, "cell"},
    {CursorType::kContextMenu, "context-menu"},
    {CursorType::kAlias, "alias"},
    {CursorType::kProgress, "progress"},
    {CursorType::kNoDrop, "no-drop"},
    {CursorType::kCopy, "copy"},
    {CursorType::kNone, "none"},
    {CursorType::kNotAllowed, "not-allowed"},
    {CursorType::kZoomIn, "zoom-in"},
    {CursorType::kZoomOut, "zoom-out"},
    {CursorType::kGrab, "grab"},
    {CursorType::kGrabbing, "grabbing"},
    {CursorType::kCustom, "url"},
});

}  // namespace

std::string_view CursorName(CursorType type) {
  const auto found = kNames.find(type);
  return found == kNames.end() ? "default" : found->second;
}

}  // namespace luzarix::control
