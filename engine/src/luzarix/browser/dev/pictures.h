// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_DEV_PICTURES_H_
#define LUZARIX_BROWSER_DEV_PICTURES_H_

#include <string>

#include "base/files/file_path.h"

namespace luzarix::dev {

// Pictures every shown window from its compositor (<name>-<n>.png) and every
// shown page or popup view from its surface (<name>-view-<n>.png), with an
// index <name>.json of their screen bounds and named child windows. The files
// are written in the background.
void TakePictures(const base::FilePath& output, const std::string& name);

}  // namespace luzarix::dev

#endif  // LUZARIX_BROWSER_DEV_PICTURES_H_
