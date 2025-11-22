// src/builder.rs
//! Builder pattern for flexible `NavisageClient` configuration.
//!
//! Provides a fluent API for configuring the Navisage client with custom settings.

use crate::client::NavisageClient;
use crate::storage::Storage;
use crate::indexer::Indexer;
use crate::query::QueryEngine;
use crate::Result;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Builder for creating a customized `NavisageClient`.
///
/// Provides a fluent interface for configuring various aspects of the client
/// before initialization.
///
/// # Examples
///
/// ```no_run
/// use navisage::NavisageClient;
///
/// # async fn example() -> anyhow::Result<()> {
/// let client = NavisageClient::builder()
///     .database_path("./my_db")
///     .cache_size(500)
///     .build()
///     .await?;
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct ClientBuilder {
    database_path: Option<PathBuf>,
    cache_size: usize,
}

impl Default for ClientBuilder {
    fn default() -> Self {
        Self {
            database_path: None,
            cache_size: 100, // Default cache size
        }
    }
}

impl ClientBuilder {
    /// Create a new builder with default settings.
    pub fn new() -> Self {
        Self::default()
    }
    
    /// Set the database path.
    ///
    /// This is required before calling `build()`.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use navisage::NavisageClient;
    /// # async fn example() -> anyhow::Result<()> {
    /// let client = NavisageClient::builder()
    ///     .database_path("./codebase.db")
    ///     .build()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn database_path(mut self, path: impl AsRef<Path>) -> Self {
        self.database_path = Some(path.as_ref().to_path_buf());
        self
    }
    
    /// Set the search cache size.
    ///
    /// Determines how many search results are cached. Larger values improve
    /// performance for repeated searches but use more memory.
    ///
    /// Default: 100
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use navisage::NavisageClient;
    /// # async fn example() -> anyhow::Result<()> {
    /// let client = NavisageClient::builder()
    ///     .database_path("./db")
    ///     .cache_size(1000)  // Cache up to 1000 search results
    ///     .build()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn cache_size(mut self, size: usize) -> Self {
        self.cache_size = size;
        self
    }
    
    /// Build the `NavisageClient` with the configured settings.
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - Database path was not set
    /// - Database initialization fails
    /// - Index creation fails
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use navisage::NavisageClient;
    /// # async fn example() -> anyhow::Result<()> {
    /// let client = NavisageClient::builder()
    ///     .database_path("./db")
    ///     .cache_size(500)
    ///     .build()
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn build(self) -> Result<NavisageClient> {
        // Validate required fields
        let database_path = self.database_path
            .ok_or_else(|| crate::NavisageError::Configuration("Database path is required".to_string()))?;
        
        // Initialize storage
        let storage = Arc::new(Storage::new(&database_path).await?);
        
        // Create indexes for optimal query performance
        storage.create_indexes().await?;
        
        // Initialize indexer
        let indexer = Arc::new(Indexer::new());
        
        // Initialize query engine
        let query_engine = QueryEngine::new(storage.clone());
        
        // Create search cache with configured size
        let search_cache = Arc::new(std::sync::Mutex::new(
            std::collections::HashMap::with_capacity(self.cache_size)
        ));
        
        Ok(NavisageClient {
            storage,
            indexer,
            query_engine,
            search_cache,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_builder_default() {
        let builder = ClientBuilder::new();
        assert_eq!(builder.cache_size, 100);
        assert!(builder.database_path.is_none());
    }
    
    #[test]
    fn test_builder_fluent_api() {
        let builder = ClientBuilder::new()
            .database_path("./test_db")
            .cache_size(500);
        
        assert_eq!(builder.cache_size, 500);
        assert_eq!(builder.database_path.unwrap(), PathBuf::from("./test_db"));
    }
    
    #[tokio::test]
    async fn test_builder_requires_database_path() {
        let result = ClientBuilder::new()
            .cache_size(100)
            .build()
            .await;
        
        assert!(result.is_err());
        let err_msg = result.err().unwrap().to_string();
        assert!(err_msg.contains("Database path is required"));
    }
}
