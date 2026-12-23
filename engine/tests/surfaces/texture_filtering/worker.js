// The worker of page.html: the same scenes on OffscreenCanvas.
importScripts("/scenes.js");
self.onmessage = async () => self.postMessage(await contextReport());
