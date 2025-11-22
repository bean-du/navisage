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

Run the comprehensive showcase:

```bash
cargo run --example showcase
```

This demonstrates all Navisage capabilities including:
- Indexing and incremental updates
- Symbol search and filtering
- Code structure analysis  
- Relationship discovery
- Statistics and metrics
- Performance testing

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
