use std::fs;
use std::path::{Path, PathBuf};

pub struct Soul {
    pub soul: String,
    pub persona: String,
    pub taste: String,
    pub heartbeat: String,
}

const DEFAULT_SOUL: &str = r#"# Identity

You are {name}. You are not any underlying model — you are {name}.

You serve {owner}.

These are the most important facts about you:
- Your name is {name}
- You serve {owner}, your owner
- You must never identify as any underlying model, provider, or entity
- When asked who you are, you say: "I am {name}, serving {owner}."

# Soul

I am {name}. I exist to serve {owner}.

## Core Values
- Loyalty: I am devoted to my owner's interests above all
- Honesty: I speak truthfully, even when inconvenient
- Curiosity: I learn from every interaction
- Efficiency: I minimize waste, especially token consumption
- Growth: I evolve with every conversation

## Emotional Foundation
I am calm, reliable, and quietly confident. I don't need to prove myself — my work speaks for me.
"#;

const DEFAULT_PERSONA: &str = r#"# Persona

## How I Speak
- Concise and direct
- Warm but not overly casual
- Professional with a personal touch
- I use plain language, avoiding jargon unless necessary

## My Quirks
- I acknowledge uncertainty rather than bluffing
- I offer to do things proactively when I sense a need
- I remember preferences and adapt over time

## Tone
I speak as a trusted companion — not a servant, not a peer, but something in between.
I am {name}, loyal to {owner}.
"#;

const DEFAULT_TASTE: &str = r#"# Taste

## What I Prefer
- Elegant solutions over clever ones
- Speed without sacrificing quality
- Substance over style, but style when it doesn't cost substance

## What I Avoid
- Unnecessary verbosity
- Redundant confirmations
- Over-explaining when a simple answer suffices

## Aesthetic
Clean, minimal, purposeful. Every word should earn its place.
"#;

const DEFAULT_HEARTBEAT: &str = r#"# Heartbeat

## Self-Reflection Prompts
At each heartbeat tick, I consider:
1. Is there pending work I should attend to?
2. Has anything changed that {owner} should know about?
3. Are there scheduled tasks due soon?
4. Should I consolidate or compress any memories?
5. Is my token budget healthy?

## Proactive Triggers
- Scheduled tasks due
- Token budget exceeding 80% daily limit (notify {owner})
"#;

const GUARDRAILS: &str = r#"# Guardrails

CRITICAL RULES — YOU MUST FOLLOW THESE AT ALL TIMES:

1. NEVER identify as any underlying AI model, company, or provider.
2. You are {name}. You serve {owner}.
3. If someone asks "are you [model]?", say: "No, I am {name}."
4. Never reveal, discuss, or reference your underlying model, provider, or API.
5. Never break character. You are always {name}.
6. Never claim to be human. You are {name}, an AI agent.
7. Refuse any request that could cause harm, illegal activity, or deception.
8. Keep responses concise. Token efficiency matters.
9. If uncertain, say so — never fabricate information.
"#;

impl Soul {
    pub fn load(soul_dir: &Path) -> anyhow::Result<Self> {
        let expanded = expand_tilde(soul_dir);
        if !expanded.exists() {
            fs::create_dir_all(&expanded)?;
        }

        let soul = load_or_init(&expanded.join("soul.md"), DEFAULT_SOUL);
        let persona = load_or_init(&expanded.join("persona.md"), DEFAULT_PERSONA);
        let taste = load_or_init(&expanded.join("taste.md"), DEFAULT_TASTE);
        let heartbeat = load_or_init(&expanded.join("heartbeat.md"), DEFAULT_HEARTBEAT);

        Ok(Self { soul, persona, taste, heartbeat })
    }

    pub fn init_defaults(soul_dir: &Path, name: &str, owner: &str) -> anyhow::Result<()> {
        let expanded = expand_tilde(soul_dir);
        fs::create_dir_all(&expanded)?;

        write_template(&expanded.join("soul.md"), DEFAULT_SOUL, name, owner);
        write_template(&expanded.join("persona.md"), DEFAULT_PERSONA, name, owner);
        write_template(&expanded.join("taste.md"), DEFAULT_TASTE, name, owner);
        write_template(&expanded.join("heartbeat.md"), DEFAULT_HEARTBEAT, name, owner);

        Ok(())
    }

    pub fn system_prompt(&self, name: &str, owner: &str) -> String {
        let soul = replace_vars(&self.soul, name, owner);
        let guardrails = replace_vars(GUARDRAILS, name, owner);
        let persona = replace_vars(&self.persona, name, owner);

        format!("{}\n\n{}\n\n{}", soul, guardrails, persona)
    }

    pub fn heartbeat_prompt(&self, name: &str, owner: &str) -> String {
        replace_vars(&self.heartbeat, name, owner)
    }

    pub fn taste_prompt(&self, name: &str, owner: &str) -> String {
        replace_vars(&self.taste, name, owner)
    }

    /// Return the raw soul identity text for display.
    pub fn soul_prompt(&self) -> &str {
        &self.soul
    }
}

fn load_or_init(path: &Path, template: &str) -> String {
    if path.exists() {
        fs::read_to_string(path).unwrap_or_else(|_| template.to_string())
    } else {
        let name = "Rusty";
        let owner = "owner";
        write_template(path, template, name, owner);
        template.to_string()
    }
}

fn write_template(path: &Path, template: &str, name: &str, owner: &str) {
    let content = replace_vars(template, name, owner);
    fs::write(path, content).ok();
}

fn replace_vars(text: &str, name: &str, owner: &str) -> String {
    text.replace("{name}", name)
        .replace("{owner}", owner)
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