# 0021. One word for one thing, and the formal address in Czech

- Status: Accepted (0.9.2)
- Sources: the owner's answer to the open words of the glossary; `docs/GLOSSARY.md`

## Context

The glossary found several words used for one thing in the messages, the help and the release
notes (saved server or profile, reconnecting or restoring, and others), and Czech messages
mixing the informal and the formal address.

## Decision

- The words of the glossary are used in the messages, the help and the release notes:
  **saved server** (not profile), **reconnection** (not restoring the connection),
  **lost connection** for the state and **drop-out** for its cause, **saved passwords** (vault
  only in the code), **running copy** (instance only in the code), **jump host**
  (in Czech the word the translation already uses, in every message).
- Czech uses the formal address everywhere.
- Code names (`Profile`, `vault`) do not have to change.
- Released notes are history and stay as they were.

## Why

One word for one thing lets a user find the help for a message, and translators translate one
word one way.

## Consequences

- The messages in `po/*.po` change with their English source; the translations are updated with
  them.

## What breaks if it is simplified

- New text written with the old words: the glossary is the list to check against.

## Open questions

- None.
