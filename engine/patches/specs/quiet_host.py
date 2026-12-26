"""The anchored edits of `40-window/quiet-host.patch`: an offscreen host leaves the owner's computer alone and learns
nothing of it. It starts no program and opens no folder, its notifications stay unseen, its sound is silent, it has no
taskbar list, does not take the media keys and does not keep the monitor on. The person in front of the computer is not
the one of the profile: one key press or a locked screen would be seen in every profile at the same moment, and the
certificates of the computer are the same in all of them.

A host with seen windows shows the notifications of sites in Chrome's own windows: Windows shows those of installed
programs only."""

PATCH = "luzarix/40-window/quiet-host.patch"

MODE = '#include "luzarix/browser/window/window_mode.h"  // Luzarix\n'
MODE_DEP = '    "//luzarix/browser/window:mode",\n'


def mode_after(own_header: str) -> tuple[str, str]:
    """The include of the window mode, in a block of its own after a file's own header."""
    line = f'#include "{own_header}"\n'
    return line, f"{line}\n{MODE}"


EDITS = {
    # Folders, downloaded files and links to programs. Its target depends on //luzarix/browser.
    "chrome/browser/platform_util_internal.cc": [
        mode_after("chrome/browser/platform_util_internal.h"),
        ("  return g_shell_operations_allowed;\n",
         "  // Luzarix: nothing of an offscreen host appears on the desktop.\n"
         "  return g_shell_operations_allowed && !luzarix::window::IsOffscreen();\n"),
    ],
    "chrome/browser/notifications/notification_platform_bridge_win.cc": [
        ('#include "chrome/browser/notifications/notification_platform_bridge_win.h"\n',
         '#include "chrome/browser/notifications/notification_platform_bridge_win.h"\n\n'
         '#include "luzarix/browser/notifications/unseen_notifications.h"  // Luzarix\n' + MODE),
        ("  return std::make_unique<NotificationPlatformBridgeWin>();\n",
         "  // Luzarix: used by an offscreen host only (SystemNotificationEnabled).\n"
         "  return std::make_unique<luzarix::notifications::UnseenNotifications>();\n"),
        ("bool NotificationPlatformBridgeWin::SystemNotificationEnabled() {\n",
         "bool NotificationPlatformBridgeWin::SystemNotificationEnabled() {\n"
         "  // Luzarix: Windows shows no notification of a program that is not\n"
         "  // installed; Chrome's own windows show those of a host with seen windows.\n"
         "  if (!luzarix::window::IsOffscreen()) {\n    return false;\n  }\n\n"),
    ],
    "chrome/browser/notifications/BUILD.gn": [
        ('      "//chrome/browser:shell_integration",\n      "//net",\n      "//third_party/libxml:xml_writer",\n',
         '      "//chrome/browser:shell_integration",\n'
         '      "//luzarix/browser/notifications",\n  ' + MODE_DEP +
         '      "//net",\n      "//third_party/libxml:xml_writer",\n'),
    ],
    # The list of the taskbar's button names the sites a profile visits.
    "chrome/browser/win/jumplist.cc": [
        mode_after("chrome/browser/win/jumplist.h"),
        ("  return JumpListUpdater::IsEnabled();\n",
         "  // Luzarix: an offscreen host has no button on the taskbar.\n"
         "  return JumpListUpdater::IsEnabled() && !luzarix::window::IsOffscreen();\n"),
    ],
    "chrome/browser/win/BUILD.gn": [
        ('    "//chrome/browser:browser_process",\n    "//chrome/browser:shell_integration",\n'
         '    "//chrome/browser/enterprise/isolated_mode",\n',
         '    "//chrome/browser:browser_process",\n    "//chrome/browser:shell_integration",\n'
         '    "//chrome/browser/enterprise/isolated_mode",\n' + MODE_DEP),
    ],
    # Windows starts the programs that ask for it again after a restart for an update; a host is started by its service.
    # The target of chrome/browser depends on //luzarix/browser.
    "chrome/browser/chrome_browser_main_win.cc": [
        mode_after("chrome/browser/chrome_browser_main_win.h"),
        ("    const base::CommandLine& parsed_command_line) {\n"
         "  base::ScopedNativeLibrary library(base::FilePath(L\"kernel32.dll\"));\n",
         "    const base::CommandLine& parsed_command_line) {\n"
         "  if (parsed_command_line.HasSwitch(luzarix::window::kWindowSwitch)) {\n"
         "    return;  // Luzarix: the service starts its hosts.\n  }\n"
         "  base::ScopedNativeLibrary library(base::FilePath(L\"kernel32.dll\"));\n"),
    ],
    # The personal certificates of Windows. Its target gets the mode by //luzarix/browser.
    "chrome/browser/net/profile_network_context_service.cc": [
        mode_after("chrome/browser/net/profile_network_context_service.h"),
        ("ProfileNetworkContextService::CreateClientCertStore() {\n  if (is_shutting_down_) {\n",
         "ProfileNetworkContextService::CreateClientCertStore() {\n"
         "  // Luzarix: a site that asks for a certificate gets none; nobody could choose\n"
         "  // one in an offscreen host.\n"
         "  if (is_shutting_down_ || luzarix::window::IsOffscreen()) {\n"),
    ],
    # Play, pause and the player of Windows.
    "content/public/browser/media_keys_listener_manager.cc": [
        mode_after("content/public/browser/media_keys_listener_manager.h"),
        ("  return base::FeatureList::IsEnabled(media::kHardwareMediaKeyHandling);\n",
         "  // Luzarix: the keys are meant for what the owner sees.\n"
         "  return !luzarix::window::IsOffscreen() &&\n"
         "         base::FeatureList::IsEnabled(media::kHardwareMediaKeyHandling);\n"),
    ],
    "content/public/browser/BUILD.gn": [
        ('    "//device/fido",\n    "//gpu/command_buffer/service:gles2",\n',
         '    "//device/fido",\n    "//gpu/command_buffer/service:gles2",\n' + MODE_DEP),
    ],
    # IdleDetector and chrome.idle: the person of the profile is there.
    "ui/base/idle/idle_win.cc": [
        mode_after("ui/base/idle/idle.h"),
        ("  return static_cast<int>(CalculateIdleTimeInternal());\n",
         "  // Luzarix: not the owner of the computer.\n"
         "  if (luzarix::window::IsOffscreen()) {\n    return 0;\n  }\n\n"
         "  return static_cast<int>(CalculateIdleTimeInternal());\n"),
        ("  return ui::IsWorkstationLocked() || IsScreensaverRunning();\n",
         "  // Luzarix: not the owner's lock.\n"
         "  if (luzarix::window::IsOffscreen()) {\n    return false;\n  }\n\n"
         "  return ui::IsWorkstationLocked() || IsScreensaverRunning();\n"),
    ],
    "ui/base/idle/BUILD.gn": [
        ('      "screensaver_state_observer.h",\n    ]\n    deps += [ "//ui/gfx" ]\n',
         '      "screensaver_state_observer.h",\n    ]\n    deps += [\n  ' + MODE_DEP + '      "//ui/gfx",\n    ]\n'),
    ],
    # Sound: played as always, at volume 0 in the last step, so that a page's clocks are those of a real output.
    "content/browser/audio/audio_service.cc": [
        mode_after("content/public/browser/audio_service.h"),
        ("#endif  // BUILDFLAG(IS_WIN)\n",
         "#endif  // BUILDFLAG(IS_WIN)\n"
         "  // Luzarix: the process that plays is silent in an offscreen host.\n"
         "  if (luzarix::window::IsOffscreen()) {\n"
         "    switches.push_back(base::StrCat({luzarix::window::kWindowSwitch, \"=\",\n"
         "                                     luzarix::window::kOffscreenValue}));\n  }\n"),
    ],
    "media/audio/win/audio_low_latency_output_win.cc": [
        mode_after("media/audio/win/audio_low_latency_output_win.h"),
        ("    audio_bus_->Scale(volume_);\n",
         "    // Luzarix: nobody listens to an offscreen host.\n"
         "    audio_bus_->Scale(luzarix::window::IsOffscreen() ? 0.0f : volume_);\n"),
    ],
    "media/audio/BUILD.gn": [
        ('    "//media/base",\n    "//third_party/flac",\n',
         MODE_DEP + '    "//media/base",\n    "//third_party/flac",\n'),
    ],
    # speechSynthesis speaks to the computer's output by itself.
    "content/browser/speech/tts_win.cc": [
        ('#include "content/public/browser/tts_controller.h"\n',
         '#include "content/public/browser/tts_controller.h"\n' + MODE),
        ("  if (params.volume >= 0.0) {\n",
         "  // Luzarix: nobody listens to an offscreen host.\n"
         "  if (luzarix::window::IsOffscreen()) {\n"
         "    speech_synthesizer_->SetVolume(0);\n"
         "  } else if (params.volume >= 0.0) {\n"),
    ],
    "content/browser/BUILD.gn": [
        ('    "//media/capture:capture_switches",\n', '    "//media/capture:capture_switches",\n' + MODE_DEP),
    ],
    # A page that plays a video or holds a wake lock keeps the computer running, not its monitor.
    "services/device/wake_lock/power_save_blocker/power_save_blocker_win.cc": [
        mode_after("services/device/wake_lock/power_save_blocker/power_save_blocker.h"),
        ("POWER_REQUEST_TYPE PowerSaveBlocker::Delegate::RequestType() {\n",
         "POWER_REQUEST_TYPE PowerSaveBlocker::Delegate::RequestType() {\n"
         "  // Luzarix: the monitor shows nothing of an offscreen host.\n"
         "  if (luzarix::window::IsOffscreen()) {\n    return PowerRequestExecutionRequired;\n  }\n\n"),
    ],
    "services/device/wake_lock/power_save_blocker/BUILD.gn": [
        ('    sources += [ "power_save_blocker_win.cc" ]\n',
         '    sources += [ "power_save_blocker_win.cc" ]\n    deps += [ "//luzarix/browser/window:mode" ]\n'),
    ],
}
