//! Shared error type, resource limits and logging for April Web View.

use std::fmt;
use std::sync::atomic::{AtomicU8, Ordering};

/// Errors returned by AWV crates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AwvError {
    InputTooLarge { len: usize, max: usize },
    InvalidNodeId,
    InvalidOperation(&'static str),
    InvalidName(String),
}

impl fmt::Display for AwvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InputTooLarge { len, max } => {
                write!(f, "input is {len} bytes, limit is {max}")
            }
            Self::InvalidNodeId => f.write_str("node id does not belong to this document"),
            Self::InvalidOperation(why) => write!(f, "invalid DOM operation: {why}"),
            Self::InvalidName(name) => write!(f, "invalid name: {name:?}"),
        }
    }
}

impl std::error::Error for AwvError {}

/// Bounds applied to untrusted input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub max_input_bytes: usize,
    /// Maximum number of simultaneously open elements.
    pub max_depth: usize,
    pub max_attributes: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_input_bytes: 8 * 1024 * 1024,
            max_depth: 512,
            max_attributes: 256,
        }
    }
}

/// Log severity, most severe first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Error = 1,
    Warn = 2,
    Info = 3,
    Debug = 4,
}

static MAX_LEVEL: AtomicU8 = AtomicU8::new(Level::Warn as u8);

/// Sets the least severe level that is still printed.
pub fn set_max_level(level: Level) {
    MAX_LEVEL.store(level as u8, Ordering::Relaxed);
}

/// Returns whether a message at `level` would be printed.
pub fn enabled(level: Level) -> bool {
    level as u8 <= MAX_LEVEL.load(Ordering::Relaxed)
}

/// Writes a message to stderr if its level is enabled.
pub fn log(level: Level, message: &str) {
    if enabled(level) {
        eprintln!("[awv {level:?}] {message}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_are_readable() {
        let e = AwvError::InputTooLarge { len: 2, max: 1 };
        assert_eq!(e.to_string(), "input is 2 bytes, limit is 1");
    }

    #[test]
    fn level_filtering() {
        assert!(enabled(Level::Error));
        assert!(!enabled(Level::Debug));
    }

    #[test]
    fn default_limits_are_nonzero() {
        let l = Limits::default();
        assert!(l.max_input_bytes > 0 && l.max_depth > 0 && l.max_attributes > 0);
    }
}
