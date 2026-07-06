use crate::config::Config;
use crate::permission::{PermissionManager, PermissionResult};
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::process::Command;

pub struct ToolRegistry {
    pub permissions: PermissionManager,
    #[allow(dead_code)]
    config: Config,
}

pub struct ToolResult {
    pub success: bool,
    pub output: String,
}

impl ToolRegistry {
    pub fn new(permissions: PermissionManager, config: Config) -> Self {
        Self { permissions, config }
    }

    /// Set the approval callback on the inner permission manager.
    pub fn set_approval_callback(&mut self, cb: crate::permission::ApprovalCallback) {
        self.permissions.set_approval_callback(cb);
    }

    pub fn definitions(&self) -> Vec<(String, String, Value)> {
        vec![
            ("run_command".into(),
             "Execute a shell command. The command is checked against the permission system before execution.".into(),
             serde_json::json!({
                 "type": "object",
                 "properties": {
                     "command": { "type": "string", "description": "The shell command to execute" }
                 },
                 "required": ["command"]
             })),
            ("read_file".into(),
             "Read the contents of a file.".into(),
             serde_json::json!({
                 "type": "object",
                 "properties": {
                     "path": { "type": "string", "description": "Path to the file to read" }
                 },
                 "required": ["path"]
             })),
            ("write_file".into(),
             "Write content to a file. Creates the file if it does not exist.".into(),
             serde_json::json!({
                 "type": "object",
                 "properties": {
                     "path": { "type": "string", "description": "Path to the file to write" },
                     "content": { "type": "string", "description": "Content to write" }
                 },
                 "required": ["path", "content"]
             })),
            ("list_dir".into(),
             "List the contents of a directory.".into(),
             serde_json::json!({
                 "type": "object",
                 "properties": {
                     "path": { "type": "string", "description": "Path to the directory to list" }
                 },
                 "required": ["path"]
             })),
            ("grep_search".into(),
             "Search for a pattern in files using grep-like matching.".into(),
             serde_json::json!({
                 "type": "object",
                 "properties": {
                     "pattern": { "type": "string", "description": "Regex pattern to search for" },
                     "path": { "type": "string", "description": "Directory or file to search in (default: .)" }
                 },
                 "required": ["pattern"]
             })),
        ]
    }

    pub fn execute(&self, name: &str, args: &str) -> ToolResult {
        let args: Value = match serde_json::from_str(args) {
            Ok(v) => v,
            Err(e) => return ToolResult { success: false, output: format!("Invalid arguments: {e}") },
        };

        match name {
            "run_command" => self.run_command(args),
            "read_file" => self.read_file(args),
            "write_file" => self.write_file(args),
            "list_dir" => self.list_dir(args),
            "grep_search" => self.grep_search(args),
            _ => ToolResult { success: false, output: format!("Unknown tool: {name}") },
        }
    }

    fn run_command(&self, args: Value) -> ToolResult {
        let command = args.get("command").and_then(|v| v.as_str()).unwrap_or("");

        match self.permissions.check_command(command) {
            PermissionResult::Allowed => {}
            PermissionResult::Denied(reason) => {
                return ToolResult { success: false, output: reason };
            }
            PermissionResult::NeedsApproval => {
                return ToolResult {
                    success: false,
                    output: format!("Command needs approval: {command}"),
                };
            }
        }

        let output = Command::new("sh").arg("-c").arg(command).output();

        match output {
            Ok(out) => {
                let stdout = String::from_utf8_lossy(&out.stdout).to_string();
                let stderr = String::from_utf8_lossy(&out.stderr).to_string();
                let combined = if stderr.is_empty() { stdout } else { format!("{stdout}\n{stderr}") };
                ToolResult { success: out.status.success(), output: combined }
            }
            Err(e) => ToolResult { success: false, output: format!("Failed to execute: {e}") },
        }
    }

    fn read_file(&self, args: Value) -> ToolResult {
        let path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
        match fs::read_to_string(path) {
            Ok(content) => {
                let truncated = if content.len() > 50000 {
                    format!("{}...\n(truncated, {} total chars)", &content[..50000], content.len())
                } else { content };
                ToolResult { success: true, output: truncated }
            }
            Err(e) => ToolResult { success: false, output: format!("Error reading file: {e}") },
        }
    }

    fn write_file(&self, args: Value) -> ToolResult {
        let path = args.get("path").and_then(|v| v.as_str()).unwrap_or("");
        let content = args.get("content").and_then(|v| v.as_str()).unwrap_or("");

        match self.permissions.check_file_access(path, "write") {
            PermissionResult::Allowed => {}
            PermissionResult::Denied(reason) => {
                return ToolResult { success: false, output: reason };
            }
            PermissionResult::NeedsApproval => {
                return ToolResult {
                    success: false,
                    output: format!("Write needs approval: {path}"),
                };
            }
        }

        if let Some(parent) = Path::new(path).parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).ok();
            }
        }

        match fs::write(path, content) {
            Ok(_) => ToolResult { success: true, output: format!("Written to {path}") },
            Err(e) => ToolResult { success: false, output: format!("Error writing file: {e}") },
        }
    }

    fn list_dir(&self, args: Value) -> ToolResult {
        let path = args.get("path").and_then(|v| v.as_str()).unwrap_or(".");
        match fs::read_dir(path) {
            Ok(entries) => {
                let mut items: Vec<String> = Vec::new();
                for entry in entries.flatten() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    let prefix = if entry.path().is_dir() { "📁 " } else { "📄 " };
                    items.push(format!("{prefix}{name}"));
                }
                items.sort();
                ToolResult { success: true, output: items.join("\n") }
            }
            Err(e) => ToolResult { success: false, output: format!("Error listing dir: {e}") },
        }
    }

    fn grep_search(&self, args: Value) -> ToolResult {
        let pattern = args.get("pattern").and_then(|v| v.as_str()).unwrap_or("");
        let path = args.get("path").and_then(|v| v.as_str()).unwrap_or(".");
        if pattern.is_empty() {
            return ToolResult { success: false, output: "No pattern provided".into() };
        }
        let output = Command::new("sh")
            .arg("-c")
            .arg(format!("grep -rn --color=never '{pattern}' '{path}' 2>/dev/null | head -100"))
            .output();
        match output {
            Ok(out) => {
                let text = String::from_utf8_lossy(&out.stdout).to_string();
                let result = if text.is_empty() {
                    format!("No matches found for '{pattern}' in {path}")
                } else { text };
                ToolResult { success: true, output: result }
            }
            Err(e) => ToolResult { success: false, output: format!("Grep error: {e}") },
        }
    }
}
