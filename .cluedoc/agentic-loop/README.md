---
title: Agentic Loop
sources:
  - src/agent/mod.rs
---

```mermaid
flowchart TD
    IN["User input arrives"] --> SYS["Load system prompt from soul"]
    SYS --> MEM["Retrieve relevant memories"]
    MEM --> HIST["Assemble conversation history (last 20)"]
    HIST --> STEP["Increment step counter"]
    STEP --> CHECK{"Step > max?"}
    CHECK -->|"yes"| MAX["Return max-steps message"]
    CHECK -->|"no"| CALL["Send messages to LLM"]
    CALL --> TOOLS{"Tool calls?"}
    TOOLS -->|"none"| FINAL["Accept text as final answer"]
    TOOLS -->|"present"| EXEC["Execute each tool"]
    EXEC --> RESULT["Append tool results to messages"]
    RESULT --> STEP
```

## Abstract

The agentic loop is the central reasoning engine of the agent. It receives a user message, assembles a system prompt and conversation history, then iterates in a multi-step cycle — calling the LLM, executing any requested tools, feeding results back — until the LLM produces a final text answer or a step ceiling is reached.

## Introduction

A single LLM call is often insufficient for real tasks. The model may need to inspect a file, run a command, then reason about the output before answering. The agentic loop solves this by treating each LLM response as a decision point: answer now, or act first and answer later. Without such a loop, the agent would be a glorified chat client; with it, the agent becomes an actor capable of multi-step problem solving.

## Related Work

This paper is a child of the root overview:

- [Parent — rust-agent](../README.md)

The loop depends on several sibling subsystems:

- [Soul & Identity](../soul-and-identity/README.md) — supplies the system prompt loaded at the top of each run.
- [Ollama Provider](../ollama-provider/README.md) — the LLM HTTP client the loop calls each step.
- [Tools](../tools/README.md) — the capabilities the loop executes when the LLM requests action.
- [Permission System](../permission-system/README.md) — gates each tool invocation inside the loop.
- [Memory](../memory/README.md) — provides recalled context injected before the loop begins.

## Description

When a user message arrives, the loop first composes the system prompt from the soul files, applying the agent name and owner to template variables. It then retrieves up to five relevant memories from the memory store and assembles the full message list: the system prompt first, followed by the last twenty conversation messages.

With the message list ready, the loop enters its iteration phase. A step counter starts at zero and increments on every pass. The configured maximum — twenty-five steps by default — acts as a hard ceiling; if exceeded, the loop returns a max-steps-reached message and halts.

| Step Phase | Action |
|---|---|
| Pre-loop | Load system prompt, retrieve memories, assemble history |
| Each iteration | Send messages to LLM, inspect response |
| Tool branch | Execute each requested tool, append results to messages |
| Final branch | No tool calls → accept text as the answer, break |

On each call, the LLM response is inspected. If it contains no tool calls, the response text is taken as the final answer and the loop exits. If tool calls are present, each is executed in order, and every result is appended back into the message list as a user-role note. The loop then repeats, sending the updated messages to the LLM for the next round of reasoning.

```mermaid
flowchart LR
    A["LLM response"] --> B{"Has tool calls?"}
    B -->|"no"| C["Final text answer"]
    B -->|"yes"| D["Run each tool"]
    D --> E["Append results"]
    E --> F["Next iteration"]
```

## Conclusion

The agentic loop is the heartbeat of the agent — a bounded, iterative cycle that turns a single prompt into multi-step action. It coordinates the soul, provider, tools, permissions, and memory into one coherent process. To understand what the loop loads at the top of each run, read [Soul & Identity](../soul-and-identity/README.md). To see how each tool invocation is gated, read [Permission System](../permission-system/README.md).