use crate::agent::Agent;
use rustyline::error::ReadlineError;
use rustyline::DefaultEditor;
use std::sync::Arc;

pub async fn start(mut agent: Agent) -> anyhow::Result<()> {
    // Set up approval callback for CLI prompt
    let approval_cb: crate::permission::ApprovalCallback = Arc::new(|command: &str| {
        use std::io::{self, Write};
        print!("\n⚠️  Allow this command? [y/N/always]: {command}\n> ");
        io::stdout().flush().ok();
        let mut input = String::new();
        io::stdin().read_line(&mut input).ok();
        match input.trim().to_lowercase().as_str() {
            "y" | "yes" => true,
            "always" => {
                // Set auto-approve for this session
                // (would need &mut self - handled by returning true for now)
                true
            }
            _ => false,
        }
    });
    agent.set_approval_callback(approval_cb);

    let mut rl = DefaultEditor::new()?;

    println!("\n━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("  {} — Soul-Driven AI Agent", agent.name());
    println!("  Type /help for commands, /exit to quit");
    println!("  Tools: run_command, read_file, write_file, list_dir, grep_search");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");

    loop {
        let prompt = format!("{}> ", agent.name());
        match rl.readline(&prompt) {
            Ok(line) => {
                let input = line.trim();

                if input.is_empty() {
                    continue;
                }

                let _ = rl.add_history_entry(input);

                // Slash commands
                match input {
                    "/exit" | "/quit" => {
                        println!("Goodbye!");
                        break;
                    }
                    "/help" => {
                        print_help(agent.name());
                        continue;
                    }
                    "/clear" => {
                        agent.clear_history();
                        println!("(conversation cleared)\n");
                        continue;
                    }
                    "/status" => {
                        println!("Agent: {}", agent.name());
                        println!("Model: {}", agent.provider().model());
                        println!("Config: {}", agent.config().ollama.url);
                        println!("Memories: (check ~/.rust-agent/data/memory.db)");
                        println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");
                        continue;
                    }
                    "/soul" => {
                        println!("--- Soul ---\n{}\n", agent.soul().soul_prompt());
                        continue;
                    }
                    "/tools" => {
                        for (name, desc, _) in &agent.tool_definitions() {
                            println!("  {name}: {desc}");
                        }
                        println!();
                        continue;
                    }
                    _ if input.starts_with('/') => {
                        println!("Unknown command: {input} (try /help)");
                        continue;
                    }
                    _ => {}
                }

                // Process with agent
                print!("{} is thinking", agent.name());
                flush();

                match agent.process(input).await {
                    Ok(response) => {
                        clear_line();
                        println!("\n{response}\n");
                    }
                    Err(e) => {
                        clear_line();
                        println!("\nError: {e}\n");
                    }
                }
            }
            Err(ReadlineError::Interrupted) => {
                println!("\n(Ctrl+C — type /exit to quit)");
                continue;
            }
            Err(ReadlineError::Eof) => {
                println!("Goodbye!");
                break;
            }
            Err(e) => {
                tracing::error!("Readline error: {:?}", e);
                break;
            }
        }
    }

    Ok(())
}

fn print_help(name: &str) {
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("  {name} — Commands");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("  /help    Show this help");
    println!("  /status  Show agent status");
    println!("  /soul    Show agent soul identity");
    println!("  /tools   List available tools");
    println!("  /clear   Clear conversation history");
    println!("  /exit    Exit the agent");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");
}

fn flush() {
    use std::io::Write;
    std::io::stdout().flush().ok();
}

fn clear_line() {
    print!("\r\x1b[2K");
    flush();
}
