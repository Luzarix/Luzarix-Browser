// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/storage_compact.h"

#include <cstdint>
#include <utility>

#include "base/barrier_closure.h"
#include "base/files/file_path.h"
#include "base/files/file_util.h"
#include "base/functional/bind.h"
#include "base/memory/scoped_refptr.h"
#include "base/task/bind_post_task.h"
#include "base/task/thread_pool.h"
#include "base/values.h"
#include "chrome/browser/profiles/profile.h"
#include "components/services/storage/public/mojom/local_storage_control.mojom.h"
#include "content/public/browser/browser_task_traits.h"
#include "content/public/browser/browser_thread.h"
#include "content/public/browser/storage_partition.h"
#include "mojo/public/cpp/bindings/callback_helpers.h"
#include "storage/browser/quota/quota_client_type.h"
#include "storage/browser/quota/quota_manager.h"

namespace luzarix::control {

namespace {

// The databases below, in the folder of a storage partition.
constexpr base::FilePath::StringViewType kDatabases[] = {
    FILE_PATH_LITERAL("Local Storage"),
    FILE_PATH_LITERAL("Service Worker/Database"),
    FILE_PATH_LITERAL("File System/Origins"),
};

int64_t SizeOfDatabases(const base::FilePath& partition) {
  int64_t size = 0;
  for (const base::FilePath::StringViewType name : kDatabases) {
    size += base::ComputeDirectorySize(partition.Append(name));
  }
  return size;
}

void MeasureDatabases(const base::FilePath& partition,
                      base::OnceCallback<void(int64_t)> done) {
  base::ThreadPool::PostTaskAndReplyWithResult(
      FROM_HERE, {base::MayBlock(), base::TaskPriority::USER_VISIBLE},
      base::BindOnce(&SizeOfDatabases, partition), std::move(done));
}

void RewriteDatabases(base::WeakPtr<Profile> profile, base::OnceClosure done) {
  if (!profile) {
    std::move(done).Run();
    return;
  }
  content::StoragePartition* partition = profile->GetDefaultStoragePartition();
  // An answer that never comes (the storage service ended) counts as done.
  auto barrier = base::BarrierClosure(
      2, base::BindPostTaskToCurrentDefault(std::move(done)));
  partition->GetLocalStorageControl()->CleanUpStorage(
      mojo::WrapCallbackWithDefaultInvokeIfNotRun(
          base::OnceClosure(barrier)));
  content::GetIOThreadTaskRunner({})->PostTask(
      FROM_HERE,
      base::BindOnce(
          &storage::QuotaManager::PerformStorageCleanup,
          base::WrapRefCounted(partition->GetQuotaManager()),
          storage::QuotaClientTypes{storage::QuotaClientType::kServiceWorker,
                                    storage::QuotaClientType::kFileSystem},
          mojo::WrapCallbackWithDefaultInvokeIfNotRun(
              base::OnceClosure(barrier))));
}

void ReplyWithSizes(int64_t before, RpcReplyCallback reply, int64_t after) {
  std::move(reply).Run(base::DictValue()
                           .Set("before_bytes", static_cast<double>(before))
                           .Set("after_bytes", static_cast<double>(after)));
}

}  // namespace

void CompactStorage(Profile* profile, RpcReplyCallback reply) {
  const base::FilePath folder =
      profile->GetDefaultStoragePartition()->GetPath();
  MeasureDatabases(
      folder,
      base::BindOnce(
          [](base::WeakPtr<Profile> target, const base::FilePath& partition,
             RpcReplyCallback cb, int64_t before) {
            RewriteDatabases(
                target,
                base::BindOnce(&MeasureDatabases, partition,
                               base::BindOnce(&ReplyWithSizes, before,
                                              std::move(cb))));
          },
          profile->GetWeakPtr(), folder, std::move(reply)));
}

}  // namespace luzarix::control
