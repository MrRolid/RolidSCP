# 0026. The default proxy is a section of the settings window

- Status: Accepted, planned for 0.9.3; extends 0013
- Sources: the owner's answer to the 0.9.3 question 10; 0013

## Context

In 0.9.2 the default proxy got a small dialog of its own (Settings → Default proxy…), saved at
once, apart from every other setting.

## Decision

- The default proxy is a section **Proxy** of the settings window, saved with the window's
  **Save** like the other settings, and dropped with **Cancel**.
- The section has the kind (none, SOCKS5, HTTP CONNECT), address, port, user and password, and
  the warning before a password is saved for an HTTP proxy.
- The password still goes only to the saved passwords (`proxy:default`), when the window is saved.
- The menu item Settings → Default proxy… stays and opens the settings window at this section.

## Why

- One place and one way of saving for all settings.
- The menu item keeps the feature findable (every feature has a menu item).

## Consequences

- Two running copies merge the default proxy with the other settings (0008), as before.

## What breaks if it is simplified

- **Saving the proxy at once while the rest waits for Save:** Cancel no longer undoes everything.
- **Dropping the menu item:** the feature is only reachable through the settings window.

## Open questions

- None.
