//! Symbol query and relationship engine.
//!
//! This module provides the [`QueryEngine`] for searching symbols, retrieving definitions,
//! and exploring code relationships. It supports fuzzy search, context retrieval with
//! source code, and finding related symbols (parents, children, siblings).
//!
//! # Overview
//!
//! The query engine sits on top of the storage layer and provides high-level querying
//! capabilities optimized for LLM context generation and code navigation.
//!
//! # Examples
//!
//! ```no_run
//! use navisage::advanced::{QueryEngine, Storage};
//! use std::sync::Arc;
//! use std::path::Path;
//!
//! # async fn example() -> anyhow::Result<()> {
//! let storage = Arc::new(Storage::new(Path::new("./db")).await?);
//! let engine = QueryEngine::new(storage);
//!
//! // Search for symbols
//! let results = engine.search("MyStruct", 10).await?;
//!
//! // Get symbol context
//! if let Some(symbol) = results.first() {
//!     if let Some(id) = &symbol.id {
//!         let context = engine.get_context(&id.to_string(), 1).await?;
//!         println!("Context: {}", context);
//!     }
//! }
//! # Ok(())
//! # }
//! ```

use crate::storage::Storage;
use crate::model::Symbol;
use std::sync::Arc;
use anyhow::Result;

/// Query engine for symbol search and relationship exploration.
///
/// The `QueryEngine` provides high-level query operations on the indexed codebase,
/// including fuzzy search, definition lookup, context retrieval, and exploring
/// symbol relationships.
///
/// # Examples
///
/// ```no_run
/// use navisage::advanced::{QueryEngine, Storage};
/// use std::sync::Arc;
/// use std::path::Path;
///
/// # async fn example() -> anyhow::Result<()> {
/// let storage = Arc::new(Storage::new(Path::new("./db")).await?);
/// let engine = QueryEngine::new(storage);
///
/// let results = engine.search("function_name", 5).await?;
/// # Ok(())
/// # }
/// ```
pub struct QueryEngine {
    /// Underlying storage layer
    storage: Arc<Storage>,
}

impl QueryEngine {
    /// Create a new query engine with the given storage backend.
    ///
    /// # Arguments
    ///
    /// * `storage` - Arc-wrapped storage instance
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use navisage::advanced::{QueryEngine, Storage};
    /// use std::sync::Arc;
    /// use std::path::Path;
    ///
    /// # async fn example() -> anyhow::Result<()> {
    /// let storage = Arc::new(Storage::new(Path::new("./db")).await?);
    /// let engine = QueryEngine::new(storage);
    /// # Ok(())
    /// # }
    /// ```
    pub fn new(storage: Arc<Storage>) -> Self {
        Self { storage }
    }

