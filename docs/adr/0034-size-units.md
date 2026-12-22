# 0034. GB means 1024³ bytes everywhere

- Status: Accepted (in force before the record was written; confirmed 2026-12-23)
- Sources: the owner's answers (2026-12-23); 0027; `crates/rolid-core/src/space.rs`

## Context

The program writes KB, MB, GB and TB for powers of 1024. Exact names of these units are KiB, MiB, GiB;
disks are sold in powers of 1000. The question was left open by 0027.

## Decision

- KB, MB, GB and TB stay, as powers of 1024, everywhere: lists, free space, transfers, dialogs.
- The help says that 1 GB is 1024³ bytes and why a disk looks smaller than on its box.
- No setting for it.

## Why

- File managers people come from (WinSCP, Total Commander, Windows Explorer) count the same way.
- One meaning needs no setting, and sizes in two places can be compared.

## Consequences

- A disk sold as 1 TB shows as 931 GB.

## What breaks if it is simplified

- **Another unit in one place only:** the size of a file and the free space next to it no longer
  compare.

## Open questions

- The transfer speed limit is written in KiB/s and MiB/s: to be looked at with the units in 0.9.5.
