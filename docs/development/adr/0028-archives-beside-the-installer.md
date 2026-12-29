# 0028 — Archives beside the installer

- Status: accepted
- Date: 2026-12-29

## Context

The program came as an installer only. Two groups of people cannot use one: those who want to take their profiles along
on a USB stick or may not install programs, and developers who build the browser into a product of their own and need no
manager.

An unpacked copy of the same programs did not serve them. It used the data folder and the endpoint of the user, so it
showed the profiles of an installed program and talked to its service. Its update ran the installer, which would have put
a second program into the user's folder. And what it kept opened on one computer only: `secrets.bin`, with the data key
of every profile, is protected with DPAPI for the Windows account.

## Decision

- **Two archives, one build.** `portable` holds the manager and the service's programs, `cli` the service's programs
  alone. They are the files of the installer, without a switch of their own.
- **A folder decides.** While `Luzarix Browser Data` lies beside the programs, it is the data folder. Both archives bring
  it. Without it a copy uses the user's folder and shares it with an installed program. The name is long on purpose: a
  product that holds our programs may have a folder `data`.
- **A portable copy is apart.** Its endpoint carries a hash of the folder's real path, so two copies are two and one is
  the same however it was opened. The manager's name among the running programs and the files of its web view follow the
  folder too.
- **Its keys travel.** In a portable folder `secrets.bin` is not protected. A key beside it would only look like
  protection. The archive, the guide and the manager's settings say that whoever has the folder has the profiles. A folder
  that is moved into a portable copy or out of it changes at the first start.
- **It ends soon.** Ten seconds after the last client and the last profile its service ends, so that the disk can be taken
  away.
- **It updates itself without an installer.** The manager replaces the programs file by file, all or none, from a signed
  archive of the release.

## Alternatives

- **A password for the folder.** It would protect the profiles of a lost stick. It needs a question at every start, in the
  manager, on the command line and in every client. It can be added later: the file names its own kind.
- **The engine inside the archives.** Every release would carry it three times. The service fetches it once, checks its
  signature, and a product that must not download packs the folder after `lbctl engines install`.
- **The engine alone for developers.** It is in the release, but without the service it has no fingerprint and no way to
  the network.

## Consequences

- A release has two more files, and `updates.json` a second entry, `windows-x86_64-portable`.
- The client libraries repeat the rule of the endpoint in their own language; a test of each starts a portable copy.
- Unprotected secrets on a lost stick are the price of a copy that opens anywhere. The transfer file (`.lbprofile`) stays
  the protected way to move a profile.
