use crate::config::Config;

pub async fn start(config: Config) -> anyhow::Result<()> {
    if config.telegram.bot_token.is_empty() {
        tracing::warn!("Telegram bot token is empty, skipping");
        return Ok(());
    }

    tracing::info!("Telegram channel started (token length: {})", config.telegram.bot_token.len());

    // TODO: implement with teloxide
    // For now, just log that it's configured
    Ok(())
}