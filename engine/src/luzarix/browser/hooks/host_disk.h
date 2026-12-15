// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_HOOKS_HOST_DISK_H_
#define LUZARIX_BROWSER_HOOKS_HOST_DISK_H_

#include <cstdint>
#include <optional>

// The disk of the host's device model (row 20): the storage quota a page sees
// (`navigator.storage.estimate()`) is a share of the disk's size, so the quota
// manager asks here for the total size instead of the volume's. The real free
// space still limits what a site can store, as on a device whose disk is that
// size and that full. //base only: //storage depends on it.
namespace luzarix::hooks {

// Set once the host's first context is open.
void SetHostDiskBytes(std::optional<int64_t> bytes);

std::optional<int64_t> HostDiskBytes();

}  // namespace luzarix::hooks

#endif  // LUZARIX_BROWSER_HOOKS_HOST_DISK_H_
