"""The anchored edits of `40-window/exact-timers.patch`: the timers of a page a program works in are as exact as those of a
page in front.

Windows 11 manages by itself whether a process gets the timers it asks for, and may refuse them to a program whose
windows are out of the user's sight: in a minimised window a timer of 4 ms took 15 now and then (2026-12-28 and 29), 5 in
front. In Chrome no page sees this, as the pages of such a window are hidden and wait a second each time. Here a page may
be in sight all the same (`attended-windows.patch`), so Windows is told to leave the timers of its process alone as long
as Chrome gives it the priority of a page in sight."""

PATCH = "luzarix/40-window/exact-timers.patch"

LAUNCHED = """    const base::LaunchOptions* options) {
  CHECK(CurrentlyOnProcessLauncherTaskRunner(), base::NotFatalUntil::M159);
"""
PRIORITY = "    process.SetPriority(priority);\n"

EDITS = {
    "content/browser/child_process_launcher_helper_win.cc": [
        ("  first_time = false;\n  return true;\n}\n",
         "  first_time = false;\n  return true;\n}\n\n"
         "// Luzarix: whether Windows may make the timers of a process coarse when the\n"
         "// browser's windows are covered or minimised.\n"
         "void KeepTimersExact(const base::Process& process, bool exact) {\n"
         "  base::win::SetProcessTimerThrottleState(\n"
         "      process.Handle(), exact ? base::win::ProcessPowerState::kDisabled\n"
         "                              : base::win::ProcessPowerState::kUnset);\n"
         "}\n"),
        (LAUNCHED,
         LAUNCHED +
         "  // Luzarix: a page is in sight until Chrome says otherwise.\n"
         "  if (process.process.IsValid() &&\n"
         "      GetProcessType() == switches::kRendererProcess) {\n"
         "    KeepTimersExact(process.process, true);\n  }\n"),
        (PRIORITY,
         PRIORITY +
         "    // Luzarix\n"
         "    KeepTimersExact(process,\n"
         "                    priority != base::Process::Priority::kBestEffort);\n"),
    ],
}
