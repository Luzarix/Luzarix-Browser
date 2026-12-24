// What an installed extension sees of its browser, for engine/build/extensions_check.py.
const names = (value) => Object.getOwnPropertyNames(value).sort();
const twoLevels = (value) => Object.fromEntries(
    names(value).map((name) => [name, value[name] && typeof value[name] === 'object' ? names(value[name]) : null]));

// Written once: a later start of the browser must find the same one.
async function mark() {
  const {mark = crypto.randomUUID()} = await chrome.storage.local.get('mark');
  await chrome.storage.local.set({mark});
  return mark;
}

async function report() {
  const cpu = await chrome.system.cpu.getInfo();
  return {
    mark: await mark(),
    self: await chrome.management.getSelf(),
    names: twoLevels(chrome),
    processors: [cpu.numOfProcessors, cpu.processors.length],
    memory: (await chrome.system.memory.getInfo()).capacity,
    cores: navigator.hardwareConcurrency,
  };
}

chrome.runtime.onMessage.addListener((question, sender, answer) => {
  report().then(answer, (error) => answer({error: String(error)}));
  return true;
});
