use crate::agent::Agent;
use crate::config::Config;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use teloxide::prelude::*;

/// Per-user agent store so conversation context persists across messages.
type AgentStore = Arc<Mutex<HashMap<i64, Agent>>>;

/// Start the Telegram bot using teloxide repl.
/// Maintains a per-user agent instance so conversation history persists.
pub async fn start(config: Config) -> anyhow::Result<()> {
    if config.telegram.bot_token.is_empty() {
        tracing::warn!("Telegram bot token is empty, skipping");
        return Ok(());
    }

    let allowed_users = config.telegram.allowed_users.clone();
    let bot = Bot::new(&config.telegram.bot_token);

    tracing::info!("Telegram bot starting...");

    let cfg = Arc::new(config);
    let agents: AgentStore = Arc::new(Mutex::new(HashMap::new()));

    teloxide::repl(bot, move |msg: Message, bot: Bot| {
        let cfg = cfg.clone();
        let allowed = allowed_users.clone();
        let agents = agents.clone();
        async move {
            let user_id = msg.from().map(|u| u.id.0 as i64);
            if let Some(uid) = user_id {
                if !allowed.is_empty() && !allowed.contains(&uid) {
                    tracing::warn!("Blocked Telegram user {uid}");
                    return Ok(());
                }
            }

            let text = match msg.text() {
                Some(t) => t.to_string(),
                None => return Ok(()),
            };

            let chat_id = msg.chat.id;

            // Handle commands
            match text.as_str() {
                "/start" => {
                    bot.send_message(
                        chat_id,
                        "👋 Hello! I'm your AI agent. Send me a message to start chatting.",
                    )
                    .await?;
                    return Ok(());
                }
                "/clear" => {
                    if let Some(uid) = user_id {
                        let mut store = agents.lock().await;
                        if let Some(agent) = store.get_mut(&uid) {
                            agent.clear_history();
                        }
                    }
                    bot.send_message(chat_id, "🧹 Conversation cleared.").await?;
                    return Ok(());
                }
                s if s.starts_with('/') => {
                    return Ok(());
                }
                _ => {}
            }

            let uid = user_id.unwrap_or(0);

            // Ensure agent exists for this user
            {
                let mut agent_store = agents.lock().await;
                if !agent_store.contains_key(&uid) {
                    let soul = match crate::soul::Soul::load(&cfg.soul_dir) {
                        Ok(s) => s,
                        Err(e) => {
                            tracing::error!("Failed to load soul: {e}");
                            let _ = bot
                                .send_message(chat_id, "❌ Failed to initialize agent.")
                                .await;
                            return Ok(());
                        }
                    };
                    let provider = crate::provider::OllamaProvider::new((*cfg).clone());
                    let permissions = crate::permission::PermissionManager::new(&cfg);
                    let memory = match crate::memory::MemoryStore::new(&cfg.data_dir) {
                        Ok(m) => m,
                        Err(e) => {
                            tracing::error!("Failed to open memory: {e}");
                            let _ = bot
                                .send_message(chat_id, "❌ Failed to open memory store.")
                                .await;
                            return Ok(());
                        }
                    };
                    let tools =
                        crate::tools::ToolRegistry::new(permissions.clone(), (*cfg).clone());
                    let agent = Agent::new((*cfg).clone(), soul, provider, permissions, memory, tools);
                    agent_store.insert(uid, agent);
                }
            }

            // Process message
            let response = {
                let mut agent_store = agents.lock().await;
                let agent = agent_store.get_mut(&uid).unwrap();
                agent.process(&text).await
            };

            match response {
                Ok(resp) => {
                    if resp.len() > 4000 {
                        let mut start = 0;
                        while start < resp.len() {
                            let end = (start + 4000).min(resp.len());
                            let part = &resp[start..end];
                            bot.send_message(chat_id, part).await?;
                            start = end;
                        }
                    } else {
                        bot.send_message(chat_id, &resp).await?;
                    }
                }
                Err(e) => {
                    let err_msg = format!("❌ Error: {e}");
                    let _ = bot.send_message(chat_id, &err_msg).await;
                }
            }

            Ok(())
        }
    })
    .await;

    Ok(())
}