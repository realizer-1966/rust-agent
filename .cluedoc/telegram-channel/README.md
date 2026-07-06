---
title: Telegram Channel
sources:
  - src/channel/telegram.rs
---

```mermaid
flowchart TD
    CFG["Configuration loaded"] --> EN{"Telegram enabled?"}
    EN -->|"no"| SKIP["Skip — do nothing"]
    EN -->|"yes"| TOKEN{"Bot token present?"}
    TOKEN -->|"empty"| WARN["Log warning, return"]
    TOKEN -->|"set"| SPAWN["Spawn background tokio task"]
    SPAWN --> STUB["Current: log and wait"]
    STUB --> PLAN["Planned: teloxide bot polling"]
```

## Abstract

The Telegram channel is a config-driven messaging interface that runs as a background task alongside the CLI. It is enabled by a toggle, authenticates with a bot token, and restricts access to a list of allowed user IDs. In its current state it is a stub that validates configuration and logs readiness; full bot polling via teloxide is planned.

## Introduction

Not every interaction happens at the terminal. A Telegram bot lets the user reach the agent from a phone, share it with a small group, or send quick requests without opening a shell. The Telegram channel is designed to run alongside the CLI and web channels as one of several concurrent interfaces, all sharing the same agent core.

## Related Work

This paper is a child of the root overview:

- [Parent — rust-agent](../README.md)

The Telegram channel depends on and relates to these siblings:

- [Configuration](../configuration/README.md) — supplies the enabled toggle, bot token, and allowed user list.
- [CLI Channel](../cli-channel/README.md) — the foreground channel that runs while Telegram operates in the background.

## Description

The channel is entirely config-driven. Three fields govern its behavior:

| Config field | Role |
|---|---|
| enabled | Master toggle — if false, the channel never starts |
| bot_token | Authentication credential — if empty, the channel logs a warning and returns |
| allowed_users | Access-control list of Telegram user IDs permitted to interact |

When the agent starts, if the enabled toggle is on, a background tokio task is spawned to run the Telegram channel. The task first checks whether a bot token is present; an empty token causes a warning log and an early return, so the agent can run with Telegram enabled but unconfigured without crashing.

In its current implementation, the channel is a stub: after validating the token, it logs that the channel has started (including the token length for debugging) and returns. The teloxide dependency — the Rust crate for Telegram bot development — is included in the project, and the planned implementation will use it for long-polling bot updates, message routing to the agent core, and enforced access control against the allowed-user list.

```mermaid
flowchart LR
    A["enabled?"] --> B["token?"]
    B --> C["spawn background task"]
    C --> D["stub: log + return"]
    D --> E["planned: teloxide polling"]
    E --> F["access control by user ID"]
    E --> G["route messages to agent"]
```

## Conclusion

The Telegram channel is scaffolded and config-gated but not yet wired to the agent core. It validates its configuration, runs as a background task, and is ready for teloxide-based implementation. To see how it is configured, read [Configuration](../configuration/README.md). For the foreground interface that runs today, read [CLI Channel](../cli-channel/README.md).