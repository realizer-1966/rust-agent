---
title: Configuration
sources:
  - src/config/mod.rs
  - src/main.rs
---

```mermaid
flowchart TD
    FILE["~/.rust-agent/config.toml"] --> LOAD{"Exists?"}
    LOAD -->|"yes"| READ["Parse TOML"]
    LOAD -->|"no"| DEF["Write defaults + notify"]
    READ --> CFG["Config struct"]
    DEF --> CFG
    CFG --> SEC["Sections"]
    SEC --> A["agent name / owner / dirs"]
    SEC --> O["ollama url / model / key / max_steps"]
    SEC --> W["web enabled / port"]
    SEC --> T["telegram enabled / token / users"]
    SEC --> P["permissions toggles / lists"]
```

## Abstract

Configuration is a TOML file at the agent's home directory with sections for the agent identity, Ollama connection, web dashboard, Telegram channel, and permissions. A setup wizard interactively collects the essential values and initializes soul files. The command-line interface offers start, setup, status, and web subcommands with sensible defaults throughout.

## Introduction

A single-binary agent needs configuration that is simple to write, easy to read, and trivial to edit by hand. TOML provides this: a plain-text file with clearly named sections that a user can open in any text editor. When the file does not exist, defaults are written automatically so the agent is never blocked on first run. A guided setup wizard covers the interactive path for users who prefer prompts over editing.

## Related Work

This paper is a child of the root overview:

- [Parent — rust-agent](../README.md)

Configuration feeds into these siblings:

- [Soul & Identity](../soul-and-identity/README.md) — receives the agent name, owner, and soul directory path.
- [Ollama Provider](../ollama-provider/README.md) — receives the endpoint URL, model, API key, and step ceiling.
- [Permission System](../permission-system/README.md) — receives the blocklist, auto-approve list, and toggles.

## Description

The configuration file lives at a path under the user's home directory by default. On load, if the file exists it is parsed as TOML; if not, a default configuration is written to that path and the user is told to run setup.

| Section | Key fields | Default |
|---|---|---|
| Agent | name, owner, soul dir, data dir | "Rusty", "owner", ~/.rust-agent/soul, ~/.rust-agent/data |
| Ollama | url, model, api_key, max_steps | ollama.com/v1, gpt-oss:120b, none, 25 |
| Web | enabled, port | true, 6175 |
| Telegram | enabled, bot_token, allowed_users | false, empty, none |
| Permissions | auto_approve_all, cwd_only, blocked, auto_approved | false, true, dangerous set, safe read set |

The default blocklist includes commands for privilege escalation, forced recursive deletion, disk formatting, raw disk writes, and system shutdown or reboot. The default auto-approve list includes basic listing, printing, and read-only version-control commands.

The setup wizard is an interactive prompt that walks the user through the essential fields — agent name, owner name, Ollama URL, model, optional API key, and optional Telegram configuration — then initializes the soul files with the chosen name and owner before saving the config.

The command-line interface provides four subcommands:

| Command | Effect |
|---|---|
| start | Load config, spawn web and Telegram if enabled, run the CLI channel (default) |
| setup | Run the interactive setup wizard |
| status | Print version, paths, URL, model, web port, and Telegram state |
| web | Run only the web dashboard server |

A global config-path flag lets the user point at an alternative TOML file.

## Conclusion

Configuration keeps the agent's settings in one editable TOML file with sensible defaults and a guided setup wizard. It is the single source of truth for identity, provider, channels, and permissions. To see how the config shapes the agent's personality, read [Soul & Identity](../soul-and-identity/README.md). To see how it feeds the LLM client, read [Ollama Provider](../ollama-provider/README.md).