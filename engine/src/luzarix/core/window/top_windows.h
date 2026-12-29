// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_CORE_WINDOW_TOP_WINDOWS_H_
#define LUZARIX_CORE_WINDOW_TOP_WINDOWS_H_

#include <map>
#include <set>
#include <vector>

#include "luzarix/core/window/activation.h"
#include "luzarix/core/window/ownership.h"

namespace luzarix::core::window {

// A window of the browser that stands on a desktop by itself: a browser window,
// a bubble, the popup of an extension.
class TopWindow {
 public:
  virtual WindowId Handle() const = 0;

  // Whether it is shown and of the kind that gets active.
  virtual bool MayBeActive() const = 0;

  // Whether the computer's desktop has it as the active one.
  virtual bool IsActiveOnDesktop() const = 0;

  // The browser and its pages learn that the window is, or is not, the active
  // one.
  virtual void TellActive(bool active) = 0;

  // With |attended| the window counts as one that can be seen, whatever covers
  // it and also when it is minimised; without, as the desktop has it.
  virtual void TellAttended(bool attended) = 0;

 protected:
  virtual ~TopWindow() = default;
};

// The top windows of a host: which of them are active, and who says so.
//
// A page learns whether its window is active and can be seen, and a person
// presses only in one that is and can. The windows of a profile a program works
// in may be anywhere: never shown at all, behind the windows of the person who
// does something else meanwhile, or minimised. So the profile's windows follow
// the computer's desktop only while a person works in them. From a program's
// first act - and a profile is opened by one - until a person presses a key or
// a button there, they are *attended*: in sight, and one of them is active, as
// on a desktop of the profile's own. The computer's desktop is not touched.
// Once the program has moved the mouse there, that of the computer only passes
// by: a page has one pointer, which never jumps from one place to another.
//
// Every call that tells a window something may close it or others.
class TopWindows {
 public:
  using Lookup = Ownership::Lookup;

  // |shown|: the windows stand on the computer's desktop. Offscreen no person
  // can work in them. |owner_of| tells the window that owns another, 0 for
  // none.
  TopWindows(bool shown, Lookup owner_of);
  TopWindows(const TopWindows&) = delete;
  TopWindows& operator=(const TopWindows&) = delete;
  ~TopWindows();

  // Tells the desktop of a browser window, 0 for a window it does not know:
  // each profile has one of its own, so that no window of one takes the focus
  // from a page of another. Null forgets the last finder.
  void SetDesktopFinder(Lookup finder);

  // |window| appears.
  void Add(TopWindow& window);
  // |window| is gone.
  void Remove(const TopWindow& window);
  // |window| is about to go: the next one of its desktop gets active first.
  void Close(TopWindow& window);
  // The same for a window that was hidden meanwhile.
  void LeaveIfHidden(WindowId handle);

  // An attended window gets active, or the next one of its desktop does.
  void Activate(TopWindow& window);
  void Deactivate(TopWindow& window);
  bool IsActive(WindowId handle) const;
  // Whether some window of the desktop of |handle| is active.
  bool HasActive(WindowId handle) const;

  // The computer's desktop activated |window| or another one instead. Returns
  // whether the browser is to be told by the caller; the rest is done here.
  bool FollowDesktop(TopWindow& window, bool active);

  bool IsAttended(WindowId handle) const;
  // Somebody acts in the window |handle|.
  void PersonActs(WindowId handle);
  void ProgramActs(WindowId handle);
  void ProgramPoints(WindowId handle);
  // Whether the mouse of |handle| is the program's.
  bool HasProgramsPointer(WindowId handle) const;

  // The window an attended |handle| opens over, wherever that stands among the
  // others of the computer's desktop: its first owner, else the one its desktop
  // had active. 0 for a window that opens in front: a person works here, or it
  // is the first of its desktop.
  WindowId OpensOver(WindowId handle) const;
  bool AreOfOneDesktop(WindowId one, WindowId other) const;

 private:
  TopWindow* Find(WindowId handle) const;
  // The window that gets active after |handle|; 0 without one.
  WindowId NextAfter(WindowId handle) const;
  std::vector<WindowId> WindowsOn(WindowId desktop) const;
  void TellAttended(WindowId desktop, bool attended);

  const bool shown_;
  Ownership ownership_;
  std::map<WindowId, TopWindow*> windows_;
  std::set<WindowId> closing_;
  // The desktops a person works on, and those a program moves the mouse on.
  std::set<WindowId> with_person_;
  std::set<WindowId> with_programs_pointer_;
  Activation activation_;
};

}  // namespace luzarix::core::window

#endif  // LUZARIX_CORE_WINDOW_TOP_WINDOWS_H_
