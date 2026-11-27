# Code signing policy

Release binaries are currently not code-signed. This document describes the policy that applies whenever this project's releases are signed.

## Team roles

This project is maintained by a single person.

- Committers and reviewers: [ChanhoZ](https://github.com/ChanhoZ)
- Approvers: [ChanhoZ](https://github.com/ChanhoZ)

Changes proposed by anyone other than the repository owner (pull requests) are merged only after review by the reviewer above. Every signing request is approved manually by the approver.

## What is signed

- Only `numpad-fix.exe` built by GitHub Actions (`.github/workflows/build.yml`) from the source code in this repository.
- Signing is requested only for releases tagged `v*`, and each request is approved manually.
- Binaries from other projects are never signed with this project's certificate.

## Privacy policy

This program will not transfer any information to other networked systems unless specifically requested by the user or the person installing or operating it.

The program has no networking functionality at all.

## Changes to the system

The program changes only the following, all of which are documented in the README:

- **Num Lock state** — while enabled, it keeps Num Lock off. When it is turned off or exits, Num Lock is restored to the state from just before it was enabled.
- **Autostart entry** — only when the user checks "Run at Windows startup" in the tray menu, it writes the `numpad-fix` value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`. Unchecking it removes the value. If the entry already exists and points to a different location, the program updates it to its own current path at startup, so autostart follows the exe the user ran last.
- **Language setting** — only when the user picks English or 한국어 in the tray menu, it creates the `HKCU\Software\numpad-fix` key and writes the `Language` value. Picking "Automatic" removes the value and the key again.
