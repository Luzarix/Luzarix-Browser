// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// Everything this realm offers a page, with the shape of each part: the globals, the members of every interface and
// namespace, and for every member whether it is a value, an accessor or a function of how many arguments.

(self.LUZARIX_PROBES ||= {}).members = async () => {
  const shape = (owner, name) => {
    const found = Object.getOwnPropertyDescriptor(owner, name);
    if (!found) {
      return 'absent';
    }
    const flags = (found.writable ? 'w' : '') + (found.enumerable ? 'e' : '') + (found.configurable ? 'c' : '');
    if (found.get || found.set) {
      return `${flags} ${found.get ? 'get' : ''}${found.set ? 'set' : ''}`;
    }
    return typeof found.value === 'function' ? `${flags} f${found.value.length}` : `${flags} ${typeof found.value}`;
  };
  const members = (owner, skipped = []) => Object.fromEntries(Object.getOwnPropertyNames(owner)
    .filter((name) => !skipped.includes(name)).sort().map((name) => [name, shape(owner, name)]));
  const names = Object.getOwnPropertyNames(self)
    .filter((name) => !/^(\d+|LUZARIX_\w+|luzarix\w+)$/.test(name)).sort();
  const interfaces = {};
  for (const name of names) {
    let value;
    try {
      value = self[name];
    } catch {
      continue;
    }
    if (typeof value === 'function' && value.prototype && /^[A-Z]|^webkit/.test(name)) {
      const parent = Object.getPrototypeOf(value.prototype);
      interfaces[name] = {
        parent: parent ? parent.constructor.name : null,
        own: members(value.prototype), statics: members(value, ['length', 'name', 'prototype', 'arguments', 'caller']),
      };
    } else if (value && typeof value === 'object' && (/^[A-Z]/.test(name) || ['console', 'chrome'].includes(name))) {
      interfaces[name] = {parent: null, own: members(value), statics: {}};
    }
  }
  return {globals: Object.fromEntries(names.map((name) => [name, shape(self, name)])), interfaces};
};
