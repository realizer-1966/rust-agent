//! Agent state management

use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Represents the current state of an agent
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AgentState {
    /// Agent is idle, waiting for input
    Idle,
    /// Agent is processing/thinking
    Thinking,
    /// Agent is executing a tool
    Executing { tool_name: String },
    /// Agent is waiting for external input
    Waiting,
    /// Agent has completed its task
    Completed,
    /// Agent encountered an error
    Error { message: String },
}

/// Conversation history entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversationTurn {
    /// Role of the message sender
    pub role: MessageRole,
    /// Content of the message
    pub content: String,
    /// Timestamp of the message
    pub timestamp: String,
}

/// Role in a conversation
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum MessageRole {
    /// User message
    User,
    /// Agent response
    Assistant,
    /// System message
    System,
    /// Tool output
    Tool,
}

/// Agent's internal state container
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentStateContainer {
    /// Current agent state
    pub state: AgentState,
    /// Conversation history
    pub history: VecDeque<ConversationTurn>,
    /// Maximum history size
    pub max_history_size: usize,
    /// Current iteration count
    pub iteration: usize,
    /// Maximum iterations allowed
    pub max_iterations: usize,
}

impl Default for AgentStateContainer {
    fn default() -> Self {
        Self {
            state: AgentState::Idle,
            history: VecDeque::new(),
            max_history_size: 100,
            iteration: 0,
            max_iterations: 10,
        }
    }
}

impl AgentStateContainer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a message to history
    pub fn add_message(&mut self, role: MessageRole, content: String) {
        let timestamp = chrono::Utc::now().to_rfc3339();
        self.history.push_back(ConversationTurn {
            role,
            content,
            timestamp,
        });

        // Trim history if it exceeds max size
        while self.history.len() > self.max_history_size {
            self.history.pop_front();
        }
    }

    /// Get the last N messages
    pub fn get_recent_messages(&self, n: usize) -> Vec<&ConversationTurn> {
        self.history.iter().rev().take(n).collect()
    }

    /// Clear history
    pub fn clear_history(&mut self) {
        self.history.clear();
    }

    /// Increment iteration counter
    pub fn increment_iteration(&mut self) -> usize {
        self.iteration += 1;
        self.iteration
    }

    /// Reset iteration counter
    pub fn reset_iteration(&mut self) {
        self.iteration = 0;
    }

    /// Check if max iterations reached
    pub fn max_iterations_reached(&self) -> bool {
        self.iteration >= self.max_iterations
    }

    /// Set agent state
    pub fn set_state(&mut self, state: AgentState) {
        self.state = state;
    }

    /// Get current state
    pub fn get_state(&self) -> &AgentState {
        &self.state
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_message() {
        let mut container = AgentStateContainer::new();
        container.add_message(MessageRole::User, "Hello".to_string());
        
        assert_eq!(container.history.len(), 1);
        assert_eq!(container.history[0].role, MessageRole::User);
        assert_eq!(container.history[0].content, "Hello");
    }

    #[test]
    fn test_history_limit() {
        let mut container = AgentStateContainer {
            max_history_size: 3,
            ..Default::default()
        };

        for i in 0..5 {
            container.add_message(MessageRole::User, format!("Message {}", i));
        }

        assert_eq!(container.history.len(), 3);
        assert_eq!(container.history[0].content, "Message 2");
    }

    #[test]
    fn test_iteration_counter() {
        let mut container = AgentStateContainer::new();
        
        assert_eq!(container.increment_iteration(), 1);
        assert_eq!(container.increment_iteration(), 2);
        assert!(!container.max_iterations_reached());
        
        container.iteration = 10;
        assert!(container.max_iterations_reached());
    }
}