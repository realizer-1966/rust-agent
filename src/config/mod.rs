use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Write, BufRead};
use std::path::{Path, PathBuf};

#[derive(Clone, Serialize, Deserialize)]
pub struct Config {
    pub agent_name: String,
    pub owner: String,
    pub soul_dir: PathBuf,
    pub data_dir: PathBuf,
    pub ollama: OllamaConfig,
    pub web: WebConfig,
    pub telegram: TelegramConfig,
    pub permissions: PermissionConfig,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct OllamaConfig {
    pub url: String,
    pub model: String,
    pub api_key: Option<String>,
    pub max_steps: u32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct WebConfig {
    pub enabled: bool,
    pub port: u16,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct TelegramConfig {
    pub enabled: bool,
    pub bot_token: String,
    pub allowed_users: Vec<i64>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct PermissionConfig {
    pub auto_approve_all: bool,
    pub cwd_only: bool,
    pub blocked_commands: Vec<String>,
    pub auto_approved_commands: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
        let base = home.join(".rust-agent");

        Self {
            agent_name: "Rusty".to_string(),
            owner: "owner".to_string(),
            soul_dir: base.join("soul"),
            data_dir: base.join("data"),
            ollama: OllamaConfig {
                url: "https://api.openai.com/v1".to_string(),
                model: "gpt-4o-mini".to_string(),
                api_key: None,
                max_steps: 25,
            },
            web: WebConfig {
                enabled: true,
                port: 6175,
            },
            telegram: TelegramConfig {
                enabled: false,
                bot_token: String::new(),
                allowed_users: Vec::new(),
            },
            permissions: PermissionConfig {
                auto_approve_all: false,
                cwd_only: true,
                blocked_commands: vec![
                    "sudo".into(), "rm -rf /".into(), "mkfs".into(),
                    "dd if=".into(), "shutdown".into(), "reboot".into(),
                ],
                auto_approved_commands: vec![
                    "ls".into(), "cat".into(), "pwd".into(),
                    "git status".into(), "git diff".into(), "git log".into(),
                ],
            },
        }
    }
}

impl Config {
    pub fn load_or_init(path: &Path) -> anyhow::Result<Self> {
        let expanded = expand_tilde(path);
        if expanded.exists() {
            let content = fs::read_to_string(&expanded)?;
            let config: Config = toml::from_str(&content)?;
            return Ok(config);
        }

        let config = Config::default();
        config.save(path)?;
        println!("Created default config at {}", expanded.display());
        println!("Run `rust-agent setup` to configure.");
        Ok(config)
    }

    pub fn save(&self, path: &Path) -> anyhow::Result<()> {
        let expanded = expand_tilde(path);
        if let Some(parent) = expanded.parent() {
            fs::create_dir_all(parent)?;
        }
        let content = toml::to_string_pretty(self)?;
        fs::write(&expanded, content)?;
        Ok(())
    }

    pub fn get_ollama_url(&self) -> &str {
        &self.ollama.url
    }
}

pub fn run_setup(path: &Path) -> anyhow::Result<()> {
    let mut config = Config::default();
    let stdin = io::stdin();
    let mut reader = stdin.lock();

    println!("=== rust-agent setup ===\n");

    config.agent_name = prompt_default(&mut reader, &format!("Agent name [{}]", config.agent_name), &config.agent_name)?;
    config.owner = prompt_default(&mut reader, &format!("Your name [{}]", config.owner), &config.owner)?;
    config.ollama.url = prompt_default(&mut reader, &format!("Ollama/API URL [{}]", config.ollama.url), &config.ollama.url)?;
    config.ollama.model = prompt_default(&mut reader, &format!("Model [{}]", config.ollama.model), &config.ollama.model)?;

    print!("Ollama API key (optional, press Enter to skip): ");
    io::stdout().flush()?;
    let mut key = String::new();
    reader.read_line(&mut key)?;
    let key = key.trim().to_string();
    if !key.is_empty() {
        config.ollama.api_key = Some(key);
    }

    print!("Enable Telegram? (y/n) [n]: ");
    io::stdout().flush()?;
    let mut tg = String::new();
    reader.read_line(&mut tg)?;
    if tg.trim().eq_ignore_ascii_case("y") {
        config.telegram.enabled = true;
        print!("Bot token: ");
        io::stdout().flush()?;
        let mut token = String::new();
        reader.read_line(&mut token)?;
        config.telegram.bot_token = token.trim().to_string();
        print!("Your Telegram user ID: ");
        io::stdout().flush()?;
        let mut uid = String::new();
        reader.read_line(&mut uid)?;
        if let Ok(id) = uid.trim().parse::<i64>() {
            config.telegram.allowed_users.push(id);
        }
    }

    // Create soul files
    let soul_dir = config.soul_dir.clone();
    fs::create_dir_all(&soul_dir)?;
    crate::soul::Soul::init_defaults(&soul_dir, &config.agent_name, &config.owner)?;

    config.save(path)?;
    println!("\nSetup complete! Config saved to {}", expand_tilde(path).display());
    Ok(())
}

fn prompt_default(reader: &mut io::StdinLock, prompt: &str, default: &str) -> io::Result<String> {
    print!("{}: ", prompt);
    io::stdout().flush()?;
    let mut input = String::new();
    reader.read_line(&mut input)?;
    let trimmed = input.trim();
    if trimmed.is_empty() {
        Ok(default.to_string())
    } else {
        Ok(trimmed.to_string())
    }
}

fn expand_tilde(path: &Path) -> PathBuf {
    let s = path.to_string_lossy();
    if s.starts_with("~/") {
        if let Some(home) = dirs::home_dir() {
            return home.join(&s[2..]);
        }
    }
    path.to_path_buf()
}
