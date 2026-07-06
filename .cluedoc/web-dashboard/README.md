---
title: Web Dashboard
sources:
  - src/web/mod.rs
---

```mermaid
flowchart TD
    CFG["Configuration"] --> EN{"Web enabled?"}
    EN -->|"no"| SKIP["Skip"]
    EN -->|"yes"| BIND["Bind 127.0.0.1:6175"]
    BIND --> STATE["Shared state: Arc + Mutex"]
    STATE --> ROUTES["Routes"]
    ROUTES --> R1["GET / — dashboard HTML"]
    ROUTES --> R2["GET /api/status — agent info"]
    ROUTES --> R3["POST /api/chat — send message"]
    ROUTES --> R4["GET /api/messages — history"]
```

## Abstract

The web dashboard is a dark-themed single-page application served by an axum HTTP server bound to localhost. It exposes routes for the dashboard HTML, agent status, chat, and message history. Shared state behind an Arc-and-Mutex holds the config and message log. Full agent integration is pending — the chat endpoint currently echoes — and the server is localhost-only for security.

## Introduction

A browser interface complements the terminal by offering a persistent, visual chat window with status at a glance. The web dashboard provides this without exposing the agent to the network: the server binds to localhost only, so only the local user can reach it. The frontend is a self-contained HTML page with no build step, keeping the single-binary philosophy intact.

## Related Work

This paper is a child of the root overview:

- [Parent — rust-agent](../README.md)

The web dashboard depends on and relates to these siblings:

- [Configuration](../configuration/README.md) — supplies the enabled toggle and port.
- [CLI Channel](../cli-channel/README.md) — the foreground terminal channel that runs while the web server operates in the background.

## Description

The server starts only when the web-enabled toggle is on. It binds to the loopback address on the configured port — six-one-seven-five by default — ensuring no external network exposure.

| Route | Method | Returns |
|---|---|---|
| / | GET | Dashboard HTML (single-page, dark theme) |
| /api/status | GET | JSON: agent name, owner, model, URL, Telegram state, message count |
| /api/chat | GET | JSON info on how to POST |
| /api/chat | POST | JSON response (currently echoes; agent integration pending) |
| /api/messages | GET | JSON array of all stored messages |

Shared state is held in an Arc-wrapped Mutex containing the configuration and a vector of chat entries. Each chat entry stores a role, content, and timestamp. The status endpoint reads config fields and the message count under the lock; the chat endpoint appends both the user message and the assistant response under the lock.

The dashboard HTML is a single static page served inline — no external assets, no build tooling. It uses a dark color scheme with a teal accent, a status bar at the top, a scrollable chat area, and a text input with a send button. JavaScript on the page fetches status and messages on load, and posts to the chat endpoint on send, refreshing the message list afterward.

```mermaid
flowchart LR
    subgraph Frontend
        HTML["Dark SPA"]
        JS["Fetch status + messages"]
    end
    subgraph Backend
        STATE["Arc Mutex state"]
        LOCK["Lock, read/write, unlock"]
    end
    HTML --> JS
    JS --> STATE
    STATE --> LOCK
```

Security is intentionally minimal: because the server binds to localhost only, no remote client can reach it. There is no authentication, no TLS, and no CORS configuration — the assumption is that only the local user is present. The chat endpoint does not yet route messages through the agent; it echoes back a placeholder noting that integration is pending.

## Conclusion

The web dashboard provides a localhost-only, dark-themed browser interface with status and chat routes, backed by shared state under a lock. Agent integration is the next step. To see how the web port and enabled toggle are configured, read [Configuration](../configuration/README.md). For the foreground terminal interface, read [CLI Channel](../cli-channel/README.md).