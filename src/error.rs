//! Error types for Navisage operations.
//!
//! This module defines custom error types for better error handling throughout the library.

use thiserror::Error;

/// Custom error type for Navisage operations.
///
/// Provides detailed error information for various failure scenarios including
/// database errors, I/O errors, parsing failures, and more.
///
/// # Examples
///
/// ```
/// use navisage::NavisageError;
///
/// fn process_file(path: &str) -> Result<(), NavisageError> {
///     if path.is_empty() {
///         return Err(NavisageError::InvalidPath("Path cannot be empty".to_string()));
///     }
///     Ok(())
/// }
/// ```
#[derive(Error, Debug)]
pub enum NavisageError {
    /// Database operation failed
    #[error("Database error: {0}")]
    Database(#[from] surrealdb::Error),
    
    /// I/O operation failed
    #[error("IO error: {0}")]
    Other(#[from] anyhow::Error),
    
    /// Configuration error (e.g., missing required settings)
    #[error("Configuration error: {0}")]
    Configuration(String),
    
    /// File parsing failed
    ///
    /// Contains the file path and a description of what went wrong.
    #[error("Parse error in file {file}: {message}")]
    Parse {
        /// Path to the file that failed to parse
        file: String,
        /// Error message describing the parsing failure
        message: String,
    },
    
    /// Indexing operation failed
    #[error("Index error: {0}")]
    Index(String),
    
    /// Requested file was not found
    #[error("File not found: {0}")]
    FileNotFound(String),
    
    /// Invalid file or directory path
    #[error("Invalid path: {0}")]
    InvalidPath(String),
    
    /// Tree-sitter language initialization failed
    #[error("Tree-sitter language error: {0}")]
    Language(String),
}

/// Result type alias for Navisage operations.
///
/// Uses [`NavisageError`] as the error type.
pub type Result<T> = std::result::Result<T, NavisageError>;
