// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// Row 36: the web API set of a realm (every global, the members of every interface and namespace) in a window, a
// dedicated, a shared and a service worker. The same file is the page's script and the workers'.

(() => {
  const STATIC_SKIP = new Set(['length', 'name', 'prototype', 'arguments', 'caller']);

  const realm = () => {
    const names = Object.getOwnPropertyNames(self).filter((name) => !/^\d+$/.test(name)).sort();
    const interfaces = {};
    for (const name of names) {
      if (!/^[A-Z]/.test(name) && name !== 'console' && name !== 'chrome') {
        continue;
      }
      let value;
      try {
        value = self[name];
      } catch {
        continue;
      }
      if (typeof value === 'function' && value.prototype) {
        let parent = null;
        try {
          parent = Object.getPrototypeOf(value.prototype).constructor.name;
        } catch {}
        const own = Object.getOwnPropertyNames(value.prototype).map((member) => `p.${member}`);
        const statics = Object.getOwnPropertyNames(value).filter((m) => !STATIC_SKIP.has(m)).map((m) => `s.${m}`);
        interfaces[name] = {parent, members: [...own, ...statics].sort()};
      } else if (value && typeof value === 'object') {
        interfaces[name] = {parent: null, members: Object.getOwnPropertyNames(value).map((m) => `n.${m}`).sort()};
      }
    }
    return {names, interfaces};
  };

  if (typeof WorkerGlobalScope !== 'undefined' && self instanceof WorkerGlobalScope) {
    if (typeof SharedWorkerGlobalScope !== 'undefined' && self instanceof SharedWorkerGlobalScope) {
      self.onconnect = (event) => event.ports[0].postMessage(realm());
    } else if (typeof ServiceWorkerGlobalScope !== 'undefined' && self instanceof ServiceWorkerGlobalScope) {
      self.addEventListener('install', () => self.skipWaiting());
      self.addEventListener('activate', (event) => event.waitUntil(self.clients.claim()));
      self.addEventListener('message', (event) => event.ports[0].postMessage(realm()));
    } else {
      self.postMessage(realm());
    }
    return;
  }

  const within = (promise, ms) => Promise.race([promise, new Promise((resolve) => setTimeout(() => resolve(null), ms))]);
  const dedicated = () => new Promise((resolve) => {
    const worker = new Worker('/surface.js');
    worker.onmessage = (event) => {
      resolve(event.data);
      worker.terminate();
    };
    worker.onerror = () => resolve(null);
  });
  const shared = () => new Promise((resolve) => {
    const worker = new SharedWorker('/surface.js', {name: 'chrome-surface'});
    worker.port.onmessage = (event) => resolve(event.data);
    worker.port.start();
  });
  const service = async () => {
    const registration = await navigator.serviceWorker.register('/surface.js', {scope: '/'});
    const active = registration.active || await new Promise((resolve) => {
      const installing = registration.installing || registration.waiting;
      installing.addEventListener('statechange', () => installing.state === 'activated' && resolve(installing));
    });
    const channel = new MessageChannel();
    const answer = new Promise((resolve) => (channel.port1.onmessage = (event) => resolve(event.data)));
    active.postMessage('realm', [channel.port2]);
    const result = await answer;
    await registration.unregister();
    return result;
  };

  (async () => {
    const report = {window: realm()};
    report.dedicated = await within(dedicated(), 15000);
    report.shared = await within(shared(), 15000);
    report.service = await within(service().catch(() => null), 15000);
    await fetch('/report', {method: 'POST', body: JSON.stringify(report)});
  })();
})();
