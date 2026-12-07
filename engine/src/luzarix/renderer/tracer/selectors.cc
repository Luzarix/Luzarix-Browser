// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/renderer/tracer/selectors.h"

#include <algorithm>
#include <array>
#include <string>
#include <utility>

#include "base/strings/string_number_conversions.h"
#include "base/strings/string_util.h"
#include "luzarix/core/tracer/text.h"
#include "third_party/blink/public/platform/web_string.h"
#include "third_party/blink/public/web/web_node.h"

namespace luzarix::renderer {

namespace {

constexpr std::array<const char*, 3> kStableAttributes = {
    "data-testid", "name", "aria-label"};

std::string Tag(const blink::WebElement& element) {
  return base::ToLowerASCII(element.TagName().Utf8());
}

// The document or the shadow root |node| lives in.
blink::WebNode TreeRoot(blink::WebNode node) {
  for (blink::WebNode parent = node.ParentNode(); !parent.IsNull();
       parent = node.ParentNode()) {
    node = parent;
  }
  return node;
}

bool MatchesOnly(const blink::WebNode& scope,
                 const std::string& css,
                 const blink::WebElement& element) {
  const std::vector<blink::WebElement> found =
      scope.QuerySelectorAll(blink::WebString::FromUtf8(css));
  return found.size() == 1 && found[0] == element;
}

// The 1-based place of |element| among its parent's children of its tag, and
// how many children have that tag.
std::pair<int, int> SameTagPlace(const blink::WebElement& element) {
  const blink::WebString tag = element.TagName();
  int place = 0;
  int count = 0;
  for (blink::WebNode child = element.ParentNode().FirstChild();
       !child.IsNull(); child = child.NextSibling()) {
    if (!child.IsElementNode() ||
        child.To<blink::WebElement>().TagName() != tag) {
      continue;
    }
    ++count;
    if (child == element) {
      place = count;
    }
  }
  return {place, count};
}

void Add(std::vector<mojom::NodeSelectorPtr>& out,
         bool xpath,
         std::string value) {
  out.push_back(mojom::NodeSelector::New(xpath, std::move(value), true));
}

// The position path from the tree's root: unique by construction.
void AddPositional(const blink::WebElement& element,
                   std::vector<mojom::NodeSelectorPtr>& out) {
  std::vector<std::string> css;
  std::vector<std::string> xpath;
  for (blink::WebNode node = element; node.IsElementNode();
       node = node.ParentNode()) {
    const blink::WebElement current = node.To<blink::WebElement>();
    const auto [place, count] = SameTagPlace(current);
    const std::string tag = Tag(current);
    const std::string index = base::NumberToString(place);
    css.push_back(count > 1 ? tag + ":nth-of-type(" + index + ")" : tag);
    xpath.push_back(count > 1 ? tag + "[" + index + "]" : tag);
  }
  std::reverse(css.begin(), css.end());
  std::reverse(xpath.begin(), xpath.end());
  Add(out, false, base::JoinString(css, " > "));
  Add(out, true, "/" + base::JoinString(xpath, "/"));
}

}  // namespace

std::vector<mojom::NodeSelectorPtr> SelectorsOf(
    const blink::WebElement& element) {
  std::vector<mojom::NodeSelectorPtr> out;
  const blink::WebNode scope = TreeRoot(element);
  // XPath does not reach into shadow trees: attribute paths only in documents.
  const bool in_document = scope.IsDocumentNode();
  const std::string tag = Tag(element);
  const std::string id = element.GetIdAttribute().Utf8();
  if (!id.empty() && MatchesOnly(scope, "#" + core::CssIdentifier(id), element)) {
    Add(out, false, "#" + core::CssIdentifier(id));
    if (in_document) {
      Add(out, true, "//*[@id=" + core::XPathLiteral(id) + "]");
    }
  }
  for (const char* attribute : kStableAttributes) {
    const std::string value =
        element.GetAttribute(blink::WebString::FromAscii(attribute)).Utf8();
    const std::string css =
        tag + "[" + attribute + "=" + core::CssString(value) + "]";
    if (value.empty() || !MatchesOnly(scope, css, element)) {
      continue;
    }
    Add(out, false, css);
    if (in_document) {
      Add(out, true, "//" + tag + "[@" + attribute + "=" +
                         core::XPathLiteral(value) + "]");
    }
  }
  AddPositional(element, out);
  return out;
}

}  // namespace luzarix::renderer
