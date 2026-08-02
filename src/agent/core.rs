//! Core agent implementation

use super::message::{Action, ActionType, Message};
use super::state::{AgentState, AgentStateContainer, MessageRole};
use crate::tools::{ToolRegistry, ToolResult};
use anyhow::Result;
use std::sync::Arc;
use tokio::sync::RwLock;

/// The main Agent struct
pub struct Agent {
    /// Agent name
    pub name: String,
    /// Tool registry
    tools: Arc<RwLock<ToolRegistry>>,
    /// Internal state
    state: AgentStateContainer,
    /// System prompt
    system_prompt: String,
}

/// Builder for creating agents
pub struct AgentBuilder {
    name: String,
    system_prompt: String,
    max_history_size: usize,
    max_iterations: usize,
}

impl Default for AgentBuilder {
    fn default() -> Self {
        Self {
            name: "Agent".to_string(),
            system_prompt: "You are a helpful AI assistant.".to_string(),
            max_history_size: 100,
            max_iterations: 10,
        }
    }
}

impl AgentBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the agent's name
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    /// Set the system prompt
    pub fn with_system_prompt(mut self, prompt: impl Into<String>) -> Self {
        self.system_prompt = prompt.into();
        self
    }

    /// Set maximum history size
    pub fn with_max_history_size(mut self, size: usize) -> Self {
        self.max_history_size = size;
        self
    }

    /// Set maximum iterations per run
    pub fn with_max_iterations(mut self, iterations: usize) -> Self {
        self.max_iterations = iterations;
        self
    }

    /// Build the agent
    pub fn build(self) -> Agent {
        let mut state = AgentStateContainer::new();
        state.max_history_size = self.max_history_size;
        state.max_iterations = self.max_iterations;

        // Add system prompt to history
        state.add_message(MessageRole::System, self.system_prompt.clone());

        Agent {
            name: self.name,
            tools: Arc::new(RwLock::new(ToolRegistry::new())),
            state,
            system_prompt: self.system_prompt,
        }
    }

    /// Build the agent with a custom tool registry
    pub fn build_with_tools(mut self, registry: ToolRegistry) -> Agent {
        let mut state = AgentStateContainer::new();
        state.max_history_size = self.max_history_size;
        state.max_iterations = self.max_iterations;

        state.add_message(MessageRole::System, self.system_prompt.clone());

        Agent {
            name: self.name,
            tools: Arc::new(RwLock::new(registry)),
            state,
            system_prompt: self.system_prompt,
        }
    }
}

impl Agent {
    /// Get the agent's name
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Get current state
    pub fn state(&self) -> &AgentState {
        &self.state.state
    }

    /// Get conversation history
    pub fn history(&self) -> &std::collections::VecDeque<super::state::ConversationTurn> {
        &self.state.history
    }

    /// Clear conversation history
    pub fn clear_history(&mut self) {
        self.state.clear_history();
        self.state.add_message(MessageRole::System, self.system_prompt.clone());
    }

