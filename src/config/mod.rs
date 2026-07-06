use serde::{Deserialize, Serialize};
use std::fs;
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
                url: "https://ollama.com/v1".to_string(),
                model: "gpt-oss:120b".to_string(),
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

    println!("=== rust-agent setup ===\n");

    print!("Agent name [{}]: ", config.agent_name);
    flush_stdout();
    config.agent_name = read_line_or_default(&config.agent_name);

    print!("Your name [{}]: ", config.owner);
    flush_stdout();
    config.owner = read_line_or_default(&config.owner);

    print!("Ollama URL [{}]: ", config.ollama.url);
    flush_stdout();
    config.ollama.url = read_line_or_default(&config.ollama.url);

    print!("Model [{}]: ", config.ollama.model);
    flush_stdout();
    config.ollama.model = read_line_or_default(&config.ollama.model);

    print!("Ollama API key (optional, press Enter to skip): ");
    flush_stdout();
    let key = read_line();
    if !key.is_empty() {
        config.ollama.api_key = Some(key);
    }

    print!("Enable Telegram? (y/n) [n]: ");
    flush_stdout();
    let tg = read_line();
    if tg.trim().eq_ignore_ascii_case("y") {
        config.telegram.enabled = true;
        print!("Bot token: ");
        flush_stdout();
        config.telegram.bot_token = read_line();
        print!("Your Telegram user ID: ");
        flush_stdout();
        let uid = read_line();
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

fn expand_tilde(path: &Path) -> PathBuf {
    let s = path.to_string_lossy();
    if s.starts_with("~/") {
        if let Some(home) = dirs::home_dir() {
            return home.join(&s[2..]);
        }
    }
    path.to_path_buf()
}

fn read_line() -> String {
    use std::io::Read;
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap_or(0);
    // stdin reads until EOF in this mode; use a simpler approach
    input.trim().to_string()
}

fn read_line_or_default(default: &str) -> String {
    use std::io::{stdin, stdout, Write};
    let mut input = String::new();
    stdout().flush().ok();
    stdin().read_line(&mut input).ok();
    let trimmed = input.trim();
    if trimmed.is_empty() { default.to_string() } else { trimmed.to_string() }
}

fn flush_stdout() {
    use std::io::Write;
    std::io::stdout().flush().ok();
}