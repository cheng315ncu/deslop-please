use std::fs;
use tracing::warn;

pub fn cleanup(path: &str) {
    if let Err(e) = fs::remove_file(path) {
        warn!("cleanup failed: {e}");
    }
}
