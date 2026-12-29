// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// Which sites Chrome refuses to open for their certificate or their protocol. A page sees it by one picture of such a
// site, and part of it is in Google's own builds only (the built-in keys of sites). badssl.com has a site per fault.

(self.LUZARIX_PROBES ||= {}).sites = async (context) => {
  if (context !== 'main') {
    return null;
  }
  const SITES = ['sha256', 'ecc256', 'tls-v1-2:1012', 'pinning-test', 'revoked', 'expired', 'wrong.host',
    'self-signed', 'untrusted-root', 'no-common-name', 'no-subject', 'incomplete-chain', 'sha1-intermediate',
    'invalid-expected-sct', 'superfish', 'edellroot', 'dsdtestprovider', 'preact-cli', 'webpack-dev-server',
    'mitm-software', 'null', 'rc4', 'rc4-md5', '3des', 'cbc', 'static-rsa', 'dh480', 'dh1024', 'dh2048',
    'tls-v1-0:1010', 'tls-v1-1:1011'];
  const address = (site) => {
    const [name, port] = site.split(':');
    return `https://${name}.badssl.com${port ? `:${port}` : ''}/icons/favicon-green.ico`;
  };
  const once = (site) => Promise.race([
    fetch(address(site), {mode: 'no-cors', cache: 'no-store'}).then(() => 'opens', () => 'refused'),
    new Promise((resolve) => setTimeout(() => resolve('no answer'), 4000)),
  ]);
  // The network fails now and then: a site is refused when it is refused twice.
  const opens = async (site) => await once(site) === 'opens' ? 'opens' : once(site);
  const answers = {};
  const waiting = [...SITES];
  await Promise.all(Array.from({length: 8}, async () => {
    for (let site = waiting.shift(); site; site = waiting.shift()) answers[site] = await opens(site);
  }));
  return Object.fromEntries(SITES.map((site) => [site, answers[site]]));
};
