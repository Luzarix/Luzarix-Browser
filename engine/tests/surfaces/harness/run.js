// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
//
// Runs every registered probe in this context (a window or a worker) and posts the results to /report of the
// context's own origin. Probes register in self.LUZARIX_PROBES: name -> async (context) => value.

// A probe that does not settle in this time gives {error: "timeout"}: one stuck API (a GPU adapter while every
// context asks for one) names itself instead of costing the context its whole report.
const PROBE_TIMEOUT_MS = 20000;

self.luzarixRun = async (context, extra = {}) => {
  const results = {};
  for (const name of Object.keys(self.LUZARIX_PROBES || {}).sort()) {
    let timer;
    const timeout = new Promise((resolve) => {
      timer = setTimeout(() => resolve({error: 'timeout'}), PROBE_TIMEOUT_MS);
    });
    try {
      results[name] = await Promise.race([self.LUZARIX_PROBES[name](context), timeout]);
    } catch (error) {
      results[name] = {error: String((error && error.stack) || error)};
    } finally {
      clearTimeout(timer);
    }
  }
  const body = JSON.stringify({context, origin: self.location.origin, ...extra, results});
  await fetch('/report', {method: 'POST', body});
};

// Helpers shared by the probes.
self.luzarixHex = async (bytes) => {
  const digest = await crypto.subtle.digest('SHA-256', bytes);
  return Array.from(new Uint8Array(digest), (b) => b.toString(16).padStart(2, '0')).join('');
};

self.luzarixBase64 = (bytes) => {
  const view = new Uint8Array(bytes.buffer || bytes);
  let text = '';
  for (let i = 0; i < view.length; i += 0x8000) {
    text += String.fromCharCode.apply(null, view.subarray(i, i + 0x8000));
  }
  return btoa(text);
};
