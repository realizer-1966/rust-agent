---
title: Memory
sources:
  - src/memory/mod.rs
---

```mermaid
flowchart TD
    STORE["Memory store opens"] --> DB["SQLite database file"]
    DB --> MEM["memories table"]
    DB --> FTS["FTS5 virtual table"]
    DB --> CONV["conversations table"]
    MEM --> TRIG["Insert trigger"]
    TRIG --> FTS
    QUERY["User input"] --> TOKENS["Split into tokens"]
    TOKENS --> FTSQ["Build OR query"]
    FTSQ --> SEARCH["FTS5 ranked search"]
    SEARCH --> RESULTS["Relevant memories"]
```

## Abstract

The memory layer persists typed memories and conversation transcripts in a local SQLite database with FTS5 full-text search. Memories carry a kind, content, and confidence score; conversations are timestamped and indexed. Retrieval splits the user query into tokens, builds an OR query, and returns ranked matches from the full-text index.

## Introduction

An agent that forgets everything between messages is limited to the current context window. Persistent memory lets the agent recall facts about the user, past decisions, and prior conversations without stuffing everything into the prompt. SQLite with FTS5 provides this in a single local file — no external database server, no network dependency, no operational burden.

## Related Work

This paper is a child of the root overview:

- [Parent — rust-agent](../README.md)

The memory layer is consulted by this sibling:

- [Agentic Loop](../agentic-loop/README.md) — retrieves relevant memories before each run and injects them into context.

## Description

The memory store opens a SQLite database file in the configured data directory, creating it and its parent directories if needed. On first open, it initializes two tables and a full-text index:

| Schema object | Columns / purpose |
|---|---|
| memories table | id, kind, content, confidence, created_at, last_seen |
| memories FTS5 table | Full-text index over memory content, backed by the memories table |
| conversations table | id, role, content, timestamp |

An insert trigger keeps the FTS5 index in sync: whenever a new memory row is inserted, the trigger adds a corresponding row to the FTS5 table keyed by rowid. This means every saved memory is automatically searchable without a separate indexing step.

Saving a memory generates a unique identifier, records the current timestamp for both creation and last-seen, and inserts the row with the provided kind, content, and confidence. Saving a conversation works similarly, storing the role and content with a timestamp; a time index on the conversations table supports efficient recent-message queries.

Retrieval takes the user's input, splits it into whitespace-delimited tokens longer than two characters, and joins them with OR into an FTS5 query string. The search joins the FTS5 table back to the memories table on rowid, orders by FTS rank, and returns up to the requested limit of memory contents. If the query produces no tokens or the search fails, an empty list is returned gracefully.

```mermaid
flowchart LR
    A["Save memory"] --> B["memories row"]
    B --> C["Trigger → FTS5 row"]
    D["User query"] --> E["Tokenize → OR query"]
    E --> F["FTS5 MATCH, rank-ordered"]
    F --> G["Top-N memory contents"]
```

All storage is local — the database file lives in the agent's data directory on the same host as the agent process. There is no remote database, no sync, and no network round-trip for memory operations.

## Conclusion

The memory layer gives the agent persistent, searchable recall in a single local SQLite file, with FTS5 providing ranked keyword search over saved memories. To see how retrieved memories are injected into the reasoning cycle, read [Agentic Loop](../agentic-loop/README.md).