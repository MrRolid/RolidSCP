# 0033. apt and RPM repositories on GitHub Pages, signed with the release key

- Status: Accepted, planned for 0.9.5 (apt first, RPM after it)
- Sources: the owner's assignment and answers (2026-12-22 and 2026-12-23); trials with the packages of
  0.9.4 in containers (Fedora 43, Leap 16.0, Tumbleweed)

## Context

Whoever installs a downloaded package gets no updates. A repository of our own adds the program to
the updates of the system. GitHub Pages has limits: 1 GB for a site, about 100 GB of traffic a month;
one package has 14 MB.

## Decision

- **Address** `https://mrrolid.github.io/RolidSCP/apt/`, suite `stable`. It stays for good: users have
  it in their systems.
- **Adding it**: the package `rolidscp-archive-keyring` carries the key and the source, which
  accepts the key for this repository only (`Signed-By`). The way by hand is in the README as the
  second choice. `apt-key` is never used.
- **Signed with the release key.** The key ends in November 2029; it is prolonged by 10 years, with the
  same fingerprint, before the repository is published. The keyring package brings a prolonged key
  to users.
- **The last 5 versions** are kept.
- **Filled only by a finished release**: a workflow of its own runs after the release build of a tag is
  green, takes the published packages, checks their signature and publishes the repository. No
  package is committed to git.
- **Tests in containers** (Debian, Ubuntu, Linux Mint): adding the repository, installing,
  updating from an older version, going over from a downloaded package, removing; a changed package
  and a wrong signature are refused.
- **RPM** the same way after apt is finished: signed packages and signed metadata, for Fedora and
  openSUSE, with a test that a foreign key is refused.

## Why

- `Signed-By`: our key cannot vouch for packages of another repository in the user's system.
- The key in a package: otherwise every user would have to renew it by hand.
- The last 5 versions: a step back stays possible and the site stays far below the limits.

## Consequences

- The release key must be prolonged on the owner's computer and stored again in the secrets of the
  repository on GitHub.

## What breaks if it is simplified

- **Publishing before the release is finished:** a build that fails its tests gets to users as an
  update.
- **`trusted=yes` or no signature:** whoever controls the network installs what they want, as root.
- **Letting the key end:** updates stop for everyone, with an error from apt.

## Open questions

- None.
