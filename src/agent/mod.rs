use crate::config::Config;
use crate::memory::MemoryStore;
use crate::permission::ApprovalCallback;
use crate::provider::{ChatMessage, OllamaProvider};
use crate::soul::Soul;
use crate::tools::ToolRegistry;

pub struct Agent {
    config: Config,
    soul: Soul,
    provider: OllamaProvider,
    memory: MemoryStore,
    tools: ToolRegistry,
    messages: Vec<ChatMessage>,
}

impl Agent {
    pub fn new(
        config: Config,
        soul: Soul,
        provider: OllamaProvider,
        _permissions: crate::permission::PermissionManager,
        memory: MemoryStore,
        tools: ToolRegistry,
    ) -> Self {
        Self {
            config,
            soul,
            provider,
            memory,
            tools,
            messages: Vec::new(),
        }
    }

    /// Set the approval callback on the tool registry's permission manager.
    pub fn set_approval_callback(&mut self, cb: ApprovalCallback) {
        self.tools.set_approval_callback(cb);
    }

    pub async fn process(&mut self, user_input: &str) -> anyhow::Result<String> {
        // Build system prompt
        let system_prompt = self.soul.system_prompt(&self.config.agent_name, &self.config.owner);

        // Save user message to persistent log
        let _ = self.memory.save_conversation("user", user_input);

        // Add user message to context
        self.messages.push(ChatMessage {
            role: "user".to_string(),
            content: user_input.to_string(),
        });

        // Retrieve relevant memories
        let memories = self.memory.retrieve_relevant(user_input, 5);

        // Build message list for the API
        let system_with_memories = if !memories.is_empty() {
            let mem_text = memories.iter()
                .map(|m| format!("- {m}"))
                .collect::<Vec<_>>()
                .join("\n");
            format!("{system_prompt}\n\n[Relevant memories about the user]\n{mem_text}")
        } else {
            system_prompt
        };

        let mut api_messages = vec![ChatMessage {
            role: "system".to_string(),
            content: system_with_memories,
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

                tracing::info!("Tool call: {tool_name} ({tool_args})");

                let result = self.tools.execute(tool_name, tool_args);

                let result_text = if result.success {
                    format!("[Tool result: {tool_name}]\n{}", result.output)
                } else {
                    format!("[Tool error: {tool_name}]\n{}", result.output)
                };

                println!("  → {tool_name} {}", if result.success { "✓" } else { "✗" });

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
        let _ = self.memory.save_conversation("assistant", &final_text);

        // Simple background memory extraction: save user input as potential memory
        // Extract key phrases from user input as basic memories
        self.extract_memories(user_input, &final_text);

        Ok(final_text)
    }

    /// Simple heuristic-based memory extraction.
    /// Saves user statements that look like facts/preferences.
    fn extract_memories(&self, user_input: &str, _response: &str) {
        let lower = user_input.to_lowercase();

        // Detect preference statements
        let preference_markers = [
            "i like", "i prefer", "i love", "i hate", "i don't like",
            "my favorite", "i want", "i need", "i am", "i have",
            "i use", "i work", "i live", "my name is",
        ];
        for marker in &preference_markers {
            if let Some(pos) = lower.find(marker) {
                let fact = user_input[pos..].trim();
                if fact.len() > 5 && fact.len() < 200 {
                    let kind = if marker.contains("name") { "identity" }
                        else if marker.contains("like") || marker.contains("love") || marker.contains("hate") || marker.contains("favorite") { "preference" }
                        else if marker.contains("work") || marker.contains("use") { "project" }
                        else { "fact" };
                    let _ = self.memory.save_memory(kind, fact, 0.6);
                    tracing::info!("Extracted memory [{kind}]: {fact}");
                    break; // one per turn
                }
            }
        }
    }

    pub fn clear_history(&mut self) {
        self.messages.clear();
    }

    pub fn name(&self) -> &str {
        &self.config.agent_name
    }

    pub fn messages(&self) -> &[ChatMessage] {
        &self.messages
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub fn memory(&self) -> &MemoryStore {
        &self.memory
    }

    pub fn provider(&self) -> &OllamaProvider {
        &self.provider
    }

    pub fn soul(&self) -> &Soul {
        &self.soul
    }

    /// Return tool definitions for display in CLI.
    pub fn tool_definitions(&self) -> Vec<(String, String, serde_json::Value)> {
        self.tools.definitions()
    }
}
