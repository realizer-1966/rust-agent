//! Basic agent example
//!
//! This example demonstrates how to create and run a simple agent.

use rust_agent::{Agent, AgentBuilder, ToolRegistry};
use rust_agent::tools::builtin::BuiltinTools;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing for logging
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("rust_agent=info".parse().unwrap()),
        )
        .init();

    println!("🤖 Rust Agent - Basic Example\n");

    // Create a new agent with built-in tools
    let mut registry = ToolRegistry::new();
    BuiltinTools::new().register_all(&mut registry);

    let mut agent = AgentBuilder::new()
        .with_name("Helper")
        .with_system_prompt("You are a helpful assistant that can perform calculations and file operations.")
        .with_max_iterations(5)
        .build_with_tools(registry);

    println!("Agent '{}' created!", agent.name());
    println!("Available tools:");
    for tool in agent.list_tools().await {
        println!("  - {}: {}", tool.name, tool.description);
    }
    println!();

    // Example 1: Simple greeting
    println!("--- Example 1: Greeting ---");
    let response = agent.run("Hello!").await?;
    println!("Agent: {}\n", response);

    // Example 2: Calculation
    println!("--- Example 2: Calculation ---");
    let response = agent.run("Calculate 25 + 17").await?;
    println!("Agent: {}\n", response);

    // Example 3: Another calculation
    println!("--- Example 3: Division ---");
    let response = agent.run("What is 100 / 4?").await?;
    println!("Agent: {}\n", response);

    // Example 4: File operation
    println!("--- Example 4: File Write ---");
    let write_input = serde_json::json!({
        "path": "/tmp/rust_agent_test.txt",
        "content": "Hello from Rust Agent!"
    });
    let response = agent.run(&format!("Write file: {}", write_input)).await?;
    println!("Agent: {}\n", response);

    // Example 5: File read
    println!("--- Example 5: File Read ---");
    let response = agent.run("Read file /tmp/rust_agent_test.txt").await?;
    println!("Agent: {}\n", response);

    println!("✅ All examples completed!");

    Ok(())
}