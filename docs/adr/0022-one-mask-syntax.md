# 0022. One mask syntax for marking, search and ignored files

- Status: Accepted, planned for 0.9.7 (moved from 0.9.5 on 2026-12-23), with tests
- Sources: the owner's answer to the open words of the glossary; `crates/rolid-ui/src/marks.rs`,
  the search (globset); `docs/GLOSSARY.md`

## Context

Two different syntaxes are both called a mask. Marking a group (`+`, `-`): `*` and `?`, `[` is
an ordinary character, a word without wildcards matches only that exact name. Search (Ctrl+F7):
`[abc]` is a set of characters and a word without wildcards means "contains". The planned
ignored files by masks (0.9.7) would add a third use.

## Decision

- One syntax and one matcher for marking, search and ignored files: `*` any text, `?` one
  character, `[...]` a set (`[!...]` its negation), several masks separated by `;`, without
  regard to case (as marking does today). Masks that exclude are a question for 0.9.7.
- A word without wildcards matches the **exact name** everywhere. "Contains" stays only in the
  search as its own choice ("Name contains"), not as a meaning of a mask.
- It changes behavior: a mask with `[` in marking means a set afterwards. The help and the
  release notes say so; names with `[` can be written as `[[]`.
- Tests first: one table of masks and names run against marking, search and ignored files.

## Why

One word, one meaning: a mask that works in marking works the same in search.

## Consequences

- A mark mask like `photo[1].jpg` matches differently after the change.

## What breaks if it is simplified

- Keeping two matchers: they drift apart again; the shared table of tests is the check.

## Open questions

- Masks that exclude (as `|*.bak` in Total Commander): needed for ignored files? To be decided
  with the tests in 0.9.7.
