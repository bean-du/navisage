# Navisage

[![Rust](https://img.shields.io/badge/rust-1.70+-orange.svg)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

**English** | [简体中文](docs/README.zh-CN.md) | [日本語](docs/README.ja-JP.md)

> A blazing-fast, embedded CodeMap indexing and search engine for Rust projects, powered by Tree-sitter and SurrealDB.

## Features

- 🚀 **High Performance** - 2000x+ cache speedup with intelligent caching
- 🔍 **Smart Search** - Case-insensitive, fuzzy symbol search
- 📊 **Rich Metadata** - Extract signatures, documentation, relationships
- 🗂️ **Multi-Language** - Extensible support for various programming languages
- 💾 **Embedded Database** - SurrealDB with RocksDB backend, no external services
- ⚡ **Incremental Updates** - Fast re-indexing of modified files
- 🎯 **Type-Safe** - Full Rust type safety with zero-cost abstractions

## Quick Start

### Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
navisage = "0.1"
```

### Basic Usage

```rust
use navisage::NavisageClient;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Create client
    let client = NavisageClient::builder()
        .database_path("./codebase.db")
        .cache_size(500)
        .build()
        .await?;
    
    // Index your project
    let stats = client.index_incremental("src").await?;
    println!("Indexed {} files", stats.total_files);
    
    // Search for symbols
    let results = client.search("MyStruct", 10).await?;
    for symbol in results {
        println!("Found: {} at line {}", symbol.name, symbol.start_line);
    }
    
    Ok(())
}
```

## Examples

See the `examples/` directory for complete examples:

```bash
# Basic usage demonstration
cargo run --example basic_usage

# Advanced analysis (call graphs, references)
cargo run --example analysis_demo

# File watching and auto-reindexing
cargo run --example watcher_demo
```

## Comprehensive Usage Guide

### 1. Client Initialization

```rust
use navisage::NavisageClient;

let client = NavisageClient::builder()
    .database_path("./my_project.db")  // Required: where to store index
    .cache_size(500)                   // Optional: search result cache size
    .build()
    .await?;
```

### 2. Indexing

```rust
// Full directory indexing
let stats = client.index_directory("./src").await?;
println!("Indexed: {}, Updated: {}, Skipped: {}", 
         stats.indexed, stats.updated, stats.skipped);

// Incremental indexing (only changed files)
let stats = client.index_incremental("./src").await?;
```

### 3. Searching & Querying

```rust
// Search for symbols by name
let results = client.search("MyFunction", 10).await?;

// Find all usages/references of a symbol
let usages = client.find_usages("MyStruct").await?;

// Get symbol context (related symbols, definitions)
let context = client.get_context("symbol:abc123").await?;

// Get symbol definition details
let definition = client.get_definition("symbol:abc123").await?;
```

### 4. Call Graph Analysis

```rust
use navisage::ThingExt;

// Get call graph for a function
let symbols = client.search("my_function", 1).await?;
if let Some(symbol) = symbols.first() {
    if let Some(id) = &symbol.id {
        let id_str = format!("symbol:{}", id.clean_id());
        let graph = client.get_call_graph(&id_str).await?;
        
        println!("Callers: {}", graph.callers.len());
        println!("Callees: {}", graph.callees.len());
    }
}
```

### 5. File Watching (Auto-Reindexing)

```rust
// Start watching a directory for changes
client.start_watching("./src").await?;

// The watcher will automatically reindex changed files
// ...your application runs...

// Stop watching when done
client.stop_watching().await?;
```

### 6. Database Statistics

```rust
let stats = client.get_database_stats().await?;
println!("Total symbols: {}", stats.total_symbols);
println!("Total files: {}", stats.total_files);
println!("Symbols by kind: {:?}", stats.symbols_by_kind);
```

## Architecture

Navisage uses a layered architecture:

```
┌─────────────────────────────────────┐
│      NavisageClient (API)           │
├─────────────────────────────────────┤
│  Indexer  │  Query Engine  │ Cache  │
├─────────────────────────────────────┤
│      Storage (SurrealDB)            │
├─────────────────────────────────────┤
│      Tree-sitter Parsers            │
└─────────────────────────────────────┘
```

**Key Components**:
- **Tree-sitter**: Fast, incremental parsing
- **SurrealDB**: Embedded graph database
- **Builder Pattern**: Flexible configuration
- **Trait-based**: Dependency injection support

For detailed architecture documentation, see [Data Architecture](docs/data_architecture.md).

## API Overview

### Core Methods

```rust
// Indexing
client.index_directory("src").await?;
client.index_incremental("src").await?;
client.update_file("src/main.rs").await?;

// Searching
client.search("function", 10).await?;
client.list_symbols_by_kind("struct_item", 100).await?;

// Analysis
client.get_definition("symbol_id").await?;
client.get_context("symbol_id", 5).await?;
client.get_related("symbol_id").await?;

// Management
client.stats().await?;
client.remove_file("old.rs").await?;
client.vacuum().await?;
```

## Performance

Measured performance on navisage's own codebase (13 files, 139 symbols):

- **Indexing**: ~100ms for full codebase
- **Search (cold)**: 8.3ms
- **Search (cached)**: 4.5µs ⚡
- **Cache speedup**: 2074x

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Acknowledgments

- [Tree-sitter](https://tree-sitter.github.io/) - Incremental parsing framework
- [SurrealDB](https://surrealdb.com/) - Multi-model database
- [Rayon](https://github.com/rayon-rs/rayon) - Data parallelism library
