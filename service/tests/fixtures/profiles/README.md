# Fake profile folders

`<name>/user-data/` imitates the engine's profile folder (Chromium `user-data`) for transfer tests: data files of the
file map (preferences, Local Storage, IndexedDB of two sites, a session file), a cache file, local files (lock, crash
dump) and one file the map does not know. SQLite databases (`Network/Cookies`, `Login Data`) are created by the tests
themselves, with free pages, so that compaction is exercised.
