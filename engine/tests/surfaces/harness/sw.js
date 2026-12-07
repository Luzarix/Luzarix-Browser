// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// A service worker: started by the browser process with its own parameters.

importScripts('/probes.js');
self.addEventListener('install', (event) => event.waitUntil(luzarixRun('service')));
