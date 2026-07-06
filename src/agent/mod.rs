use crate::config::Config;
use crate::memory::MemoryStore;
use crate::permission::PermissionManager;
use crate::provider::{AgentResponse, ChatMessage, OllamaProvider};
use crate::soul::Soul;
use crate::tools::ToolRegistry;
use std::collections::HashMap;

pub struct Agent {
    config: Config,
    soul: Soul,
    provider: OllamaProvider,
    _permissions: PermissionManager,
    memory: MemoryStore,
    tools: ToolRegistry,
    messages: Vec<ChatMessage>,
}

impl Agent {
    pub fn new(
        config: Config,
        soul: Soul,
        provider: OllamaProvider,
        permissions: PermissionManager,
        memory: MemoryStore,
        tools: ToolRegistry,
    ) -> Self {
        Self {
            config,
            soul,
            provider,
            _permissions: permissions,
            memory,
            tools,
            messages: Vec::new(),
        }
    }

    pub async fn process(&mut self, user_input: &str) -> anyhow::Result<String> {
        // Build system prompt
        let system_prompt = self.soul.system_prompt(&self.config.agent_name, &self.config.owner);

        // Add user message
        self.messages.push(ChatMessage {
            role: "user".to_string(),
            content: user_input.to_string(),
        });

        // Retrieve relevant memories
        let memories = self.memory.retrieve_relevant(user_input, 5);
        if !memories.is_empty() {
            let mem_text = memories.iter()
                .map(|m| format!("- {}", m))
                .collect::<Vec<_>>()
                .join("\n");
            let mem_injection = format!("[Relevant memories about the user]\n{}", mem_text);
            // Prepend as a system note in the first user message context
        }

        // Build message list for the API
        let mut api_messages = vec![ChatMessage {
            role: "system".to_string(),
            content: system_prompt,
        }];

        // Add conversation history (last 20 messages)
        let history: Vec<ChatMessage> = self.messages.iter().rev().take(20).rev().cloned().collect();
        api_messages.extend(history);

        // Agentic loop
        let max_steps = self.config.ollama.max_steps;
        let tool_defs = self.provider.build_tool_defs(&self.tools.definitions());

        let mut final_text = String::new();
        let mut step = 0;

        loop {
            step += 1;
            if step > max_steps {
                final_text = "(Maximum steps reached)".to_string();
                break;
            }

            tracing::info!("Agent loop step {}", step);

            let response = self.provider.chat(&api_messages, Some(&tool_defs)).await?;

            if response.tool_calls.is_empty() {
                // No tool calls — final response
                final_text = response.text.clone();
                api_messages.push(ChatMessage {
                    role: "assistant".to_string(),
                    content: response.text,
                });
                break;
            }

            // Process tool calls
            // Add assistant message with tool calls
            let assistant_content = if response.text.is_empty() {
                "Using tools...".to_string()
            } else {
                response.text.clone()
            };
            api_messages.push(ChatMessage {
                role: "assistant".to_string(),
                content: assistant_content,
            });

            for tool_call in &response.tool_calls {
                let tool_name = &tool_call.function.name;
                let tool_args = &tool_call.function.arguments;

                tracing::info!("Tool call: {} ({})", tool_name, tool_args);

                let result = self.tools.execute(tool_name, tool_args);

                let result_text = if result.success {
                    format!("[Tool result: {}]\n{}", tool_name, result.output)
                } else {
                    format!("[Tool error: {}]\n{}", tool_name, result.output)
                };

                println!("  → {} {}", tool_name, if result.success { "✓" } else { "✗" });

                api_messages.push(ChatMessage {
                    role: "user".to_string(),
                    content: result_text,
                });
            }
        }

        // Save assistant response
        self.messages.push(ChatMessage {
            role: "assistant".to_string(),
            content: final_text.clone(),
        });

        // Extract memories in background (simplified)
        // TODO: async memory extraction with separate LLM call

        Ok(final_text)
    }

    pub fn clear_history(&mut self) {
        self.messages.clear();
    }

    pub fn name(&self) -> &str {
        &self.config.agent_name
    }
}