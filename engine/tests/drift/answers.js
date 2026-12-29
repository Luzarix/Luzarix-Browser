// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// What Chrome answers when it is asked for something: permissions, formats, protection systems, sign-in, payment, its
// own language models. Windows only. Nothing here leaves the page or asks the user.

(self.LUZARIX_PROBES ||= {}).answers = async (context) => {
  if (!self.document || context === 'iframe-cross') {
    return null;
  }
  const said = (error) => `${error.name}: ${error.message}`;
  const ask = (call, seconds = 3) => Promise.race([
    (async () => call())().then((value) => value === undefined ? 'undefined' : value, said),
    new Promise((resolve) => setTimeout(() => resolve('no answer'), seconds * 1000)),
  ]);
  const each = async (names, call, seconds) => Object.fromEntries(
    await Promise.all(names.map(async (name) => [name, await ask(() => call(name), seconds)])));
  const out = {};

  out.permissions = await each(['accelerometer', 'accessibility-events', 'ambient-light-sensor', 'automatic-fullscreen',
    'background-fetch', 'background-sync', 'bluetooth', 'camera', 'captured-surface-control', 'clipboard-read',
    'clipboard-write', 'display-capture', 'fullscreen', 'geolocation', 'gyroscope', 'hand-tracking', 'idle-detection',
    'keyboard-lock', 'local-fonts', 'local-network', 'local-network-access', 'loopback-network', 'magnetometer',
    'microphone', 'midi', 'nfc', 'notifications', 'payment-handler', 'periodic-background-sync',
    'persistent-storage', 'pointer-lock', 'push', 'screen-wake-lock', 'smart-card', 'speaker-selection',
    'storage-access', 'system-wake-lock', 'top-level-storage-access', 'web-app-installation', 'web-printing',
    'window-management', 'xr-spatial-tracking'],
  async (name) => (await navigator.permissions.query({name, userVisibleOnly: true})).state);

  const formats = ['video/mp4; codecs="avc1.42E01E"', 'video/mp4; codecs="avc1.640028"',
    'video/mp4; codecs="hvc1.1.6.L93.B0"', 'video/mp4; codecs="hev1.2.4.L120.B0"', 'video/mp4; codecs="dvh1.05.06"',
    'video/mp4; codecs="av01.0.08M.08"', 'video/mp4; codecs="av01.0.12M.10"', 'video/mp4; codecs="vvc1.1.L51.CQA"',
    'video/webm; codecs="vp8"', 'video/webm; codecs="vp9"', 'video/webm; codecs="vp09.02.10.10"', 'video/ogg',
    'video/mp2t; codecs="avc1.42E01E"', 'video/x-matroska', 'video/quicktime', 'video/3gpp',
    'application/vnd.apple.mpegurl', 'application/x-mpegurl', 'audio/mp4; codecs="mp4a.40.2"',
    'audio/mp4; codecs="mp4a.40.42"', 'audio/mp4; codecs="ac-3"', 'audio/mp4; codecs="ec-3"',
    'audio/mp4; codecs="ac-4.02.01.01"', 'audio/mp4; codecs="mhm1.0x0D"', 'audio/mp4; codecs="iamf.001.001.Opus"',
    'audio/mp4; codecs="dtsc"', 'audio/mp4; codecs="flac"', 'audio/mp4; codecs="opus"', 'audio/mp4; codecs="alac"',
    'audio/mpeg', 'audio/aac', 'audio/wav; codecs="1"', 'audio/ogg; codecs="vorbis"', 'audio/x-m4a'];
  const video = document.createElement('video');
  out.plays = await each(formats, (type) => video.canPlayType(type) || 'no');
  out.streams = await each(formats, (type) => MediaSource.isTypeSupported(type));
  out.records = await each(formats, (type) => MediaRecorder.isTypeSupported(type));
  out.calls = {};
  for (const kind of ['audio', 'video']) {
    for (const [name, side] of [['send', RTCRtpSender], ['receive', RTCRtpReceiver]]) {
      const {codecs, headerExtensions} = side.getCapabilities(kind);
      const lines = codecs.map((c) => `${c.mimeType} ${c.clockRate} ${c.channels} ${c.sdpFmtpLine}`);
      out.calls[`${kind} ${name}`] = [...lines, ...headerExtensions.map((e) => `${e.uri} ${e.direction}`)];
    }
  }

  // Each protection system in each way a page can want it: what it may keep, how films are encrypted, how safe it is.
  const wishes = {plain: {}, keeps: {persistentState: 'required'}, knows: {distinctiveIdentifier: 'required'},
    keeps_licences: {persistentState: 'required', sessionTypes: ['persistent-license']}};
  for (const scheme of ['cenc', 'cbcs', 'cbcs-1-9']) wishes[scheme] = {video: {encryptionScheme: scheme}};
  for (const robustness of ['SW_SECURE_CRYPTO', 'SW_SECURE_DECODE', 'HW_SECURE_CRYPTO', 'HW_SECURE_DECODE',
    'HW_SECURE_ALL', '150', '2000', '3000']) wishes[robustness] = {video: {robustness}};
  for (const at of [2, 5, 9]) wishes[formats[at]] = {video: {contentType: formats[at]}};
  const systems = ['com.widevine.alpha', 'com.widevine.alpha.experiment', 'org.w3.clearkey', 'com.microsoft.playready',
    'com.microsoft.playready.recommendation', 'com.microsoft.playready.recommendation.3000', 'com.apple.fps'];
  out.protection = await each(systems.flatMap((system) => Object.keys(wishes).map((wish) => `${system} ${wish}`)),
    async (name) => {
      const {video, ...rest} = wishes[name.slice(name.indexOf(' ') + 1)];
      const granted = await navigator.requestMediaKeySystemAccess(name.split(' ')[0], [{initDataTypes: ['cenc'],
        videoCapabilities: [{contentType: formats[0], ...video}], ...rest}]);
      return granted.getConfiguration();
    }, 10);
  out.decoding = await each(formats.filter((type) => type.includes('codecs')), async (type) => {
    const side = type.startsWith('video') ? {video: {contentType: type, width: 1920, height: 1080, bitrate: 4e6,
      framerate: 30}} : {audio: {contentType: type, channels: '2', bitrate: 128000, samplerate: 48000}};
    const {supported, smooth} = await navigator.mediaCapabilities.decodingInfo({type: 'media-source', ...side});
    return {supported, smooth};
  });

  const total = {total: {label: 'x', amount: {currency: 'USD', value: '1.00'}}};
  const pay = (method, data) => new PaymentRequest([{supportedMethods: method, data}], total);
  const google = {apiVersion: 2, apiVersionMinor: 0, merchantInfo: {merchantName: 'x'}, allowedPaymentMethods: []};
  out.payment = {
    google: await ask(() => pay('https://google.com/pay', google).canMakePayment(), 10),
    other: await ask(() => pay('https://pay.example/x').canMakePayment(), 10),
    confirmation: await ask(() => PaymentRequest.securePaymentConfirmationAvailability()),
    features: await ask(() => PaymentRequest.getSecurePaymentConfirmationCapabilities(), 10),
  };
  out.apps = {related: await ask(() => navigator.getInstalledRelatedApps()),
    learning: await ask(() => navigator.ml.createContext().then((made) => Object.keys(made.opSupportLimits())), 10)};
  out.chrome = {times: await ask(() => Object.keys(chrome.loadTimes())),
    csi: await ask(() => Object.keys(chrome.csi())),
    app: await ask(() => [chrome.app.isInstalled, chrome.app.getDetails(), chrome.app.runningState()])};

  out.sign_in = {
    capabilities: await ask(() => PublicKeyCredential.getClientCapabilities()),
    conditional: await ask(() => PublicKeyCredential.isConditionalMediationAvailable()),
    digital: await ask(() => ['openid4vp', 'openid4vp-v1-unsigned', 'org-iso-mdoc', 'openid4vci']
      .map((name) => DigitalCredential.userAgentAllowsProtocol(name))),
  };
  out.storage = {
    access: await ask(() => document.hasStorageAccess()), persisted: await ask(() => navigator.storage.persisted()),
    cookies: await ask(() => document.hasUnpartitionedCookieAccess()),
  };
  out.models = await each(['LanguageModel', 'Summarizer', 'Writer', 'Rewriter', 'Proofreader', 'LanguageDetector',
    'Translator'], (name) => self[name].availability({sourceLanguage: 'en', targetLanguage: 'de'}), 8);
  out.speech = await each(['en-US', 'de-DE', 'xx-XX'], (lang) =>
    webkitSpeechRecognition.available({langs: [lang], processLocally: true}));
  out.media = Object.fromEntries(['(color-gamut: p3)', '(dynamic-range: high)', '(video-dynamic-range: high)',
    '(update: fast)', '(prefers-reduced-transparency: reduce)', '(prefers-reduced-data: reduce)',
    '(scripting: enabled)', '(display-mode: browser)', '(device-posture: continuous)', '(forced-colors: active)',
    '(inverted-colors: inverted)', '(overflow-block: scroll)', '(any-pointer: coarse)']
    .map((query) => [query, `${matchMedia(query).media} ${matchMedia(query).matches}`]));

  // Refusals whose words a build chooses.
  const refused = {
    share: () => navigator.share({}), capture: () => navigator.mediaDevices.getDisplayMedia(),
    protocol: () => navigator.registerProtocolHandler('foo', 'https://x.example/%s'),
    fonts: () => queryLocalFonts(), idle: () => IdleDetector.requestPermission(), eye: () => new EyeDropper().open(),
    topics: () => document.browsingTopics(), group: () => navigator.joinAdInterestGroup({name: 'a', owner: origin}, 10),
    shared: () => sharedStorage.set('a', 'b'), sound: () => new Audio('data:audio/wav;base64,UklGRg==').play(),
    bluetooth: () => navigator.bluetooth.requestDevice({acceptAllDevices: true}),
    usb: () => navigator.usb.requestDevice({filters: []}), serial: () => navigator.serial.requestPort(),
    window: () => documentPictureInPicture.requestWindow(), full: () => document.body.requestFullscreen(),
  };
  out.refusals = await each(Object.keys(refused), (name) => refused[name]().then((value) => `gave ${value}`));
  return out;
};
