"""The anchored edits of `30-network/request-rules.patch`: the rules of `network.rules.set` (block a request, change its
headers). Chrome has a service that adds an administrator's headers to every request that goes to the network
(`//components/enterprise/network_header_injection`); it keeps the context's rules too and asks them first. Without
rules nothing is put between a page and the network."""

PATCH = "luzarix/30-network/request-rules.patch"

CORE = "components/enterprise/network_header_injection/core"

EDITS = {
    "components/enterprise/DEPS": [
        ('  "+google_apis/gaia",\n', '  "+google_apis/gaia",\n  "+luzarix/browser/hooks",\n'),
    ],
    f"{CORE}/BUILD.gn": [
        ('    "//components/keyed_service/core",\n    "//components/prefs",\n    "//components/url_matcher",\n    "//net",\n'
         '    "//url",\n  ]\n}\n\nsource_set("unit_tests") {\n',
         '    "//components/keyed_service/core",\n    "//components/prefs",\n    "//components/url_matcher",\n    "//net",\n'
         '    "//url",\n  ]\n  public_deps = [ "//luzarix/browser/hooks:request_rules" ]\n}\n\nsource_set("unit_tests") {\n'),
    ],
    f"{CORE}/http_header_injection_service.h": [
        ("  // Returns true if there are active rules in the matcher.\n  bool HasRules() const;\n",
         "  // Returns true if there are active rules in the matcher.\n  bool HasRules() const;\n\n"
         "  // Luzarix: the rules of `network.rules.set`.\n"
         "  luzarix::hooks::RequestRules& luzarix_rules() { return luzarix_rules_; }\n"),
        ("  std::unique_ptr<HttpHeaderInjectionMatcher> matcher_;\n",
         "  std::unique_ptr<HttpHeaderInjectionMatcher> matcher_;\n"
         "  luzarix::hooks::RequestRules luzarix_rules_;\n"),
        ("\nclass PrefService;\n",
         '#include "luzarix/browser/hooks/request_rules.h"  // Luzarix\n\nclass PrefService;\n'),
    ],
    f"{CORE}/http_header_injection_service.cc": [
        ("  return matcher_ && !matcher_->IsEmpty();\n",
         "  return (matcher_ && !matcher_->IsEmpty()) ||\n         !luzarix_rules_.empty();  // Luzarix\n"),
    ],
    "chrome/browser/enterprise/network_header_injection/http_header_injection_client.cc": [
        ("  net::HttpRequestHeaders headers_to_inject =\n",
         "  // Luzarix: the rules of `network.rules.set` come first.\n"
         "  if (auto ruled = service_->luzarix_rules().Apply(\n"
         "          request_url, headers.value_or(original_headers))) {\n"
         "    std::move(callback).Run(ruled->error, std::move(ruled->headers),\n"
         "                            std::move(extended_net_log_events));\n"
         "    return;\n  }\n\n"
         "  net::HttpRequestHeaders headers_to_inject =\n"),
    ],
}
