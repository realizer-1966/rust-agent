---
title: Soul & Identity
sources:
  - src/soul/mod.rs
---

```mermaid
flowchart TD
    DIR["Soul directory"] --> S["soul.md"]
    DIR --> P["persona.md"]
    DIR --> T["taste.md"]
    DIR --> H["heartbeat.md"]
    S --> SYS["System prompt composition"]
    G["Hardcoded guardrails"] --> SYS
    P --> SYS
    SYS --> SP["Final system prompt sent to LLM"]
```

## Abstract

The soul system defines who the agent is. Four user-owned markdown files — soul, persona, taste, and heartbeat — supply identity, voice, aesthetic, and self-reflection prompts. Template variables weave the agent name and owner throughout, and a set of hardcoded guardrails anchors the system prompt with non-negotiable rules.

## Introduction

Most AI agents inherit whatever personality the underlying model provides. The soul system takes the opposite stance: the user owns the personality as plain markdown, and the agent never breaks character. This design, inspired by Mercury's soul architecture, means the identity is portable, editable, and entirely decoupled from the model. When the agent first runs, it auto-initializes default soul files so the user has a starting point to customize.

## Related Work

This paper is a child of the root overview:

- [Parent — rust-agent](../README.md)

The soul system feeds into and is configured by these siblings:

- [Agentic Loop](../agentic-loop/README.md) — loads the composed system prompt at the start of each run.
- [Configuration](../configuration/README.md) — provides the agent name, owner, and soul directory path used for template substitution and file loading.

## Description

The soul directory contains four markdown files, each with a distinct role:

| File | Purpose |
|---|---|
| soul.md | Core identity, values, emotional foundation |
| persona.md | Speaking style, quirks, tone |
| taste.md | Preferences, aesthetic, what to avoid |
| heartbeat.md | Self-reflection prompts for periodic ticks |

When the soul loads, it checks whether each file exists. If a file is missing, a default template is written in its place and used — this is the auto-init behavior that ensures a first-run user has something to work with.

All four files and the guardrails use two template variables: the agent name and the owner. These are substituted into the text wherever the corresponding placeholders appear, so a single set of templates can serve any named agent serving any owner.

The guardrails are hardcoded — not a markdown file — and cannot be removed by the user. They enforce identity protection: never identify as an underlying model, always stay in character, refuse harmful requests, keep responses concise, and admit uncertainty rather than fabricate.

The system prompt is composed from three parts in order: the soul text, the guardrails, then the persona. The taste and heartbeat files are available separately for specialized prompts rather than being included in the main system prompt.

```mermaid
flowchart LR
    subgraph Composed into system prompt
        A["soul.md"] --> B["guardrails"]
        B --> C["persona.md"]
    end
    subgraph Available separately
        D["taste.md"]
        E["heartbeat.md"]
    end
```

## Conclusion

The soul system keeps the agent's identity in the user's hands as editable markdown while hardcoding the guardrails that keep it safe and in-character. It is the first thing the agentic loop loads. To see how the soul directory path and agent name are configured, read [Configuration](../configuration/README.md). To see how the composed prompt drives the loop, read [Agentic Loop](../agentic-loop/README.md).