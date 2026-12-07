// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/core/tracer/text.h"

#include <array>

namespace luzarix::core {

namespace {

constexpr std::array<std::string_view, 11> kReported = {
    "id",    "name", "type", "href", "src",        "alt",
    "placeholder", "title", "for", "role", "data-testid"};

bool IsSpace(unsigned char c) {
  return c == ' ' || c == '\t' || c == '\n' || c == '\r' || c == '\f';
}

bool IsIdentifierChar(unsigned char c) {
  return (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') ||
         (c >= '0' && c <= '9') || c == '_' || c == '-' || c >= 0x80;
}

}  // namespace

std::string CollapseWhitespace(std::string_view text, size_t max_chars) {
  std::string out;
  size_t chars = 0;
  bool pending_space = false;
  for (size_t i = 0; i < text.size(); ++i) {
    const unsigned char c = static_cast<unsigned char>(text[i]);
    // U+00A0 (no-break space) counts as whitespace too.
    const bool nbsp = c == 0xC2 && i + 1 < text.size() &&
                      static_cast<unsigned char>(text[i + 1]) == 0xA0;
    if (IsSpace(c) || nbsp) {
      pending_space = !out.empty();
      i += nbsp ? 1 : 0;
      continue;
    }
    const bool starts_char = (c & 0xC0) != 0x80;
    if (starts_char && pending_space) {
      if (chars == max_chars) {
        break;
      }
      out.push_back(' ');
      ++chars;
      pending_space = false;
    }
    if (starts_char && chars == max_chars) {
      break;
    }
    out.push_back(static_cast<char>(c));
    chars += starts_char ? 1 : 0;
  }
  return out;
}

bool IsReportedAttribute(std::string_view name) {
  if (name.starts_with("aria-")) {
    return true;
  }
  for (std::string_view reported : kReported) {
    if (reported == name) {
      return true;
    }
  }
  return false;
}

std::string CssString(std::string_view value) {
  std::string out = "\"";
  for (char c : value) {
    if (c == '"' || c == '\\') {
      out.push_back('\\');
      out.push_back(c);
    } else if (c == '\n') {
      out += "\\a ";
    } else {
      out.push_back(c);
    }
  }
  out.push_back('"');
  return out;
}

std::string CssIdentifier(std::string_view value) {
  std::string out;
  for (size_t i = 0; i < value.size(); ++i) {
    const unsigned char c = static_cast<unsigned char>(value[i]);
    if (i == 0 && c >= '0' && c <= '9') {
      out += "\\3";
      out.push_back(static_cast<char>(c));
      out.push_back(' ');
    } else if (IsIdentifierChar(c)) {
      out.push_back(static_cast<char>(c));
    } else {
      out.push_back('\\');
      out.push_back(static_cast<char>(c));
    }
  }
  return out;
}

std::string XPathLiteral(std::string_view value) {
  if (value.find('"') == std::string_view::npos) {
    return "\"" + std::string(value) + "\"";
  }
  if (value.find('\'') == std::string_view::npos) {
    return "'" + std::string(value) + "'";
  }
  std::string out = "concat(";
  size_t start = 0;
  while (true) {
    const size_t quote = value.find('"', start);
    out += "\"" + std::string(value.substr(start, quote - start)) + "\"";
    if (quote == std::string_view::npos) {
      break;
    }
    out += ", '\"', ";
    start = quote + 1;
  }
  return out + ")";
}

}  // namespace luzarix::core
