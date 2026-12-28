// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_INPUT_WINDOW_FOCUS_H_
#define LUZARIX_BROWSER_INPUT_WINDOW_FOCUS_H_

namespace aura {
class WindowTreeHost;
}

namespace content {
class RenderWidgetHostView;
class WebContents;
}  // namespace content

namespace views {
class Widget;
}

namespace luzarix::input {

// Whether something in the window of |widget| has the focus: the platform
// window is the active one, whichever of its widgets is.
bool IsWindowActive(const views::Widget* widget);

// Makes the window of |widget| the active one of its profile, as a program that
// works there does (core/window/top_windows.h): the focus of the computer's
// desktop stays where it is. Nothing for the active one, whose focus would
// leave what has it inside.
void ActivateWindow(views::Widget* widget);

// A program is about to point at |page|. Its window counts as one that can be
// seen from now on; one that could not be seen until now gets active, too, as
// when a person brings it back. Returns whether that happened. A window that
// was only not active gets it with the press.
bool AttendPage(content::WebContents* page);

// A program moves the mouse in |page| from now on: that of the computer passes
// over its window without a word to the page, until a person presses there.
void TakePointer(content::WebContents* page);

// The window of |page| gets active as by ActivateWindow().
void ActivatePage(content::WebContents* page);

// A program does something with |page| that needs no pointer. A person would do
// it in an active window: |page|'s gets active when none of the profile is.
void ActInPage(content::WebContents* page);

// The window the keys for |page| go to: the active one of the page's browser
// window and of those over it, as a popup of an extension. When another window
// of the profile is active, or none, that of the page becomes it. The
// page's own popup (<select>, a date picker) and a menu never have the focus:
// the page's window hands them the keys. Null for a view without a window.
aura::WindowTreeHost* KeyboardHost(content::RenderWidgetHostView* page);

// Tells |page| and its browser window that the page is active and has the focus
// its window already has. A script's dialog answered through the API closes
// while the page is still held, so neither learns that the focus is back.
void ReturnPageFocus(content::WebContents* page);

}  // namespace luzarix::input

#endif  // LUZARIX_BROWSER_INPUT_WINDOW_FOCUS_H_
