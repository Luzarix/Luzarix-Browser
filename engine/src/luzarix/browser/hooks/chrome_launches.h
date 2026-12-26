// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_HOOKS_CHROME_LAUNCHES_H_
#define LUZARIX_BROWSER_HOOKS_CHROME_LAUNCHES_H_

namespace base {
class CommandLine;
}

namespace luzarix::hooks {

// Adds to the browser's --enable-features / --disable-features the features
// Google launched through field trials to every Chrome of this version that
// pages or servers can see (core/chrome/launches.h): ungoogled-chromium
// applies no seed.
// Called after Chrome turned about:flags into switches and before it builds its
// feature list (ChromeFeatureListCreator::GetOrCreateMetricsServicesManager); a
// feature the command line names keeps the command line's state.
void AddChromeLaunches(base::CommandLine& command_line);

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_CHROME_LAUNCHES_H_
