# 0011 — Chrome's built-in AI answers as the claimed hardware would

- Status: accepted
- Date: 2026-12-23

## Context

Chrome 159 gives pages an on-device language model (`LanguageModel`, `Summarizer`; `Writer`, `Rewriter` and
`Proofreader` in origin trials), a language detector and a translator. Detection sites read their availability and the
text of a failed `create()`. An unbranded build answers unlike any Chrome: ungoogled-chromium turns the AI services
off, so the language model was missing with a reason only such a build gives, and `LanguageDetector.create()` and
`Translator.create()` waited for ever without a progress event. In Chrome the answer depends on the hardware: the model
runs on a GPU with more than 4 GiB of video memory, or on the CPU of a 64-bit system with at least 15000 MiB of memory
and 4 logical processors; elsewhere it is "not eligible". On an eligible computer that never used it, the model
(about 4 GB, distributed by Google to Chrome only) is "downloadable".

## Decision

- **The language model is never there, and says so as Chrome does.** The engine applies Chrome's thresholds to the
  claimed hardware. Above them the APIs are `downloadable`: a `create()` starts a download whose progress events come at
  the profile's own steady rate and which stalls part of the way, as on a slow or interrupted connection; the promise
  stays pending and the availability becomes `downloading`. Below them they are `unavailable`, and `create()` fails with
  Chrome's own text. We ship no substitute model: its answers would not be Gemini Nano's.
- **Video memory is part of the claimed GPU.** The catalogue's GPU sets carry `vram_mb`, collected with the set; the
  thresholds use it, so memory, cores and GPU of a profile agree with what the AI interfaces answer.
- **The language detector is real.** Chromium's own detection model is a resource of the engine package and is
  given to Chrome's code through its model override; nothing is downloaded.
- **The translator is real.** The service fetches Google's TranslateKit library and the language packs the profiles need
  from Google's component server, checks their signatures as Widevine's are checked and hands them to the hosts before
  they start ([`engines.md`](../../reference/engines.md), "Translation models"). They are Google's files: they are neither in the
  repository nor in our packages, and the setting `translation_models` turns them off.

## Consequences

- A site that asks for a translation or a language gets a right answer; one that waits for the language model waits as
  on a real computer that has not finished the download.
- A page that has a model working in it (few sites depend on one today) does not work in a profile. If Google
  distributes the model to other Chromium browsers, this decision is taken again.
- A pack for a pair no profile speaks is not there when a page asks for it: its `create()` waits. Fetching it on
  demand needs a call from the engine to the service and comes later.
- The thresholds are Chrome's of version 159 and are compared with each new major version
  (`engine/build/built_in_ai_check.py`).
- The size of the video memory also shows in what WebGL and WebGPU can allocate: the generator takes a GPU set with no
  more of it than the host's where the catalogue has one, and the validator warns otherwise
  (`hardware.gpu_memory_within_host`).
