# 0027 — A program works in a window that is in sight

- Status: accepted
- Date: 2026-12-28

## Context

Automation and people share one computer. A profile with a window of its own runs its scenario behind the user's other
programs, or minimised, and Chrome tells every page the truth about that: `document.hasFocus()` is false, the page is
`hidden` once its window is covered or minimised, a minimised one is 160 by 28 pixels large and is not drawn. A person
presses only in a window they see, and Windows gives a window the focus before it gets the press. So a press in a page
that is hidden, or has no focus, is one no person has made.

Measured on 2026-12-28 with Google Chrome 159.0.8154.113 and the engine of 0.1.1 on a desktop with a second program:

- When a person comes back to the window the page gets `visibilitychange`, `focus` and then `pointerdown`, in this order.
- An input of the API found the page of an inactive window without the focus, and did not reach a minimised one at all.
- Chrome asks Windows for the foreground with every press on a page. Windows refuses it to a program in the background,
  and then the page stays without the focus; or it agrees, and takes the focus from the person at the computer.
- The browser window came up over the other program with the first press, and so did every list and menu it opened.

Offscreen windows were not concerned: they have an activation of their own.

Three ways were open:

- **Bring the window to the front for each input.** The user could not work beside it, and two profiles would take the
  focus from each other.
- **Change what a page reads** (`hasFocus()`, `visibilityState`). Each value has others beside it: events, frames,
  timers, the sizes of the window, `:focus`. One forgotten contradicts the rest.
- **Tell the browser itself that the window is in front**, above everything that follows from it.

## Decision

The engine keeps for each profile who works in its windows: a program or a person.

- While a program does, the profile's windows are *attended*. Each counts as in sight whatever covers it, also when it is
  minimised: it keeps its place and size, is drawn, and its pages are visible. One of them is the active one, as on a
  desktop of the profile's own. All of this is decided in the window code (`HWNDMessageHandler`), so the browser, its
  pages, their frames and timers follow by themselves.
- The computer's desktop is not touched: the program in front stays there and keeps the keyboard.
- A profile begins attended, because a program opens it. A press or a key of a person in one of its windows ends it, and
  Chrome's own behaviour is back: the page learns when its user turns to another program.
- When a program goes on after a person, the window comes into sight and gets the focus first. Had it been hidden, the
  press waits 0.4 to 0.9 seconds, as a person looks at a window they have just brought back.
- What a program opens - a list, a menu, a question, another window - comes up right over the window it belongs to and
  stays under what the user has in front. Over a minimised window it is there for the program only, until the window is
  back. The first window of a profile opens in front, as Windows lets it.
- A window that a program or its page gives another size, or the whole screen, stays where it is among the others. Windows
  has neither for a minimised one: it comes back from the taskbar, under everything the user has.
- A page has one pointer. Once a program moves it, the mouse of the computer passes over the window without a word to
  the page, which would see it jump between two places. A press of a person gives it back.
- Moving a window by its title bar, the wheel over it and the keys that switch programs are no work in a page.

`engine/build/attention_check.py` plays all of it with a second program on the desktop. It blocks a release.

## Consequences

- A covered or minimised window of an attended profile costs as much as one in front, as an offscreen window does. Once
  its user has pressed in it, Chrome saves on it again.
- A person who only looks at a window that a program works in does not change anything for its page.
