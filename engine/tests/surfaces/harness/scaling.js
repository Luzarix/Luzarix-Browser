// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
//
// Worker scaling (rows 32 and 35): the same integer work in 1 to 8 dedicated workers at once. The throughput stops
// growing at the real core count, whatever navigator.hardwareConcurrency says, so a claimed core count above the
// host's would show; the claim stays at or below it. Each count is measured three times and the best one kept: other
// programs on the computer only take away.

(async () => {
  try {
    await measure();
  } catch (error) {
    await fetch('/report', {method: 'POST', body: JSON.stringify({context: 'scaling', error: String(error)})});
  }
})();

async function measure() {
  const source = `onmessage = (event) => {
    let x = 0;
    const start = performance.now();
    for (let i = 0; i < event.data; i++) {
      x = (Math.imul(x, 1103515245) + 12345) | 0;
    }
    postMessage([performance.now() - start, x]);
  };`;
  const url = URL.createObjectURL(new Blob([source], {type: 'text/javascript'}));
  const work = 4000000;
  const run = (workers, amount) => Promise.all(workers.map((worker) => new Promise((done) => {
    worker.onmessage = done;
    worker.postMessage(amount);
  })));
  const results = [];
  for (const count of [1, 2, 3, 4, 6, 8]) {
    const workers = Array.from({length: count}, () => new Worker(url));
    await run(workers, 1000000);
    let ms = Infinity;
    for (let turn = 0; turn < 3; turn++) {
      const start = performance.now();
      await run(workers, work);
      ms = Math.min(ms, performance.now() - start);
    }
    results.push({workers: count, ms, throughput: (count * work) / ms / 1000});
    workers.forEach((worker) => worker.terminate());
  }
  await fetch('/report', {method: 'POST', body: JSON.stringify({context: 'scaling', results})});
}
