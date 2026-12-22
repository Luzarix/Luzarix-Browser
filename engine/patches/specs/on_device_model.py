"""The anchored edits of `ai/on-device-model.patch` (row 37, WU-B2-22): every Gemini Nano API of a profile answers as
Chrome 159 does on the profile's claimed hardware ("downloadable", or "unavailable: not eligible"), and a create
request where the model is downloadable waits for its download as in Chrome."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "build"))
from anchored import include_after  # noqa: E402

PATCH = "luzarix/20-fingerprint/ai/on-device-model.patch"

AVAILABILITY = (
    "  // Luzarix: the on-device model as the profile's claimed hardware makes it\n"
    "  // (WU-B2-22).\n"
    "  if (const auto claimed =\n"
    "          luzarix::hooks::OnDeviceModelAvailability(browser_context_)) {\n"
    "    std::move(callback).Run(*claimed);\n"
    "    return;\n"
    "  }\n"
)

TAKE = (
    "  // Luzarix: where the claimed hardware may download the model, the request\n"
    "  // waits for the download as in Chrome (WU-B2-22).\n"
    "  if (luzarix::hooks::TakeOnDeviceModelCreate(browser_context_, client,\n"
    "                                              monitor)) {\n"
    "    return;\n"
    "  }\n"
    "\n"
)


def can_create(signature: str) -> tuple[str, str]:
    return signature, signature + AVAILABILITY


def create(client_line: str) -> tuple[str, str]:
    anchor = "  if (!model_broker_client_) {\n" + client_line
    return anchor, TAKE + anchor


EDITS = {
    "chrome/browser/ai/ai_manager.cc": [
        include_after("chrome/browser/ai/ai_manager.h", "luzarix/browser/hooks/on_device_model.h"),
        can_create("void AIManager::CanCreateSession(\n"
                   "    optimization_guide::mojom::OnDeviceFeature capability,\n"
                   "    on_device_model::Capabilities capabilities,\n"
                   "    CanCreateLanguageModelCallback callback) {\n"),
        can_create("void AIManager::CanCreateSession(const std::string& use_case_string,\n"
                   "                                 on_device_model::Capabilities capabilities,\n"
                   "                                 CanCreateLanguageModelCallback callback) {\n"),
        can_create("void AIManager::CanCreateSessionWithConfig(\n"
                   "    optimization_guide::mojom::OnDeviceFeature capability,\n"
                   "    on_device_model::Capabilities capabilities,\n"
                   "    CanCreateLanguageModelCallback callback,\n"
                   "    UseCaseResolver resolver) {\n"),
        create("    mojo::Remote<blink::mojom::AIManagerCreateLanguageModelClient>\n"),
        create("    mojo::Remote<blink::mojom::AIManagerCreateSummarizerClient> client_remote(\n"),
        create("    mojo::Remote<blink::mojom::AIManagerCreateProofreaderClient> client_remote(\n"),
        create("    mojo::Remote<blink::mojom::AIManagerCreateWriterClient> client_remote(\n"),
        create("    mojo::Remote<blink::mojom::AIManagerCreateRewriterClient> client_remote(\n"),
    ],
    "chrome/browser/ai/BUILD.gn": [
        ('    "//components/site_engagement/content",\n    "//pdf:buildflags",\n',
         '    "//components/site_engagement/content",\n    "//luzarix/browser/hooks:on_device_model",\n'
         '    "//pdf:buildflags",\n'),
    ],
}
