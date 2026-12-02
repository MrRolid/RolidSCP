# 0025. What a way is, its time limit, and which servers have ways

- Status: Accepted, planned for 0.9.3; extends 0014
- Sources: the owner's answers to the 0.9.3 questions 6 to 9; 0010, 0011, 0012, 0013, 0014

## Context

[0014](0014-several-ways-to-one-server.md) decided that a saved server can have several ways,
tried in order, with one server key. It left open what a way consists of, which ways get the
short limit, whether hosts of `~/.ssh/config` get ways and how the terminal chooses one.

## Decision

- **A way** has its own address and port, and at most one of: a jump host, a proxy (0013) or a
  proxy command (0012). The user, key and password belong to the saved server, not to the way.
  The server key is checked under the saved server's name on every way (0014).
- A jump host used by a way takes its own ways in order. The whole chain has at most four jump
  hosts, as before.
- **Every way except the last gets 3 s** to connect; the last gets the full connection time limit.
  Only a failure to connect moves to the next way (0014). The program does not try to find out
  which network it is in.
- **Only saved servers have ways.** A host of `~/.ssh/config` has the one way the file gives;
  Save as server makes a saved server of it, which can then get more.
- **The terminal (Ctrl+P)** takes the way the panel's connection uses. When the panel has no
  connection, the program tries the ways in order with a short TCP check (the same limits) and
  gives `ssh` the first that answers; `ssh` itself does not try another way.
- The way in use is shown in the bar above the panel and in the tab's tooltip.

## Why

- Each way can need its own route out (a proxy at work, a jump host from home); everything
  about who logs in stays the same.
- A fixed order with a short limit is predictable; guessing the network is not.
- The file is read only (0010); adding ways to it would need writing it or keeping data aside.

## Consequences

- A local way that is slow to answer (over 3 s) is skipped while it is not the last.
- The terminal can go another way than the panel later takes, when the network changes between.

## What breaks if it is simplified

- **A way with its own user or key:** two ways would be two servers, and the key check under one
  name loses its meaning.
- **The full limit for every way:** an unreachable local way costs the whole time limit at every
  connection from outside.
- **The terminal trying ways through `ssh` alone:** `ssh` stops at the first failure.

## Open questions

- None.
