// `calls*.ts`: the method groups of `Client.api` and the payload of every event, as interfaces.
import { header, importLines, pack } from './render-types.mjs';
import { refName } from './schema-model.mjs';

function tree(methods) {
  const root = new Map();
  for (const [name, entry] of Object.entries(methods).sort(([a], [b]) => (a < b ? -1 : 1))) {
    const path = name.split('.');
    const last = path.pop();
    let node = root;
    for (const part of path) node = node.get(part) ?? node.set(part, new Map()).get(part);
    node.set(last, [refName(entry.params), refName(entry.result)]);
  }
  return root;
}

const title = (path) =>
  `${path.flatMap((part) => part.split('_')).map((word) => word[0].toUpperCase() + word.slice(1)).join('')}Calls`;

/** One block per group, the inner ones first. */
function groups(path, node, schema) {
  const out = [];
  const lines = [`export interface ${path.length ? title(path) : 'Api'} {`];
  const wanted = [];
  const inner = [];
  for (const [name, entry] of node) {
    if (entry instanceof Map) {
      out.push(...groups([...path, name], entry, schema));
      inner.push(title([...path, name]));
      lines.push(`  ${name}: ${title([...path, name])};`);
      continue;
    }
    const [params, result] = entry;
    const required = schema.$defs[params].required?.length;
    const argument = params === 'Empty' ? '' : `params${required ? '' : '?'}: ${params}`;
    lines.push(`  ${name}(${argument}): Promise<${result}>;`);
    wanted.push(result, ...(params === 'Empty' ? [] : [params]));
  }
  out.push({ name: path.length ? title(path) : 'Api', lines: [...lines, '}'], wanted, inner });
  return out;
}

function events(schema) {
  const entries = Object.entries(schema['x-lba-events']).sort(([a], [b]) => (a < b ? -1 : 1));
  const lines = entries.map(([name, entry]) => `  '${name}': ${refName(entry.params)};`);
  return {
    name: 'EventParams', inner: [], wanted: entries.map(([, entry]) => refName(entry.params)),
    lines: ['/** The payload of each event. */', 'export interface EventParams {', ...lines, '}'],
  };
}

export function renderCalls(schema, homes) {
  const blocks = [...groups([], tree(schema['x-lba-methods']), schema), events(schema)];
  const text = (held, earlier) => {
    const placed = new Map(homes);
    earlier.forEach((file) => file.blocks.forEach((block) => placed.set(block.name, file.name)));
    const imports = new Map();
    for (const wanted of new Set(held.flatMap((block) => [...block.wanted, ...block.inner]))) {
      const home = placed.get(wanted);
      if (home) (imports.get(home) ?? imports.set(home, []).get(home)).push(wanted);
    }
    const lines = [...imports.keys()].sort().flatMap((home) => importLines(`./${home}.ts`, imports.get(home)));
    return [...header('Typed method groups and events'), ...lines, ...held.flatMap((block) => ['', ...block.lines]), '']
      .join('\n').replace('\n\n\n', '\n\n');
  };
  return new Map(pack('calls', blocks, text).map((file) => [`${file.name}.ts`, file.text]));
}
