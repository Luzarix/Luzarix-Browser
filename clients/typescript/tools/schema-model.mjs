// The named types of the API schema, sorted for code generation: the definitions that method params and results and
// event payloads reach, each in the group that alone uses it (`common` when several do), every group ordered so that a
// definition follows what it refers to.

// Event prefixes that belong to the group of the methods.
const GROUP_OF_PREFIX = {
  profile: 'profiles', page: 'pages', download: 'downloads', dialog: 'dialogs', engine: 'engines', proxy: 'proxies',
};

export const refName = (node) => node.$ref.split('/').at(-1);

/** The definitions `node` names, in the order they appear. */
export function references(node) {
  if (Array.isArray(node)) return node.flatMap(references);
  if (!node || typeof node !== 'object') return [];
  return [...(node.$ref ? [refName(node)] : []), ...Object.values(node).flatMap(references)];
}

/** For every reachable definition, the groups that reach it. */
function usersOf(schema) {
  const users = new Map();
  for (const table of ['x-lba-methods', 'x-lba-events']) {
    for (const [method, entry] of Object.entries(schema[table])) {
      const prefix = method.split('.')[0];
      const group = GROUP_OF_PREFIX[prefix] ?? prefix;
      const waiting = references(entry);
      while (waiting.length) {
        const name = waiting.pop();
        const groups = users.get(name) ?? users.set(name, new Set()).get(name);
        if (!groups.has(group)) {
          groups.add(group);
          waiting.push(...references(schema.$defs[name]));
        }
      }
    }
  }
  return users;
}

/** `[group, definition names]` pairs with `common` first. */
export function grouped(schema) {
  const users = usersOf(schema);
  const members = new Map();
  for (const name of [...users.keys()].sort()) {
    const groups = users.get(name);
    const group = groups.size === 1 ? [...groups][0] : 'common';
    (members.get(group) ?? members.set(group, []).get(group)).push(name);
  }
  const ordered = (names) => {
    const wanted = new Set(names);
    const seen = new Set();
    const out = [];
    const visit = (name) => {
      if (seen.has(name) || !wanted.has(name)) return;
      seen.add(name);
      references(schema.$defs[name]).forEach(visit);
      out.push(name);
    };
    names.forEach(visit);
    return out;
  };
  return [...members.keys()]
    .sort((a, b) => Number(a !== 'common') - Number(b !== 'common') || (a < b ? -1 : 1))
    .map((group) => [group, ordered(members.get(group))]);
}
