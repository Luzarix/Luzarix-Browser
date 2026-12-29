# Copyright 2026 The Luzarix Browser Authors
# SPDX-License-Identifier: Apache-2.0

# Local build of the pure core and its tests, without Chromium (Chromium itself builds core/ through BUILD.gn).
# The include root is engine/src, so includes read "luzarix/core/..." as inside the Chromium tree; the tests'
# "testing/gtest/include/gtest/gtest.h" is mapped to GoogleTest by a shim folder.

cmake_minimum_required(VERSION 3.24)
project(luzarix_core LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)
if(MSVC)
  set(LUZARIX_WARNINGS /W4 /WX /utf-8 /permissive-)
else()
  set(LUZARIX_WARNINGS -Wall -Wextra -Werror)
endif()

include(FetchContent)
FetchContent_Declare(
  googletest
  URL https://github.com/google/googletest/archive/refs/tags/v1.18.0.tar.gz
  URL_HASH SHA256=6e3191c1455468b3fc35a417fb565c1c5071aee1b7e7f85e30cf48a98d37d8b5
  DOWNLOAD_EXTRACT_TIMESTAMP TRUE)
set(gtest_force_shared_crt ON CACHE BOOL "" FORCE)
set(INSTALL_GTEST OFF CACHE BOOL "" FORCE)
FetchContent_MakeAvailable(googletest)

get_filename_component(LUZARIX_SRC_ROOT "${CMAKE_CURRENT_SOURCE_DIR}/../.." ABSOLUTE)
set(LUZARIX_TEST_DIR "${LUZARIX_SRC_ROOT}/luzarix/test/core")

add_library(luzarix_core STATIC
  ai/on_device_model.cc
  audio/audio_output.cc
  chrome/feature_switches.cc
  chrome/windows_programs.cc
  cpu/processors.cc
  device_model.cc
  fonts/font_names.cc
  frames/overlay.cc
  frames/overlay_stack.cc
  frames/ring_writer.cc
  frames/window_stack.cc
  gpu/driver_filtering.cc
  gpu/webgl_parameters.cc
  gpu/webgpu_limits.cc
  keyboard/keyboard_layout.cc
  keyboard/layout_en_us.cc
  media/media_devices.cc
  media/protected_video.cc
  network/request_rules.cc
  screen/input_class.cc
  screen/page_screens.cc
  seed/seed.cc
  speech/voices.cc
  strings/angle_renderer.cc
  strings/client_hints.cc
  strings/update_system.cc
  strings/user_agent.cc
  tracer/roles.cc
  tracer/text.cc
  window/activation.cc
  window/ownership.cc
  window/top_windows.cc
)
target_include_directories(luzarix_core PUBLIC "${LUZARIX_SRC_ROOT}")
target_compile_options(luzarix_core PRIVATE ${LUZARIX_WARNINGS})

add_executable(luzarix_core_unittests
  ${LUZARIX_TEST_DIR}/ai/on_device_model_unittest.cc
  ${LUZARIX_TEST_DIR}/chrome/feature_switches_unittest.cc
  ${LUZARIX_TEST_DIR}/chrome/windows_programs_unittest.cc
  ${LUZARIX_TEST_DIR}/cpu/processors_unittest.cc
  ${LUZARIX_TEST_DIR}/device_model_unittest.cc
  ${LUZARIX_TEST_DIR}/fonts/font_names_unittest.cc
  ${LUZARIX_TEST_DIR}/frames/overlay_stack_unittest.cc
  ${LUZARIX_TEST_DIR}/frames/overlay_unittest.cc
  ${LUZARIX_TEST_DIR}/frames/ring_writer_unittest.cc
  ${LUZARIX_TEST_DIR}/frames/window_stack_unittest.cc
  ${LUZARIX_TEST_DIR}/gpu/driver_filtering_unittest.cc
  ${LUZARIX_TEST_DIR}/gpu/webgl_parameters_unittest.cc
  ${LUZARIX_TEST_DIR}/gpu/webgpu_limits_unittest.cc
  ${LUZARIX_TEST_DIR}/keyboard/keyboard_layout_unittest.cc
  ${LUZARIX_TEST_DIR}/media/media_devices_unittest.cc
  ${LUZARIX_TEST_DIR}/media/protected_video_unittest.cc
  ${LUZARIX_TEST_DIR}/network/request_rules_unittest.cc
  ${LUZARIX_TEST_DIR}/screen/input_class_unittest.cc
  ${LUZARIX_TEST_DIR}/screen/page_screens_unittest.cc
  ${LUZARIX_TEST_DIR}/seed/seed_unittest.cc
  ${LUZARIX_TEST_DIR}/speech/voices_unittest.cc
  ${LUZARIX_TEST_DIR}/strings/angle_renderer_unittest.cc
  ${LUZARIX_TEST_DIR}/strings/client_hints_unittest.cc
  ${LUZARIX_TEST_DIR}/strings/update_system_unittest.cc
  ${LUZARIX_TEST_DIR}/strings/user_agent_unittest.cc
  ${LUZARIX_TEST_DIR}/tracer/tracer_text_unittest.cc
  ${LUZARIX_TEST_DIR}/window/activation_unittest.cc
  ${LUZARIX_TEST_DIR}/window/top_windows_unittest.cc
)
target_include_directories(luzarix_core_unittests PRIVATE "${LUZARIX_TEST_DIR}/shim")
target_link_libraries(luzarix_core_unittests PRIVATE luzarix_core GTest::gtest_main)
target_compile_options(luzarix_core_unittests PRIVATE ${LUZARIX_WARNINGS})

enable_testing()
include(GoogleTest)
# The build asks the program for its list of tests; on a busy PC the default 5 s are not enough to start it.
gtest_discover_tests(luzarix_core_unittests DISCOVERY_TIMEOUT 120)
