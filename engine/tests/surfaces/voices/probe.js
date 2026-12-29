// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// Row 14: speechSynthesis.getVoices() (windows only: workers have no speechSynthesis), and in the main frame what
// speak() does with the first voice and with the last one (silent: volume 0).

(self.LUZARIX_PROBES ||= {}).voices = async (context) => {
  if (!self.speechSynthesis) {
    return null;
  }
  // Chrome's own voices and those of Windows arrive apart: the list is read once it has stayed the same for a second.
  let voices = speechSynthesis.getVoices();
  for (let waited = 0, still = 0; waited < 8000 && still < (voices.length ? 1000 : 3000); waited += 100) {
    await new Promise((resolve) => setTimeout(resolve, 100));
    const now = speechSynthesis.getVoices();
    still = now.length === voices.length ? still + 100 : 0;
    voices = now;
  }
  const speak = (voice) => new Promise((resolve) => {
    const utterance = new SpeechSynthesisUtterance('a');
    utterance.volume = 0;
    utterance.voice = voice;
    const done = (event) => resolve(event.type === 'error' ? `error:${event.error}` : event.type);
    utterance.onend = done;
    utterance.onerror = done;
    setTimeout(() => resolve('timeout'), 5000);
    speechSynthesis.speak(utterance);
  });
  const result = {voices: voices.map((voice) => ({name: voice.name, lang: voice.lang, local: voice.localService,
    default: voice.default, uri: voice.voiceURI}))};
  if (context === 'main' && voices.length) {
    result.speak_first = await speak(voices[0]);
    result.speak_last = await speak(voices[voices.length - 1]);
  }
  return result;
};
