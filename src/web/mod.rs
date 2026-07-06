use crate::config::Config;
use axum::{routing::get, Router, Json, extract::State};
use std::sync::Arc;
use tokio::sync::Mutex;
use serde::{Serialize, Deserialize};

struct AppState {
    config: Config,
    messages: Vec<ChatEntry>,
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
    let state = Arc::new(Mutex::new(AppState {
        config: config.clone(),
        messages: Vec::new(),
    }));

    let app = Router::new()
        .route("/", get(dashboard_html))
        .route("/api/status", get(status))
        .route("/api/chat", get(chat_get).post(chat_post))
        .route("/api/messages", get(messages))
        .with_state(state);

    let addr = format!("127.0.0.1:{}", port);
    tracing::info!("Web dashboard on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn dashboard_html() -> &'static str {
    DASHBOARD_HTML
}

async fn status(State(state): State<Arc<Mutex<AppState>>>) -> Json<serde_json::Value> {
    let s = state.lock().await;
    Json(serde_json::json!({
        "agent": s.config.agent_name,
        "owner": s.config.owner,
        "model": s.config.ollama.model,
        "ollama_url": s.config.ollama.url,
        "telegram": s.config.telegram.enabled,
        "message_count": s.messages.len(),
    }))
}

async fn chat_get() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "info": "POST a message to /api/chat with {\"message\": \"...\"}"
    }))
}

async fn chat_post(
    State(state): State<Arc<Mutex<AppState>>>,
    Json(req): Json<ChatRequest>,
) -> Json<ChatResponse> {
    let s = state.lock().await;
    let now = chrono::Utc::now().timestamp();

    // For now, echo back. Full agent integration TODO.
    let response = format!("[{}] {} received: '{}'",
        s.config.agent_name,
        "Web chat — agent integration pending",
        req.message.chars().take(100).collect::<String>()
    );

    drop(s);

    // Store message
    let mut s = state.lock().await;
    s.messages.push(ChatEntry {
        role: "user".to_string(),
        content: req.message,
        timestamp: now,
    });
    s.messages.push(ChatEntry {
        role: "assistant".to_string(),
        content: response.clone(),
        timestamp: now,
    });

    Json(ChatResponse { response })
}

async fn messages(
    State(state): State<Arc<Mutex<AppState>>>,
) -> Json<Vec<ChatEntry>> {
    let s = state.lock().await;
    Json(s.messages.clone())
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
.status { background: #16213e; padding: 15px; border-radius: 8px; margin-bottom: 20px; }
.chat { background: #16213e; padding: 15px; border-radius: 8px; margin-bottom: 20px; height: 400px; overflow-y: auto; }
.msg { margin-bottom: 10px; padding: 8px 12px; border-radius: 6px; }
.msg.user { background: #0f3460; text-align: right; }
.msg.assistant { background: #1a1a2e; border: 1px solid #333; }
.msg .role { font-size: 0.8em; color: #64ffda; margin-bottom: 4px; }
input { width: 100%; padding: 12px; background: #16213e; border: 1px solid #333; border-radius: 6px; color: #e0e0e0; font-size: 14px; }
button { padding: 12px 24px; background: #0f3460; border: none; border-radius: 6px; color: #64ffda; cursor: pointer; margin-top: 8px; }
button:hover { background: #1a1a3e; }
</style>
</head>
<body>
<div class="container">
<h1>🦀 rust-agent</h1>
<div class="status" id="status">Loading...</div>
<div class="chat" id="chat"></div>
<div>
<input id="msg" placeholder="Type a message..." onkeydown="if(event.key==='Enter')send()">
<button onclick="send()">Send</button>
</div>
</div>
<script>
async function loadStatus() {
const r = await fetch('/api/status');
const d = await r.json();
document.getElementById('status').innerHTML =
'<b>Agent:</b> ' + d.agent + ' | <b>Model:</b> ' + d.model + ' | <b>Telegram:</b> ' + (d.telegram ? '✓' : '✗');
}
async function loadMessages() {
const r = await fetch('/api/messages');
const msgs = await r.json();
const chat = document.getElementById('chat');
chat.innerHTML = msgs.map(m =>
'<div class="msg ' + m.role + '"><div class="role">' + m.role + '</div>' + m.content + '</div>'
).join('');
chat.scrollTop = chat.scrollHeight;
}
async function send() {
const input = document.getElementById('msg');
const msg = input.value.trim();
if (!msg) return;
input.value = '';
const r = await fetch('/api/chat', {
method: 'POST',
headers: {'Content-Type': 'application/json'},
body: JSON.stringify({message: msg})
});
const d = await r.json();
loadMessages();
}
loadStatus();
loadMessages();
</script>
</body>
</html>"#;