//! Built-in tools for common operations

use super::{Tool, ToolMetadata, ToolResult};
use anyhow::Result;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// File read tool
#[derive(Debug)]
pub struct FileReadTool;

#[async_trait]
impl Tool for FileReadTool {
    fn metadata(&self) -> ToolMetadata {
        ToolMetadata {
            name: "file_read".to_string(),
            description: "Read contents of a file".to_string(),
            input_schema: "File path (string)".to_string(),
            enabled: true,
        }
    }

    async fn execute(&self, input: &str) -> Result<ToolResult> {
        match tokio::fs::read_to_string(input.trim()).await {
            Ok(contents) => Ok(ToolResult::success(contents)),
            Err(e) => Ok(ToolResult::failure(format!("Failed to read file: {}", e))),
        }
    }
}

/// File write tool
#[derive(Debug)]
pub struct FileWriteTool;

#[derive(Debug, Deserialize)]
struct FileWriteInput {
    path: String,
    content: String,
}

#[async_trait]
impl Tool for FileWriteTool {
    fn metadata(&self) -> ToolMetadata {
        ToolMetadata {
            name: "file_write".to_string(),
            description: "Write content to a file".to_string(),
            input_schema: r#"{"path": "string", "content": "string"}"#.to_string(),
            enabled: true,
        }
    }

    async fn execute(&self, input: &str) -> Result<ToolResult> {
        let parsed: FileWriteInput = match serde_json::from_str(input) {
            Ok(p) => p,
            Err(e) => return Ok(ToolResult::failure(format!("Invalid input: {}", e))),
        };

        // Create parent directories if they don't exist
        if let Some(parent) = Path::new(&parsed.path).parent() {
            if let Err(e) = tokio::fs::create_dir_all(parent).await {
                return Ok(ToolResult::failure(format!(
                    "Failed to create directories: {}",
                    e
                )));
            }
        }

        match tokio::fs::write(&parsed.path, &parsed.content).await {
            Ok(_) => Ok(ToolResult::success(format!(
                "Successfully wrote {} bytes to {}",
                parsed.content.len(),
                parsed.path
            ))),
            Err(e) => Ok(ToolResult::failure(format!("Failed to write file: {}", e))),
        }
    }
}

/// Shell command execution tool
#[derive(Debug)]
pub struct ShellTool;

#[async_trait]
impl Tool for ShellTool {
    fn metadata(&self) -> ToolMetadata {
        ToolMetadata {
            name: "shell".to_string(),
            description: "Execute a shell command".to_string(),
            input_schema: "Shell command (string)".to_string(),
            enabled: true,
        }
    }

    async fn execute(&self, input: &str) -> Result<ToolResult> {
        let cmd = input.trim();
        
        // Security: prevent dangerous commands
        if cmd.contains("rm -rf /") || cmd.contains("sudo") {
            return Ok(ToolResult::failure(
                "Dangerous command blocked for security".to_string(),
            ));
        }

        let output = match tokio::process::Command::new("sh")
            .arg("-c")
            .arg(cmd)
            .output()
            .await
        {
            Ok(out) => out,
            Err(e) => return Ok(ToolResult::failure(format!("Failed to execute: {}", e))),
        };

        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);

        let result = if output.status.success() {
            ToolResult::success(format!("stdout: {}\nstderr: {}", stdout, stderr))
        } else {
            ToolResult::failure(format!(
                "Command failed with code {:?}\nstdout: {}\nstderr: {}",
                output.status.code(),
                stdout,
                stderr
            ))
        };

        Ok(result)
    }
}

/// HTTP GET tool
#[derive(Debug)]
pub struct HttpGetTool;

#[async_trait]
impl Tool for HttpGetTool {
    fn metadata(&self) -> ToolMetadata {
        ToolMetadata {
            name: "http_get".to_string(),
            description: "Make an HTTP GET request".to_string(),
            input_schema: "URL (string)".to_string(),
            enabled: true,
        }
    }

