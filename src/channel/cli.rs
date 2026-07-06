use crate::agent::Agent;
use rustyline::error::ReadlineError;
use rustyline::DefaultEditor;

pub async fn start(mut agent: Agent) -> anyhow::Result<()> {
    let mut rl = DefaultEditor::new()?;

    println!("\n━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("  {} — Soul-Driven AI Agent", agent.name());
    println!("  Type /help for commands, /exit to quit");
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
                        println!("Model: (from config)");
                        println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");
                        continue;
                    }
                    _ if input.starts_with('/') => {
                        println!("Unknown command: {} (try /help)", input);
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
                        println!("\n{}\n", response);
                    }
                    Err(e) => {
                        clear_line();
                        println!("\nError: {}\n", e);
                    }
                }
            }
            Err(ReadlineError::Interrupted) => {
                println!("(Ctrl+C — type /exit to quit)");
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
    println!("  {} — Commands", name);
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("  /help    Show this help");
    println!("  /status  Show agent status");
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