//! Integration tests for rust-agent

use rust_agent::{Agent, AgentBuilder, ToolRegistry};
use rust_agent::tools::builtin::BuiltinTools;

#[tokio::test]
async fn test_agent_with_all_builtin_tools() {
    let mut registry = ToolRegistry::new();
    BuiltinTools::new().register_all(&mut registry);

    let mut agent = AgentBuilder::new()
        .with_name("TestAgent")
        .with_max_iterations(5)
        .build_with_tools(registry);

    // Verify tools are registered
    let tools = agent.list_tools().await;
    assert!(tools.len() >= 5); // At least 5 built-in tools
}

#[tokio::test]
async fn test_agent_greeting() {
    let mut agent = AgentBuilder::new().build();
    let response = agent.run("Hello").await.unwrap();
    
    assert!(!response.is_empty());
    assert!(response.contains("Hello") || response.contains("received"));
}

#[tokio::test]
async fn test_agent_calculation_request() {
    let mut registry = ToolRegistry::new();
    BuiltinTools::new().register_all(&mut registry);

    let mut agent = AgentBuilder::new().build_with_tools(registry);
    let response = agent.run("Calculate 5 + 3").await.unwrap();
    
    // Should trigger calculator tool
    assert!(!response.is_empty());
}

#[tokio::test]
async fn test_agent_state_transitions() {
    use rust_agent::agent::AgentState;
    
    let mut agent = AgentBuilder::new().build();
    
    // Initial state should be Idle
    assert!(matches!(agent.state(), AgentState::Idle));
    
    // Run a simple command
    let _ = agent.run("Hello").await;
    
    // After completion, should be Completed
    assert!(matches!(agent.state(), AgentState::Completed));
}

#[tokio::test]
async fn test_agent_history() {
    let mut agent = AgentBuilder::new()
        .with_max_history_size(10)
        .build();

    agent.run("First message").await.unwrap();
    agent.run("Second message").await.unwrap();

    let history: Vec<_> = agent.history().collect();
    assert!(history.len() >= 2);
}

#[tokio::test]
async fn test_agent_clear_history() {
    let mut agent = AgentBuilder::new().build();
    
    agent.run("Message 1").await.unwrap();
    agent.run("Message 2").await.unwrap();
    
    let history_len_before = agent.history().len();
    assert!(history_len_before > 0);
    
    agent.clear_history();
    
    let history_len_after = agent.history().len();
    assert_eq!(history_len_after, 1); // Only system prompt remains
}

#[tokio::test]
async fn test_max_iterations() {
    let mut registry = ToolRegistry::new();
    BuiltinTools::new().register_all(&mut registry);

    let mut agent = AgentBuilder::new()
        .with_max_iterations(2)
        .build_with_tools(registry);

    // This should complete within iterations
    let response = agent.run("Hello").await.unwrap();
    assert!(!response.is_empty());
}

#[tokio::test]
async fn test_tool_registry() {
    let mut registry = ToolRegistry::new();
    
    // Initially empty
    assert!(registry.list_tools().is_empty());
    
    // Register built-in tools
    BuiltinTools::new().register_all(&mut registry);
    
    // Should have tools now
    let tools = registry.list_tools();
    assert!(!tools.is_empty());
    
    // Check specific tools exist
    assert!(registry.has_tool("calc"));
    assert!(registry.has_tool("file_read"));
    assert!(registry.has_tool("file_write"));
}

#[tokio::test]
async fn test_calculator_tool_directly() {
    use rust_agent::tools::{Tool, ToolResult};
    use rust_agent::tools::builtin::CalculatorTool;
    
    let tool = CalculatorTool;
    
    // Test addition
    let result = tool.execute("2 + 2").await.unwrap();
    assert!(result.success);
    assert!(result.output.contains("4"));
    
    // Test subtraction
    let result = tool.execute("10 - 3").await.unwrap();
    assert!(result.success);
    assert!(result.output.contains("7"));
    
    // Test multiplication
    let result = tool.execute("6 * 7").await.unwrap();
    assert!(result.success);
    assert!(result.output.contains("42"));
    
    // Test division
    let result = tool.execute("20 / 4").await.unwrap();
    assert!(result.success);
    assert!(result.output.contains("5"));
}

#[tokio::test]
async fn test_message_creation() {
    use rust_agent::agent::{Message, MessageRole};
    
    // Test user message
    let user_msg = Message::user("Hello");
    assert_eq!(user_msg.role, MessageRole::User);
    assert_eq!(user_msg.content, "Hello");
    
    // Test assistant message
    let assistant_msg = Message::assistant("Hi there!");
    assert_eq!(assistant_msg.role, MessageRole::Assistant);
    
    // Test system message
    let system_msg = Message::system("System init");
    assert_eq!(system_msg.role, MessageRole::System);
    
    // Test tool message
    let tool_msg = Message::tool("Result", "calculator");
    assert_eq!(tool_msg.role, MessageRole::Tool);
    assert!(tool_msg.metadata.is_some());
}

#[tokio::test]
async fn test_agent_builder_options() {
    let agent = AgentBuilder::new()
        .with_name("CustomName")
        .with_system_prompt("Custom system prompt")
        .with_max_history_size(50)
        .with_max_iterations(20)
        .build();
    
    assert_eq!(agent.name(), "CustomName");
}