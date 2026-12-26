"""The anchored edits of `40-window/unseen-choosers.patch`: what a page asks its user to choose, in an offscreen host: a
device, a color of the screen, a screen to cast to, a wallet. Nobody sees the choice there: it covers the page and keeps
it out of the active window for ever, and the devices and the screen are those of the computer's owner. All of them end
as when a person closes them (`unseen_windows.py` has the windows that are no choice)."""

PATCH = "luzarix/40-window/unseen-choosers.patch"

HOOK = '#include "luzarix/browser/hooks/unseen_windows.h"  // Luzarix\n'
MODE = '#include "luzarix/browser/window/window_mode.h"  // Luzarix\n'
HOOK_DEP = '"//luzarix/browser/hooks:unseen_windows",\n'
MODE_DEP = '"//luzarix/browser/window:mode",\n'


def deps(indent: int) -> str:
    return " " * indent + HOOK_DEP + " " * indent + MODE_DEP


EDITS = {
    # Devices: USB, HID, serial ports, Bluetooth.
    "chrome/browser/ui/views/permissions/chooser_bubble_ui.cc": [
        ('#include "extensions/buildflags/buildflags.h"\n',
         '#include "extensions/buildflags/buildflags.h"\n' + HOOK + MODE),
        ("  GetBubbleFrameView()->SetTitleView(CreateTitleOriginLabel(GetWindowTitle()));\n",
         "  GetBubbleFrameView()->SetTitleView(CreateTitleOriginLabel(GetWindowTitle()));\n\n"
         "  // Luzarix: closed without a choice.\n"
         "  if (luzarix::window::IsOffscreen()) {\n"
         "    luzarix::hooks::CloseUnseen(MakeCloseClosure());\n  }\n"),
    ],
    "chrome/browser/ui/views/permissions/BUILD.gn": [
        ('      "//skia",\n      "//third_party/blink/public:buildflags",\n      "//third_party/icu",\n',
         deps(6) + '      "//skia",\n      "//third_party/blink/public:buildflags",\n      "//third_party/icu",\n'),
    ],
    # A color of the screen. The real one takes pictures of the owner's desktop.
    "chrome/browser/ui/views/eye_dropper/eye_dropper_aura.cc": [
        ('#include <memory>\n\n#include "build/build_config.h"\n',
         '#include <memory>\n\n#include "base/functional/bind.h"\n#include "base/memory/raw_ptr.h"\n'
         '#include "base/memory/weak_ptr.h"\n#include "build/build_config.h"\n'),
        ('#include "content/public/browser/eye_dropper.h"\n',
         '#include "content/public/browser/eye_dropper.h"\n#include "content/public/browser/eye_dropper_listener.h"\n'),
        ('#include "content/public/browser/web_contents.h"\n',
         '#include "content/public/browser/web_contents.h"\n' + HOOK + MODE),
        ("std::unique_ptr<content::EyeDropper> ShowEyeDropper(\n",
         "namespace {\n\n"
         "// Luzarix: in an offscreen host the screen is not the profile's; given up\n"
         "// without a color.\n"
         "class UnseenEyeDropper : public content::EyeDropper {\n public:\n"
         "  explicit UnseenEyeDropper(content::EyeDropperListener* listener)\n"
         "      : listener_(listener) {\n"
         "    luzarix::hooks::CloseUnseen(base::BindOnce(\n"
         "        &UnseenEyeDropper::Cancel, weak_ptr_factory_.GetWeakPtr()));\n  }\n\n"
         " private:\n"
         "  // Deletes this.\n"
         "  void Cancel() { listener_->ColorSelectionCanceled(); }\n\n"
         "  const raw_ptr<content::EyeDropperListener> listener_;\n"
         "  base::WeakPtrFactory<UnseenEyeDropper> weak_ptr_factory_{this};\n};\n\n"
         "}  // namespace\n\n"
         "std::unique_ptr<content::EyeDropper> ShowEyeDropper(\n"),
        ("  auto* web_contents = content::WebContents::FromRenderFrameHost(frame);\n",
         "  if (luzarix::window::IsOffscreen()) {  // Luzarix\n"
         "    return std::make_unique<UnseenEyeDropper>(listener);\n  }\n\n"
         "  auto* web_contents = content::WebContents::FromRenderFrameHost(frame);\n"),
    ],
    "chrome/browser/ui/views/eye_dropper/BUILD.gn": [
        ('      "//components/eye_dropper",\n      "//ui/base:features",\n    ]\n\n    if (use_dbus',
         '      "//components/eye_dropper",\n' + deps(6) + '      "//ui/base:features",\n    ]\n\n    if (use_dbus'),
    ],
    # A screen to cast to.
    "chrome/browser/ui/views/media_router/media_router_dialog_controller_views.cc": [
        ('#include "chrome/browser/ui/views/media_router/media_router_dialog_controller_views.h"\n',
         '#include "chrome/browser/ui/views/media_router/media_router_dialog_controller_views.h"\n\n' + HOOK + MODE),
        ("    MediaDialogView::HideDialog();\n    return;\n  }\n",
         "    MediaDialogView::HideDialog();\n    return;\n  }\n"
         "  // Luzarix: closed without a choice.\n"
         "  if (luzarix::window::IsOffscreen()) {\n"
         "    luzarix::hooks::CloseUnseen(base::BindOnce(&MediaDialogView::HideDialog));\n  }\n"),
    ],
    "chrome/browser/ui/views/media_router/BUILD.gn": [
        ('    "//components/vector_icons",\n    "//content/public/browser",\n    "//ui/base",\n'
         '    "//ui/base/interaction",\n    "//ui/views",\n  ]\n',
         '    "//components/vector_icons",\n    "//content/public/browser",\n' + deps(4) + '    "//ui/base",\n'
         '    "//ui/base/interaction",\n    "//ui/views",\n  ]\n'),
    ],
    # An identity document of a phone: the warning before and the code to scan.
    "chrome/browser/digital_credentials/digital_identity_provider_desktop.cc": [
        ('#include "chrome/browser/digital_credentials/digital_identity_provider_desktop.h"\n',
         '#include "chrome/browser/digital_credentials/digital_identity_provider_desktop.h"\n\n' + HOOK + MODE),
        ('#include "base/functional/callback.h"\n',
         '#include "base/functional/callback.h"\n#include "base/functional/callback_helpers.h"\n'),
        ("  auto controller =\n      std::make_unique<DigitalIdentitySafetyInterstitialControllerDesktop>();\n",
         "  // Luzarix: declined in an offscreen host.\n"
         "  if (luzarix::window::IsOffscreen()) {\n"
         "    luzarix::hooks::OpenUnseen(\n        &web_contents,\n"
         "        base::BindOnce(std::move(callback),\n"
         "                       RequestStatusForMetrics::kErrorUserDeclined));\n"
         "    return base::DoNothing();\n  }\n\n"
         "  auto controller =\n      std::make_unique<DigitalIdentitySafetyInterstitialControllerDesktop>();\n"),
        ("  callback_ = std::move(callback);\n\n  RequestInfo request_info{",
         "  callback_ = std::move(callback);\n\n"
         "  // Luzarix: declined; the Bluetooth of the computer is not the profile's.\n"
         "  if (luzarix::window::IsOffscreen()) {\n"
         "    luzarix::hooks::OpenUnseen(\n        web_contents,\n"
         "        base::BindOnce(&DigitalIdentityProviderDesktop::OnCanceled,\n"
         "                       weak_ptr_factory_.GetWeakPtr()));\n    return;\n  }\n\n"
         "  RequestInfo request_info{"),
    ],
    "chrome/browser/digital_credentials/BUILD.gn": [
        ('      "//components/qr_code_generator:bitmap_generator",\n      "//device/fido",\n',
         '      "//components/qr_code_generator:bitmap_generator",\n      "//device/fido",\n' + deps(6)),
    ],
}
