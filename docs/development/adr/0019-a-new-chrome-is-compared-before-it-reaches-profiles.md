# 0019 — A new Chrome is compared before it reaches profiles, and reaches them step by step

- Status: accepted
- Date: 2026-12-27

## Context

The engine follows every new stable Chrome by itself: the pins move, the series is carried over, the engine is built,
checked and released, and the service installs it. The engine checks compare a build with what we know. They are blind to
what we do not know yet:

1. **Something is new.** Chrome gives pages another way to look at the computer. No patch of ours covers it, so every
   profile of a user shows the same real value.
2. **Something changed under a value of ours.** Chrome computes a value in another way, or writes it differently; ours
   takes its place and stays as it was. Every profile then claims a Chrome that does not exist. Nothing fails, as the
   check expects our value.
3. **Something was taken away** by ungoogled-chromium or by a patch that carries over but no longer does what it did.

Any of these marks all profiles of all users at once, within hours, and a profile that was recognised cannot be made
unseen again. For an anti-detect browser this is the worst fault there is. A lag of a few days costs much less: Google
itself gives a new version to everybody only over a week or more, so an older one is ordinary.

## Decision

Four barriers, each for what gets past the one before it. The first two decide whether an engine is released at all, the
other two limit the damage when both were wrong.

**1. What changed in the source.** For every move `engine/build/drift_sources.py` compares the old and the new Chromium
in the places that decide what a page or a server sees: Chromium's own lists of everything pages can call (windows and
every kind of worker, CSS properties), the switches of web features, and the watched files
(`engine/fingerprint/watched.json`), among them every file a fingerprint patch of ours touches. Each change is a
*finding* with an id made of its content.

**2. How the built engine behaves.** `engine/build/drift_check.py` runs Google Chrome of the same version and the engine side by
side on one machine, with the same probes in every context, and Chrome for Testing of this version and the one before.
Three kinds of findings:
   - the engine, opened with a profile whose surfaces are all left to Chrome's own values, answers otherwise than Google
     Chrome, and `engine/fingerprint/known.json` does not explain it;
   - the engine, opened with a profile that describes this very computer, answers otherwise than Google Chrome on it. The
     profile is made of what Chrome has just answered, and every surface is in the engine's hands: a difference is a trace
     the engine leaves where it puts a profile's values in place of the computer's;
   - Chrome answers otherwise than its last version **where the engine puts a value of the profile in place of Chrome's**.
     This is the second case above, and the reason for running the older Chrome as well.

Until 2026-12-28 Chrome for Testing stood on both sides. It is built without Google's branding, as the engine is, and so
the comparison could not see what only the branding switches on. A site did: version 0.1.0 opened a site whose key
Google Chrome refuses. The browser to be like is the one people have, so that one is compared now.

The profile of this computer was added on the same day. A page that opened a popup without a size got one as large as
the screen, where Chrome makes it as large as the window before it: with the surface switched off nothing was wrong, and
so the first comparison was blind to it.

Google changes running Chromes without a new version too, through its field trials. The workflow `launch-watch` compares
them with the engine once a day and opens an issue when every Chrome has something the engine lacks.

**Every finding needs an answer** in `engine/fingerprint/answers/<version>.json`: what it means for a profile (`no
effect`, `follows` because Chrome's own code does it, or `changed` with the commit) and why. A finding without an answer
holds the release: the engine is built and kept, an issue lists the findings, nobody gets it. There is no switch around
this. Tried on real versions: a new major version (159 to 160) has 58 findings in the source, an update within Chrome 159
(58 to 113) has three. One without any passes by itself. The first comparison of behaviour found a fault nobody had
looked for: no WebGL on a computer without a graphics card, where every Chrome has it.

**3. Step by step.** The service gives a new engine to a few profiles first, chosen by the profile's id, and to all of them
after a week; after two days when the comparison found nothing. The release says which pace it has, in its signed manifest.
A user never has more than that share of profiles on an engine that may be recognised. Whoever wants it at once can say so,
for a profile or for all.

**4. Taken back.** The channel can name a release as withdrawn. No profile moves to it any more, installed or not. A
profile that ran on it moves to the next one at once, or stays there until one comes, as a browser never gets younger.

## Consequences

- An engine for a new major version of Chrome needs somebody to read the findings and answer them: hours of work every four
  weeks, by design. Updates in between stay automatic.
- The service keeps the older engine as long as a profile may still need it (about 0.7 GB).
- The barriers see what a page or a server can read. They do not see how a detection service weighs it: before a major
  version is released the detection sites are visited with new profiles ([report](../reports/detection-sites.md)), and
  the answers name that report.
