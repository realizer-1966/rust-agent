use crate::agent::Agent;
use crate::config::Config;
use axum::{
    extract::State,
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;

struct AppState {
    agent: Mutex<Agent>,
}

#[derive(Clone, Serialize, Deserialize)]
struct ChatEntry {
    role: String,
    content: String,
    timestamp: i64,
}

#[derive(Deserialize)]
struct ChatRequest {
    message: String,
}

#[derive(Serialize)]
struct ChatResponse {
    response: String,
}

pub async fn start_server(config: Config) -> anyhow::Result<()> {
    if !config.web.enabled {
        return Ok(());
    }

    let port = config.web.port;

    // Create a dedicated agent for the web dashboard
    let soul = crate::soul::Soul::load(&config.soul_dir)?;
    let provider = crate::provider::OllamaProvider::new(config.clone());
    let permissions = crate::permission::PermissionManager::new(&config);
    let memory = crate::memory::MemoryStore::new(&config.data_dir)?;
    let tools = crate::tools::ToolRegistry::new(permissions.clone(), config.clone());
    let agent = Agent::new(
        config.clone(),
        soul,
        provider,
        permissions,
        memory,
        tools,
    );

    let state = Arc::new(AppState {
        agent: Mutex::new(agent),
    });

    let app = Router::new()
        .route("/", get(dashboard_html))
        .route("/api/status", get(status))
        .route("/api/chat", get(chat_get).post(chat_post))
        .route("/api/messages", get(messages))
        .with_state(state);

    let addr = format!("127.0.0.1:{port}");
    tracing::info!("Web dashboard on http://{addr}");

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn dashboard_html() -> &'static str {
    DASHBOARD_HTML
}

async fn status(
    State(state): State<Arc<AppState>>,
) -> Json<serde_json::Value> {
    let agent = state.agent.lock().await;
    Json(serde_json::json!({
        "agent": agent.name(),
        "owner": agent.config().owner,
        "model": agent.provider().model(),
        "ollama_url": agent.config().ollama.url,
        "telegram": agent.config().telegram.enabled,
        "message_count": agent.messages().len(),
    }))
}

async fn chat_get() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "info": "POST a message to /api/chat with {\"message\": \"...\"}"
    }))
}

async fn chat_post(
    State(state): State<Arc<AppState>>,
    Json(req): Json<ChatRequest>,
) -> Json<ChatResponse> {
    let mut agent = state.agent.lock().await;

    match agent.process(&req.message).await {
        Ok(response) => Json(ChatResponse { response }),
        Err(e) => Json(ChatResponse {
            response: format!("❌ Error: {e}"),
        }),
    }
}

async fn messages(
    State(state): State<Arc<AppState>>,
) -> Json<Vec<ChatEntry>> {
    let agent = state.agent.lock().await;
    let now = chrono::Utc::now().timestamp();
    let msgs: Vec<ChatEntry> = agent.messages()
        .iter()
        .enumerate()
        .map(|(i, m)| ChatEntry {
            role: m.role.clone(),
            content: m.content.chars().take(500).collect(),
            timestamp: now - (agent.messages().len() - i) as i64,
        })
        .collect();
    Json(msgs)
}

const DASHBOARD_HTML: &str = r#"<!DOCTYPE html>
<html>
<head>
<meta charset="utf-8">
<title>rust-agent</title>
<style>
* { margin: 0; padding: 0; box-sizing: border-box; }
body { font-family: system-ui, sans-serif; background: #1a1a2e; color: #e0e0e0; }
.container { max-width: 800px; margin: 0 auto; padding: 20px; }
h1 { color: #64ffda; margin-bottom: 20px; }
.status { background: #16213e; padding: 15px; border-radius: 8px; margin-bottom: 20px; font-size: 14px; }
.chat { background: #16213e; padding: 15px; border-radius: 8px; margin-bottom: 20px; height: 400px; overflow-y: auto; }
.msg { margin-bottom: 10px; padding: 8px 12px; border-radius: 6px; white-space: pre-wrap; word-break: break-word; }
.msg.user { background: #0f3460; text-align: right; }
.msg.assistant { background: #1a1a2e; border: 1px solid #333; }
.msg .role { font-size: 0.8em; color: #64ffda; margin-bottom: 4px; font-weight: bold; }
.input-row { display: flex; gap: 8px; }
input { flex: 1; padding: 12px; background: #16213e; border: 1px solid #333; border-radius: 6px; color: #e0e0e0; font-size: 14px; }
input:focus { outline: none; border-color: #64ffda; }
button { padding: 12px 24px; background: #0f3460; border: none; border-radius: 6px; color: #64ffda; cursor: pointer; font-size: 14px; }
button:hover { background: #1a1a3e; }
button:disabled { opacity: 0.5; cursor: not-allowed; }
.thinking { color: #64ffda; font-style: italic; padding: 8px; }
</style>
</head>
<body>
<div class="container">
<h1>🦀 rust-agent</h1>
<div class="status" id="status">Loading...</div>
<div class="chat" id="chat">
  <div class="msg assistant"><div class="role">assistant</div>Hello! I'm rust-agent. Send me a message.</div>
</div>
<div class="input-row">
<input id="msg" placeholder="Type a message..." onkeydown="if(event.key==='Enter' && !event.shiftKey) { event.preventDefault(); send(); }">
<button id="sendBtn" onclick="send()">Send</button>
</div>
</div>
<script>
let loading = false;
async function loadStatus() {
const r = await fetch('/api/status');
const d = await r.json();
document.getElementById('status').innerHTML =
'<b>Agent:</b> ' + d.agent + ' | <b>Model:</b> ' + d.model + ' | <b>Messages:</b> ' + d.message_count + ' | <b>Telegram:</b> ' + (d.telegram ? '✓' : '✗');
}
async function loadMessages() {
const r = await fetch('/api/messages');
const msgs = await r.json();
const chat = document.getElementById('chat');
chat.innerHTML = msgs.map(m =>
'<div class="msg ' + m.role + '"><div class="role">' + m.role + '</div>' + escapeHtml(m.content) + '</div>'
).join('');
chat.scrollTop = chat.scrollHeight;
}
function escapeHtml(text) {
const div = document.createElement('div');
div.textContent = text;
return div.innerHTML;
}
async function send() {
if (loading) return;
const input = document.getElementById('msg');
const btn = document.getElementById('sendBtn');
const msg = input.value.trim();
if (!msg) return;
input.value = '';
loading = true;
btn.disabled = true;
const chat = document.getElementById('chat');
chat.innerHTML += '<div class="msg user"><div class="role">user</div>' + escapeHtml(msg) + '</div>';
chat.innerHTML += '<div class="thinking">...</div>';
chat.scrollTop = chat.scrollHeight;
try {
const r = await fetch('/api/chat', {
method: 'POST',
headers: {'Content-Type': 'application/json'},
body: JSON.stringify({message: msg})
});
const d = await r.json();
loadMessages();
loadStatus();
} catch(e) {
loadMessages();
}
loading = false;
btn.disabled = false;
}
loadStatus();
loadMessages();
setInterval(loadStatus, 10000);
</script>
</body>
</html>"#;
