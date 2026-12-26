// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/profile/host_data_key.h"

#include <optional>
#include <utility>
#include <vector>

#include "base/functional/bind.h"
#include "base/no_destructor.h"
#include "base/synchronization/lock.h"
#include "base/task/sequenced_task_runner.h"
#include "components/os_crypt/async/browser/key_provider.h"
#include "components/os_crypt/async/common/algorithm.mojom.h"
#include "components/os_crypt/async/common/encryptor.h"
#include "luzarix/browser/hooks/profile_keys.h"
#include "luzarix/browser/profile/data_key_provider.h"

namespace luzarix::profile {

namespace {

using KeyCallback = os_crypt_async::KeyProvider::KeyCallback;

struct Waiter {
  scoped_refptr<base::SequencedTaskRunner> runner;
  KeyCallback callback;
};

struct HostKey {
  base::Lock lock;
  bool expected = false;
  std::optional<std::array<uint8_t, 32>> key;
  std::vector<Waiter> waiters;
};

HostKey& State() {
  static base::NoDestructor<HostKey> state;
  return *state;
}

void Answer(KeyCallback callback, const std::array<uint8_t, 32>& key) {
  std::move(callback).Run(
      kDataKeyTag, os_crypt_async::Encryptor::Key(
                       key, os_crypt_async::mojom::Algorithm::kAES256GCM));
}

class HostDataKeyProvider : public os_crypt_async::KeyProvider {
 public:
  HostDataKeyProvider() = default;
  ~HostDataKeyProvider() override = default;

  void GetKey(KeyCallback callback) override {
    HostKey& state = State();
    std::optional<std::array<uint8_t, 32>> key;
    {
      base::AutoLock guard(state.lock);
      if (!state.key) {
        state.waiters.push_back({base::SequencedTaskRunner::GetCurrentDefault(),
                                 std::move(callback)});
        return;
      }
      key = state.key;
    }
    Answer(std::move(callback), *key);
  }

  bool UseForEncryption() override { return true; }
};

}  // namespace

void ExpectHostDataKey() {
  hooks::ExpectProfileKey();
  HostKey& state = State();
  base::AutoLock guard(state.lock);
  state.expected = true;
}

bool HostDataKeyExpected() {
  HostKey& state = State();
  base::AutoLock guard(state.lock);
  return state.expected;
}

std::unique_ptr<os_crypt_async::KeyProvider> MakeHostDataKeyProvider() {
  return std::make_unique<HostDataKeyProvider>();
}

void DeliverHostDataKey(const std::array<uint8_t, 32>& key) {
  HostKey& state = State();
  std::vector<Waiter> waiters;
  {
    base::AutoLock guard(state.lock);
    if (state.key) {
      return;
    }
    state.key = key;
    waiters.swap(state.waiters);
  }
  hooks::SetDefaultProfileKey(key);
  for (Waiter& waiter : waiters) {
    waiter.runner->PostTask(
        FROM_HERE, base::BindOnce(&Answer, std::move(waiter.callback), key));
  }
}

}  // namespace luzarix::profile
