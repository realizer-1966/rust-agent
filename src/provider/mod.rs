use crate::config::Config;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

pub struct OllamaProvider {
    config: Config,
    client: Client,
}

#[derive(Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessage>,
    stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    tools: Option<Vec<ToolDef>>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Serialize, Clone)]
pub struct ToolDef {
    #[serde(rename = "type")]
    pub tool_type: String,
    pub function: ToolFunction,
}

#[derive(Serialize, Clone)]
pub struct ToolFunction {
    pub name: String,
    pub description: String,
    pub parameters: serde_json::Value,
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<ChatChoice>,
}

#[derive(Deserialize)]
struct ChatChoice {
    message: ResponseMessage,
}

#[derive(Deserialize)]
struct ResponseMessage {
    role: String,
    content: Option<String>,
    tool_calls: Option<Vec<ToolCall>>,
}

#[derive(Deserialize, Clone)]
pub struct ToolCall {
    pub id: String,
    pub function: ToolCallFunction,
}

#[derive(Deserialize, Clone)]
pub struct ToolCallFunction {
    pub name: String,
    pub arguments: String,
}

pub struct AgentResponse {
    pub text: String,
    pub tool_calls: Vec<ToolCall>,
}

impl OllamaProvider {
    pub fn new(config: Config) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(120))
            .build()
            .expect("Failed to build HTTP client");

        Self { config, client }
    }

    pub async fn chat(
        &self,
        messages: &[ChatMessage],
        tools: Option<&[ToolDef]>,
    ) -> anyhow::Result<AgentResponse> {
        let req = ChatRequest {
            model: self.config.ollama.model.clone(),
            messages: messages.to_vec(),
            stream: false,
            tools: tools.map(|t| t.to_vec()),
        };

        let url = format!("{}/chat/completions", self.config.ollama.url);
        let mut builder = self.client.post(&url).json(&req);

        // Load API key from env or config
        let api_key = self.config.ollama.api_key.clone()
            .or_else(|| std::env::var("OLLAMA_API_KEY").ok())
            .or_else(|| std::env::var("OLLAMA_CLOUD_API_KEY").ok());

        if let Some(key) = &api_key {
            if !key.is_empty() {
                builder = builder.bearer_auth(key);
            }
        }

        let resp = builder.send().await?;

        if !resp.status().is_success() {
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            anyhow::bail!("Ollama API error {}: {}", status, body);
        }

        let chat_resp: ChatResponse = resp.json().await?;

        let choice = chat_resp.choices.into_iter().next()
            .ok_or_else(|| anyhow::anyhow!("No response from Ollama"))?;

        Ok(AgentResponse {
            text: choice.message.content.unwrap_or_default(),
            tool_calls: choice.message.tool_calls.unwrap_or_default(),
        })
    }

    pub fn build_tool_defs(&self, tools: &[(String, String, serde_json::Value)]) -> Vec<ToolDef> {
        tools.iter().map(|(name, desc, params)| {
            ToolDef {
                tool_type: "function".to_string(),
                function: ToolFunction {
                    name: name.clone(),
                    description: desc.clone(),
                    parameters: params.clone(),
                },
            }
        }).collect()
    }

    pub fn model(&self) -> &str {
        &self.config.ollama.model
    }
}