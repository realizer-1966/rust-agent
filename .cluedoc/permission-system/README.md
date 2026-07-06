---
title: Permission System
sources:
  - src/permission/mod.rs
---

```mermaid
flowchart TD
    CMD["Incoming command"] --> BL{"Matches blocklist?"}
    BL -->|"yes"| DENY["Denied"]
    BL -->|"no"| AUTO{"Auto-approve all?"}
    AUTO -->|"yes"| ALLOW["Allowed"]
    AUTO -->|"no"| APPROVED{"Matches auto-approved list?"}
    APPROVED -->|"yes"| ALLOW
    APPROVED -->|"no"| SAFE{"Is a safe read command?"}
    SAFE -->|"yes"| ALLOW
    SAFE -->|"no"| NEEDS["Needs approval"]
```

## Abstract

The permission system is the boundary layer between the agent's intentions and the host system. Every shell command and file write passes through a three-tier check — blocked, auto-approved, or needs-approval — before execution. A blocklist catches dangerous patterns, an auto-approve list whitelists known-safe commands, and a global toggle can bypass approval entirely.

## Introduction

An agent that can run shell commands and write files is powerful, but that power is dangerous without a gate. The permission system provides that gate with a layered approach: first deny anything explicitly dangerous, then allow anything explicitly safe, then ask for human approval on everything else. This keeps the agent autonomous for routine operations while preventing destructive actions.

## Related Work

This paper is a child of the root overview:

- [Parent — rust-agent](../README.md)

The permission system is used by and configured through these siblings:

- [Tools](../tools/README.md) — consults the permission check before executing any command or file write.
- [Configuration](../configuration/README.md) — supplies the blocklist, auto-approve list, and global toggle values.

## Description

Every command enters the check pipeline and is evaluated against three tiers in order:

| Tier | Outcome | Trigger |
|---|---|---|
| Blocked | Denied | Command matches a blocklist pattern |
| Auto-approved | Allowed | Global toggle on, or command matches auto-approve list, or command is a known-safe read |
| Needs approval | NeedsApproval | Nothing above matched |

The blocklist is checked first and uses substring matching — if the command contains or starts with any blocked pattern, it is denied immediately with the matching pattern cited as the reason. This catches dangerous operations like forced recursive deletes, disk formatting, and privilege escalation.

If the blocklist does not match, the system checks whether auto-approve-all mode is enabled. When on, every command that is not blocked is allowed without further checks. This is the escape hatch for users who want full autonomy.

When auto-approve-all is off, the system checks the user-configured auto-approve list. Commands matching these patterns are allowed. If that also fails, a built-in set of safe read-only commands — listing, printing, searching, status checks, and version-control queries — is checked by base command name. Anything that falls through all layers is returned as needing approval.

File access follows a simpler path: if auto-approve-all is on, access is allowed; otherwise it needs approval. There is no safe-read shortcut for files.

```mermaid
flowchart LR
    subgraph Three tiers
        T1["1. Blocklist → deny"]
        T2["2. Auto-approve → allow"]
        T3["3. Safe reads → allow"]
        T4["4. Fallback → ask"]
        T1 --> T2 --> T3 --> T4
    end
```

## Conclusion

The permission system gives the agent a safe boundary: dangerous commands are blocked, safe ones flow through, and the rest pauses for human judgment. To see how these checks gate tool execution, read [Tools](../tools/README.md). To see how the blocklist and auto-approve list are configured, read [Configuration](../configuration/README.md).