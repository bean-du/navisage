//! Source code file indexing and symbol extraction.
//!
//! This module handles the core indexing functionality - walking directory trees,
//! parsing source files, and extracting code symbols using Tree-sitter parsers.
//!
//! # Overview
//!
//! The [`Indexer`] processes source code files in parallel, extracts symbols using
//! language-specific parsers, and converts them into a flat structure suitable for
//! database storage.
//!
//! # Features
//!
//! - **Multi-language support**: Handles multiple programming languages via [`LanguageRegistry`]
//! - **Parallel processing**: Uses rayon for concurrent file processing
//! - **Gitignore support**: Respects .gitignore files during directory traversal
//! - **Metadata tracking**: Captures file modification times for incremental indexing
//!
//! # Examples
//!
//! ```no_run
//! use navisage::advanced::Indexer;
//! use std::path::Path;
//!
//! let indexer = Indexer::new();
//! let maps = indexer.index_dir(Path::new("src")).unwrap();
//!
//! for map in maps {
//!     println!("File: {}, Symbols: {}", map.file.path, map.symbols.len());
//! }
//! ```

use crate::codemap::{CodeItem, CodeMap};
use crate::language_registry::LanguageRegistry;
use crate::model::{File, FlatCodeMap, Symbol};
use anyhow::Result;
use ignore::WalkBuilder;
use rayon::prelude::*;
use std::fs;
use std::path::Path;
use std::time::SystemTime;
use uuid::Uuid;

use surrealdb::sql::Thing;

/// Multi-language source code indexer.
///
/// The `Indexer` walks directory trees, parses source files using Tree-sitter,
/// and extracts structured symbol information. It supports multiple programming
/// languages through a configurable language registry.
///
/// # Examples
///
/// ```no_run
/// use navisage::advanced::Indexer;
/// use std::path::Path;
///
/// // Create indexer with default language support
/// let indexer = Indexer::new();
///
/// // Index a directory
/// let maps = indexer.index_dir(Path::new("src")).unwrap();
/// println!("Indexed {} files", maps.len());
/// ```
pub struct Indexer {
    /// Registry of supported programming languages
    language_registry: LanguageRegistry,
}

impl Indexer {
    /// Create a new indexer with default language support.
    ///
    /// Initializes with all languages enabled by feature flags. For custom
    /// language configuration, use [`with_registry`](Self::with_registry).
    ///
    /// # Examples
    ///
    /// ```
    /// use navisage::advanced::Indexer;
    ///
    /// let indexer = Indexer::new();
    /// let languages = indexer.supported_languages();
    /// println!("Supported: {:?}", languages);
    /// ```
    pub fn new() -> Self {
        Self {
            language_registry: LanguageRegistry::new(),
        }
    }

    /// Create an indexer with a custom language registry.
    ///
    /// This allows fine-grained control over which languages are supported.
    ///
    /// # Arguments
    ///
    /// * `registry` - Custom language registry configuration
    ///
    /// # Examples
    ///
    /// ```
    /// use navisage::advanced::{Indexer, LanguageRegistry};
    ///
    /// let registry = LanguageRegistry::new();
    /// let indexer = Indexer::with_registry(registry);
    /// ```
    pub fn with_registry(registry: LanguageRegistry) -> Self {
        Self {
            language_registry: registry,
        }
    }

