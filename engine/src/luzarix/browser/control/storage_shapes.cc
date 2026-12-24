// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/storage_shapes.h"

#include <utility>

#include "base/strings/strcat.h"
#include "base/strings/utf_string_conversions.h"
#include "components/services/storage/privileged/mojom/indexed_db_internals_types.mojom.h"
#include "components/services/storage/public/cpp/buckets/bucket_locator.h"
#include "content/public/browser/storage_usage_info.h"
#include "luzarix/browser/control/digest_hash.h"
#include "third_party/blink/public/common/storage_key/storage_key.h"
#include "url/origin.h"

namespace luzarix::control {

StorageShapes::Record::Record() = default;
StorageShapes::Record::~Record() = default;

StorageShapes::StorageShapes() = default;
StorageShapes::~StorageShapes() = default;

void StorageShapes::Add(const blink::StorageKey& key,
                        const std::string& kind,
                        const std::string& token) {
  if (key.origin().opaque()) {
    return;
  }
  Record& record = origins_[key.origin().Serialize()];
  record.kinds.insert(kind);
  // The storage of the site's own pages needs no partition name.
  record.tokens.insert(key.IsFirstPartyContext()
                           ? token
                           : base::StrCat({token, "\t", key.Serialize()}));
}

void StorageShapes::AddLocalStorage(
    const std::vector<content::StorageUsageInfo>& stores) {
  for (const content::StorageUsageInfo& store : stores) {
    Add(store.storage_key, "local_storage",
        "ls:" + store.storage_key.origin().Serialize());
  }
}

void StorageShapes::AddIndexedDb(
    const std::vector<storage::mojom::IdbOriginMetadataPtr>& origins) {
  for (const auto& origin : origins) {
    for (const auto& partition : origin->storage_keys) {
      for (const auto& bucket : partition->buckets) {
        const std::string place =
            bucket->bucket_locator.is_default ? "" : bucket->name + "/";
        for (const auto& database : bucket->databases) {
          Add(bucket->bucket_locator.storage_key, "indexed_db",
              base::StrCat(
                  {"idb:", place, base::UTF16ToUTF8(database->name)}));
        }
      }
    }
  }
}

base::DictValue StorageShapes::ToDict() const {
  base::DictValue storage;
  for (const auto& [origin, record] : origins_) {
    base::ListValue kinds;
    for (const std::string& kind : record.kinds) {
      kinds.Append(kind);
    }
    std::string joined;
    for (const std::string& token : record.tokens) {
      joined.append(token).push_back('\n');
    }
    storage.Set(origin, base::DictValue()
                            .Set("kinds", std::move(kinds))
                            .Set("keys", Sha256OfString(joined)));
  }
  return storage;
}

}  // namespace luzarix::control
