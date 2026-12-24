// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
//
// What lie detectors look at, beyond the integrity probe: the shape of every property descriptor behind a surface,
// the source text, name, length and own keys of its functions, the errors of a wrong receiver and of `new` (name,
// message, stack shape), toString of a child and cyclic prototypes (both tell a Proxy posing as native), the own
// property order and prototype chains of the interfaces, and whether a frame the page creates itself answers as the
// page does. Every entry is a string; the runner compares them with the same engine without a device model, where each
// must be equal.

(() => {
  const TARGETS = {
    Navigator: ['userAgent', 'appVersion', 'platform', 'vendor', 'languages', 'language', 'hardwareConcurrency',
      'deviceMemory', 'webdriver', 'userAgentData', 'maxTouchPoints', 'plugins', 'mimeTypes', 'pdfViewerEnabled',
      'connection', 'storage', 'mediaDevices', 'mediaCapabilities', 'keyboard', 'geolocation', 'permissions', 'gpu',
      'getBattery', 'requestMediaKeySystemAccess', 'cookieEnabled', 'globalPrivacyControl'],
    NavigatorUAData: ['brands', 'mobile', 'platform', 'getHighEntropyValues', 'toJSON'],
    Screen: ['width', 'height', 'availWidth', 'availHeight', 'availLeft', 'availTop', 'colorDepth', 'pixelDepth',
      'isExtended', 'orientation'],
    Date: ['getTimezoneOffset', 'toString', 'toLocaleString'],
    WebGLRenderingContext: ['getParameter', 'getExtension', 'getSupportedExtensions', 'getShaderPrecisionFormat',
      'getContextAttributes', 'readPixels'],
    WebGL2RenderingContext: ['getParameter', 'getExtension', 'getSupportedExtensions', 'getShaderPrecisionFormat'],
    HTMLCanvasElement: ['getContext', 'toDataURL', 'toBlob'],
    CanvasRenderingContext2D: ['getImageData', 'measureText', 'fillText'],
    OffscreenCanvas: ['getContext', 'convertToBlob'],
    OffscreenCanvasRenderingContext2D: ['getImageData', 'measureText', 'fillText'],
    AudioContext: ['baseLatency', 'outputLatency'],
    BaseAudioContext: ['sampleRate', 'createOscillator', 'createAnalyser'],
    AudioDestinationNode: ['maxChannelCount'],
    Element: ['getClientRects', 'getBoundingClientRect'],
    Range: ['getClientRects', 'getBoundingClientRect'],
    MediaDevices: ['enumerateDevices'],
    MediaCapabilities: ['decodingInfo'],
    StorageManager: ['estimate'],
    Permissions: ['query'],
    SpeechSynthesis: ['getVoices', 'speak'],
    NetworkInformation: ['effectiveType', 'rtt', 'downlink', 'saveData'],
    BatteryManager: ['charging', 'level', 'chargingTime', 'dischargingTime'],
    GPU: ['requestAdapter'],
    GPUAdapter: ['features', 'limits', 'info'],
    Function: ['toString'],
  };
  const WINDOW_GLOBALS = ['outerWidth', 'outerHeight', 'screenX', 'screenY', 'devicePixelRatio', 'matchMedia',
    'screen', 'navigator'];

  const shapeOfStack = (error) => String(error && error.stack).split('\n')
      .map((line) => line.replace(/\w+:\/\/[^)\s]+/g, 'URL').trim()).join(' / ');
  const failure = (error) => `${error && error.constructor && error.constructor.name}: ${error && error.message}`;
  // The outcome of `action`: what it threw or rejected with, or the type it gave.
  const outcome = async (action, stack = false) => {
    try {
      const value = action();
      const settled = await value;
      return `gave ${typeof settled}`;
    } catch (error) {
      return stack ? `${failure(error)} @ ${shapeOfStack(error)}` : failure(error);
    }
  };

  const functionShape = (fn) => [Function.prototype.toString.call(fn), fn.name, fn.length,
    Object.getOwnPropertyNames(fn).join(','), Object.getPrototypeOf(fn) === Function.prototype].join(' | ');

  const inspect = async (out, key, fn, receivers) => {
    out[key] = functionShape(fn);
    out[`${key} new`] = await outcome(() => new fn());
    for (const [label, receiver] of receivers) {
      out[`${key} on ${label}`] = await outcome(() => fn.call(receiver), label === 'object');
    }
    out[`${key} toString of a child`] = await outcome(() => Function.prototype.toString.call(Object.create(fn)), true);
    // Refused for an ordinary function; a Proxy posing as one takes the cycle. Nothing is changed when refused.
    out[`${key} prototype cycle`] = await outcome(() => Object.setPrototypeOf(fn, Object.create(fn)), true);
  };

  const describe = async (out, key, holder, property, prototype) => {
    const descriptor = Object.getOwnPropertyDescriptor(holder, property);
    if (!descriptor) {
      out[key] = property in holder ? 'inherited' : 'absent';
      return;
    }
    const {enumerable, configurable, writable, get, set, value} = descriptor;
    out[`${key} descriptor`] = JSON.stringify({enumerable, configurable, writable, get: typeof get, set: typeof set,
      value: typeof value});
    const receivers = [['object', {}], ['its prototype', prototype], ['a child', Object.create(prototype)],
      ['null', null]];
    for (const [role, fn] of [['get', get], ['set', set], ['value', value]]) {
      if (typeof fn === 'function') {
        // A setter is never called without a receiver: on a window it would replace the value (window.screen).
        const tried = role === 'value' ? receivers.slice(0, 2) : role === 'set' ? receivers.slice(0, 3) : receivers;
        await inspect(out, `${key} ${role}`, fn, tried);
      }
    }
  };

  const chain = (object) => {
    const names = [];
    for (let proto = Object.getPrototypeOf(object); proto; proto = Object.getPrototypeOf(proto)) {
      names.push(proto.constructor ? proto.constructor.name : '?');
    }
    return names.join(' < ');
  };

  // Values a frame the page creates itself must answer as the page does.
  const frameMismatch = () => {
    if (!self.document || !document.body) {
      return [];
    }
    const frame = document.createElement('iframe');
    document.body.appendChild(frame);
    const read = (scope) => ({
      userAgent: scope.navigator.userAgent, appVersion: scope.navigator.appVersion,
      platform: scope.navigator.platform, languages: scope.navigator.languages.join(),
      hardwareConcurrency: scope.navigator.hardwareConcurrency, deviceMemory: scope.navigator.deviceMemory,
      webdriver: scope.navigator.webdriver, maxTouchPoints: scope.navigator.maxTouchPoints,
      timezone: new scope.Intl.DateTimeFormat().resolvedOptions().timeZone,
      offset: new scope.Date(2026, 0, 15).getTimezoneOffset(),
      screen: [scope.screen.width, scope.screen.height, scope.screen.availWidth, scope.screen.colorDepth].join(),
      getter: scope.Function.prototype.toString.call(
          Object.getOwnPropertyDescriptor(scope.Navigator.prototype, 'userAgent').get),
      keys: scope.Object.getOwnPropertyNames(scope.Navigator.prototype).join(),
    });
    const mine = read(self);
    const theirs = read(frame.contentWindow);
    frame.remove();
    return Object.keys(mine).filter((key) => mine[key] !== theirs[key]);
  };

  (self.LUZARIX_PROBES ||= {}).lies = async () => {
    const out = {};
    for (const [name, properties] of Object.entries(TARGETS)) {
      const prototype = name === 'Navigator' ? Object.getPrototypeOf(navigator) :
          self[name] && self[name].prototype;
      if (!prototype) {
        continue;
      }
      out[`${name} own names`] = Object.getOwnPropertyNames(prototype).join(',');
      out[`${name} chain`] = chain(prototype);
      for (const property of properties) {
        await describe(out, `${name}.${property}`, prototype, property, prototype);
      }
    }
    if (self.document) {
      for (const property of WINDOW_GLOBALS) {
        await describe(out, `window.${property}`, self, property, Window.prototype);
      }
      out['screen chain'] = chain(screen);
    }
    out['navigator chain'] = chain(navigator);
    out['navigator enumeration'] = (() => {
      const names = [];
      for (const name in navigator) {
        names.push(name);
      }
      return names.join(',');
    })();
    out['frame mismatch'] = frameMismatch().join(',');
    return out;
  };
})();
