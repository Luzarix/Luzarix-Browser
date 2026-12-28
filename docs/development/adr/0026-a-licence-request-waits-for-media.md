# 0026 — A licence request waits for media that needs it

- Status: accepted
- Date: 2026-12-28

## Context

Protected video needs Google's Widevine module, and Google Chrome offers it to every page. A page can have the module
write a licence request without any video: it asks for the keys, answers the module's first question with the
certificate of a licence server and gets a request of about 4 KB. That request is sealed for the server and says which
program the module runs in and whether Google has signed it. Only Google's own builds, and those of the companies it
has an agreement with, have that signature (VMP).

Some sites take such a request to a licence server only to learn who visits them. Measured on 2026-12-28 with a new
profile each time: the site called the engine an "anti-detect browser" with 90 of 100 points; with Widevine switched
off, 0; with Widevine on and the one request kept back, 0. Google Chrome with its signature files moved aside was
called a modified browser there too (10 of 100 points); with them, 0.

Three ways were open:

- **No Widevine by default.** Google Chrome answers like that when its user has switched protected content off, but
  hardly anybody does, and films and music would not play.
- **A signature of our own.** Only Google can give one, by an agreement. It is not imitated.
- **The request goes out when it is needed.**

## Decision

The engine hands a Widevine licence request to a page once the keys are set on a video or audio element that has
something to play. Until then the request waits; the page sees a module that has not answered yet.

- Everything before it stays as in Chrome: the list of protection systems, their capabilities, the keys, the sessions
  and the module's first message, which asks only for the server's certificate.
- Where protected media is really played, the element has the keys before or with the request, so films and music
  play as before. Later requests (renewals, further keys) go out at once.
- `engine/build/widevine_check.py` holds both halves: a page that plays nothing gets no request, one with an element
  and a source gets it. It blocks a release.

## Consequences

- A site that plays protected media and looks at the request still sees a program without Google's signature. Some
  services refuse high definition to such a program, as to any Chromium-based browser without an agreement. Only an
  agreement with Google changes that.
- A player that waits for the licence before it touches its video element would wait for ever. None is known.
- The setting `widevine` stays: with it off, a profile has no protected media at all.
