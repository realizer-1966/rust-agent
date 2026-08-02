//! Utility functions and helpers

use anyhow::Result;
use std::path::Path;

/// Generate a unique ID
pub fn generate_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

/// Get current timestamp in ISO format
pub fn now() -> String {
    chrono::Utc::now().to_rfc3339()
}

/// Read file contents
pub async fn read_file<P: AsRef<Path>>(path: P) -> Result<String> {
    tokio::fs::read_to_string(path).await.map_err(|e| e.into())
}

/// Write contents to file
pub async fn write_file<P: AsRef<Path>, C: AsRef<[u8]>>(path: P, contents: C) -> Result<()> {
    tokio::fs::write(path, contents).await.map_err(|e| e.into())
}

/// Check if file exists
pub async fn file_exists<P: AsRef<Path>>(path: P) -> bool {
    tokio::fs::metadata(path).await.is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_id() {
        let id1 = generate_id();
        let id2 = generate_id();
        assert_ne!(id1, id2);
        assert_eq!(id1.len(), 36); // UUID format
    }

    #[test]
    fn test_now_format() {
        let timestamp = now();
        assert!(timestamp.contains('T'));
        assert!(timestamp.contains('+'));
    }
}