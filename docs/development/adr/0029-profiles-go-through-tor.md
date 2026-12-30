# 0029 — Profiles go through Tor

- Status: accepted
- Date: 2026-12-29

## Context

A profile went out directly or through a proxy. Whoever has no proxy, or does not want to trust one, had no way to hide
the address of this computer. The Tor network is such a way, and it is free.

Two things matter more than the connection itself. A profile that is meant to go through Tor must never go out another
way, not even for a name lookup or for a question of the service. And a site has to see one visitor: one address for as
long as a session lasts, with the clock and the languages of the place the address belongs to.

Tor's own program, `tor`, does not give the second. It looks for another circuit whenever a site is slow to answer, so
one silent advertisement server changes the address of a profile in the middle of a visit. The country of the exit
(`ExitNodes`) counts for the whole program: every country would need a process of its own. Each process opens a SOCKS port
and a control port that any program on the computer can reach.

## Decision

- **The client is part of the service.** `lbd` has `arti` built in, the Tor Project's client for use inside other
  programs. There is no second process, no open port and nothing to download first. It connects when the first profile
  needs it and rests a minute after the last one.
- **A route is one of three.** `network.proxy`, `network.tor` or neither. `tor` may name the country of the exit. The
  gateway gets a way through Tor the same way it gets one through a proxy: the engine does not know which it is.
- **One circuit for a profile.** The service builds it and holds it. Everything the profile opens goes through it, no
  other profile shares it, and a silent site does not end it. When a relay fails, the next circuit leaves in the same
  country.
- **The exit comes first.** A start waits until the program is connected to Tor (`waiting_for: tor`), looks at the
  address the exit shows, takes the clock, languages and place from it and only then starts the engine. Tor's idea of
  where a relay stands differs from the GeoIP database now and then, so up to four exits are looked at.
- **No way around.** The way knows nothing of direct connections: while there is no circuit a connection waits or fails.
  UDP is refused, so WebRTC behaves as in a network that blocks it. Names are
  resolved by the exit, or over HTTPS through the same circuit, never by this computer.
- **A lost connection is over when it is over.** `arti` tries a relay that did not answer again after 30 seconds to
  several minutes. After a cut of 25 seconds a profile had no pages for another 97. The service therefore makes the client
  anew when no circuit comes within 15 seconds: 25 seconds in the same test.
- **Google learns no language.** The service fetches the packs of Chrome's translation from Google directly. The
  languages of a profile that goes through Tor are no reason to ask for one.
- **A site learns nothing new.** `.onion` names do not resolve, as in every Chrome. That the address belongs to Tor is
  public, and the program says so where Tor is chosen.
- **Another address on request.** `profiles.change_exit` takes another exit in the same country and ends what is open.

## Alternatives

- **`tor` as a separate program.** It is the reference and gets repairs first. The reasons against it are above; a
  process for every country, a program to download and to check, and a file of settings come on top.
- **A part that is downloaded when it is needed.** The installer would be 3 MB smaller, next to an engine of 210 MB. In
  return there would be a second program, a channel to it that nothing else may use, versions that have to fit and one
  more signature. A profile that does not go through Tor pays nothing now either: the client is made for the first one
  that does.
- **`.onion` sites.** A page could tell from one lookup that the browser is not Chrome. Tor Browser is made for them.
- **Bridges, for networks that block Tor.** They need programs of their own that disguise the connection. They can come
  later, downloaded when they are needed: the client knows how to use them.

## Consequences

- `lbd.exe` grows from 24.8 to 39.8 MB, and the service takes longer to build.
- A repair of the Tor client reaches users with a release of the program, not by itself.
- Parts of `arti` that the service uses (circuits of its own, the list of relays) are marked experimental: an update of
  it may need work here. They are used in one place, `lb-tor/src/arti/`.
- `arti` holds a lock on its folder with a crate that asks the disk for what FAT32 and exFAT do not have, so a portable
  copy on a USB stick could not use Tor in 0.1.3. `service/crates/platform/fslock-guard` takes that crate's place. The
  tests run on such a disk too: `ci/stick.ps1` attaches one on the hosted runner.
- A version before this one refuses a profile that goes through Tor: it does not know the setting and would otherwise go
  out directly.
- Tests bring a Tor network of their own (`lb_test_proxies::tor`): no test needs the real one.
