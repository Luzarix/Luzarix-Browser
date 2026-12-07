// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_TRACER_TEXT_H_
#define LUZARIX_CORE_TRACER_TEXT_H_

#include <cstddef>
#include <string>
#include <string_view>

namespace luzarix::core {

// |text| (UTF-8) with every run of whitespace turned into one space, trimmed,
// cut at |max_chars| characters (code points).
std::string CollapseWhitespace(std::string_view text, size_t max_chars);

// Whether an attribute is reported in lbt/1: id, name, type, href, src, alt,
// placeholder, title, for, role, data-testid and every aria-* attribute.
bool IsReportedAttribute(std::string_view name);

// |value| as a quoted CSS string ("a\"b").
std::string CssString(std::string_view value);

// |value| as a CSS identifier (#|value| selects an id).
std::string CssIdentifier(std::string_view value);

// |value| as an XPath string literal: quoted with " or ', or concat(...).
std::string XPathLiteral(std::string_view value);

}  // namespace luzarix::core

#endif  // LUZARIX_CORE_TRACER_TEXT_H_
