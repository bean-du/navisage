//! Database storage layer using SurrealDB.
//!
//! This module manages all database operations for storing and retrieving indexed code data.
//! It uses SurrealDB with RocksDB backend for persistent, embedded storage.
//!
//! # Overview
//!
//! The [`Storage`] struct provides methods for:
//! - Saving indexed files and symbols
//! - Searching symbols by name
//! - Retrieving symbol definitions and relationships
//! - Managing file metadata
//! - Creating database indexes for performance
//!
//! # Database Schema
//!
//! ## Tables
//! - `file`: Source code files with metadata
//! - `symbol`: Code symbols (functions, classes, etc.)
//!
//! ## Relationships
//! - `symbol->defined_in->file`: Symbol belongs to file
//! - `symbol->child_of->symbol`: Symbol hierarchy
//!
//! # Examples
//!
//! ```no_run
//! use navisage::advanced::Storage;
//! use std::path::Path;
//!
//! # async fn example() -> anyhow::Result<()> {
//! let storage = Storage::new(Path::new("./codebase.db")).await?;
//! storage.create_indexes().await?;
//!
//! let files = storage.list_indexed_files().await?;
//! println!("Found {} indexed files", files.len());
//! # Ok(())
//! # }
//! ```

use crate::model::{FlatCodeMap, File, Symbol};
use surrealdb::engine::local::{RocksDb, Db};
use surrealdb::Surreal;
use surrealdb::sql::Id;
use anyhow::Result;
use std::path::Path;

/// Database storage backend using SurrealDB.
///
/// Manages persistent storage of indexed code using an embedded SurrealDB
/// instance with RocksDB backend. Provides CRUD operations for files and
/// symbols, plus querying capabilities.
///
/// # Examples
///
/// ```no_run
/// use navisage::advanced::Storage;
/// use std::path::Path;
///
/// # async fn example() -> anyhow::Result<()> {
/// let storage = Storage::new(Path::new("./db")).await?;
/// let files = storage.list_indexed_files().await?;
/// # Ok(())
/// # }
/// ```
pub struct Storage {
    /// SurrealDB instance
    db: Surreal<Db>,
}

