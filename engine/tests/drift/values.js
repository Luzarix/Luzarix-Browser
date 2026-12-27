// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// Every plain value a page reads from the objects that describe the browser and the computer. The objects are walked,
// not listed member by member: an attribute a later Chrome adds is read without anyone knowing of it.

(self.LUZARIX_PROBES ||= {}).values = async () => {
  const plain = (value) => value === null || !['object', 'function', 'symbol'].includes(typeof value);
  const read = (owner, depth) => {
    const values = {};
    for (const name in owner) {
      let value;
      try {
        value = owner[name];
      } catch (error) {
        values[name] = `throws ${error.name}`;
        continue;
      }
      if (plain(value)) {
        values[name] = String(value);
      } else if (typeof value === 'object' && depth > 0) {
        values[name] = Array.isArray(value) ? value.map(String) : read(value, depth - 1);
      }
    }
    return values;
  };
  const answers = {navigator: read(navigator, 1)};
  answers.realm = {secure: self.isSecureContext, isolated: self.crossOriginIsolated,
    origin_agent: self.originAgentCluster ?? null, ancestors: self.location.ancestorOrigins?.length ?? null};
  answers.memory = performance.memory ? {limit: performance.memory.jsHeapSizeLimit} : null;
  answers.entry_types = [...PerformanceObserver.supportedEntryTypes];
  answers.intl = {...Intl.DateTimeFormat().resolvedOptions(), date: new Date(0).toString(),
    number: (1234.5).toLocaleString()};
  answers.intl_sizes = Object.fromEntries(['calendar', 'collation', 'currency', 'numberingSystem', 'timeZone', 'unit']
    .map((key) => [key, Intl.supportedValuesOf(key).length]));
  const failing = [() => null.x, () => undefined.y(), () => new Array(-1), () => JSON.parse('{'),
    () => (1).toFixed(200), () => structuredClone(() => 0), () => new URL('x'), () => atob('*'), () => BigInt(1.5),
    () => new RegExp('[')];
  answers.errors = failing.map((call) => {
    try {
      return `gave ${call()}`;
    } catch (error) {
      return `${error.name}: ${error.message}`;
    }
  });
  if (!self.document) {
    return answers;
  }
  const windows = ['innerWidth', 'innerHeight', 'outerWidth', 'outerHeight', 'screenX', 'screenY', 'devicePixelRatio',
    'length', 'name', 'status', 'closed', 'offscreenBuffering'];
  answers.window = Object.fromEntries(windows.map((name) => [name, String(self[name])]));
  answers.screen = read(screen, 1);
  answers.viewport = read(visualViewport, 0);
  answers.document = read(document, 0);
  const style = getComputedStyle(document.documentElement);
  answers.style = Object.fromEntries([...style].map((name) => [name, style.getPropertyValue(name)]));
  answers.history = read(history, 1);
  answers.chrome = self.chrome ? JSON.stringify(self.chrome) : null;
  answers.policy = {all: document.featurePolicy.features().sort(),
    allowed: document.featurePolicy.allowedFeatures().sort()};
  answers.navigation = Object.keys(performance.getEntriesByType('navigation')[0].toJSON());
  return answers;
};
