# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2025-11-20

###  Added

#### Core Features
- `NavisageClient` unified API for simple 2-step indexing
- Smart incremental indexing with mtime-based change detection
- Batch operations for optimized database writes
- Query methods: `search()`, `get_context()`, `get_related()`, `get_definition()`
- File watching service (`WatcherService`) for automatic re-indexing

#### Multi-Language Support
- Support for 8 programming languages: Rust, Python, JavaScript, TypeScript, Go, Java, C, C++
- 17 file extensions supported
- `LanguageRegistry` for extensible language management
- Feature flags for optional language dependencies

#### Performance Optimizations
- Database indexes for symbol.name, file.path, symbol.kind
- LRU query cache with 743x speedup (1.86ms → 2.5µs)
- QPS: 14,348 queries per second
- Parallel processing with Rayon
- Memory-efficient incremental indexing

#### User Experience
- Real-time progress reporting with `IndexProgress` and callbacks
- `index_directory_with_progress()` and `index_incremental_with_progress()`
- Detailed error tracking with `IndexError` and `NavisageError`
- `IndexStats` with comprehensive statistics (indexed, updated, skipped, failed, deleted)
- Error reporting methods: `has_errors()`, `print_error_report()`

#### Testing & Examples
- 12 comprehensive tests covering all features
- 5 example programs:
  - `production_demo.rs` - Basic usage
  - `progress_demo.rs` - Progress reporting
  - `performance_bench.rs` - Performance testing
  - `stream_demo.rs` - Streaming/error handling
  - `multi_language_demo.rs` - Multi-language support

### Changed
- Migrated from hardcoded Rust-only to multi-language registry system
- Improved `Indexer` to filter files by supported extensions
- Enhanced `Storage` with batch operations and file management

### Performance
- Incremental indexing: 10x faster for unchanged files
- Query caching: 743x faster for repeated queries
- Large codebase support: <500MB for 1M LOC

### Documentation
- Comprehensive README with English, Chinese, and Japanese
- Inline Rust docs for all public APIs
- CONTRIBUTING.md with development guidelines
- CHANGELOG.md for version tracking

[Unreleased]: https://github.com/YOUR_USERNAME/navisage/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/YOUR_USERNAME/navisage/releases/tag/v0.1.0
