"""The anchored edits of `30-network/masked-names.patch`: ungoogled-chromium masks the addresses of Google's services in
the program and fails every request to such a name before anything is looked up. A page can time that: a name nobody
has takes Chrome a question to a name server, here it took no time at all. What the browser asks for by itself stays
blocked; a site's request goes the way of any other. Who asks is known at the start of a request, not when it is made."""

PATCH = "luzarix/30-network/masked-names.patch"

BLOCK = ('\n  if (!url.SchemeIs(url::kTraceScheme) &&\n'
         '      base::EndsWith(url.host(), "qjz9zk", base::CompareCase::INSENSITIVE_ASCII)) {\n'
         '    LOG(ERROR) << "Block URL in URLRequest: " << url;\n'
         '    url_chain_[0] = GURL(url::kTraceScheme + (":" + url.possibly_invalid_spec()));\n'
         '  }\n')
STARTS = "  if (status_ != OK) {\n    return;\n  }\n\n  if (context_->require_network_anonymization_key()) {\n"

EDITS = {
    "net/url_request/url_request.cc": [
        (BLOCK, ""),
        ("// When the URLRequest first assempts load timing information, it has the times\n",
         "// Luzarix: a site's own request, not one the browser makes by itself.\n"
         "bool AskedByASite(const std::optional<url::Origin>& initiator) {\n"
         "  return initiator && (initiator->opaque() ||\n"
         "                       initiator->scheme() == url::kHttpsScheme ||\n"
         "                       initiator->scheme() == url::kHttpScheme);\n"
         "}\n\n"
         "// When the URLRequest first assempts load timing information, it has the times\n"),
        (STARTS,
         "  if (status_ != OK) {\n    return;\n  }\n\n"
         "  // Luzarix: a masked name fails here, unless a site asks for it: the site\n"
         "  // would tell this browser by an answer that comes before a lookup could.\n"
         '  if (base::EndsWith(url().host(), "qjz9zk",\n'
         "                     base::CompareCase::INSENSITIVE_ASCII) &&\n"
         "      !AskedByASite(initiator_)) {\n"
         "    url_chain_[0] =\n"
         '        GURL(url::kTraceScheme + (":" + url().possibly_invalid_spec()));\n'
         "  }\n\n"
         "  if (context_->require_network_anonymization_key()) {\n"),
    ],
}
