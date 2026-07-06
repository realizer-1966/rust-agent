---
title: rust-agent
sources:
  - src/main.rs
  - Cargo.toml
---

```mermaid
flowchart TD
    ROOT["rust-agent: Soul-Driven AI Agent"]
    ROOT --> AGENT["Agentic Loop"]
    ROOT --> SOUL["Soul & Identity"]
    ROOT --> PERM["Permission System"]
    ROOT --> PROV["Ollama Provider"]
    ROOT --> TOOLS["Tools"]
    ROOT --> MEM["Memory"]
    ROOT --> CFG["Configuration"]
    ROOT --> CHAN["Channels"]
    CHAN --> CLI["CLI"]
    CHAN --> TG["Telegram"]
    ROOT --> WEB["Web Dashboard"]
```

## Abstract

rust-agent is a soul-driven, lightweight AI agent written in Rust. It runs a multi-step agentic loop that calls tools — shell commands, file operations — governed by a permission system. Its personality is defined by markdown files the user owns (soul, persona, taste, heartbeat). It communicates via CLI, Telegram, and a web dashboard, and stores persistent memories in SQLite with full-text search.

## Introduction

Coding agents have changed who writes software. The human directs; the agent does. But most agents are heavy — megabytes of Node.js, dozens of dependencies, complex setups. rust-agent takes a different approach: a single Rust binary, compiled with everything built in, running on anything from a desktop to an Android phone. The soul system, inspired by Mercury's design, keeps the personality in markdown files the user owns. The agentic loop, inspired by Vercel's AI SDK pattern, iterates with tool calls until a final answer is ready.

## Related Work

This root paper is the parent of the whole set. Its capabilities are documented in the following children:

- [Agentic Loop](./agentic-loop/README.md) — the multi-step reasoning engine.
- [Soul & Identity](./soul-and-identity/README.md) — the personality system.
- [Permission System](./permission-system/README.md) — the boundary layer for tools.
- [Ollama Provider](./ollama-provider/README.md) — the LLM HTTP client.
- [Tools](./tools/README.md) — the four built-in capabilities.
- [Memory](./memory/README.md) — SQLite-backed persistent recall.
- [Configuration](./configuration/README.md) — TOML config and setup wizard.
- [CLI Channel](./cli-channel/README.md) — the terminal interface.
- [Telegram Channel](./telegram-channel/README.md) — the messaging interface.
- [Web Dashboard](./web-dashboard/README.md) — the browser interface.

## Description

rust-agent is a single-binary Rust application built on tokio for async runtime. The system has one organizing idea — the agentic loop — and several services around it.

```mermaid
flowchart LR
    subgraph User defines
    A["soul/*.md"]
    B["config.toml"]
    end
    subgraph rust-agent provides
    D["agentic loop"]
    E["4 tools"]
    F["memory layer"]
    G["3 channels"]
    end
    A --> D
    B --> D
    D --> E
    D --> F
    D --> G
```

A user message arrives through any channel. The agent loads its system prompt — composed from the soul files and guardrails — and enters a multi-step loop. At each step, the LLM decides whether to respond with text or call a tool. If it calls a tool, the permission system checks whether the action is allowed. If allowed, the tool executes and its result returns to the LLM. The loop continues until the LLM produces a final text response, which is sent back through the originating channel.

The soul system supplies personality from four markdown files with template variables. The permission system enforces a dangerous-command blocklist and an auto-approve list. The memory layer stores typed memories in SQLite with FTS5 full-text search. The web dashboard provides a dark-themed browser UI on localhost.

## Conclusion

rust-agent turns one recurring design — a soul-driven agent with permission-hardened tools, persistent memory, and multi-channel access — into a single Rust binary. The user defines the personality; the agent supplies the loop, the tools, the memory, and the boundaries. To understand the whole, start with the [Agentic Loop](./agentic-loop/README.md), then follow [Soul & Identity](./soul-and-identity/README.md).