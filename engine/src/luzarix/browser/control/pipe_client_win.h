// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#ifndef LUZARIX_BROWSER_CONTROL_PIPE_CLIENT_WIN_H_
#define LUZARIX_BROWSER_CONTROL_PIPE_CLIENT_WIN_H_

#include <memory>
#include <string>

#include "base/functional/callback.h"
#include "base/memory/scoped_refptr.h"
#include "base/task/sequenced_task_runner.h"
#include "base/task/single_thread_task_runner.h"

namespace luzarix::control {

// Overlapped Windows named-pipe client for the line-delimited JSON-RPC channel
// `lbc/1` (up to 4 MiB per line). A dedicated thread reads, another writes;
// both hold the pipe through a shared, reference-counted state, so a write
// queued before Close() never touches a destroyed client.
class PipeClientWin {
 public:
  using LineCallback = base::RepeatingCallback<void(std::string)>;
  using ClosedCallback = base::OnceClosure;

  static std::unique_ptr<PipeClientWin> Connect(
      const std::string& pipe_name,
      scoped_refptr<base::SequencedTaskRunner> caller_runner,
      LineCallback on_line,
      ClosedCallback on_closed);

  PipeClientWin(const PipeClientWin&) = delete;
  PipeClientWin& operator=(const PipeClientWin&) = delete;
  ~PipeClientWin();

  void SendLine(std::string line);
  void Close();

  class Channel;

 private:
  explicit PipeClientWin(scoped_refptr<Channel> channel);

  scoped_refptr<Channel> channel_;
  scoped_refptr<base::SingleThreadTaskRunner> writer_runner_;
};

}  // namespace luzarix::control

#endif  // LUZARIX_BROWSER_CONTROL_PIPE_CLIENT_WIN_H_
