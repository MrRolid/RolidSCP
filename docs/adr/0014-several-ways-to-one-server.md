# 0014. Several ways to one server: one key, refuse on a different key, the first way first

- Status: Accepted, planned for 0.9.3 (moved out of 0.9.2); extended by 0025
- Sources: the owner's answer to the 0.9.2 question 7; ROADMAP 0.9.3; 0005, 0007

## Context

A server can be reached in more than one way, for example directly in the local network and
through a jump host from elsewhere. Trying them in turn must not let a forged server key on one
way be "solved" by taking the next way.

## Decision

- All ways of one saved server check the server key under **one name** (as `HostKeyAlias`):
  the saved server, not the address of the way.
- A **different key** on any way means **refuse**, not try the next way.
- Only a failure to connect (no route, refused, timeout) moves to the next way. The local way
  gets a short limit of 3 s.
- A way is never switched while connected. After a lost connection the reconnection starts
  again from the first way.
- The program shows which way is in use.
- It is a version of its own, 0.9.3; the versions after it moved by one.

## Why

- One name for the key: the same server is the same server, whatever the way.
- Refusing on a different key: otherwise an attack on one way is passed by silently.
- Not switching while connected: a switch would break the transfers under way.

## Consequences

- A server that really has different keys on different ways (two machines behind one name) cannot
  be one saved server with several ways.

## What breaks if it is simplified

- Checking the key per address: the first connection through each way asks again, and a forged
  key on one way is trusted as "unknown".
- Moving to the next way on a key error: a forged key goes unnoticed.

## Open questions

- None.
