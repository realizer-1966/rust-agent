use crate::config::Config;
use std::collections::HashSet;

#[derive(Clone)]
pub struct PermissionManager {
    auto_approve_all: bool,
    cwd_only: bool,
    blocked: HashSet<String>,
    auto_approved: HashSet<String>,
}

impl PermissionManager {
    pub fn new(config: &Config) -> Self {
        Self {
            auto_approve_all: config.permissions.auto_approve_all,
            cwd_only: config.permissions.cwd_only,
            blocked: config.permissions.blocked_commands.iter().cloned().collect(),
            auto_approved: config.permissions.auto_approved_commands.iter().cloned().collect(),
        }
    }

    pub fn check_command(&self, command: &str) -> PermissionResult {
        let trimmed = command.trim();
        let base = trimmed.split_whitespace().next().unwrap_or("");

        // Check blocklist
        for blocked_pattern in &self.blocked {
            if trimmed.starts_with(blocked_pattern) || trimmed.contains(blocked_pattern) {
                return PermissionResult::Denied(format!("Blocked: matches '{}'", blocked_pattern));
            }
        }

        // Check auto-approved
        if self.auto_approve_all {
            return PermissionResult::Allowed;
        }

        for approved_pattern in &self.auto_approved {
            if trimmed.starts_with(approved_pattern) {
                return PermissionResult::Allowed;
            }
        }

        // Safe read commands
        let safe = ["ls", "cat", "pwd", "echo", "head", "tail", "wc", "find",
                     "grep", "rg", "ps", "df", "du", "uname", "which", "tree",
                     "git", "node", "npm"];
        if safe.contains(&base) {
            return PermissionResult::Allowed;
        }

        PermissionResult::NeedsApproval
    }

    pub fn check_file_access(&self, _path: &str, _mode: &str) -> PermissionResult {
        if self.auto_approve_all {
            return PermissionResult::Allowed;
        }
        PermissionResult::NeedsApproval
    }

    pub fn set_auto_approve_all(&mut self, value: bool) {
        self.auto_approve_all = value;
    }
}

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