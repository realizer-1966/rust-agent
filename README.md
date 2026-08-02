# Rust Agent

A pure Rust agent framework with extensible tools and modular architecture.

## Features

- **🔧 Modular Design**: Independent, replaceable components
- **🛡️ Type Safety**: Leverages Rust's type system for compile-time guarantees
- **⚡ Async Support**: Built on tokio for asynchronous execution
- **🧩 Extensible Tools**: Easy to add custom tools
- **📝 Conversation History**: Built-in message tracking and state management
- **🔌 Plugin Architecture**: Register tools at runtime

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
rust-agent = "0.1.0"
tokio = { version = "1", features = ["full"] }
anyhow = "1.0"
```

## Quick Start

```rust
use rust_agent::{Agent, AgentBuilder, ToolRegistry};
use rust_agent::tools::builtin::BuiltinTools;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Create agent with built-in tools
    let mut registry = ToolRegistry::new();
    BuiltinTools::new().register_all(&mut registry);

    let mut agent = AgentBuilder::new()
        .with_name("Helper")
        .with_system_prompt("You are a helpful assistant.")
        .build_with_tools(registry);

    // Run the agent
    let response = agent.run("Calculate 25 + 17").await?;
    println!("{}", response);

    Ok(())
}
```

## Built-in Tools

| Tool | Description | Input |
|------|-------------|-------|
| `file_read` | Read contents of a file | File path (string) |
| `file_write` | Write content to a file | `{"path": "...", "content": "..."}` |
| `shell` | Execute a shell command | Command (string) |
| `http_get` | Make an HTTP GET request | URL (string) |
| `calc` | Evaluate mathematical expressions | Expression (e.g., "2 + 2") |

## Creating Custom Tools

Implement the `Tool` trait to create custom tools:

```rust
use rust_agent::{Tool, ToolMetadata, ToolResult};
use anyhow::Result;
use async_trait::async_trait;

#[derive(Debug)]
struct MyCustomTool;

#[async_trait]
impl Tool for MyCustomTool {
    fn metadata(&self) -> ToolMetadata {
        ToolMetadata {
            name: "my_tool".to_string(),
            description: "Does something useful".to_string(),
            input_schema: "Input description".to_string(),
            enabled: true,
        }
    }

    async fn execute(&self, input: &str) -> Result<ToolResult> {
        // Your tool logic here
        Ok(ToolResult::success("Result"))
    }
}

// Register the tool
let mut registry = ToolRegistry::new();
registry.register(MyCustomTool);
```

## Agent Configuration

```rust
let agent = AgentBuilder::new()
    .with_name("MyAgent")           // Agent name
    .with_system_prompt("...")       // System prompt
    .with_max_history_size(100)      // Max conversation history
    .with_max_iterations(10)         // Max iterations per run
    .build_with_tools(registry);
```

## Running Examples

```bash
# Basic agent example
cargo run --example basic_agent

# Custom tool example
cargo run --example tool_usage
```

## Running Tests

```bash
cargo test
```

## Project Structure

```
rust-agent/
├── Cargo.toml
├── src/
│   ├── lib.rs           # Library root
│   ├── agent/
│   │   ├── mod.rs
│   │   ├── core.rs      # Main agent implementation
│   │   ├── state.rs     # State management
│   │   └── message.rs   # Message types
│   ├── tools/
│   │   ├── mod.rs       # Tool trait and registry
│   │   └── builtin/     # Built-in tools
│   └── utils/           # Utility functions
├── examples/
│   ├── basic_agent.rs
│   └── tool_usage.rs
└── tests/
```

## Architecture

```
┌─────────────────────────────────────────┐
│           Agent Core                    │
│  ┌─────────────┐  ┌─────────────────┐  │
│  │ State Mgmt  │  │ Message System  │  │
│  └─────────────┘  └─────────────────┘  │
│  ┌─────────────┐  ┌─────────────────┐  │
│  │ Tool System │  │ Execution Loop  │  │
│  └─────────────┘  └─────────────────┘  │
└─────────────────────────────────────────┘
```

### Execution Flow

1. **Input**: User provides input
2. **Think**: Agent processes input and decides on action
3. **Act**: Agent executes action (respond or use tool)
4. **Observe**: Agent observes tool output
5. **Repeat**: Continue until task is complete

## License

MIT

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.
