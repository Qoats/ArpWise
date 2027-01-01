# Security policy

## Supported versions

Security fixes are provided for the latest released version (currently the
0.5.x series) distributed through GitHub Releases, crates.io, npm, Scoop and
winget.

## Reporting a vulnerability

Please do not open a public issue for a security problem.

Report it by email to **support@axim.ch** with:

- the ArpWise version and operating system,
- a description of the issue and its impact,
- steps to reproduce or a proof of concept, if available.

You will get an acknowledgement as soon as possible; a fix and a coordinated
disclosure date will be agreed with you. Credit is given in the release notes
unless you prefer to stay anonymous.

## Scope

ArpWise is a local network scanner that runs without administrator rights and
without kernel drivers. Areas of particular interest:

- memory safety of the native calls (`SendARP` on Windows and OS commands),
- validation of user input (subnets, port ranges, MAC addresses, file paths),
- handling of downloaded files (IEEE OUI registry, npm post-install archive,
  checksum verification),
- unintended network traffic or data written outside the user's ArpWise
  configuration folder.

Only scan networks you own or are authorized to inspect.
