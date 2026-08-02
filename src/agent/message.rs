//! Message types for agent communication

use crate::agent::state::MessageRole;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A message in the agent system
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    /// Unique message ID
    pub id: String,
    /// Role of the message sender
    pub role: MessageRole,
    /// Content of the message
    pub content: String,
    /// Timestamp
    pub timestamp: String,
    /// Optional metadata
    pub metadata: Option<MessageMetadata>,
}

/// Additional metadata for messages
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MessageMetadata {
    /// Tool name if this is a tool-related message
    pub tool_name: Option<String>,
    /// Parent message ID for threading
    pub parent_id: Option<String>,
    /// Custom key-value pairs
    pub extra: std::collections::HashMap<String, String>,
}

impl Message {
    /// Create a new user message
    pub fn user(content: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            role: MessageRole::User,
            content: content.into(),
            timestamp: chrono::Utc::now().to_rfc3339(),
            metadata: None,
        }
    }

    /// Create a new assistant message
    pub fn assistant(content: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            role: MessageRole::Assistant,
            content: content.into(),
            timestamp: chrono::Utc::now().to_rfc3339(),
            metadata: None,
        }
    }

    /// Create a new system message
    pub fn system(content: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            role: MessageRole::System,
            content: content.into(),
            timestamp: chrono::Utc::now().to_rfc3339(),
            metadata: None,
        }
    }

    /// Create a new tool message
    pub fn tool(content: impl Into<String>, tool_name: impl Into<String>) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            role: MessageRole::Tool,
            content: content.into(),
            timestamp: chrono::Utc::now().to_rfc3339(),
            metadata: Some(MessageMetadata {
                tool_name: Some(tool_name.into()),
                parent_id: None,
                extra: std::collections::HashMap::new(),
            }),
        }
    }

    /// Set parent message ID for threading
    pub fn with_parent(mut self, parent_id: impl Into<String>) -> Self {
        self.metadata
            .get_or_insert_with(MessageMetadata::default)
            .parent_id = Some(parent_id.into());
        self
    }

    /// Add extra metadata
    pub fn with_extra(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.metadata
            .get_or_insert_with(MessageMetadata::default)
            .extra
            .insert(key.into(), value.into());
        self
    }
}

/// Action that the agent wants to take
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Action {
    /// Action type
    pub action_type: ActionType,
    /// Action content/parameters
    pub content: String,
}

/// Types of actions the agent can take
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ActionType {
    /// Respond directly to the user
    Respond,
    /// Use a tool
    UseTool { tool_name: String },
    /// Think/plan internally
    Think,
    /// Request more information
    AskClarification,
}

impl Action {
    /// Create a respond action
    pub fn respond(content: impl Into<String>) -> Self {
        Self {
            action_type: ActionType::Respond,
            content: content.into(),
        }
    }

    /// Create a use tool action
    pub fn use_tool(tool_name: impl Into<String>, input: impl Into<String>) -> Self {
        Self {
            action_type: ActionType::UseTool {
                tool_name: tool_name.into(),
            },
            content: input.into(),
        }
    }

    /// Create a think action
    pub fn think(content: impl Into<String>) -> Self {
        Self {
            action_type: ActionType::Think,
            content: content.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_message() {
        let msg = Message::user("Hello");
        assert_eq!(msg.role, MessageRole::User);
        assert_eq!(msg.content, "Hello");
        assert!(!msg.id.is_empty());
    }

    #[test]
    fn test_tool_message() {
        let msg = Message::tool("Result", "calculator");
        assert_eq!(msg.role, MessageRole::Tool);
        assert!(msg.metadata.is_some());
        assert_eq!(msg.metadata.unwrap().tool_name, Some("calculator".to_string()));
    }

    #[test]
    fn test_action_creation() {
        let action = Action::use_tool("file_read", "/tmp/test.txt");
        match action.action_type {
            ActionType::UseTool { tool_name } => {
                assert_eq!(tool_name, "file_read");
            }
            _ => panic!("Wrong action type"),
        }
        assert_eq!(action.content, "/tmp/test.txt");
    }
}