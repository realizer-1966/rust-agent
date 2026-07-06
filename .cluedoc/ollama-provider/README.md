---
title: Ollama Provider
sources:
  - src/provider/mod.rs
---

```mermaid
flowchart TD
    MSGS["Message list + tool defs"] --> REQ["Build chat request JSON"]
    REQ --> URL["POST to /chat/completions"]
    URL --> AUTH["Attach bearer token from config or env"]
    AUTH --> SEND["Send with 120s timeout"]
    SEND --> RESP["Parse response"]
    RESP --> TEXT["Extract text content"]
    RESP --> CALLS["Extract tool calls"]
    TEXT --> OUT["Agent response"]
    CALLS --> OUT
```

## Abstract

The Ollama provider is the LLM HTTP client. It speaks the OpenAI-compatible chat completions API, authenticates with a bearer token sourced from configuration or environment variables, builds tool definitions for the model, and parses responses into text and tool-call components. A one-hundred-twenty-second timeout bounds every request.

## Introduction

The agent needs to talk to a language model, but it should not be coupled to a single vendor. By targeting the OpenAI-compatible chat completions endpoint — which Ollama Cloud and many other providers implement — the provider remains portable. The provider handles the mechanics of serialization, authentication, and response parsing so the agentic loop can work in terms of messages and tool calls alone.

## Related Work

This paper is a child of the root overview:

- [Parent — rust-agent](../README.md)

The provider is called by and configured through these siblings:

- [Agentic Loop](../agentic-loop/README.md) — invokes the provider each step with the current message list and tool definitions.
- [Configuration](../configuration/README.md) — supplies the endpoint URL, model name, API key, and step ceiling.

## Description

Each request begins with a message list and an optional set of tool definitions. The provider serializes these into a chat completions request — model name, messages, streaming disabled, and tools if provided — and posts to the chat completions endpoint under the configured base URL.

Authentication uses a bearer token. The provider looks for the key in three places, in order: the configuration file, an environment variable for the Ollama API key, and a second environment variable for the Ollama Cloud API key. If a non-empty key is found, it is attached as a bearer auth header; if none is found, the request is sent unauthenticated.

The HTTP client is built with a one-hundred-twenty-second timeout, which prevents the agent from hanging indefinitely on a slow or unresponsive endpoint.

| Request concern | Handling |
|---|---|
| Endpoint | Configured base URL + chat completions path |
| Auth | Bearer token from config, then env, then env fallback |
| Streaming | Disabled — responses are received whole |
| Timeout | 120 seconds |
| Tools | Serialized function definitions, omitted when none |

Tool definitions are built from the tool registry's plain definitions: each tool becomes a function-typed entry with a name, description, and JSON-schema parameter block. This is the format the OpenAI-compatible API expects.

On response, the provider extracts the first choice. The message's text content and tool-call list are pulled out and returned together as the agent response. If no choices are present, an error is raised. Non-success HTTP statuses are reported with the status code and response body.

## Conclusion

The Ollama provider is a thin, portable HTTP client that turns the OpenAI-compatible chat completions API into a simple message-and-tool-call interface for the agentic loop. To see how the loop drives these requests, read [Agentic Loop](../agentic-loop/README.md). To see how the endpoint and key are configured, read [Configuration](../configuration/README.md).