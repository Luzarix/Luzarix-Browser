// lb-parity collector: the signals a page can read, taken in an isolated world of the page. Returns one JSON object;
// every probe that fails reports "error: <name>" instead of throwing, so one missing API never hides the rest.
(async () => {
  const signals = {};
  const guard = async (name, probe) => {
    try {
      signals[name] = await probe();
    } catch (problem) {
      signals[name] = `error: ${problem && problem.name}`;
    }
  };
  const nav = navigator;
  await guard("navigator", () => ({
    userAgent: nav.userAgent, platform: nav.platform, vendor: nav.vendor, language: nav.language,
    languages: [...nav.languages], hardwareConcurrency: nav.hardwareConcurrency, deviceMemory: nav.deviceMemory,
    maxTouchPoints: nav.maxTouchPoints, webdriver: nav.webdriver, pdfViewerEnabled: nav.pdfViewerEnabled,
    cookieEnabled: nav.cookieEnabled, doNotTrack: nav.doNotTrack,
  }));
  await guard("userAgentData", async () => ({
    mobile: nav.userAgentData.mobile,
    ...(await nav.userAgentData.getHighEntropyValues(
      ["architecture", "bitness", "model", "platformVersion", "fullVersionList", "wow64", "formFactors"])),
  }));
  await guard("screen", () => ({
    width: screen.width, height: screen.height, availWidth: screen.availWidth, availHeight: screen.availHeight,
    availLeft: screen.availLeft, availTop: screen.availTop, colorDepth: screen.colorDepth,
    pixelDepth: screen.pixelDepth, orientation: screen.orientation && screen.orientation.type,
    isExtended: screen.isExtended,
  }));
  await guard("window", () => ({
    outerWidth, outerHeight, innerWidth, innerHeight, screenX, screenY, devicePixelRatio,
  }));
  const queries = [
    "(prefers-color-scheme: dark)", "(prefers-reduced-motion: reduce)", "(prefers-contrast: more)",
    "(forced-colors: active)", "(inverted-colors: inverted)", "(pointer: fine)", "(pointer: coarse)",
    "(any-pointer: coarse)", "(hover: hover)", "(any-hover: hover)", "(display-mode: browser)",
    "(dynamic-range: high)", "(color-gamut: p3)", "(update: fast)", "(scripting: enabled)",
  ];
  await guard("mediaQueries", () => Object.fromEntries(queries.map((q) => [q, matchMedia(q).matches])));
  await guard("focus", () => ({
    hasFocus: document.hasFocus(), visibilityState: document.visibilityState, hidden: document.hidden,
  }));
  // Frames per second from the median frame interval over one second, after a warm-up: frames dropped by page
  // startup would otherwise make two runs of the same browser differ.
  await guard("animationFrameRate", () => new Promise((done) => {
    const stamps = [];
    const start = performance.now();
    const tick = (now) => {
      if (now - start > 300) stamps.push(now);
      if (now - start < 1300) return requestAnimationFrame(tick);
      const gaps = stamps.slice(1).map((t, i) => t - stamps[i]).sort((a, b) => a - b);
      done(gaps.length ? Math.round(1000 / gaps[gaps.length >> 1]) : 0);
    };
    requestAnimationFrame(tick);
  }));
  await guard("timerDrift", async () => {
    let late = 0;
    for (let i = 0; i < 10; i++) {
      const start = performance.now();
      await new Promise((done) => setTimeout(done, 50));
      late += performance.now() - start - 50;
    }
    return Math.round((late / 10) * 10) / 10;
  });
  const names = ["geolocation", "notifications", "camera", "microphone", "clipboard-read", "clipboard-write",
    "persistent-storage", "midi", "background-sync", "accelerometer"];
  await guard("permissions", async () => {
    const states = {};
    for (const name of names) {
      try { states[name] = (await nav.permissions.query({ name })).state; } catch (e) { states[name] = "error"; }
    }
    return states;
  });
  await guard("webgl", () => {
    const gl = document.createElement("canvas").getContext("webgl2") || document.createElement("canvas").getContext("webgl");
    const debug = gl.getExtension("WEBGL_debug_renderer_info");
    return {
      vendor: gl.getParameter(debug ? debug.UNMASKED_VENDOR_WEBGL : gl.VENDOR),
      renderer: gl.getParameter(debug ? debug.UNMASKED_RENDERER_WEBGL : gl.RENDERER),
      version: gl.getParameter(gl.VERSION),
      maxTextureSize: gl.getParameter(gl.MAX_TEXTURE_SIZE),
      extensions: gl.getSupportedExtensions(),
    };
  });
  await guard("webgpu", async () => {
    const adapter = nav.gpu && (await nav.gpu.requestAdapter());
    if (!adapter) return null;
    const info = adapter.info || {};
    return { vendor: info.vendor, architecture: info.architecture, features: [...adapter.features].sort(),
      maxTextureDimension2D: adapter.limits.maxTextureDimension2D };
  });
  const types = ['video/mp4; codecs="avc1.42E01E"', 'video/mp4; codecs="hev1.1.6.L93.B0"', 'video/webm; codecs="vp9"',
    'video/mp4; codecs="av01.0.05M.08"', 'audio/mp4; codecs="mp4a.40.2"', 'audio/webm; codecs="opus"', "audio/flac"];
  await guard("codecs", () => Object.fromEntries(types.map((t) => [t,
    `${window.MediaSource ? MediaSource.isTypeSupported(t) : "none"}/${document.createElement("video").canPlayType(t)}`])));
  const families = ["Arial", "Calibri", "Cambria", "Consolas", "Segoe UI", "Helvetica Neue", "Menlo", "SF Pro Text",
    "Roboto", "Noto Sans", "DejaVu Sans", "Ubuntu", "Tahoma", "Verdana", "Courier New", "Georgia", "Yu Gothic",
    "Microsoft YaHei", "Malgun Gothic", "PingFang SC"];
  await guard("fonts", () => families.filter((f) => document.fonts.check(`12px "${f}"`)));
  const hash = (text) => {
    let h = 2166136261;
    for (let i = 0; i < text.length; i++) h = Math.imul(h ^ text.charCodeAt(i), 16777619);
    return (h >>> 0).toString(16);
  };
  await guard("canvasHash", () => {
    const canvas = document.createElement("canvas");
    canvas.width = 240; canvas.height = 60;
    const ctx = canvas.getContext("2d");
    ctx.textBaseline = "top"; ctx.font = "16px Arial"; ctx.fillStyle = "#f60"; ctx.fillRect(100, 1, 62, 20);
    ctx.fillStyle = "#069"; ctx.fillText("Luzarix parity ✓ 😀", 2, 15);
    return hash(canvas.toDataURL());
  });
  await guard("audioHash", async () => {
    const context = new OfflineAudioContext(1, 5000, 44100);
    const oscillator = context.createOscillator();
    const compressor = context.createDynamicsCompressor();
    oscillator.type = "triangle"; oscillator.frequency.value = 10000;
    oscillator.connect(compressor); compressor.connect(context.destination); oscillator.start(0);
    const data = (await context.startRendering()).getChannelData(0);
    let sum = 0;
    for (let i = 4500; i < 5000; i++) sum += Math.abs(data[i]);
    return sum.toFixed(10);
  });
  return signals;
})()
