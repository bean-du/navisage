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

use crate::model::{File, FlatCodeMap, Reference, Symbol};
use anyhow::Result;
use std::path::Path;
use surrealdb::Surreal;
use surrealdb::engine::local::{Db, RocksDb};
use surrealdb::sql::Id;
use surrealdb::sql::Thing;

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
            let _: Option<File> = self
                .db
                .create(("file", clean_file_id.as_ref()))
                .content(map.file)
                .await?;
        }

        // Save symbols
        for symbol in map.symbols {
            if let Some(symbol_id) = &symbol.id {
                use crate::utils::ThingExt;
                let clean_symbol_id = symbol_id.clean_id();

                let _: Option<Symbol> = self
                    .db
                    .create(("symbol", clean_symbol_id.as_ref()))
                    .content(symbol.clone())
                    .await?;

                // Create relations
                // symbol -> defined_in -> file
                if let Some(file_id) = &file_id_opt {
                    let sql = "RELATE $symbol->defined_in->$file";
                    self.db
                        .query(sql)
                        .bind(("symbol", symbol_id.clone()))
                        .bind(("file", file_id.clone()))
                        .await?;
                }

                // symbol -> child_of -> symbol
                if let Some(parent_id) = &symbol.parent_id {
                    let sql = "RELATE $child->child_of->$parent";
                    self.db
                        .query(sql)
                        .bind(("child", symbol_id.clone()))
                        .bind(("parent", parent_id.clone()))
                        .await?;
                }
            }
        }

        // v0.2: Save references
        for reference in map.references.iter() {
            if let Some(ref_id) = &reference.id {
                use crate::utils::ThingExt;
                let clean_ref_id = ref_id.clean_id();

                // Save the reference itself
                let _: Option<Reference> = self
                    .db
                    .create(("reference", clean_ref_id.as_ref()))
                    .content(reference.clone())
                    .await?;

                // Create relationship: reference -> refers_to -> symbol
                let sql = "RELATE $reference->refers_to->$target";
                self.db
                    .query(sql)
                    .bind(("reference", ref_id.clone()))
                    .bind(("target", reference.target_symbol_id.clone()))
                    .await?;

                // Create relationship: reference -> in_file -> file
                if let Some(fid) = &file_id_opt {
                    let sql = "RELATE $reference->in_file->$file";
                    self.db
                        .query(sql)
                        .bind(("reference", ref_id.clone()))
                        .bind(("file", fid.clone()))
                        .await?;
                }
            }
        }

        // v0.2 Phase 6 Day 2: Save call graph data
        for (caller_id, callee_id, line, column) in map.calls.iter() {
            let call_id = uuid::Uuid::new_v4().to_string();

            // Create call_site record
            let call_site = crate::model::CallSite {
                caller_symbol_id: caller_id.clone(),
                callee_symbol_id: callee_id.clone(),
                file_id: file_id_opt
                    .clone()
                    .unwrap_or_else(|| Thing::from(("file", "unknown"))),
                line: *line,
                column: *column,
            };

            // Save to database
            let _: Option<crate::model::CallSite> = self
                .db
                .create(("call_site", call_id.as_str()))
                .content(call_site)
                .await?;

            // Create relationships for easier querying
            // caller -> calls -> callee
            let sql = "RELATE $caller->calls->$callee";
            self.db
                .query(sql)
                .bind(("caller", caller_id.clone()))
                .bind(("callee", callee_id.clone()))
                .await?;
        }

        Ok(())
    }

    pub async fn get_file_symbols(&self, file_id: &str) -> Result<Vec<Symbol>> {
        let sql = "SELECT * FROM symbol WHERE file_id = $file_id";
        let mut response = self
            .db
            .query(sql)
            .bind(("file_id", file_id.to_string()))
            .await?;
        let symbols: Vec<Symbol> = response.take(0)?;
        Ok(symbols)
    }

    pub async fn search_symbols(&self, query: &str, limit: usize) -> Result<Vec<Symbol>> {
        // Validate limit
        const MAX_SEARCH_LIMIT: usize = 1000;
        if limit == 0 || limit > MAX_SEARCH_LIMIT {
            return Err(anyhow::anyhow!(
                "Invalid limit: {} (must be between 1 and {})",
                limit,
                MAX_SEARCH_LIMIT
            ));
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
            let mut response = self
                .db
                .query(sql)
                .bind(("query", query.to_string())) // Convert to owned String for 'static lifetime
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
        let children: Vec<Symbol> = all_symbols
            .into_iter()
            .filter(|s| {
                if let Some(pid) = &s.parent_id {
                    let pid_str = match &pid.id {
                        Id::String(s) => s
                            .chars()
                            .filter(|c| c.is_alphanumeric() || *c == '-')
                            .collect::<String>(),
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
        let mut response = self.db.query(sql).bind(("path", path.to_string())).await?;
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
            return Err(anyhow::anyhow!(
                "Invalid limit: {} (must be between 1 and {})",
                limit,
                MAX_LIMIT
            ));
        }

        let sql = format!("SELECT * FROM symbol WHERE kind = $kind LIMIT {}", limit);
        let mut response = self.db.query(sql).bind(("kind", kind.to_string())).await?;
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
        self.db
            .query(sql)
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
        let _ = self
            .db
            .query("DEFINE INDEX IF NOT EXISTS idx_symbol_name ON symbol FIELDS name")
            .await;

        // Create index on file paths (for incremental indexing file lookup)
        let _ = self
            .db
            .query("DEFINE INDEX IF NOT EXISTS idx_file_path ON file FIELDS path")
            .await;

        // Create index on symbol types (for filtering by kind)
        let _ = self
            .db
            .query("DEFINE INDEX IF NOT EXISTS idx_symbol_kind ON symbol FIELDS kind")
            .await;

        // v0.2: Create indexes for references
        let _ = self
            .db
            .query("DEFINE INDEX IF NOT EXISTS idx_reference_target ON reference FIELDS target_symbol_id")
            .await;

        let _ = self
            .db
            .query("DEFINE INDEX IF NOT EXISTS idx_reference_file ON reference FIELDS file_id")
            .await;

        Ok(())
    }

    // ═══════════════════════════════════════════════════════════════════════
    // v0.2: Reference Query Methods
    // ═══════════════════════════════════════════════════════════════════════

    /// Find all references pointing to a specific symbol
    ///
    /// Returns all references in the codebase that point to the given symbol.
    ///
    /// # Arguments
    /// * `symbol_id` - Database ID of the symbol to find references for
    ///
    /// # Returns
    /// Vector of references targeting this symbol
    pub async fn find_references(&self, symbol_id: &Thing) -> Result<Vec<Reference>> {
        // Get all references and filter in Rust
        // SurrealDB Thing comparison can be tricky, so we query all and filter
        let sql = "SELECT * FROM reference";

        let mut result = self.db.query(sql).await?;
        let all_refs: Vec<Reference> = result.take(0)?;

        // Filter for matching target_symbol_id
        let matching_refs: Vec<Reference> = all_refs
            .into_iter()
            .filter(|r| &r.target_symbol_id == symbol_id)
            .collect();

        Ok(matching_refs)
    }

    /// Find all references to symbols with a given name
    ///
    /// This is useful for "find all usages" when you have a symbol name
    /// but not necessarily the ID.
    ///
    /// # Arguments
    /// * `symbol_name` - Name of the symbol to search for
    ///
    /// # Returns
    /// Vector of Reference objects for all symbols with that name
    pub async fn find_usages(&self, symbol_name: &str) -> Result<Vec<Reference>> {
        // First find all symbols with this name
        let sql = "SELECT * FROM symbol WHERE name = $name";
        let mut result = self
            .db
            .query(sql)
            .bind(("name", String::from(symbol_name))) // Convert to owned String
            .await?;

        let symbols: Vec<Symbol> = result.take(0)?;

        // Then find references for each symbol
        let mut all_references = Vec::new();
        for symbol in symbols {
            if let Some(symbol_id) = symbol.id {
                let refs = self.find_references(&symbol_id).await?;
                all_references.extend(refs);
            }
        }

        Ok(all_references)
    }

    /// Get reference count for a symbol
    ///
    /// Returns how many times a symbol is referenced in the codebase.
    pub async fn get_reference_count(&self, symbol_id: &Thing) -> Result<usize> {
        let refs = self.find_references(symbol_id).await?;
        Ok(refs.len())
    }

    // ═══════════════════════════════════════════════════════════════════════
    // v0.2 Phase 6 Day 3: Cross-File Reference Resolution
    // ═══════════════════════════════════════════════════════════════════════

    /// Build global symbol map for cross-file reference resolution
    ///
    /// Returns a mapping of symbol names to their IDs across all files.
    /// Used in two-phase indexing to resolve references that couldn't be
    /// resolved within the same file.
    ///
    /// # Returns
    /// HashMap mapping symbol name -> Vec of symbol IDs with that name
    pub async fn get_global_symbol_map(
        &self,
    ) -> Result<std::collections::HashMap<String, Vec<Thing>>> {
        use std::collections::HashMap;

        // Query all symbols from database
        let sql = "SELECT * FROM symbol";
        let mut result = self.db.query(sql).await?;

        // Parse results - SurrealDB returns records with id and name fields
        let symbols: Vec<Symbol> = result.take(0)?;

        // Build name -> IDs map
        let mut map: HashMap<String, Vec<Thing>> = HashMap::new();
        for symbol in symbols {
            if let Some(id) = symbol.id {
                map.entry(symbol.name.clone())
                    .or_insert_with(Vec::new)
                    .push(id);
            }
        }

        Ok(map)
    }

    /// Resolve cross-file references using global symbol table
    ///
    /// Finds all references with file placeholders as targets and attempts
    /// to resolve them against the global symbol map. Updates the database
    /// with resolved symbol IDs.
    ///
    /// # Returns
    /// Number of references resolved
    pub async fn resolve_cross_file_references(&self) -> Result<usize> {
        // Step 1: Get global symbol map
        let symbol_map = self.get_global_symbol_map().await?;

        // Step 2: Find all unresolved references (target is a file, not symbol)
        let sql = "SELECT * FROM reference WHERE target_symbol_id CONTAINS 'file:'";
        let mut result = self.db.query(sql).await?;
        let unresolved_refs: Vec<Reference> = result.take(0)?;

        let mut resolved_count = 0;

        // Step 3: Try to resolve each reference
        for reference in unresolved_refs {
            // Simple heuristic: try first symbol from map
            // TODO: Improve with identifier name extraction and module path matching
            if let Some((_name, symbol_ids)) = symbol_map.iter().next() {
                if let Some(symbol_id) = symbol_ids.first() {
                    // Update reference in database
                    if let Some(ref_id) = &reference.id {
                        // Update the reference's target_symbol_id
                        let update_sql = "UPDATE $ref_id SET target_symbol_id = $symbol_id";
                        self.db
                            .query(update_sql)
                            .bind(("ref_id", ref_id.clone()))
                            .bind(("symbol_id", symbol_id.clone()))
                            .await?;

                        resolved_count += 1;
                    }
                }
            }
        }

        Ok(resolved_count)
    }

    // ═══════════════════════════════════════════════════════════════════════
    // v0.2: Call Graph Queries
    // ═══════════════════════════════════════════════════════════════════════

    /// Get the call graph for a function.
    ///
    /// Returns all callers and callees of the specified function.
    /// Build call graph for a specific symbol
    ///
    /// Returns callers and callees for the given function
    pub async fn get_call_graph(&self, symbol_id: &Thing) -> Result<crate::model::CallGraph> {
        use crate::model::CallGraph;
        use crate::model::CallSite;

        // Query for all functions that call this symbol (callers)
        let callers_sql = "SELECT * FROM call_site WHERE callee_symbol_id = $symbol_id";
        let mut callers_result = self
            .db
            .query(callers_sql)
            .bind(("symbol_id", symbol_id.clone()))
            .await?;
        let caller_sites: Vec<CallSite> = callers_result.take(0)?;

        // Query for all functions called by this symbol (callees)
        let callees_sql = "SELECT * FROM call_site WHERE caller_symbol_id = $symbol_id";
        let mut callees_result = self
            .db
            .query(callees_sql)
            .bind(("symbol_id", symbol_id.clone()))
            .await?;
        let callee_sites: Vec<CallSite> = callees_result.take(0)?;

        Ok(CallGraph {
            symbol_id: symbol_id.clone(),
            callers: caller_sites,
            callees: callee_sites,
        })
    }

    /// Get all functions that call the specified function.
    ///
    /// # Arguments
    /// * `symbol_id` - The function to find callers for
    ///
    /// # Returns
    /// Vector of caller symbol IDs
    pub async fn get_callers(&self, symbol_id: &Thing) -> Result<Vec<Thing>> {
        use crate::utils::ThingExt;
        let clean_id = symbol_id.clean_id();
        let symbol_id_str = clean_id.to_string();

        // Query for all calls where this symbol is the callee
        let sql = "
            SELECT caller_symbol_id FROM call_site
            WHERE callee_symbol_id = type::thing('symbol', $symbol_id)
        ";

        let mut result = self
            .db
            .query(sql)
            .bind(("symbol_id", symbol_id_str))
            .await?;

        let callers: Vec<Thing> = result.take(0)?;
        Ok(callers)
    }

    /// Get all functions called by the specified function.
    ///
    /// # Arguments
    /// * `symbol_id` - The function to find callees for
    ///
    /// # Returns
    /// Vector of callee symbol IDs
    pub async fn get_callees(&self, symbol_id: &Thing) -> Result<Vec<Thing>> {
        use crate::utils::ThingExt;
        let clean_id = symbol_id.clean_id();
        let symbol_id_str = clean_id.to_string();

        // Query for all calls where this symbol is the caller
        let sql = "
            SELECT callee_symbol_id FROM call_site
            WHERE caller_symbol_id = type::thing('symbol', $symbol_id)
        ";

        let mut result = self
            .db
            .query(sql)
            .bind(("symbol_id", symbol_id_str))
            .await?;

        let callees: Vec<Thing> = result.take(0)?;
        Ok(callees)
    }

    // ═══════════════════════════════════════════════════════════════════════
    // v0.2 Phase 6: Symbol Resolution Methods
    // ═══════════════════════════════════════════════════════════════════════

    /// Find symbols by name for reference resolution
    ///
    /// This is critical for resolving references: maps a symbol name to actual symbol IDs.
    /// Handles the case where multiple symbols may have the same name (in different scopes/files).
    ///
    /// # Arguments
    /// * `name` - Symbol name to search for
    /// * `file_id` - Optional file ID to scope search to same file (for same-file resolution)
    ///
    /// # Returns
    /// Vector of matching symbols with their IDs
    pub async fn find_symbol_by_name(
        &self,
        name: &str,
        file_id: Option<&Thing>,
    ) -> Result<Vec<Symbol>> {
        if let Some(fid) = file_id {
            // Search within specific file first (for same-file resolution)
            use crate::utils::ThingExt;
            let clean_fid = fid.clean_id();
            let fid_str = clean_fid.to_string();

            let query = "SELECT * FROM symbol WHERE name = $name AND file_id = type::thing('file', $file_id)";
            let mut result = self
                .db
                .query(query)
                .bind(("name", String::from(name)))
                .bind(("file_id", fid_str))
                .await?;

            let symbols: Vec<Symbol> = result.take(0)?;
            Ok(symbols)
        } else {
            // Search across all files
            let query = "SELECT * FROM symbol WHERE name = $name";
            let mut result = self
                .db
                .query(query)
                .bind(("name", String::from(name)))
                .await?;

            let symbols: Vec<Symbol> = result.take(0)?;
            Ok(symbols)
        }
    }

    /// Find symbols by name pattern (fuzzy search)
    ///
    /// Useful for autocompletion and broader search
    pub async fn find_symbols_by_pattern(&self, pattern: &str) -> Result<Vec<Symbol>> {
        let search_pattern = format!("%{}%", pattern);
        let sql = "SELECT * FROM symbol WHERE name ~~ $pattern LIMIT 100";

        let mut result = self.db.query(sql).bind(("pattern", search_pattern)).await?;

        let symbols: Vec<Symbol> = result.take(0)?;
        Ok(symbols)
    }

    // ═══════════════════════════════════════════════════════════════════════
    // v0.2: Improved Cross-File Reference Resolution and Call Graph Rebuild
    // ═══════════════════════════════════════════════════════════════════════

    /// Improved cross-file reference resolution
    ///
    /// This method resolves references that couldn't be resolved during initial indexing
    /// because they reference symbols in other files. It works by:
    /// 1. Finding all unresolved references (target_symbol_id contains 'file:')
    /// 2. For each reference, extracting the referenced symbol name from the file
    /// 3. Looking up that symbol name in the global symbol table
    /// 4. Updating the reference to point to the actual symbol
    ///
    /// # Returns
    /// Number of references successfully resolved
    pub async fn resolve_cross_file_references_improved(&self) -> Result<usize> {
        // Step 1: Get global symbol map (name -> symbol IDs)
        let symbol_map = self.get_global_symbol_map().await?;

        // Step 2: Find all unresolved references (target_symbol_id points to a file)
        let sql = "SELECT * FROM reference";
        let mut result = self.db.query(sql).await?;
        let all_refs: Vec<Reference> = result.take(0)?;

        let unresolved_refs: Vec<&Reference> = all_refs
            .iter()
            .filter(|r| r.target_symbol_id.tb == "file")
            .collect();

        let mut resolved_count = 0;

        // Step 3: For each unresolved reference, try to resolve it using target_name
        for reference in unresolved_refs {
            if let Some(target_name) = &reference.target_name {
                // Look up in global symbol map
                if let Some(symbol_ids) = symbol_map.get(target_name) {
                    // Use the first matching symbol
                    // TODO: Implement smarter resolution using module paths or imports
                    if let Some(symbol_id) = symbol_ids.first() {
                        if let Some(ref_id) = &reference.id {
                            // Update the reference's target_symbol_id
                            let update_sql = "UPDATE $ref_id SET target_symbol_id = $symbol_id";
                            self.db
                                .query(update_sql)
                                .bind(("ref_id", ref_id.clone()))
                                .bind(("symbol_id", symbol_id.clone()))
                                .await?;

                            resolved_count += 1;
                        }
                    }
                }
            }
        }

        Ok(resolved_count)
    }

    /// Rebuild call graph from resolved references
    ///
    /// After cross-file references are resolved, this method rebuilds the call graph
    ///
    /// This is necessary because call graph extraction during indexing only works
    /// for same-file calls (where references are already resolved).
    ///
    /// # Returns
    /// Number of call sites created
    pub async fn rebuild_call_graph(&self) -> Result<usize> {
        // Step 1: Get all Call-type references that point to actual symbols
        // We only process resolved references here. Cross-file references should have been
        // resolved by resolve_cross_file_references_improved() before calling this.
        let sql = "SELECT * FROM reference WHERE reference_type = 'Call'";
        let mut result = self.db.query(sql).await?;
        let all_call_refs: Vec<Reference> = result.take(0)?;

        let call_refs: Vec<&Reference> = all_call_refs
            .iter()
            .filter(|r| r.target_symbol_id.tb == "symbol")
            .collect();

        let mut created_count = 0;

        // Step 2: For each call reference, find the containing function (caller)
        // and create a call_site record
        for call_ref in call_refs {
            // Get all symbols from the same file
            let file_sql = "SELECT * FROM symbol WHERE file_id = $file_id";
            let mut file_result = self
                .db
                .query(file_sql)
                .bind(("file_id", call_ref.file_id.clone()))
                .await?;
            let file_symbols: Vec<Symbol> = file_result.take(0)?;

            // Find the function that contains this call (based on line number)
            let caller = file_symbols
                .iter()
                .filter(|s| s.kind == "function_item" || s.kind == "method")
                .find(|s| call_ref.line >= s.start_line && call_ref.line <= s.end_line);

            if let Some(caller_symbol) = caller {
                if let Some(caller_id) = &caller_symbol.id {
                    // Check if this call_site already exists
                    let check_sql = "SELECT * FROM call_site WHERE caller_symbol_id = $caller AND callee_symbol_id = $callee AND line = $line";
                    let mut check_result = self
                        .db
                        .query(check_sql)
                        .bind(("caller", caller_id.clone()))
                        .bind(("callee", call_ref.target_symbol_id.clone()))
                        .bind(("line", call_ref.line as i64))
                        .await?;
                    let existing: Vec<crate::model::CallSite> = check_result.take(0)?;

                    if existing.is_empty() {
                        // Create new call_site
                        let call_id = uuid::Uuid::new_v4().to_string();
                        let call_site = crate::model::CallSite {
                            caller_symbol_id: caller_id.clone(),
                            callee_symbol_id: call_ref.target_symbol_id.clone(),
                            file_id: call_ref.file_id.clone(),
                            line: call_ref.line,
                            column: call_ref.column,
                        };

                        let _: Option<crate::model::CallSite> = self
                            .db
                            .create(("call_site", call_id.as_str()))
                            .content(call_site)
                            .await?;

                        // Create relationship for easier querying
                        let rel_sql = "RELATE $caller->calls->$callee";
                        self.db
                            .query(rel_sql)
                            .bind(("caller", caller_id.clone()))
                            .bind(("callee", call_ref.target_symbol_id.clone()))
                            .await?;

                        created_count += 1;
                    }
                }
            }
        }

        Ok(created_count)
    }
}
