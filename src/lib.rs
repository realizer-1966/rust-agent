//! # Rust Agent
//!
//! A pure Rust agent framework with extensible tools and modular architecture.
//!
//! ## Features
//!
//! - **Modular Design**: Independent, replaceable components
//! - **Type Safety**: Leverages Rust's type system
//! - **Async Support**: Built on tokio for asynchronous execution
//! - **Extensible Tools**: Easy to add custom tools
//!
//! ## Example
//!
//! ```rust,no_run
//! use rust_agent::agent::{Agent, AgentBuilder};
//! use rust_agent::tools::builtin::BuiltinTools;
//!
//! #[tokio::main]
//! async fn main() -> anyhow::Result<()> {
//!     let mut agent = AgentBuilder::new()
//!         .with_tools(BuiltinTools::new())
//!         .build();
//!
//!     let response = agent.run("Hello, world!").await?;
//!     println!("{}", response);
//!
//!     Ok(())
//! }
//! ```

pub mod agent;
pub mod tools;
pub mod utils;

pub use agent::{Agent, AgentBuilder, AgentState};
pub use tools::{Tool, ToolRegistry, ToolResult};

/// Library version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");