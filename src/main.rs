mod agent;
mod channel;
mod config;
mod memory;
mod permission;
mod provider;
mod soul;
mod tools;
mod web;

use clap::{Parser, Subcommand};
use std::path::PathBuf;
use tracing_subscriber::EnvFilter;

#[derive(Parser)]
#[command(name = "rust-agent")]
#[command(about = "Soul-driven lightweight AI agent", long_about = None)]
struct Cli {
    /// Path to config file
    #[arg(short, long, default_value = "~/.rust-agent/config.toml")]
    config: PathBuf,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Start the agent (default)
    Start {
        /// Start in background
        #[arg(short, long)]
        daemon: bool,
    },
    /// Run setup wizard
    Setup,
    /// Show status
    Status,
    /// Run web dashboard only
    Web,
}

/// Load .env file from agent's home directory if it exists.
fn load_env_file(cfg: &config::Config) {
    // Try ~/.rust-agent/.env
    let env_path = cfg.data_dir.parent()
        .map(|p| p.join(".env"))
        .unwrap_or_else(|| std::path::PathBuf::from(".env"));

    if let Ok(content) = std::fs::read_to_string(&env_path) {
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') { continue; }
            if let Some((key, val)) = line.split_once('=') {
                let key = key.trim();
                let val = val.trim().trim_matches(|c| c == '"' || c == '\'');
                if std::env::var(key).is_err() {
                    std::env::set_var(key, val);
                    tracing::debug!("Loaded {} from .env", key);
                }
            }
        }
        tracing::info!("Loaded .env from {}", env_path.display());
    }
}

/// Helper: build an Agent from config.
fn create_agent(cfg: &config::Config) -> anyhow::Result<agent::Agent> {
    let soul = soul::Soul::load(&cfg.soul_dir)?;
    let provider = provider::OllamaProvider::new(cfg.clone());
    let permissions = permission::PermissionManager::new(cfg);
    let memory = memory::MemoryStore::new(&cfg.data_dir)?;
    let tools = tools::ToolRegistry::new(permissions.clone(), cfg.clone());
    Ok(agent::Agent::new(
        cfg.clone(), soul, provider, permissions, memory, tools,
    ))
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::from_default_env()
                .add_directive("rust_agent=info".parse().unwrap()),
        )
        .init();

    let cli = Cli::parse();
    let cfg = config::Config::load_or_init(&cli.config)?;
    load_env_file(&cfg);

    match cli.command.unwrap_or(Commands::Start { daemon: false }) {
        Commands::Start { daemon } => {
            // Web dashboard in background (separate agent instance)
            if cfg.web.enabled {
                let web_cfg = cfg.clone();
                tokio::spawn(async move {
                    if let Err(e) = web::start_server(web_cfg).await {
                        tracing::error!("Web server error: {e}");
                    }
                });
            }

            // Telegram in background (separate agent instance)
            if cfg.telegram.enabled {
                let tg_cfg = cfg.clone();
                tokio::spawn(async move {
                    if let Err(e) = channel::telegram::start(tg_cfg).await {
                        tracing::error!("Telegram error: {e}");
                    }
                });
            }

            if daemon {
                tracing::info!("Daemon mode: web+telegram running, no CLI");
                // Keep the process alive for background channels
                loop {
                    tokio::time::sleep(tokio::time::Duration::from_secs(3600)).await;
                }
            }

            // CLI channel (foreground) — has its own agent
            let cli_agent = create_agent(&cfg)?;
            channel::cli::start(cli_agent).await?;
        }
        Commands::Setup => {
            config::run_setup(&cli.config)?;
        }
        Commands::Status => {
            println!("rust-agent v{}", env!("CARGO_PKG_VERSION"));
            println!("Config: {}", cli.config.display());
            println!("Soul dir: {}", cfg.soul_dir.display());
            println!("Data dir: {}", cfg.data_dir.display());
            println!("Ollama URL: {}", cfg.ollama.url);
            println!("Model: {}", cfg.ollama.model);
            println!("Web: http://127.0.0.1:{}", cfg.web.port);
            println!("Telegram: {}", if cfg.telegram.enabled { "enabled" } else { "disabled" });
        }
        Commands::Web => {
            web::start_server(cfg).await?;
        }
    }

    Ok(())
}