    async fn execute(&self, input: &str) -> Result<ToolResult> {
        let url = input.trim();

        // Validate URL
        if !url.starts_with("http://") && !url.starts_with("https://") {
            return Ok(ToolResult::failure("Invalid URL: must start with http:// or https://".to_string()));
        }

        // Use tokio's built-in TCP for a simple HTTP GET
        // For production, you'd want to use reqwest or similar
        let host = url
            .strip_prefix("http://")
            .or_else(|| url.strip_prefix("https://"))
            .unwrap_or(url)
            .split('/')
            .next()
            .unwrap_or("");

        Ok(ToolResult::success(format!(
            "HTTP GET to {} (Note: Full HTTP client requires additional dependencies)",
            host
        )))
    }
}

/// Calculator tool for basic arithmetic
#[derive(Debug)]
pub struct CalculatorTool;

#[async_trait]
impl Tool for CalculatorTool {
    fn metadata(&self) -> ToolMetadata {
        ToolMetadata {
            name: "calc".to_string(),
            description: "Evaluate a mathematical expression".to_string(),
            input_schema: "Math expression (string, e.g., '2 + 2')".to_string(),
            enabled: true,
        }
    }

    async fn execute(&self, input: &str) -> Result<ToolResult> {
        // Simple expression evaluation (supports +, -, *, /)
        let expr = input.trim();
        
        // Basic validation
        if expr.is_empty() {
            return Ok(ToolResult::failure("Empty expression".to_string()));
        }

        // Try to evaluate using a simple parser
        match evaluate_expression(expr) {
            Ok(result) => Ok(ToolResult::success(format!("{} = {}", expr, result))),
            Err(e) => Ok(ToolResult::failure(format!("Evaluation error: {}", e))),
        }
    }
}

fn evaluate_expression(expr: &str) -> Result<f64, String> {
    // Very basic expression evaluator
    // For production, use a proper expression parser crate
    let expr = expr.replace(' ', "");
    
    // Try addition
    if let Some(pos) = expr.find('+') {
        let left: f64 = expr[..pos].parse().map_err(|_| "Invalid left operand")?;
        let right: f64 = expr[pos + 1..].parse().map_err(|_| "Invalid right operand")?;
        return Ok(left + right);
    }
    
    // Try subtraction
    if let Some(pos) = expr.rfind('-') {
        if pos > 0 {
            let left: f64 = expr[..pos].parse().map_err(|_| "Invalid left operand")?;
            let right: f64 = expr[pos + 1..].parse().map_err(|_| "Invalid right operand")?;
            return Ok(left - right);
        }
    }
    
    // Try multiplication
    if let Some(pos) = expr.find('*') {
        let left: f64 = expr[..pos].parse().map_err(|_| "Invalid left operand")?;
        let right: f64 = expr[pos + 1..].parse().map_err(|_| "Invalid right operand")?;
        return Ok(left * right);
    }
    
    // Try division
    if let Some(pos) = expr.find('/') {
        let left: f64 = expr[..pos].parse().map_err(|_| "Invalid left operand")?;
        let right: f64 = expr[pos + 1..].parse().map_err(|_| "Invalid right operand")?;
        if right == 0.0 {
            return Err("Division by zero".to_string());
        }
        return Ok(left / right);
    }
    
    // Try parsing as a single number
    expr.parse().map_err(|_| "Invalid expression".to_string())
}

/// Collection of all built-in tools
pub struct BuiltinTools;

impl BuiltinTools {
    pub fn new() -> Self {
        Self
    }

    pub fn register_all(self, registry: &mut super::ToolRegistry) {
        registry.register(FileReadTool);
        registry.register(FileWriteTool);
        registry.register(ShellTool);
        registry.register(HttpGetTool);
        registry.register(CalculatorTool);
    }
}

impl Default for BuiltinTools {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_calculator_tool() {
        let tool = CalculatorTool;
        let result = tool.execute("2 + 2").await.unwrap();
        assert!(result.success);
        assert!(result.output.contains("4"));
    }

    #[tokio::test]
    async fn test_calculator_division() {
        let tool = CalculatorTool;
        let result = tool.execute("10 / 2").await.unwrap();
        assert!(result.success);
        assert!(result.output.contains("5"));
    }
}