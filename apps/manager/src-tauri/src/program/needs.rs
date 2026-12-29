//! What has to be there before a window can open. An installer sees to it; a copy that was unpacked can only say what it
//! misses.

use rfd::{MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};

const TITLE: &str = "Luzarix Browser";
/// Microsoft's own address of the small installer of WebView2.
const WEB_VIEW: &str = "https://go.microsoft.com/fwlink/p/?LinkId=2124703";

/// A message in the two languages of the manager; its own choice of language lives in the window that is not there yet.
struct Message {
    english: &'static str,
    russian: &'static str,
}

/// Windows opens a program inside an archive by unpacking that one file.
const ALONE: Message = Message {
    english: "The other programs of Luzarix Browser are not beside this one.\n\n\
              Unpack the whole archive and open Luzarix Browser from its folder.",
    russian: "Рядом нет остальных программ Luzarix Browser.\n\n\
              Распакуйте архив целиком и откройте Luzarix Browser из его папки.",
};

const NO_WEB_VIEW: Message = Message {
    english: "Microsoft WebView2 is not on this computer, and Luzarix Browser needs it to show its window.\n\n\
              Download it from Microsoft now? Install it, then open Luzarix Browser again.",
    russian: "На этом компьютере нет Microsoft WebView2, без него окно Luzarix Browser не открывается.\n\n\
              Скачать его с сайта Microsoft? Установите его и откройте Luzarix Browser снова.",
};

/// Whether the window can open; when not, the person has been told why.
pub fn are_met() -> bool {
    // A developer's build runs beside a service of another folder.
    if !cfg!(debug_assertions) && !lb_api_client::can_start_service() {
        show(&ALONE, MessageButtons::Ok);
        return false;
    }
    // Microsoft's WebView2 draws the window. Every updated Windows 10 and 11 has it.
    if tauri::webview_version().is_ok() {
        return true;
    }
    if show(&NO_WEB_VIEW, MessageButtons::YesNo) == MessageDialogResult::Yes {
        // The system's own way to open an address in the browser of the person.
        let _ = std::process::Command::new("explorer").arg(WEB_VIEW).spawn();
    }
    false
}

fn show(message: &Message, buttons: MessageButtons) -> MessageDialogResult {
    let languages = lb_platform::host::facts().languages;
    let first = languages.first();
    let russian = first.is_some_and(|language| language.starts_with("ru"));
    MessageDialog::new()
        .set_level(MessageLevel::Warning)
        .set_title(TITLE)
        .set_description(if russian {
            message.russian
        } else {
            message.english
        })
        .set_buttons(buttons)
        .show()
}