    /// Get list of supported file extensions.
    ///
    /// Returns all file extensions that this indexer can process, based on
    /// the enabled language parsers.
    ///
    /// # Returns
    ///
    /// A vector of file extensions (without leading dots) that are supported.
    ///
    /// # Examples
    ///
    /// ```
    /// use navisage::advanced::Indexer;
    ///
    /// let indexer = Indexer::new();
    /// let extensions = indexer.supported_languages();
    /// assert!(extensions.contains(&"rs"));
    /// ```
    pub fn supported_languages(&self) -> Vec<&'static str> {
        self.language_registry.supported_extensions()
    }

    /// Index all supported source files in a directory recursively.
    ///
    /// Walks the directory tree (respecting .gitignore files), filters for supported
    /// file types, and processes them in parallel using rayon. Each file is parsed
    /// and its symbols are extracted.
    ///
    /// # Arguments
    ///
    /// * `root` - Root directory to start indexing from
    ///
    /// # Returns
    ///
    /// Returns a vector of [`FlatCodeMap`] objects, one per successfully indexed file.
    /// Files that fail to parse are silently skipped.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use navisage::advanced::Indexer;
    /// use std::path::Path;
    ///
    /// let indexer = Indexer::new();
    /// let maps = indexer.index_dir(Path::new("src")).unwrap();
    ///
    /// for map in maps {
    ///     println!("Indexed: {}", map.file.path);
    /// }
    /// ```
    pub fn index_dir(&self, root: &Path) -> Result<Vec<FlatCodeMap>> {
        let walker = WalkBuilder::new(root).build();

        // Collect paths first to enable parallel processing
        let paths: Vec<_> = walker
            .filter_map(|entry| {
                match entry {
                    Ok(e) if e.file_type().map(|ft| ft.is_file()).unwrap_or(false) => {
                        // Only collect supported file types
                        let path = e.path();
                        let extension = path.extension().and_then(|s| s.to_str()).unwrap_or("");

                        if self.language_registry.supports(extension) {
                            Some(path.to_owned())
                        } else {
                            None
                        }
                    }
                    _ => None,
                }
            })
            .collect();

        // Process files in parallel using rayon
        let results: Vec<Result<FlatCodeMap>> = paths
            .par_iter()
            .map(|path| self.process_file(path))
            .collect();

        // Filter out errors and return successful results
        let maps = results.into_iter().filter_map(|r| r.ok()).collect();
        Ok(maps)
    }

    /// Process a single source file and extract its symbols.
    ///
    /// Reads the file, determines its language from the extension, parses it using
    /// the appropriate Tree-sitter grammar, and extracts all code symbols.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the source file to index
    ///
    /// # Returns
    ///
    /// Returns a [`FlatCodeMap`] containing the file metadata and extracted symbols.
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - File cannot be read
    /// - File metadata cannot be accessed
    /// - File extension is unsupported (symbols will be empty but no error)
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use navisage::advanced::Indexer;
    /// use std::path::Path;
    ///
    /// let indexer = Indexer::new();
    /// let map = indexer.process_file(Path::new("src/main.rs")).unwrap();
    ///
    /// println!("Found {} symbols in {}", map.symbols.len(), map.file.path);
    /// ```
    pub fn process_file(&self, path: &Path) -> Result<FlatCodeMap> {
        let source = fs::read_to_string(path)?;
        let extension = path.extension().and_then(|s| s.to_str()).unwrap_or("");

        // Get language parser from registry
        let language = self.language_registry.get_language(extension);

        let file_uuid = Uuid::new_v4().to_string();
        let file_id = Thing::from(("file", file_uuid.as_str()));

        // Get file modification time for incremental indexing
        let metadata = fs::metadata(path)?;
        let last_modified = metadata
            .modified()
            .ok()
            .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);

        let file = File {
            id: Some(file_id.clone()),
            path: path.to_string_lossy().to_string(),
            language: extension.to_string(),
            last_modified,
        };

        let mut symbols = Vec::new();
        let mut references = Vec::new();

        // Parse and extract symbols + references if language is supported
        if let Some(lang) = language {
            let map = CodeMap::new(lang.clone());
            if let Ok(items) = map.generate(&source) {
                self.flatten_items(items, file_id.clone(), None, &mut symbols);
            }

            // v0.2: Extract references using Tree-sitter
            if let Ok(mut refs) = crate::reference_extractor::extract_rust_references(
                source.as_bytes(),
                &lang,
                &file_id,
            ) {
                // v0.2 Phase 6: Resolve references to symbol IDs
                // This maps reference names to actual symbols in the same file
                let _ = crate::symbol_resolver::resolve_references(
                    &mut refs,
                    &symbols,
                    source.as_bytes(),
                );

                references = refs;
            }
        }

        // v0.2 Phase 6 Day 2: Extract call graph from references
        let calls = Self::extract_calls_from_references(&references, &symbols, &file_id);

        Ok(FlatCodeMap {
            file,
            symbols,
            references,
            calls,
        })
    }

    /// Extract call sites from references
    ///
    /// Builds call graph by:
    /// 1. Filtering for Call-type references
    /// 2. Determining the caller (containing function) for each call
    /// 3. Creating tuple entries (caller_id, callee_id, line, column)
    fn extract_calls_from_references(
        references: &[crate::model::Reference],
        symbols: &[Symbol],
        _file_id: &Thing,
    ) -> Vec<(Thing, Thing, usize, usize)> {
        use crate::model::ReferenceType;

        let mut calls = Vec::new();

        // Filter for function call references
        let call_refs: Vec<&crate::model::Reference> = references
            .iter()
            .filter(|r| r.reference_type == ReferenceType::Call)
            .collect();

        for call_ref in call_refs {
            // Find which function contains this call
            if let Some(caller_symbol) = Self::find_containing_function(call_ref.line, symbols) {
                if let (Some(caller_id), target_id) =
                    (&caller_symbol.id, &call_ref.target_symbol_id)
                {
                    // Only create call entry if target is actually a symbol (not file placeholder)
                    if target_id.tb == "symbol" {
                        calls.push((
                            caller_id.clone(),
                            target_id.clone(),
                            call_ref.line,
                            call_ref.column,
                        ));
                    }
                }
            }
        }

        calls
    }

    /// Find the function that contains a given line number
    fn find_containing_function(line: usize, symbols: &[Symbol]) -> Option<Symbol> {
        // Find functions that contain this line
        symbols
            .iter()
            .filter(|s| s.kind == "function_item" || s.kind == "method")
            .find(|s| {
                // Check if line is within function's range
                line >= s.start_line && line <= s.end_line
            })
            .cloned()
    }

    /// Convert hierarchical code items into a flat list of symbols.
    ///
    /// This internal method recursively traverses the AST tree and flattens it
    /// into a list of symbols with parent-child relationships encoded as IDs.
    ///
    /// # Arguments
    ///
    /// * `items` - Hierarchical code items from AST parsing
    /// * `file_id` - Database ID of the containing file
    /// * `parent_id` - Database ID of the parent symbol (if nested)
    /// * `out` - Output vector to append symbols to
    fn flatten_items(
        &self,
        items: Vec<CodeItem>,
        file_id: Thing,
        parent_id: Option<Thing>,
        out: &mut Vec<Symbol>,
    ) {
        for item in items {
            let symbol_uuid = Uuid::new_v4().to_string();
            let symbol_id = Thing::from(("symbol", symbol_uuid.as_str()));

            let symbol = Symbol {
                id: Some(symbol_id.clone()),
                file_id: Some(file_id.clone()),
                parent_id: parent_id.clone(),
                name: item.name,
                kind: item.kind,
                start_line: item.start_line,
                end_line: item.end_line,
                docstring: item.docstring,
                signature: item.signature,
            };
            out.push(symbol);

            // Recursively process nested symbols
            self.flatten_items(item.children, file_id.clone(), Some(symbol_id), out);
        }
    }
}