    /// Register a tool
    pub async fn register_tool<T: crate::tools::Tool + 'static>(&mut self, tool: T) {
        let mut tools = self.tools.write().await;
        tools.register(tool);
    }

    /// Get list of available tools
    pub async fn list_tools(&self) -> Vec<crate::tools::ToolMetadata> {
        let tools = self.tools.read().await;
        tools.list_tools()
    }

    /// Run the agent with an input
    pub async fn run(&mut self, input: &str) -> Result<String> {
        self.state.set_state(AgentState::Thinking);
        self.state.add_message(MessageRole::User, input.to_string());
        self.state.reset_iteration();

        let mut current_input = input.to_string();
        let mut response = String::new();

        loop {
            // Check iteration limit
            if self.state.max_iterations_reached() {
                self.state.set_state(AgentState::Error {
                    message: "Max iterations reached".to_string(),
                });
                return Ok("Error: Max iterations reached".to_string());
            }

            self.state.increment_iteration();

            // Think about the input (simple echo for now - would be replaced with LLM logic)
            let action = self.think(&current_input).await?;

            match action.action_type {
                ActionType::Respond => {
                    response = action.content;
                    self.state.add_message(MessageRole::Assistant, response.clone());
                    self.state.set_state(AgentState::Completed);
                    break;
                }
                ActionType::UseTool { tool_name } => {
                    self.state.set_state(AgentState::Executing {
                        tool_name: tool_name.clone(),
                    });

                    let result = self.execute_tool(&tool_name, &action.content).await?;

                    if result.success {
                        current_input = format!(
                            "Tool '{}' returned: {}. What should I do next?",
                            tool_name, result.output
                        );
                    } else {
                        current_input = format!(
                            "Tool '{}' failed: {}. How should I proceed?",
                            tool_name,
                            result.error.unwrap_or_default()
                        );
                    }

                    self.state.set_state(AgentState::Thinking);
                }
                ActionType::Think => {
                    // Internal thinking, continue loop
                    current_input = format!(
                        "Previous thought: {}. Continue processing.",
                        action.content
                    );
                }
                ActionType::AskClarification => {
                    response = action.content;
                    self.state.set_state(AgentState::Waiting);
                    break;
                }
            }
        }

        Ok(response)
    }

    /// Process input and decide on an action (placeholder for LLM integration)
    async fn think(&self, input: &str) -> Result<Action> {
        // This is a placeholder - in a real implementation, this would call an LLM
        // For now, implement simple pattern matching

        let input_lower = input.to_lowercase();

        // Check for tool usage patterns
        if input_lower.contains("calculate") || input_lower.contains("calc:") {
            let expr = extract_after_keyword(input, &["calculate", "calc:"]);
            return Ok(Action::use_tool("calc", expr.unwrap_or_else(|| input.to_string())));
        }

        if input_lower.contains("read file") || input_lower.contains("cat ") {
            let path = extract_after_keyword(input, &["read file", "read ", "cat "]);
            return Ok(Action::use_tool("file_read", path.unwrap_or_else(|| input.to_string())));
        }

        if input_lower.contains("write file") || input_lower.contains("save to") {
            return Ok(Action::use_tool(
                "file_write",
                input.to_string(),
            ));
        }

        if input_lower.contains("shell") || input_lower.contains("run command") {
            let cmd = extract_after_keyword(input, &["shell", "run command", "execute"]);
            return Ok(Action::use_tool("shell", cmd.unwrap_or_else(|| input.to_string())));
        }

        // Default: respond directly
        Ok(Action::respond(format!(
            "I received: \"{}\". I can help with calculations, file operations, and shell commands.",
            input
        )))
    }

    /// Execute a tool
    async fn execute_tool(&self, name: &str, input: &str) -> Result<ToolResult> {
        let tools = self.tools.read().await;
        tools.execute(name, input).await
    }

    /// Continue after receiving clarification
    pub async fn continue_with(&mut self, input: &str) -> Result<String> {
        if !matches!(self.state.state, AgentState::Waiting) {
            return Ok("Agent is not waiting for input".to_string());
        }

        self.run(input).await
    }
}

/// Helper function to extract text after a keyword
fn extract_after_keyword(text: &str, keywords: &[&str]) -> Option<String> {
    for keyword in keywords {
        if let Some(pos) = text.to_lowercase().find(keyword) {
            let start = pos + keyword.len();
            let extracted = text[start..].trim();
            if !extracted.is_empty() {
                return Some(extracted.to_string());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tools::builtin::BuiltinTools;

    #[tokio::test]
    async fn test_agent_creation() {
        let agent = AgentBuilder::new()
            .with_name("TestAgent")
            .with_system_prompt("Test prompt")
            .build();

        assert_eq!(agent.name(), "TestAgent");
        assert!(matches!(agent.state(), AgentState::Idle));
    }

    #[tokio::test]
    async fn test_agent_with_tools() {
        let mut registry = ToolRegistry::new();
        BuiltinTools::new().register_all(&mut registry);

        let mut agent = AgentBuilder::new()
            .with_name("ToolAgent")
            .build_with_tools(registry);

        let tools = agent.list_tools().await;
        assert!(!tools.is_empty());
    }

    #[tokio::test]
    async fn test_agent_simple_response() {
        let mut agent = AgentBuilder::new().build();
        let response = agent.run("Hello").await.unwrap();
        assert!(response.contains("Hello"));
    }

    #[tokio::test]
    async fn test_agent_calculation() {
        let mut registry = ToolRegistry::new();
        BuiltinTools::new().register_all(&mut registry);

        let mut agent = AgentBuilder::new().build_with_tools(registry);
        let response = agent.run("Calculate 2 + 2").await.unwrap();
        assert!(response.contains("4") || response.contains("calc"));
    }
}