---
title: Tools
sources:
  - src/tools/mod.rs
---

```mermaid
flowchart TD
    DEFS["Tool definitions for LLM"] --> LLM["Model requests a tool call"]
    LLM --> EXEC["Tool registry executes"]
    EXEC --> PCHECK{"Permission check"}
    PCHECK -->|"allowed"| RUN["Run the tool"]
    PCHECK -->|"denied / needs approval"| BLOCK["Return error message"]
    RUN --> RESULT["Tool result"]
    BLOCK --> RESULT
    RESULT --> LOOP["Back to agentic loop"]
```

## Abstract

The tool registry exposes four capabilities to the LLM: running shell commands, reading files, writing files, and listing directories. Every command and file write passes through the permission system before execution. Reads truncate at fifty kilobytes, writes create parent directories automatically, and directory listings are sorted with type indicators.

## Introduction

An agent without tools can only talk. With tools, it can inspect its environment, run builds, read source code, and persist output. The tool registry provides a small, focused set of four capabilities — enough for real work without the sprawling surface area of a plugin system. Each tool is gated by the permission system so the agent's power stays bounded.

## Related Work

This paper is a child of the root overview:

- [Parent — rust-agent](../README.md)

The tools are invoked by and gated through these siblings:

- [Agentic Loop](../agentic-loop/README.md) — calls the registry when the LLM requests a tool, and feeds results back into the conversation.
- [Permission System](../permission-system/README.md) — checks each command and file write before the tool executes.

## Description

The registry exposes four tools, each defined with a name, description, and JSON-schema parameter block that the LLM uses to decide when and how to call them:

| Tool | Purpose | Key behavior |
|---|---|---|
| Run command | Execute a shell command | Permission-checked before execution |
| Read file | Return file contents | Truncated at 50 KB with a note |
| Write file | Persist content to a path | Parent directories auto-created |
| List directory | Enumerate directory entries | Sorted, with folder/file icons |

When the LLM requests a tool call, the registry parses the JSON arguments and dispatches to the matching tool. Invalid JSON returns an error result immediately.

The run-command tool consults the permission system before executing anything. If the check returns allowed, the command runs through a shell; if denied or needing approval, an error result is returned without execution. Output combines standard output and standard error.

The read-file tool reads the full file contents. If the content exceeds fifty kilobytes, it is truncated at that boundary with an appended note stating the total character count, so the LLM knows the file is larger than what it received.

The write-file tool checks file-access permission before writing. If allowed, it ensures the parent directory exists — creating it recursively if needed — then writes the content. This means the LLM can write to paths that do not yet exist without a separate mkdir step.

The list-directory tool reads a directory and returns sorted entries, each prefixed with an icon indicating whether it is a folder or a file.

```mermaid
flowchart LR
    subgraph Four tools
        A["Run command"]
        B["Read file"]
        C["Write file"]
        D["List directory"]
    end
    A --> PERM["Permission gate"]
    C --> PERM
```

## Conclusion

The four tools give the agent a practical action surface — shell, files, and directories — while the permission system keeps each invocation bounded. To see how tool results flow back into the reasoning cycle, read [Agentic Loop](../agentic-loop/README.md). To understand the gate each tool passes through, read [Permission System](../permission-system/README.md).