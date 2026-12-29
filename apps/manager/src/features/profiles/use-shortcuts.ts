import * as React from "react";
import { useLatest } from "@/shared/lib/hooks";

export interface Shortcuts {
  create: () => void;
  focusSearch: () => void;
  toggleSelected: () => void;
  deleteSelected: () => void;
  selectAll: () => void;
  clearSelection: () => void;
}

function typing(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  return target.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName);
}

/** Whether the focus is beside the profiles: on the title bar, the sidebar, a folder or something that opened over them.
 * Space and Delete are about what has the focus there. */
function elsewhere(target: EventTarget | null): boolean {
  return target instanceof Element && target.closest("header, nav, aside, [data-radix-popper-content-wrapper]") !== null;
}

/** Whether the focus came to a button by the keyboard: Space presses it then. After a click Space is about the profiles. */
function pressable(target: EventTarget | null): boolean {
  return target instanceof Element && target.matches("button:focus-visible");
}

/** Keys of the profile page: Ctrl+N, Ctrl+F, Space, Delete, Ctrl+A, Esc. None while a dialog is open. */
export function useShortcuts(shortcuts: Shortcuts) {
  const latest = useLatest(shortcuts);
  React.useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      // An open menu has used the key it took.
      if (event.defaultPrevented || document.querySelector("[role=dialog]")) return;
      const keys = latest.current;
      const key = event.key.toLowerCase();
      if (event.ctrlKey && (key === "n" || key === "f")) {
        event.preventDefault();
        if (key === "n") keys.create();
        else keys.focusSearch();
        return;
      }
      if (typing(event.target)) return;
      if (elsewhere(event.target) && [" ", "Delete"].includes(event.key)) return;
      if (event.key === " " && pressable(event.target)) return;
      if (event.key === " ") {
        event.preventDefault();
        keys.toggleSelected();
      } else if (event.key === "Delete") keys.deleteSelected();
      else if (event.ctrlKey && key === "a") {
        event.preventDefault();
        keys.selectAll();
      } else if (event.key === "Escape") keys.clearSelection();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [latest]);
}
