"""The anchored edits of `40-window/unseen-windows.patch`: what a page makes Chrome or Windows open over it, in an
offscreen host. Nobody sees or answers it there: `window.print()` stops the page's scripts for ever, a question or a
picker keeps the page out of the active window, and the windows of Windows itself (share, passkey) appear on the desktop
of the computer. All of them end as when a person closes them, after the time a person takes."""

PATCH = "luzarix/40-window/unseen-windows.patch"

HOOK = '#include "luzarix/browser/hooks/unseen_windows.h"  // Luzarix\n'
MODE = '#include "luzarix/browser/window/window_mode.h"  // Luzarix\n'
HOOK_DEP = '    "//luzarix/browser/hooks:unseen_windows",\n'
MODE_DEP = '    "//luzarix/browser/window:mode",\n'


def both_after(own_header: str) -> tuple[str, str]:
    """The includes of the hook and of the window mode, in a block of their own after a file's own header."""
    line = f'#include "{own_header}"\n'
    return line, f"{line}\n{HOOK}{MODE}"


EDITS = {
    # A link to a program of the computer: "Open ...?" is answered with "Cancel", a mail program is not started
    # (platform_util, quiet_host.py) but takes the page's focus.
    "chrome/browser/external_protocol/external_protocol_handler.cc": [
        both_after("chrome/browser/external_protocol/external_protocol_handler.h"),
        ('#include "base/functional/bind.h"\n',
         '#include "base/functional/bind.h"\n#include "base/functional/callback_helpers.h"\n'),
        ("  if (program_name.empty()) {\n    AddMessageToConsole(\n",
         "  // Luzarix: an offscreen host knows the programs of Windows only.\n"
         "  if (program_name.empty() ||\n"
         "      !luzarix::hooks::MayTellProgram(url.GetScheme())) {\n    AddMessageToConsole(\n"),
        ("  ExternalProtocolHandler::RunExternalProtocolDialog(\n      url, web_contents, page_transition,",
         "  // Luzarix: the question nobody sees is answered with \"Cancel\".\n"
         "  if (luzarix::window::IsOffscreen()) {\n"
         "    luzarix::hooks::OpenUnseen(web_contents, base::DoNothing());\n    return;\n  }\n\n"
         "  ExternalProtocolHandler::RunExternalProtocolDialog(\n      url, web_contents, page_transition,"),
        ("  platform_util::OpenExternal(\n",
         "  // Luzarix: no program is started from an offscreen host, the page is behind\n"
         "  // its window all the same.\n"
         "  if (luzarix::window::IsOffscreen()) {\n"
         "    luzarix::hooks::OpenUnseen(web_contents, base::DoNothing());\n  }\n\n"
         "  platform_util::OpenExternal(\n"),
    ],
    "chrome/browser/external_protocol/BUILD.gn": [
        ('    "//components/prefs",\n    "//components/url_matcher",\n    "//services/network/public/cpp",\n',
         '    "//components/prefs",\n    "//components/url_matcher",\n' + HOOK_DEP + MODE_DEP
         + '    "//services/network/public/cpp",\n'),
    ],
    # The print preview opens as always and is cancelled once it shows the page. On a busy computer it still loads when a
    # person's time is up; then it is looked at again.
    "chrome/browser/printing/print_preview_dialog_controller.cc": [
        both_after("chrome/browser/printing/print_preview_dialog_controller.h"),
        ("  return web_ui ? web_ui->GetController()->GetAs<PrintPreviewUI>() : nullptr;\n}\n",
         "  return web_ui ? web_ui->GetController()->GetAs<PrintPreviewUI>() : nullptr;\n}\n\n"
         "// Luzarix: cancels the preview of an offscreen host once it shows the page;\n"
         "// one that does not get there is closed as a window is.\n"
         "void CancelUnseen(int looks_left, base::WeakPtr<WebContents> dialog) {\n"
         "  if (!dialog) {\n    return;\n  }\n"
         "  PrintPreviewUI* const preview = GetPrintPreviewUIForDialog(dialog.get());\n"
         "  if (looks_left > 0 && (!preview || preview->page_size().IsEmpty())) {\n"
         "    base::SequencedTaskRunner::GetCurrentDefault()->PostDelayedTask(\n"
         "        FROM_HERE, base::BindOnce(&CancelUnseen, looks_left - 1, dialog),\n"
         "        base::Milliseconds(250));\n    return;\n  }\n"
         "  if (preview) {\n    preview->OnInitiatorClosed();\n  } else {\n    dialog->Close();\n  }\n}\n"),
        ("  web_contents_collection_.StartObserving(initiator);\n"
         "  web_contents_collection_.StartObserving(preview_dialog);\n\n  return preview_dialog;\n",
         "  web_contents_collection_.StartObserving(initiator);\n"
         "  web_contents_collection_.StartObserving(preview_dialog);\n\n"
         "  // Luzarix: the page's scripts stand until the preview closes; nobody sees it\n"
         "  // in an offscreen host.\n"
         "  if (luzarix::window::IsOffscreen()) {\n"
         "    luzarix::hooks::CloseUnseen(\n"
         "        base::BindOnce(&CancelUnseen, 40, preview_dialog->GetWeakPtr()));\n  }\n\n"
         "  return preview_dialog;\n"),
    ],
    "chrome/browser/printing/BUILD.gn": [
        ('        "//components/pref_registry",\n        "//components/web_modal",\n        "//ui/web_dialogs",\n',
         '        "//components/pref_registry",\n        "//components/web_modal",\n    ' + HOOK_DEP + "    " + MODE_DEP
         + '        "//ui/web_dialogs",\n'),
    ],
    # The share sheet of Windows.
    "chrome/browser/webshare/share_service_impl.cc": [
        both_after("chrome/browser/webshare/share_service_impl.h"),
        ("  auto share_operation = std::make_unique<webshare::ShareOperation>(\n",
         "  // Luzarix: closed without a choice.\n"
         "  if (luzarix::window::IsOffscreen()) {\n"
         "    luzarix::hooks::OpenUnseen(\n        web_contents,\n"
         "        base::BindOnce(\n"
         "            [](base::ScopedClosureRunner fullscreen_block,\n"
         "               ShareCallback callback) {\n"
         "              fullscreen_block.RunAndReset();\n"
         "              std::move(callback).Run(blink::mojom::ShareError::CANCELED);\n"
         "            },\n            std::move(*blocker), std::move(callback)));\n    return;\n  }\n\n"
         "  auto share_operation = std::make_unique<webshare::ShareOperation>(\n"),
    ],
    "chrome/browser/webshare/BUILD.gn": [
        ('      "//components/tabs:public",\n      "//mojo/public/cpp/bindings",\n    ]\n\n    if (safe_browsing_mode',
         '      "//components/tabs:public",\n  ' + HOOK_DEP + "  " + MODE_DEP
         + '      "//mojo/public/cpp/bindings",\n    ]\n\n    if (safe_browsing_mode'),
    ],
    # The picker of a screen, a window or a tab to share.
    "chrome/browser/media/webrtc/display_media_access_handler.cc": [
        both_after("chrome/browser/media/webrtc/display_media_access_handler.h"),
        ("  auto source_lists = picker_factory_->CreateMediaList(\n",
         "  // Luzarix: closed without a choice; the screens are the computer's own.\n"
         "  if (luzarix::window::IsOffscreen()) {\n"
         "    luzarix::hooks::OpenUnseen(\n        ui_web_contents,\n"
         "        base::BindOnce(&DisplayMediaAccessHandler::OnDisplaySurfaceSelected,\n"
         "                       base::Unretained(this), web_contents->GetWeakPtr(),\n"
         "                       base::unexpected(\n"
         "                           MediaStreamRequestResult::PERMISSION_DENIED_BY_USER)));\n"
         "    return;\n  }\n\n"
         "  auto source_lists = picker_factory_->CreateMediaList(\n"),
    ],
    "chrome/browser/media/webrtc/BUILD.gn": [
        ('    deps += [\n      "//chrome/browser/glic",\n      "//chrome/browser/ui:url_identity",\n    ]\n',
         '    deps += [\n      "//chrome/browser/glic",\n      "//chrome/browser/ui:url_identity",\n  '
         + HOOK_DEP + "  " + MODE_DEP + "    ]\n"),
    ],
    # The passkey window of Windows.
    "chrome/browser/webauthn/chrome_authenticator_request_delegate.cc": [
        both_after("chrome/browser/webauthn/chrome_authenticator_request_delegate.h"),
        ("  barrier_->SetTransportAvailabilityInfo(std::move(data));\n",
         "  // Luzarix: cancelled in an offscreen host. A request that shall not wait\n"
         "  // (\"immediate\") finds no passkey.\n"
         "  if (luzarix::window::IsOffscreen()) {\n"
         "    const UIPresentation presentation = dialog_controller_->ui_presentation();\n"
         "    if (presentation == UIPresentation::kModalImmediate &&\n"
         "        immediate_not_found_callback_) {\n"
         "      std::move(immediate_not_found_callback_).Run();\n      return;\n    }\n"
         "    if (presentation == UIPresentation::kModal) {\n"
         "      luzarix::hooks::OpenUnseen(\n"
         "          content::WebContents::FromRenderFrameHost(GetRenderFrameHost()),\n"
         "          base::BindOnce(&ChromeAuthenticatorRequestDelegate::OnCancelRequest,\n"
         "                         weak_ptr_factory_.GetWeakPtr()));\n      return;\n    }\n  }\n\n"
         "  barrier_->SetTransportAvailabilityInfo(std::move(data));\n"),
    ],
    "chrome/browser/webauthn/BUILD.gn": [
        ('      "//components/webauthn/content/browser",\n      "//components/webauthn/core/browser",\n'
         '      "//services/network/public/cpp",\n',
         '      "//components/webauthn/content/browser",\n      "//components/webauthn/core/browser",\n  '
         + HOOK_DEP + "  " + MODE_DEP + '      "//services/network/public/cpp",\n'),
    ],
    # The sheet of a payment.
    "chrome/browser/ui/views/payments/payment_request_dialog_view.cc": [
        both_after("chrome/browser/ui/views/payments/payment_request_dialog_view.h"),
        ("  occlusion_observation_.Observe(widget);\n}\n",
         "  occlusion_observation_.Observe(widget);\n\n"
         "  // Luzarix: nobody sees it in an offscreen host, it is closed.\n"
         "  if (luzarix::window::IsOffscreen()) {\n"
         "    luzarix::hooks::CloseUnseen(\n"
         "        base::BindOnce(&PaymentRequestDialogView::CloseDialog,\n"
         "                       weak_ptr_factory_.GetWeakPtr()));\n  }\n}\n"),
    ],
    "chrome/browser/ui/views/payments/BUILD.gn": [
        ('    "//components/tabs:public",\n    "//components/variations/service",\n',
         '    "//components/tabs:public",\n    "//components/variations/service",\n' + HOOK_DEP + MODE_DEP),
    ],
}
