// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/control/pipe_client_win.h"

#include <windows.h>

#include <array>
#include <atomic>
#include <utility>

#include "base/containers/span.h"
#include "base/functional/bind.h"
#include "base/logging.h"
#include "base/memory/ref_counted.h"
#include "base/strings/utf_string_conversions.h"
#include "base/task/single_thread_task_runner_thread_mode.h"
#include "base/task/thread_pool.h"
#include "base/win/scoped_handle.h"

namespace luzarix::control {

namespace {

constexpr size_t kMaxFrameBytes = 4 * 1024 * 1024;
constexpr DWORD kWaitPipeMs = 5000;

// The reader blocks for the channel's whole life and a write may wait on the
// service: neither may hold up the browser's shutdown.
constexpr base::TaskTraits kIoTraits = {
    base::MayBlock(), base::TaskPriority::USER_BLOCKING,
    base::TaskShutdownBehavior::CONTINUE_ON_SHUTDOWN};

base::win::ScopedHandle OpenOverlappedPipe(const std::wstring& path) {
  for (int attempt = 0; attempt < 20; ++attempt) {
    HANDLE raw =
        ::CreateFileW(path.c_str(), GENERIC_READ | GENERIC_WRITE, 0, nullptr,
                      OPEN_EXISTING, FILE_FLAG_OVERLAPPED, nullptr);
    if (raw != INVALID_HANDLE_VALUE) {
      return base::win::ScopedHandle(raw);
    }
    if (::GetLastError() != ERROR_PIPE_BUSY ||
        !::WaitNamedPipeW(path.c_str(), kWaitPipeMs)) {
      break;
    }
  }
  return base::win::ScopedHandle();
}

// One overlapped operation, waited for; the bytes moved (0: failed, closed).
DWORD Transfer(HANDLE pipe,
               base::span<char> read,
               base::span<const char> write) {
  base::win::ScopedHandle event(::CreateEventW(nullptr, TRUE, FALSE, nullptr));
  OVERLAPPED overlapped = {};
  overlapped.hEvent = event.get();
  DWORD moved = 0;
  BOOL ok =
      read.empty()
          ? ::WriteFile(pipe, write.data(), static_cast<DWORD>(write.size()),
                        &moved, &overlapped)
          : ::ReadFile(pipe, read.data(), static_cast<DWORD>(read.size()),
                       &moved, &overlapped);
  if (!ok && ::GetLastError() == ERROR_IO_PENDING) {
    ok = ::GetOverlappedResult(pipe, &overlapped, &moved, TRUE);
  }
  return ok ? moved : 0;
}

}  // namespace

// The pipe and the callbacks, shared by the client, its reader and writer.
class PipeClientWin::Channel : public base::RefCountedThreadSafe<Channel> {
 public:
  Channel(base::win::ScopedHandle pipe,
          scoped_refptr<base::SequencedTaskRunner> caller_runner,
          LineCallback on_line,
          ClosedCallback on_closed)
      : pipe_(std::move(pipe)),
        caller_runner_(std::move(caller_runner)),
        on_line_(std::move(on_line)),
        on_closed_(std::move(on_closed)) {}

  // On the reader's own thread until the channel closes.
  void ReadLoop() {
    std::string pending;
    std::array<char, 16384> chunk = {};
    while (!stopping_.load(std::memory_order_acquire)) {
      const DWORD got = Transfer(pipe_.get(), chunk, {});
      if (got == 0) {
        break;
      }
      pending.append(base::span(chunk).first(got).data(), got);
      if (!DispatchLines(pending)) {
        break;
      }
    }
    if (!stopping_.load(std::memory_order_acquire)) {
      caller_runner_->PostTask(FROM_HERE, std::move(on_closed_));
    }
  }

  void Write(std::string payload) {
    base::span<const char> rest(payload);
    while (!rest.empty() && !stopping_.load(std::memory_order_acquire)) {
      const DWORD wrote = Transfer(pipe_.get(), {}, rest);
      if (wrote == 0) {
        return;
      }
      rest = rest.subspan(wrote);
    }
  }

  void Stop() {
    if (!stopping_.exchange(true, std::memory_order_acq_rel)) {
      ::CancelIoEx(pipe_.get(), nullptr);
    }
  }

  bool stopping() const { return stopping_.load(std::memory_order_acquire); }

 private:
  friend class base::RefCountedThreadSafe<Channel>;
  ~Channel() = default;

  bool DispatchLines(std::string& buffer) {
    size_t newline = 0;
    while ((newline = buffer.find('\n')) != std::string::npos) {
      if (newline > kMaxFrameBytes) {
        return false;
      }
      std::string line = buffer.substr(0, newline);
      if (!line.empty() && line.back() == '\r') {
        line.pop_back();
      }
      buffer.erase(0, newline + 1);
      caller_runner_->PostTask(FROM_HERE,
                               base::BindOnce(on_line_, std::move(line)));
    }
    return buffer.size() <= kMaxFrameBytes;
  }

  base::win::ScopedHandle pipe_;
  std::atomic<bool> stopping_{false};
  scoped_refptr<base::SequencedTaskRunner> caller_runner_;
  LineCallback on_line_;
  ClosedCallback on_closed_;
};

// static
std::unique_ptr<PipeClientWin> PipeClientWin::Connect(
    const std::string& pipe_name,
    scoped_refptr<base::SequencedTaskRunner> caller_runner,
    LineCallback on_line,
    ClosedCallback on_closed) {
  base::win::ScopedHandle handle =
      OpenOverlappedPipe(base::UTF8ToWide(pipe_name));
  if (!handle.is_valid()) {
    LOG(ERROR) << "luzarix: could not open control channel " << pipe_name;
    return nullptr;
  }
  auto channel =
      base::MakeRefCounted<Channel>(std::move(handle), std::move(caller_runner),
                                    std::move(on_line), std::move(on_closed));
  base::ThreadPool::CreateSingleThreadTaskRunner(
      kIoTraits, base::SingleThreadTaskRunnerThreadMode::DEDICATED)
      ->PostTask(FROM_HERE, base::BindOnce(&Channel::ReadLoop, channel));
  return std::unique_ptr<PipeClientWin>(new PipeClientWin(std::move(channel)));
}

PipeClientWin::PipeClientWin(scoped_refptr<Channel> channel)
    : channel_(std::move(channel)),
      writer_runner_(base::ThreadPool::CreateSingleThreadTaskRunner(
          kIoTraits,
          base::SingleThreadTaskRunnerThreadMode::DEDICATED)) {}

PipeClientWin::~PipeClientWin() {
  Close();
}

void PipeClientWin::SendLine(std::string line) {
  if (channel_->stopping()) {
    return;
  }
  line.push_back('\n');
  writer_runner_->PostTask(
      FROM_HERE, base::BindOnce(&Channel::Write, channel_, std::move(line)));
}

void PipeClientWin::Close() {
  channel_->Stop();
}

}  // namespace luzarix::control