    /// Perform fuzzy search for symbols by name.
    ///
    /// Searches across all indexed symbols and returns matches based on name similarity.
    /// Useful for finding code related to a particular concept or identifier.
    ///
    /// # Arguments
    ///
    /// * `query` - Search term (supports partial/fuzzy matching)
    /// * `limit` - Maximum number of results to return
    ///
    /// # Returns
    ///
    /// Returns a vector of matching symbols, truncated to the specified limit.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use navisage::advanced::{QueryEngine, Storage};
    /// # use std::sync::Arc;
    /// # use std::path::Path;
    /// # async fn example() -> anyhow::Result<()> {
    /// # let storage = Arc::new(Storage::new(Path::new("./db")).await?);
    /// # let engine = QueryEngine::new(storage);
    /// let results = engine.search("MyStruct", 10).await?;
    /// for symbol in results {
    ///     println!("{}: {} (line {})", symbol.name, symbol.kind, symbol.start_line);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn search(&self, query: &str, limit: usize) -> Result<Vec<Symbol>> {
        self.storage.search_symbols(query, limit).await
    }

    /// Get the definition of a symbol by its ID.
    ///
    /// Retrieves the complete symbol information including name, kind, location,
    /// documentation, and signature.
    ///
    /// # Arguments
    ///
    /// * `symbol_id` - Unique symbol identifier (supports both "symbol:id" and "id" formats)
    ///
    /// # Returns
    ///
    /// Returns `Some(Symbol)` if found, `None` if the symbol doesn't exist.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use navisage::advanced::{QueryEngine, Storage};
    /// # use std::sync::Arc;
    /// # use std::path::Path;
    /// # async fn example() -> anyhow::Result<()> {
    /// # let storage = Arc::new(Storage::new(Path::new("./db")).await?);
    /// # let engine = QueryEngine::new(storage);
    /// if let Some(symbol) = engine.get_definition("abc123").await? {
    ///     println!("Found: {} at {}:{}", symbol.name, symbol.start_line, symbol.end_line);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_definition(&self, symbol_id: &str) -> Result<Option<Symbol>> {
        // Extract ID part if in "symbol:id" format
        let id_part = symbol_id.split(':').last().unwrap_or(symbol_id);
        self.storage.get_symbol(id_part).await
    }

    /// Get contextual information for a symbol, including source code.
    ///
    /// Retrieves a "prompt-ready" context string containing the symbol's documentation,
    /// signature, and actual source code. This is optimized for feeding to LLMs or
    /// displaying in code navigation tools.
    ///
    /// # Arguments
    ///
    /// * `symbol_id` - Unique symbol identifier
    /// * `_depth` - Context depth (currently unused, reserved for future enhancement)
    ///
    /// # Returns
    ///
    /// Returns a formatted string with documentation, signature, and source code.
    /// Returns "Symbol not found" if the symbol doesn't exist.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use navisage::advanced::{QueryEngine, Storage};
    /// # use std::sync::Arc;
    /// # use std::path::Path;
    /// # async fn example() -> anyhow::Result<()> {
    /// # let storage = Arc::new(Storage::new(Path::new("./db")).await?);
    /// # let engine = QueryEngine::new(storage);
    /// let context = engine.get_context("symbol_id", 1).await?;
    /// println!("Context:\n{}", context);
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_context(&self, symbol_id: &str, _depth: usize) -> Result<String> {
        let id_part = symbol_id.split(':').last().unwrap_or(symbol_id);
        if let Some(symbol) = self.storage.get_symbol(id_part).await? {
            let mut context = String::new();
            
            // Add docstring if available
            if let Some(doc) = &symbol.docstring {
                context.push_str(doc);
                context.push('\n');
            }
            
            // Add signature if available
            if let Some(sig) = &symbol.signature {
                context.push_str(sig);
                context.push('\n');
            }
            
            // Retrieve actual source code lines from file
            if let Some(file_id) = &symbol.file_id {
                let file_id_str = match &file_id.id {
                    surrealdb::sql::Id::String(s) => s.clone(),
                    _ => file_id.id.to_string(),
                };
                
                if let Ok(Some(file)) = self.storage.get_file(&file_id_str).await {
                    if let Ok(source) = std::fs::read_to_string(&file.path) {
                        let lines: Vec<&str> = source.lines().collect();
                        // Convert from 1-indexed to 0-indexed
                        let start = symbol.start_line.saturating_sub(1);
                        let end = symbol.end_line.min(lines.len());
                        
                        if start < lines.len() && start < end {
                            context.push_str("\n// Source code:\n");
                            for line in &lines[start..end] {
                                context.push_str(line);
                                context.push('\n');
                            }
                        }
                    }
                }
            }
            
            Ok(context)
        } else {
            Ok("Symbol not found".to_string())
        }
    }

    /// Find symbols that are semantically related to the given symbol.
    ///
    /// Retrieves parent, children, and sibling symbols, allowing navigation through
    /// the code structure hierarchy. This is useful for understanding the context
    /// around a symbol.
    ///
    /// # Arguments
    ///
    /// * `symbol_id` - Unique symbol identifier
    ///
    /// # Returns
    ///
    /// Returns a vector containing:
    /// - Parent symbol (if this is a nested symbol)
    /// - All child symbols (nested within this symbol)
    /// - All sibling symbols (at the same nesting level)
    ///
    /// Returns an empty vector if the symbol doesn't exist.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use navisage::advanced::{QueryEngine, Storage};
    /// # use std::sync::Arc;
    /// # use std::path::Path;
    /// # async fn example() -> anyhow::Result<()> {
    /// # let storage = Arc::new(Storage::new(Path::new("./db")).await?);
    /// # let engine = QueryEngine::new(storage);
    /// let related = engine.get_related("symbol_id").await?;
    /// println!("Found {} related symbols", related.len());
    /// for symbol in related {
    ///     println!("  {}: {}", symbol.kind, symbol.name);
    /// }
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_related(&self, symbol_id: &str) -> Result<Vec<Symbol>> {
        let id_part = symbol_id.split(':').last().unwrap_or(symbol_id);
        
        if let Some(symbol) = self.storage.get_symbol(id_part).await? {
            let mut related = Vec::new();
            
            // Get parent symbol (if this is a child)
            if let Some(parent_id) = &symbol.parent_id {
                let parent_id_str = match &parent_id.id {
                    surrealdb::sql::Id::String(s) => s.clone(),
                    _ => parent_id.id.to_string(),
                };
                if let Ok(Some(parent)) = self.storage.get_symbol(&parent_id_str).await {
                    related.push(parent);
                }
            }
            
            // Get child symbols
            if let Ok(children) = self.storage.get_children_symbols(id_part).await {
                related.extend(children);
            }
            
            // Get siblings (symbols with the same parent)
            if let Some(parent_id) = &symbol.parent_id {
                let parent_id_str = match &parent_id.id {
                    surrealdb::sql::Id::String(s) => s.clone(),
                    _ => parent_id.id.to_string(),
                };
                if let Ok(siblings) = self.storage.get_children_symbols(&parent_id_str).await {
                    // Filter out the current symbol to avoid duplication
                    for sibling in siblings {
                        if let (Some(sibling_id), Some(current_id)) = (&sibling.id, &symbol.id) {
                            if sibling_id != current_id {
                                related.push(sibling);
                            }
                        }
                    }
                }
            }
            
            Ok(related)
        } else {
            Ok(Vec::new())
        }
    }
}
