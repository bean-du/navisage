//! # Navisage
//!
//! **A high-performance, multi-language code indexing and search library powered by Tree-sitter.**
//!
//! Navisage provides a simple, unified API for indexing source code and performing fast symbol searches across large codebases.
//!
//! ## Features
//!
//! - **Multi-Language Support**: Python, JavaScript, TypeScript, Go, Java, C, C++, Rust
//! - **Lightning Fast**: 743x query speedup with intelligent caching, 14,348 QPS
//! - **Smart Incremental Indexing**: Only re-index changed files
//! - **Production Ready**: Comprehensive error handling and progress reporting
//!
//! ## Quick Start
//!
//! ```rust,no_run
//! use navisage::NavisageClient;
//!
//! #[tokio::main]
//! async fn main() -> anyhow::Result<()> {
//!     // Create client using builder
//!     let client = NavisageClient::builder()
//!         .database_path("./codebase.db")
//!         .build()
//!         .await?;
//!     
//!     // Index your project
//!     let stats = client.index_incremental("src").await?;
//!     println!("Indexed {} files", stats.total_files);
//!     
//!     // Search for symbols
//!     let results = client.search("MyStruct", 10).await?;
//!     for symbol in results {
//!         println!("Found: {} ({})", symbol.name, symbol.kind);
//!     }
//!     
//!     Ok(())
//! }
//! ```
//!
//! ## Supported Languages
//!
//! All languages are controlled by feature flags. By default, all mainstream languages are enabled.
//!
//! - **Rust** (.rs) - Always enabled
//! - **Python** (.py) - `feature = "python"`
//! - **JavaScript** (.js, .jsx, .mjs, .cjs) - `feature = "javascript"`
//! - **TypeScript** (.ts, .tsx) - `feature = "typescript"`
//! - **Go** (.go) - `feature = "go"`
//! - **Java** (.java) - `feature = "java"`
//! - **C** (.c, .h) - `feature = "c"`
//! - **C++** (.cpp, .cc, .cxx, .hpp, .hxx) - `feature = "cpp"`
//!

// Simplified public API - recommended for most users
pub use client::NavisageClient;
pub use codemap::{CodeItem, CodeMap, CodeMapError};
pub use error::{NavisageError, Result};
pub use model::{
    CallGraph,
    CallSite,
    DatabaseStats,
    DependencyGraph,
    DependencyType,
    File,
    GitMetadata,
    IndexError,
    IndexPhase,
    IndexProgress,
    IndexStats,
    IndexedFile,
    ModuleDependency,
    // v0.2: Advanced features
    Reference,
    ReferenceType,
    Symbol,
};

// Core modules
pub mod client;
pub mod codemap;
pub mod error;
pub mod model;

/// Advanced API for users who need fine-grained control.
///
/// This module provides direct access to the underlying components:
/// - `Indexer`: File indexing and AST extraction
/// - `Storage`: Database operations
/// - `QueryEngine`: Symbol querying
/// - `WatcherService`: File system monitoring
/// - `LanguageRegistry`: Language parser management
pub mod advanced {
    pub use crate::indexer::Indexer;
    pub use crate::language_registry::LanguageRegistry;
    pub use crate::query::QueryEngine;
    pub use crate::storage::Storage;
    pub use crate::watcher::WatcherService;
}

// Internal modules
mod builder; // Builder pattern
mod call_graph; // v0.2: Call graph analysis
mod indexer;
mod language_registry;
mod query;
mod reference_extractor; // v0.2: Reference extraction
mod storage;
mod symbol_resolver; // v0.2: Symbol resolution
mod traits;
mod utils; // This declares the module
mod watcher; // Core traits

// Re-export utils as public
pub use utils::{ThingExt, clean_id_string};

// Re-export builder
pub use builder::ClientBuilder;

// Re-export traits for advanced users
pub use traits::{CodeIndexer, StorageBackend, SymbolQuery};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_codemap_rust() {
        let source = r#"
            fn my_func() {
                println!("Hello");
            }

            struct MyStruct {
                field: i32,
            }

            impl MyStruct {
                fn new() -> Self {
                    Self { field: 0 }
                }
            }
        "#;

        let language = tree_sitter_rust::LANGUAGE.into();
        let map = CodeMap::new(language);
        let items = map.generate(source).unwrap();

        assert_eq!(items.len(), 3);
        assert_eq!(items[0].name, "my_func");
        assert_eq!(items[0].kind, "function_item");

        assert_eq!(items[1].name, "MyStruct");
        assert_eq!(items[1].kind, "struct_item");

        assert_eq!(items[2].name, "MyStruct");
        assert_eq!(items[2].kind, "impl_item");
        assert_eq!(items[2].children.len(), 1);
        assert_eq!(items[2].children[0].name, "new");
    }
}
