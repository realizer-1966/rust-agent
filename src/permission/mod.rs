use crate::config::Config;
use std::collections::HashSet;
use std::sync::Arc;

/// Callback type for permission approval: given a command string,
/// return true to allow or false to deny.
pub type ApprovalCallback = Arc<dyn Fn(&str) -> bool + Send + Sync>;

#[derive(Clone)]
pub struct PermissionManager {
    auto_approve_all: bool,
    cwd_only: bool,
    blocked: HashSet<String>,
    auto_approved: HashSet<String>,
    /// Optional callback invoked when a command needs manual approval.
    pub approval_callback: Option<ApprovalCallback>,
}

impl PermissionManager {
    pub fn new(config: &Config) -> Self {
        Self {
            auto_approve_all: config.permissions.auto_approve_all,
            cwd_only: config.permissions.cwd_only,
            blocked: config.permissions.blocked_commands.iter().cloned().collect(),
            auto_approved: config.permissions.auto_approved_commands.iter().cloned().collect(),
            approval_callback: None,
        }
    }

    /// Set the approval callback (e.g., a CLI prompt function).
    pub fn set_approval_callback(&mut self, cb: ApprovalCallback) {
        self.approval_callback = Some(cb);
    }

    /// Check a command and, if it NeedsApproval, invoke the callback if set.
    /// Returns Allowed if the callback approves, Denied otherwise.
    pub fn check_command(&self, command: &str) -> PermissionResult {
        let trimmed = command.trim();
        let base = trimmed.split_whitespace().next().unwrap_or("");

        // 1. Blocklist check (hard deny)
        for blocked_pattern in &self.blocked {
            if trimmed.starts_with(blocked_pattern) || trimmed.contains(blocked_pattern) {
                return PermissionResult::Denied(format!("Blocked: matches '{}'", blocked_pattern));
            }
        }

        // 2. Auto-approve all toggle
        if self.auto_approve_all {
            return PermissionResult::Allowed;
        }

        // 3. Auto-approved command patterns
        for approved_pattern in &self.auto_approved {
            if trimmed.starts_with(approved_pattern) {
                return PermissionResult::Allowed;
            }
        }

        // 4. Safe read commands
        let safe = [
            "ls", "cat", "pwd", "echo", "head", "tail", "wc", "find",
            "grep", "rg", "ps", "df", "du", "uname", "which", "tree",
            "git", "node", "npm", "cargo", "rustc",
        ];
        if safe.contains(&base) {
            return PermissionResult::Allowed;
        }

        // 5. Needs approval — try callback if available
        if let Some(ref cb) = self.approval_callback {
            if cb(command) {
                return PermissionResult::Allowed;
            } else {
                return PermissionResult::Denied("User denied approval".into());
            }
        }

        PermissionResult::NeedsApproval
    }

    pub fn check_file_access(&self, path: &str, mode: &str) -> PermissionResult {
        if self.auto_approve_all {
            return PermissionResult::Allowed;
        }
        if let Some(ref cb) = self.approval_callback {
            let prompt = format!("{} file: {}", mode, path);
            if cb(&prompt) {
                return PermissionResult::Allowed;
            } else {
                return PermissionResult::Denied("User denied file access".into());
            }
        }
        PermissionResult::NeedsApproval
    }

    pub fn set_auto_approve_all(&mut self, value: bool) {
        self.auto_approve_all = value;
    }
}

#[derive(Clone, Debug)]
pub enum PermissionResult {
    Allowed,
    Denied(String),
    NeedsApproval,
}

impl PermissionResult {
    pub fn is_allowed(&self) -> bool {
        matches!(self, PermissionResult::Allowed)
    }
}
