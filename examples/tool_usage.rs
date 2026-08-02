//! Custom tool example
//!
//! This example demonstrates how to create and register custom tools.

use rust_agent::{Agent, AgentBuilder, Tool, ToolMetadata, ToolRegistry, ToolResult};
use anyhow::Result;
use async_trait::async_trait;

// Custom tool: Weather (simulated)
#[derive(Debug)]
struct WeatherTool;

#[async_trait]
impl Tool for WeatherTool {
    fn metadata(&self) -> ToolMetadata {
        ToolMetadata {
            name: "weather".to_string(),
            description: "Get current weather for a city (simulated)".to_string(),
            input_schema: "City name (string)".to_string(),
            enabled: true,
        }
    }

    async fn execute(&self, input: &str) -> Result<ToolResult> {
        let city = input.trim();
        
        // Simulated weather data
        let weather_data = match city.to_lowercase().as_str() {
            "seoul" => "Seoul: 22°C, Partly Cloudy, Humidity 65%",
            "tokyo" => "Tokyo: 25°C, Sunny, Humidity 70%",
            "london" => "London: 15°C, Rainy, Humidity 85%",
            "new york" => "New York: 20°C, Clear, Humidity 55%",
            _ => "Weather data not available for this city",
        };

        Ok(ToolResult::success(weather_data))
    }
}

// Custom tool: Random number generator
#[derive(Debug)]
struct RandomTool;

#[async_trait]
impl Tool for RandomTool {
    fn metadata(&self) -> ToolMetadata {
        ToolMetadata {
            name: "random".to_string(),
            description: "Generate a random number between min and max".to_string(),
            input_schema: r#"{"min": number, "max": number}"#.to_string(),
            enabled: true,
        }
    }

    async fn execute(&self, input: &str) -> Result<ToolResult> {
        #[derive(serde::Deserialize)]
        struct RandomInput {
            min: i32,
            max: i32,
        }

        let parsed: RandomInput = match serde_json::from_str(input) {
            Ok(p) => p,
            Err(e) => return Ok(ToolResult::failure(format!("Invalid input: {}", e))),
        };

        if parsed.min >= parsed.max {
            return Ok(ToolResult::failure("min must be less than max".to_string()));
        }

        let random_num = rand::random::<i32>() % (parsed.max - parsed.min) + parsed.min;
        Ok(ToolResult::success(format!(
            "Random number between {} and {}: {}",
            parsed.min, parsed.max, random_num
        )))
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter("rust_agent=info")
        .init();

    println!("🤖 Rust Agent - Custom Tool Example\n");

    // Create agent with custom tools
    let mut registry = ToolRegistry::new();
    
    // Register built-in tools
    rust_agent::tools::builtin::BuiltinTools::new().register_all(&mut registry);
    
    // Register custom tools
    registry.register(WeatherTool);
    registry.register(RandomTool);

    let mut agent = AgentBuilder::new()
        .with_name("CustomAgent")
        .with_system_prompt("You are an assistant with custom tools for weather and random numbers.")
        .build_with_tools(registry);

    println!("Agent '{}' created with custom tools!\n", agent.name());

    // List all available tools
    println!("Available tools:");
    for tool in agent.list_tools().await {
        println!("  - {}: {}", tool.name, tool.description);
    }
    println!();

    // Use custom weather tool
    println!("--- Weather Query ---");
    let response = agent.run("What's the weather in Seoul?").await?;
    println!("Agent: {}\n", response);

    // Use custom random tool
    println!("--- Random Number ---");
    let random_input = serde_json::json!({
        "min": 1,
        "max": 100
    });
    let response = agent.run(&format!("Generate random: {}", random_input)).await?;
    println!("Agent: {}\n", response);

    // Use built-in calculator
    println!("--- Built-in Calculator ---");
    let response = agent.run("Calculate 15 * 3").await?;
    println!("Agent: {}\n", response);

    println!("✅ Custom tool examples completed!");

    Ok(())
}