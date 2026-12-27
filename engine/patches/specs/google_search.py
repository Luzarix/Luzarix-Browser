"""The anchored edits of `20-fingerprint/identity/google-search.patch`: words typed into the address bar are searched for
with Google, as in a fresh Chrome. ungoogled-chromium puts an engine "No Search" there, which turns the words into the
address of a site that does not exist, and a new tab stays empty. Chrome's own entry is back, with the names of Google's
sites in it (their constants are masked in this tree) and without the search by pictures, whose service is not there.

The browser still calls nobody by itself: no connection is made to Google ahead of a search, no result fetched ahead of
the Enter key, and suggestions while somebody types stay off (`search.suggest_enabled`)."""

PATCH = "luzarix/20-fingerprint/identity/google-search.patch"

SEARCH = ("https://www.google.com/search?q={searchTerms}&{google:RLZ}{google:originalQueryForSuggestion}"
          "{google:assistedQueryStats}{google:searchFieldtrialParameter}{google:language}{google:prefetchSource}"
          "{google:searchClient}{google:sourceId}{google:searchSource}{google:contextualSearchVersion}"
          "ie={inputEncoding}")
SUGGEST = ("https://www.google.com/complete/{google:suggestPath}?{google:searchFieldtrialParameter}"
           "client={google:suggestClient}&gs_ri={google:suggestRid}&xssi=t&q={searchTerms}&{google:inputType}"
           "{google:omniboxFocusType}{google:cursorPosition}{google:currentPageUrl}{google:pageClassification}"
           "{google:clientCacheTimeToLive}{google:searchVersion}{google:sessionToken}{google:prefetchQuery}"
           "sugkey={google:suggestAPIKeyParameter}")
# Where Google Chrome says it was searched from: the address bar or the box of a new tab.
SOURCE = """        DCHECK(!replacement.is_post_param);
        using OEP = ::metrics::OmniboxEventProto;
        std::string source_param;
        const auto pc = search_terms_args.page_classification;
        if (pc == OEP::NTP ||
            pc == OEP::INSTANT_NTP_WITH_OMNIBOX_AS_STARTING_FOCUS ||
            pc == OEP::SEARCH_RESULT_PAGE_NO_SEARCH_TERM_REPLACEMENT ||
            pc == OEP::SEARCH_RESULT_PAGE_DOING_SEARCH_TERM_REPLACEMENT ||
            pc == OEP::SEARCH_RESULT_PAGE_ON_CCT ||
            pc == OEP::SRP_ZPS_PREFETCH || pc == OEP::OTHER) {
          source_param = "chrome.ob";
        } else if (pc == OEP::NTP_REALBOX) {
          source_param = "chrome.rb";
        }
        if (!source_param.empty()) {
          HandleReplacement("source", source_param, replacement, &url);
        }
"""

EDITS = {
    "third_party/search_engines_data/resources/definitions/prepopulated_engines.json": [
        ('      "name": "No Search",\n      "keyword": "nosearch",\n      "favicon_url": "about:blank",\n'
         '      "search_url": "http://{searchTerms}",\n      "new_tab_url": "about:blank",\n',
         '      "name": "Google",\n      "keyword": "google.com",\n'
         '      "favicon_url": "https://www.google.com/images/branding/product/ico/googleg_alldp.ico",\n'
         '      "base_builtin_resource_id": "SEARCH_ENGINE_GOOGLE",\n'
         f'      "search_url": "{SEARCH}",\n      "suggest_url": "{SUGGEST}",\n'
         '      "search_intent_params": ["si", "gs_ssp", "udm"],\n'
         '      "alternate_urls": [\n        "https://www.google.com/#q={searchTerms}",\n'
         '        "https://www.google.com/search#q={searchTerms}",\n'
         '        "https://www.google.com/webhp#q={searchTerms}",\n'
         '        "https://www.google.com/s#q={searchTerms}",\n'
         '        "https://www.google.com/s?q={searchTerms}"\n      ],\n'),
        ('      "type": "SEARCH_ENGINE_GOOGLE",\n      "preconnect_to_search_url" : "ALLOWED",\n'
         '      "prefetch_likely_navigations" : "ALLOWED",\n',
         '      "type": "SEARCH_ENGINE_GOOGLE",\n'),
    ],
    "components/search_engines/template_url.cc": [
        ("      case GOOGLE_SEARCH_SOURCE: {\n        break;\n",
         f"      case GOOGLE_SEARCH_SOURCE: {{\n        // Luzarix: as in Chrome.\n{SOURCE}        break;\n"),
    ],
}
