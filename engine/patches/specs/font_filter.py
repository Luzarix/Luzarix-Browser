"""The anchored edits of `fonts/font-filter.patch` (row 12): a renderer process finds only the fonts of its context's
device model. Since Chromium 159 a Windows renderer gets every font from the browser's FontDataService (family lookup,
the font for a character, the family list, the default typeface) and uses the DirectWrite font proxy only for CSS
`local()`; both are bound per renderer process, `queryLocalFonts()` goes to FontAccessManager per frame."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))
from anchored import include_after  # noqa: E402

PATCH = "luzarix/20-fingerprint/fonts/font-filter.patch"

BINDINGS = "content/browser/renderer_host/render_process_host_impl_receiver_bindings.cc"

EDITS = {
    BINDINGS: [
        ('#include "content/browser/renderer_host/dwrite_font_proxy_impl_win.h"\n',
         '#include "content/browser/renderer_host/dwrite_font_proxy_impl_win.h"\n'
         '#include "luzarix/browser/hooks/fonts/win/model_font_proxy.h"  // Luzarix\n'),
        ('#include "components/services/font_data/font_data_service_impl.h"\n',
         '#include "components/services/font_data/font_data_service_impl.h"\n'
         '#include "luzarix/browser/hooks/fonts/model_font_data.h"  // Luzarix\n'),
        ("    registry->AddInterface(\n"
         "        base::BindRepeating(&DWriteFontProxyImpl::Create),\n",
         "    // Luzarix: local() finds only the fonts of the process's device model\n"
         "    // (row 12).\n"
         "    registry->AddInterface(\n"
         "        luzarix::hooks::ModelFontProxyBinder(\n"
         "            GetID().GetUnsafeValue(),\n"
         "            base::BindRepeating(&DWriteFontProxyImpl::Create)),\n"),
        ("            receiver.As<font_data_service::mojom::FontDataService>()) {\n"
         "      font_data_service::FontDataServiceImpl::ConnectToFontService(\n",
         "            receiver.As<font_data_service::mojom::FontDataService>()) {\n"
         "      // Luzarix: the fonts of the process's device model (row 12).\n"
         "      if (luzarix::hooks::BindModelFontData(\n"
         "              render_process_id_.GetUnsafeValue(), font_data_receiver)) {\n"
         "        return;\n"
         "      }\n"
         "      font_data_service::FontDataServiceImpl::ConnectToFontService(\n"),
    ],
    "content/browser/font_access/font_access_manager.cc": [
        include_after("content/browser/font_access/font_access_manager.h", "luzarix/browser/hooks/fonts/local_fonts.h"),
        ("  CHECK_CURRENTLY_ON(BrowserThread::UI, base::NotFatalUntil::M159);\n"
         "\n"
         "  if (skip_privacy_checks_for_testing_) {\n",
         "  CHECK_CURRENTLY_ON(BrowserThread::UI, base::NotFatalUntil::M159);\n"
         "\n"
         "  // Luzarix: queryLocalFonts() lists only the fonts of the device model\n"
         "  // (row 12).\n"
         "  callback = luzarix::hooks::ModelLocalFonts(\n"
         "      receivers_.current_context().frame_id.child_id.GetUnsafeValue(),\n"
         "      std::move(callback));\n"
         "\n"
         "  if (skip_privacy_checks_for_testing_) {\n"),
    ],
}
