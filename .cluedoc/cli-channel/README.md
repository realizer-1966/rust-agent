---
title: CLI Channel
sources:
  - src/channel/cli.rs
---

```mermaid
flowchart TD
    START["Channel starts"] --> BANNER["Welcome banner"]
    BANNER --> PROMPT["Show prompt with agent name"]
    PROMPT --> READ["Line editor reads input"]
    READ --> SLASH{"Starts with /?"}
    SLASH -->|"yes"| CMD["Handle slash command"]
    SLASH -->|"no"| THINK["Show thinking indicator"]
    THINK --> AGENT["Send to agent"]
    AGENT --> RESP["Print response"]
    CMD --> PROMPT
    RESP --> PROMPT
    READ -->|"Ctrl+C"| CONT["Continue, hint /exit"]
    READ -->|"EOF"| EXIT["Exit"]
```

## Abstract

The CLI channel is the terminal interface — the default way to interact with the agent. It uses a line editor for input with history, supports slash commands for help, status, clearing history, and exit, shows a thinking indicator while the agent works, handles Ctrl+C and EOF gracefully, and greets the user with a welcome banner.

## Introduction

The simplest, most reliable channel for a local agent is the terminal. No browser, no network, no token — just a prompt and a response. The CLI channel provides this with a comfortable line-editing experience, quick slash commands for common actions, and graceful signal handling so the user never loses their session to an accidental keypress.

## Related Work

This paper is a child of the root overview:

- [Parent — rust-agent](../README.md)

The CLI channel is one of three interfaces and relates to these siblings:

- [Agentic Loop](../agentic-loop/README.md) — the reasoning engine the channel sends each user message to.
- [Telegram Channel](../telegram-channel/README.md) — a sibling channel for messaging.
- [Web Dashboard](../web-dashboard/README.md) — a sibling channel for the browser.

## Description

On start, the channel prints a banner with the agent's name and a hint about available commands, then enters a read loop. Each iteration shows a prompt prefixed with the agent's name and reads a line of input through a line editor that maintains history across the session.

| Input | Handling |
|---|---|
| Empty line | Ignored, loop continues |
| /help | Prints the command list |
| /status | Prints agent name and model source |
| /clear | Clears conversation history |
| /exit or /quit | Prints goodbye and exits |
| Unknown /command | Prints an error hinting at /help |
| Any other text | Sent to the agent for processing |

When a non-command line is entered, a thinking indicator is printed before the agent processes the input. Once the response arrives, the indicator is cleared and the response is printed. Errors are caught and displayed inline rather than crashing the session.

Signal handling is deliberate: Ctrl+C prints a reminder that /exit quits rather than killing the session, and EOF (Ctrl+D) prints goodbye and exits cleanly. Other readline errors are logged and the loop breaks.

```mermaid
flowchart LR
    subgraph Slash commands
        H["/help"]
        S["/status"]
        C["/clear"]
        E["/exit /quit"]
    end
    subgraph Signal handling
        I["Ctrl+C → continue"]
        O["EOF → exit"]
    end
```

## Conclusion

The CLI channel is the default, zero-dependency interface — a line-edited prompt with slash commands, a thinking indicator, and graceful signal handling. To see what happens to each message after it leaves the channel, read [Agentic Loop](../agentic-loop/README.md). For alternative interfaces, read [Telegram Channel](../telegram-channel/README.md) or [Web Dashboard](../web-dashboard/README.md).