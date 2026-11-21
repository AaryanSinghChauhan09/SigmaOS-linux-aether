//! Error types for the aether component.

/// Errors in theme parsing/generation.
#[derive(Debug, thiserror::Error)]
pub enum AetherError {
    /// Invalid color hex.
    #[error("invalid color: {0}")]
    InvalidColor(String),

    /// I/O error.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}
