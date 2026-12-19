// Copyright 2026 The Luzarix Browser Authors
// SPDX-License-Identifier: Apache-2.0
// Row 16: what media a context says it plays — canPlayType, MediaSource.isTypeSupported, MediaCapabilities
// (supported, smooth, power efficient) and the RTP codecs of WebRTC — for a fixed list of types.

const LUZARIX_MEDIA_TYPES = [
  'video/mp4; codecs="avc1.42E01E"', 'video/mp4; codecs="avc1.640028"', 'video/mp4; codecs="hev1.1.6.L93.B0"',
  'video/mp4; codecs="av01.0.05M.08"', 'video/webm; codecs="vp8"', 'video/webm; codecs="vp9"',
  'audio/mp4; codecs="mp4a.40.2"', 'audio/webm; codecs="opus"', 'audio/ogg; codecs="vorbis"', 'audio/flac',
  'audio/mpeg', 'audio/wav',
];

(self.LUZARIX_PROBES ||= {}).media_capabilities = async () => {
  const result = {};
  if (self.document) {
    const video = document.createElement('video');
    result.can_play = Object.fromEntries(LUZARIX_MEDIA_TYPES.map((type) => [type, video.canPlayType(type)]));
  }
  if (self.MediaSource) {
    result.source = Object.fromEntries(LUZARIX_MEDIA_TYPES.map((type) => [type, MediaSource.isTypeSupported(type)]));
  }
  if (self.navigator && navigator.mediaCapabilities) {
    const decoding = {};
    for (const type of LUZARIX_MEDIA_TYPES.filter((t) => t.startsWith('video/'))) {
      const info = await navigator.mediaCapabilities.decodingInfo({type: 'media-source',
        video: {contentType: type, width: 1920, height: 1080, bitrate: 4000000, framerate: 30}});
      decoding[type] = [info.supported, info.smooth, info.powerEfficient];
    }
    result.decoding = decoding;
  }
  if (self.RTCRtpReceiver && RTCRtpReceiver.getCapabilities) {
    const codecs = (kind) => (RTCRtpReceiver.getCapabilities(kind)?.codecs || []).map((c) => c.mimeType).sort();
    result.rtp = {audio: codecs('audio'), video: codecs('video')};
  }
  return result;
};
