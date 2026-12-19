// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// Row 11: the audio output (sample rate, latencies, channels) and the classic audio fingerprint: an oscillator through
// a compressor rendered offline (the sum every library computes, and an analyser's data), plus a silent graph that
// must render exact zeros. Web Audio exists in windows only; workers report null.

(() => {
  const LENGTH = 5000;

  const rendered = async () => {
    const context = new OfflineAudioContext(1, LENGTH, 44100);
    const oscillator = context.createOscillator();
    oscillator.type = 'triangle';
    oscillator.frequency.value = 10000;
    const compressor = context.createDynamicsCompressor();
    const analyser = context.createAnalyser();
    oscillator.connect(compressor);
    compressor.connect(analyser);
    analyser.connect(context.destination);
    oscillator.start(0);
    const buffer = await context.startRendering();
    const samples = buffer.getChannelData(0);
    let sum = 0;
    for (let i = 4500; i < LENGTH; i++) {
      sum += Math.abs(samples[i]);
    }
    const frequencies = new Float32Array(analyser.frequencyBinCount);
    analyser.getFloatFrequencyData(frequencies);
    const time = new Float32Array(analyser.fftSize);
    analyser.getFloatTimeDomainData(time);
    return {sum, sha: await luzarixHex(new Uint8Array(samples.buffer)),
            frequencies: await luzarixHex(new Uint8Array(frequencies.buffer)),
            time: await luzarixHex(new Uint8Array(time.buffer))};
  };

  const silent = async () => {
    const context = new OfflineAudioContext(1, 100, 44100);
    context.createOscillator();
    const samples = (await context.startRendering()).getChannelData(0);
    return samples.every((v) => v === 0);
  };

  (self.LUZARIX_PROBES ||= {}).audio = async () => {
    if (!self.AudioContext) {
      return null;
    }
    const context = new AudioContext();
    const output = {sample_rate: context.sampleRate, base_latency: context.baseLatency,
                    max_channel_count: context.destination.maxChannelCount};
    const playback = new AudioContext({latencyHint: 'playback'});
    output.playback_sample_rate = playback.sampleRate;
    await Promise.all([context.close(), playback.close()]);
    return {output, rendered: await rendered(), again: (await rendered()).sha, silent: await silent()};
  };
})();
