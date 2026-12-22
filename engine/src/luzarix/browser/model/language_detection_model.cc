// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0

#include "luzarix/browser/model/language_detection_model.h"

#include "base/base_paths.h"
#include "base/command_line.h"
#include "base/files/file_path.h"
#include "base/files/file_util.h"
#include "base/path_service.h"
#include "build/build_config.h"

namespace luzarix::model {

namespace {

// optimization_guide::kModelOverrideSwitch; on Windows an entry is
// `<target>|<absolute path>`, elsewhere `<target>:<absolute path>`.
constexpr char kModelOverrideSwitch[] = "optimization-guide-model-override";
#if BUILDFLAG(IS_WIN)
constexpr base::FilePath::CharType kEntry[] =
    FILE_PATH_LITERAL("OPTIMIZATION_TARGET_LANGUAGE_DETECTION|");
#else
constexpr base::FilePath::CharType kEntry[] =
    FILE_PATH_LITERAL("OPTIMIZATION_TARGET_LANGUAGE_DETECTION:");
#endif

}  // namespace

void UseLanguageDetectionModel() {
  base::CommandLine* command_line = base::CommandLine::ForCurrentProcess();
  base::FilePath engine;
  if (command_line->HasSwitch(kModelOverrideSwitch) ||
      !base::PathService::Get(base::DIR_EXE, &engine)) {
    return;
  }
  const base::FilePath file = engine.AppendASCII("luzarix").AppendASCII(
      "language_detection.tflite");
  if (base::PathExists(file)) {
    command_line->AppendSwitchNative(kModelOverrideSwitch,
                                     kEntry + file.value());
  }
}

}  // namespace luzarix::model
