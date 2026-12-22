# 0031. The check for a new version asks for consent first, sends three values and installs nothing

- Status: Accepted, planned for 0.9.5 (its last part, after the package repositories)
- Sources: the owner's assignment (2026-12-22); 0013 and 0026 (the default proxy)

## Context

The program does not say when a newer version is out. Whoever installs a downloaded package or the
AppImage finds out only on the releases page. A check has to contact a server, and a file manager
that knows people's servers must not send anything they did not agree to.

## Decision

- **Address**: `GET https://rolid.com/api/apps/rolidscp/version.json`. Other programs of the owner
  will use the same address with another name in the path; it is kept in one place in the code.
- **What is sent**: the parameters `v` (version of the program), `os` (system) and `osv` (version of
  the system). Nothing else: no identifier of the installation, no computer name, nothing about
  servers.
- **Answer**: `{"latest":"0.9.5","released":"2027-01-10"}`, optionally with `prerelease` and
  `prerelease_released`, which are offered only to someone who runs a pre-release. Unknown keys
  are ignored. Versions are compared by their numbers: 0.9.10 is newer than 0.9.9.
- **Consent**: the program asks once, existing users too. Without consent nothing is sent. It can be
  turned off in the settings; the Help menu has a check by hand.
- **When**: at most once a day, in the background, with a short time limit. It never delays the start
  or blocks the window. It goes through the default proxy of the settings.
- **Errors**: no server, 404, a senseless or too large answer are only written to the log by the
  automatic check. The check by hand says that the version could not be found out.
- **A new version** is shown quietly on the RolidSCP button and in the About dialog, never in a window
  that pops up. One version can be skipped.
- **Nothing is downloaded or installed.** The program advises by the way it was installed: from the
  repository the update of the system, for the AppImage AppImageUpdate, otherwise it opens the
  releases page on GitHub. That address is fixed in the program and never taken from the answer.
- The README and the help say exactly what is sent, when, and how to turn it off. The privacy page says
  what the server keeps: the time, the IP address, the country, the version and the system, and after
  90 days only totals without addresses.
- **Tests first**, against a local stand-in for the server: no request without consent, the exact
  content of the request, a newer, the same and an older version, 0.9.10 after 0.9.9, every
  kind of error.

## Why

- Consent first: nobody finds out from a network log that the program calls home.
- Advice instead of an update: the package manager and AppImageUpdate check signatures and
  checksums; an updater of our own would be a second way to put code on the computer.

## Consequences

- The server sees the IP address of everyone who agreed; that is why its text says so.
- The program needs TLS, which it does not have yet (SSH brings its own encryption).
- Until the server exists, every check ends as an error in the log.

## What breaks if it is simplified

- **Asking only new users:** an update starts sending data for people who never agreed.
- **Taking the download address from the answer:** whoever controls the server sends users to a
  package of their own.
- **Comparing versions as text:** 0.9.10 counts as older than 0.9.9.
- **Checking in the thread of the window:** a dead network freezes the start.

## Open questions

- Who runs a pre-release? Answered (2026-12-23): only a version with a suffix, such as
  `1.0.0-beta.1`. The 0.9 versions do not count, though GitHub marks their releases as pre-releases.
- The password of the default proxy is among the locked saved passwords? Answered (2026-12-23): the
  automatic check is left out without a question and the log says so.
- Which TLS library? Answered (2026-12-23): rustls, with the certificates of the system
  (no list of certificates of our own, so a company's certificate works).
