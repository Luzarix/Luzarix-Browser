// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_STORAGE_SHAPES_H_
#define LUZARIX_BROWSER_CONTROL_STORAGE_SHAPES_H_

#include <map>
#include <set>
#include <string>
#include <vector>

#include "base/values.h"
#include "components/services/storage/privileged/mojom/indexed_db_internals_types.mojom-forward.h"

namespace blink {
class StorageKey;
}

namespace content {
struct StorageUsageInfo;
}

namespace luzarix::control {

// `storage` of the continuity digest: per origin the kinds of storage present
// and one hash over what is there: each Local Storage and each storage bucket
// with IndexedDB. Storage of an origin embedded in other sites is partitioned
// by the embedding site; each partition counts of its own.
class StorageShapes {
 public:
  StorageShapes();
  ~StorageShapes();

  void AddLocalStorage(const std::vector<content::StorageUsageInfo>& stores);
  void AddIndexedDb(
      const std::vector<storage::mojom::IdbOriginMetadataPtr>& origins);

  base::DictValue ToDict() const;

 private:
  struct Record {
    Record();
    ~Record();

    std::set<std::string> kinds;
    std::set<std::string> tokens;
  };

  void Add(const blink::StorageKey& key,
           const std::string& kind,
           const std::string& token);

  std::map<std::string, Record> origins_;
};

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_STORAGE_SHAPES_H_
