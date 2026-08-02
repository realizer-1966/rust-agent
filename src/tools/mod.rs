//! Tool system for the agent framework
//!
//! Tools are the building blocks that give agents capabilities.
//! Each tool implements the `Tool` trait and can be registered in the `ToolRegistry`.

pub mod builtin;

use anyhow::Result;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Result of a tool execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResult {
    /// Whether the tool execution was successful
    pub success: bool,
    /// The output of the tool
    pub output: String,
    /// Optional error message if failed
    pub error: Option<String>,
}

impl ToolResult {
    pub fn success(output: impl Into<String>) -> Self {
        Self {
            success: true,
            output: output.into(),
            error: None,
        }
    }

    pub fn failure(error: impl Into<String>) -> Self {
        let error_msg = error.into();
        Self {
            success: false,
            output: String::new(),
            error: Some(error_msg.clone()),
        }
    }
}

/// Metadata about a tool
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolMetadata {
    /// Unique name of the tool
    pub name: String,
    /// Human-readable description
    pub description: String,
    /// Input schema description
    pub input_schema: String,
    /// Whether the tool is enabled
    pub enabled: bool,
}

/// Trait that all tools must implement
#[async_trait]
pub trait Tool: Send + Sync {
    /// Returns the tool's metadata
    fn metadata(&self) -> ToolMetadata;

    /// Execute the tool with the given input
    async fn execute(&self, input: &str) -> Result<ToolResult>;
}

/// Registry for managing available tools
#[derive(Default)]
pub struct ToolRegistry {
    tools: HashMap<String, Box<dyn Tool>>,
}

impl ToolRegistry {
    pub fn new() -> Self {
        Self {
            tools: HashMap::new(),
        }
    }

    /// Register a tool in the registry
    pub fn register<T: Tool + 'static>(&mut self, tool: T) {
        let metadata = tool.metadata();
        self.tools.insert(metadata.name.clone(), Box::new(tool));
    }

    /// Get a tool by name
    pub fn get(&self, name: &str) -> Option<&dyn Tool> {
        self.tools.get(name).map(|t| t.as_ref())
    }

    /// List all registered tools
    pub fn list_tools(&self) -> Vec<ToolMetadata> {
        self.tools.values().map(|t| t.metadata()).collect()
    }

    /// Check if a tool exists
    pub fn has_tool(&self, name: &str) -> bool {
        self.tools.contains_key(name)
    }

    /// Execute a tool by name
    pub async fn execute(&self, name: &str, input: &str) -> Result<ToolResult> {
        match self.tools.get(name) {
            Some(tool) => tool.execute(input).await,
            None => Ok(ToolResult::failure(format!("Unknown tool: {}", name))),
        }
    }
}