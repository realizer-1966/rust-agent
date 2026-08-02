//! Agent module containing the core agent implementation

mod core;
mod state;
mod message;

pub use core::{Agent, AgentBuilder};
pub use message::{Message, MessageRole};
pub use state::AgentState;