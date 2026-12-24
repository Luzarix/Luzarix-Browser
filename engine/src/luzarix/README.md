# //luzarix

The Luzarix component of the engine. `engine/build/apply.py` copies this folder to `src/luzarix` of the Chromium
tree; Chromium files only get short hooks that call into it (`engine/patches/luzarix/`).

- `core/` — pure C++ (standard library only): device model structs, the profile seed's streams, user agent, Client
  Hints and ANGLE strings, keyboard layouts. Built and tested without Chromium:

  ```
  cmake -S engine/src/luzarix/core -B <build dir> -G "Visual Studio 18 2026" -A x64
  cmake --build <build dir> --config Release
  ctest --test-dir <build dir> -C Release
  ```

- `graphics/` — what ANGLE and Dawn call in the GPU process; ANGLE's library links it, so it knows the core and the
  system alone.
- `common/`, `browser/`, `renderer/`, `network/`, `automation/` — code inside Chromium processes, each folder with
  its `BUILD.gn` and `DEPS` (include rules; `core/` may include nothing from Chromium).
- `test/` — tests mirroring the folders above.
