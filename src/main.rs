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

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("rust_agent=info".parse().unwrap()))
        .init();

    let cli = Cli::parse();

    let config = config::Config::load_or_init(&cli.config)?;
    let soul = soul::Soul::load(&config.soul_dir)?;
    let provider = provider::OllamaProvider::new(config.clone());
    let permissions = permission::PermissionManager::new(&config);
    let memory = memory::MemoryStore::new(&config.data_dir)?;
    let tools = tools::ToolRegistry::new(permissions.clone(), config.clone());

    match cli.command.unwrap_or(Commands::Start { daemon: false }) {
        Commands::Start { daemon } => {
            let agent = agent::Agent::new(
                config.clone(),
                soul,
                provider,
                permissions,
                memory,
                tools,
            );

            if daemon {
                tracing::info!("Starting in daemon mode...");
            }

            // Start web dashboard in background
            let web_config = config.clone();
            tokio::spawn(async move {
                if let Err(e) = web::start_server(web_config).await {
                    tracing::error!("Web server error: {}", e);
                }
            });

            // Start Telegram if configured
            if config.telegram.enabled {
                let tg_config = config.clone();
                tokio::spawn(async move {
                    if let Err(e) = channel::telegram::start(tg_config).await {
                        tracing::error!("Telegram error: {}", e);
                    }
                });
            }

            // Run CLI channel (blocks)
            channel::cli::start(agent).await?;
        }
        Commands::Setup => {
            config::run_setup(&cli.config)?;
        }
        Commands::Status => {
            println!("rust-agent v{}", env!("CARGO_PKG_VERSION"));
            println!("Config: {}", cli.config.display());
            println!("Soul dir: {}", config.soul_dir.display());
            println!("Data dir: {}", config.data_dir.display());
            println!("Ollama URL: {}", config.ollama.url);
            println!("Model: {}", config.ollama.model);
            println!("Web: http://127.0.0.1:{}", config.web.port);
            println!("Telegram: {}", if config.telegram.enabled { "enabled" } else { "disabled" });
        }
        Commands::Web => {
            web::start_server(config).await?;
        }
    }

    Ok(())
}