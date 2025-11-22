// src/traits.rs
//! Core traits for dependency injection and testability.
//!
//! These traits define the contracts for storage, indexing, and querying operations,
//! enabling mock implementations for testing and alternative backends.

use async_trait::async_trait;
use crate::Result;
use crate::model::{Symbol, File, FlatCodeMap};
use std::path::Path;

/// Storage backend trait for database operations.
///
/// Enables swapping storage implementations (e.g., different databases)
/// and mocking for testing.
#[async_trait]
pub trait StorageBackend: Send + Sync {
    /// Save a code map to storage.
    async fn save_map(&self, map: FlatCodeMap) -> Result<()>;
    
    /// Save multiple code maps in batch.
    async fn save_maps_batch(&self, maps: Vec<FlatCodeMap>) -> Result<()>;
    
    /// Search for symbols by query string.
    async fn search_symbols(&self, query: &str, limit: usize) -> Result<Vec<Symbol>>;
    
    /// Get a symbol by its ID.
    async fn get_symbol(&self, symbol_id: &str) -> Result<Option<Symbol>>;
    
    /// Get a file by its ID.
    async fn get_file(&self, file_id: &str) -> Result<Option<File>>;
    
    /// Get all symbols in a file.
    async fn get_file_symbols(&self, file_id: &str) -> Result<Vec<Symbol>>;
    
    /// Get file by path.
    async fn get_file_by_path(&self, path: &str) -> Result<Option<File>>;
    
    /// List all indexed files.
    async fn list_indexed_files(&self) -> Result<Vec<File>>;
    
    /// List symbols by kind.
    async fn list_symbols_by_kind(&self, kind: &str, limit: usize) -> Result<Vec<Symbol>>;
    
    /// Delete a file and its symbols.
    async fn delete_file_and_symbols(&self, file_path: &str) -> Result<()>;
    
    /// Get parent symbol.
    async fn get_parent_symbol(&self, symbol_id: &str) -> Result<Option<Symbol>>;
    
    /// Get children symbols.
    async fn get_children_symbols(&self, symbol_id: &str) -> Result<Vec<Symbol>>;
    
    /// Create database indexes.
    async fn create_indexes(&self) -> Result<()>;
}

/// Code indexer trait for AST extraction and parsing.
///
/// Enables alternative parsers or mock implementations for testing.
pub trait CodeIndexer: Send + Sync {
    /// Process a single file and extract its code structure.
    fn process_file(&self, path: &Path) -> Result<FlatCodeMap>;
    
    /// Index an entire directory.
    fn index_dir(&self, path: &Path) -> Result<Vec<FlatCodeMap>>;
}

/// Symbol query trait for code analysis operations.
///
/// Enables custom query implementations and mocking for testing.
#[async_trait]
pub trait SymbolQuery: Send + Sync {
    /// Search for symbols.
    async fn search(&self, query: &str, limit: usize) -> Result<Vec<Symbol>>;
    
    /// Get symbol definition.
    async fn get_definition(&self, symbol_id: &str) -> Result<Option<Symbol>>;
    
    /// Get symbol context (code + documentation).
    async fn get_context(&self, symbol_id: &str) -> Result<String>;
    
    /// Get related symbols (parent, children, siblings).
    async fn get_related(&self, symbol_id: &str) -> Result<Vec<Symbol>>;
}

#[cfg(test)]
mod tests {
    use super::*;
    
    // Example mock implementation
    struct MockStorage {
        symbols: Vec<Symbol>,
    }
    
    #[async_trait]
    impl StorageBackend for MockStorage {
        async fn save_map(&self, _map: FlatCodeMap) -> Result<()> {
            Ok(())
        }
        
        async fn save_maps_batch(&self, _maps: Vec<FlatCodeMap>) -> Result<()> {
            Ok(())
        }
        
        async fn search_symbols(&self, _query: &str, _limit: usize) -> Result<Vec<Symbol>> {
            Ok(self.symbols.clone())
        }
        
        async fn get_symbol(&self, _id: &str) -> Result<Option<Symbol>> {
            Ok(self.symbols.first().cloned())
        }
        
        async fn get_file(&self, _id: &str) -> Result<Option<File>> {
            Ok(None)
        }
        
        async fn get_file_symbols(&self, _id: &str) -> Result<Vec<Symbol>> {
            Ok(vec![])
        }
        
        async fn get_file_by_path(&self, _path: &str) -> Result<Option<File>> {
            Ok(None)
        }
        
        async fn list_indexed_files(&self) -> Result<Vec<File>> {
            Ok(vec![])
        }
        
        async fn list_symbols_by_kind(&self, _kind: &str, _limit: usize) -> Result<Vec<Symbol>> {
            Ok(vec![])
        }
        
        async fn delete_file_and_symbols(&self, _path: &str) -> Result<()> {
            Ok(())
        }
        
        async fn get_parent_symbol(&self, _id: &str) -> Result<Option<Symbol>> {
            Ok(None)
        }
        
        async fn get_children_symbols(&self, _id: &str) -> Result<Vec<Symbol>> {
            Ok(vec![])
        }
        
        async fn create_indexes(&self) -> Result<()> {
            Ok(())
        }
    }
    
    #[test]
    fn test_mock_storage_compiles() {
        // This test ensures our mock implementation compiles
        let _mock = MockStorage { symbols: vec![] };
    }
}