impl Storage {
    /// Create a new storage instance.
    ///
    /// Initializes an embedded SurrealDB database at the specified path.
    /// Creates the database file if it doesn't exist.
    ///
    /// # Arguments
    ///
    /// * `path` - Directory path where the database will be stored
    ///
    /// # Returns
    ///
    /// Returns a configured `Storage` instance ready for use.
    ///
    /// # Errors
    ///
    /// Returns an error if the database cannot be initialized.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use navisage::advanced::Storage;
    /// use std::path::Path;
    ///
    /// # async fn example() -> anyhow::Result<()> {
    /// let storage = Storage::new(Path::new("./codebase.db")).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn new(path: &Path) -> Result<Self> {
        let db = Surreal::new::<RocksDb>(path).await?;
        db.use_ns("navisage").use_db("codemap").await?;
        Ok(Self { db })
    }

    pub async fn save_map(&self, map: FlatCodeMap) -> Result<()> {
        // Store file_id before moving map.file
        let file_id_opt = map.file.id.clone();
        
        // Save file
        if let Some(file_id) = &file_id_opt {
            use crate::utils::ThingExt;
            let clean_file_id = file_id.clean_id();
            let _: Option<File> = self.db.create(("file", clean_file_id.as_ref()))
                .content(map.file)
                .await?;
        }

        // Save symbols
        for symbol in map.symbols {
            if let Some(symbol_id) = &symbol.id {
                use crate::utils::ThingExt;
                let clean_symbol_id = symbol_id.clean_id();
                
                let _: Option<Symbol> = self.db.create(("symbol", clean_symbol_id.as_ref()))
                    .content(symbol.clone())
                    .await?;
                
                // Create relations
                // symbol -> defined_in -> file
                if let Some(file_id) = &file_id_opt {
                    let sql = "RELATE $symbol->defined_in->$file";
                    self.db.query(sql)
                        .bind(("symbol", symbol_id.clone()))
                        .bind(("file", file_id.clone()))
                        .await?;
                }

                // symbol -> child_of -> symbol
                if let Some(parent_id) = &symbol.parent_id {
                    let sql = "RELATE $child->child_of->$parent";
                    self.db.query(sql)
                        .bind(("child", symbol_id.clone()))
                        .bind(("parent", parent_id.clone()))
                        .await?;
                }
            }
        }

        Ok(())
    }

    pub async fn get_file_symbols(&self, file_id: &str) -> Result<Vec<Symbol>> {
        let sql = "SELECT * FROM symbol WHERE file_id = $file_id";
        let mut response = self.db.query(sql)
            .bind(("file_id", file_id.to_string()))
            .await?;
        let symbols: Vec<Symbol> = response.take(0)?;
        Ok(symbols)
    }
    
    
    pub async fn search_symbols(&self, query: &str, limit: usize) -> Result<Vec<Symbol>> {
        // Validate limit
        const MAX_SEARCH_LIMIT: usize = 1000;
        if limit == 0 || limit > MAX_SEARCH_LIMIT {
            return Err(anyhow::anyhow!("Invalid limit: {} (must be between 1 and {})", limit, MAX_SEARCH_LIMIT));
        }
        
        let symbols: Vec<Symbol> = if query.is_empty() {
            // Handle empty query - return all symbols up to limit
            let sql = format!("SELECT * FROM symbol LIMIT {}", limit);
            let mut response = self.db.query(sql).await?;
            response.take(0)?
        } else {
            // Case-insensitive search with parameterized limit
            let sql = format!(
                "SELECT * FROM symbol WHERE string::lowercase(name) CONTAINS string::lowercase($query) LIMIT {}",
                limit
            );
            let mut response = self.db.query(sql)
                .bind(("query", query.to_string()))  // Convert to owned String for 'static lifetime
                .await?;
            response.take(0)?
        };
        
        Ok(symbols)
    }

    pub async fn get_symbol(&self, symbol_id: &str) -> Result<Option<Symbol>> {
        use crate::utils::clean_id_string;
        let clean_id = clean_id_string(symbol_id);
        
        // Try to select directly by ID
        if let Ok(Some(symbol)) = self.db.select(("symbol", clean_id.as_str())).await {
            return Ok(Some(symbol));
        }
        Ok(None)
    }

    pub async fn get_file(&self, file_id: &str) -> Result<Option<File>> {
        use crate::utils::clean_id_string;
        let clean_id = clean_id_string(file_id);
        
        if let Ok(Some(file)) = self.db.select(("file", clean_id.as_str())).await {
            return Ok(Some(file));
        }
        Ok(None)
    }

    pub async fn get_children_symbols(&self, parent_id: &str) -> Result<Vec<Symbol>> {
        // Extract only UUID-like characters (alphanumeric + dashes)
        let clean_id = parent_id
            .chars()
            .filter(|c| c.is_alphanumeric() || *c == '-')
            .collect::<String>();
        
        // Query all symbols to filter in Rust (SurrealDB Thing comparison can be tricky)
        let sql = "SELECT * FROM symbol";
        let mut response = self.db.query(sql).await?;
        let all_symbols: Vec<Symbol> = response.take(0)?;
        
        // Filter symbols with matching parent_id
        let children: Vec<Symbol> = all_symbols.into_iter()
            .filter(|s| {
                if let Some(pid) = &s.parent_id {
                    let pid_str = match &pid.id {
                        Id::String(s) => s.chars().filter(|c| c.is_alphanumeric() || *c == '-').collect::<String>(),
                        _ => pid.id.to_string(),
                    };
                    pid_str == clean_id
                } else {
                    false
                }
            })
            .collect();
        
        Ok(children)
    }

    /// Save a batch of code maps for bulk indexing (performance optimization).
    pub async fn save_maps_batch(&self, maps: Vec<FlatCodeMap>) -> Result<()> {
        for map in maps {
            self.save_map(map).await?;
        }
        Ok(())
    }

    /// Get a file record by its path.
    pub async fn get_file_by_path(&self, path: &str) -> Result<Option<File>> {
        let sql = "SELECT * FROM file WHERE path = $path LIMIT 1";
        let mut response = self.db.query(sql)
            .bind(("path", path.to_string()))
            .await?;
        let files: Vec<File> = response.take(0)?;
        Ok(files.into_iter().next())
    }

    /// List all indexed files in the database.
    pub async fn list_indexed_files(&self) -> Result<Vec<File>> {
        let sql = "SELECT * FROM file";
        let mut response = self.db.query(sql).await?;
        let files: Vec<File> = response.take(0)?;
        Ok(files)
    }
    
    /// List symbols by their kind (e.g., "function_item", "struct_item").
    pub async fn list_symbols_by_kind(&self, kind: &str, limit: usize) -> Result<Vec<Symbol>> {
        const MAX_LIMIT: usize = 1000;
        if limit == 0 || limit > MAX_LIMIT {
            return Err(anyhow::anyhow!("Invalid limit: {} (must be between 1 and {})", limit, MAX_LIMIT));
        }
        
        let sql = format!("SELECT * FROM symbol WHERE kind = $kind LIMIT {}", limit);
        let mut response = self.db.query(sql)
            .bind(("kind", kind.to_string()))
            .await?;
        let symbols: Vec<Symbol> = response.take(0)?;
        Ok(symbols)
    }

    /// Delete file and all associated symbols.
    pub async fn delete_file_and_symbols(&self, file_path: &str) -> Result<()> {
        let clean_id = file_path
            .chars()
            .filter(|c| c.is_alphanumeric() || *c == '-')
            .collect::<String>();
        
        // Delete all symbols belonging to this file
        let sql = "DELETE FROM symbol WHERE file_id = type::thing('file', $file_id)";
        self.db.query(sql)
            .bind(("file_id", clean_id.clone()))
            .await?;
        
        // Delete the file record
        let _: Option<File> = self.db.delete(("file", clean_id.as_str())).await?;
        
        Ok(())
    }

    /// Create database indexes to improve query performance.
    /// 
    /// Should be called once when first initializing the database.
    pub async fn create_indexes(&self) -> Result<()> {
        // Create index on symbol names (for search)
        let _ = self.db.query("DEFINE INDEX IF NOT EXISTS idx_symbol_name ON symbol FIELDS name").await;
        
        // Create index on file paths (for incremental indexing file lookup)
        let _ = self.db.query("DEFINE INDEX IF NOT EXISTS idx_file_path ON file FIELDS path").await;
        
        // Create index on symbol types (for filtering by kind)
        let _ = self.db.query("DEFINE INDEX IF NOT EXISTS idx_symbol_kind ON symbol FIELDS kind").await;
        
        Ok(())
    }
}
