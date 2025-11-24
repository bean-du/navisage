/// End-to-end integration test: Index the entire navisage project and query it
use navisage::advanced::{Indexer, QueryEngine, Storage};
use std::path::Path;
use std::sync::Arc;
use surrealdb::sql::Id;
use tempfile::TempDir;

#[tokio::test]
async fn test_index_entire_navisage_project() {
    println!("\n=== Indexing Entire Navisage Project ===\n");

    // 1. Setup: Index the actual navisage src directory
    let src_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    println!("Indexing directory: {:?}", src_dir);

    let temp_dir = TempDir::new().unwrap();
    let db_dir = temp_dir.path().join("db");
    let storage = Arc::new(Storage::new(&db_dir).await.unwrap());

    let indexer = Indexer::new();
    let maps = indexer
        .index_dir(&src_dir)
        .expect("Failed to index src directory");

    println!("Found {} files to index", maps.len());

    // Save all maps to storage
    for map in &maps {
        println!("  - Indexing: {}", map.file.path);
        storage.save_map(map.clone()).await.unwrap();
    }

    // 2. Verify: Check that all major modules are indexed
    let query_engine = QueryEngine::new(storage.clone());

    println!("\n=== Verifying Core Modules ===\n");

    // Should find Indexer struct
    let indexer_results = query_engine.search("Indexer", 10).await.unwrap();
    println!("Found 'Indexer': {} results", indexer_results.len());
    assert!(!indexer_results.is_empty(), "Should find Indexer struct");
    let indexer_symbol = indexer_results
        .iter()
        .find(|s| s.name == "Indexer" && s.kind == "struct_item");
    assert!(indexer_symbol.is_some(), "Should find Indexer as struct");

    // Should find Storage struct
    let storage_results = query_engine.search("Storage", 10).await.unwrap();
    println!("Found 'Storage': {} results", storage_results.len());
    assert!(!storage_results.is_empty(), "Should find Storage struct");

    // Should find QueryEngine struct
    let query_results = query_engine.search("QueryEngine", 10).await.unwrap();
    println!("Found 'QueryEngine': {} results", query_results.len());
    assert!(!query_results.is_empty(), "Should find QueryEngine struct");

    // Should find WatcherService struct
    let watcher_results = query_engine.search("WatcherService", 10).await.unwrap();
    println!("Found 'WatcherService': {} results", watcher_results.len());
    assert!(
        !watcher_results.is_empty(),
        "Should find WatcherService struct"
    );

    // Should find CodeMap struct
    let codemap_results = query_engine.search("CodeMap", 10).await.unwrap();
    println!("Found 'CodeMap': {} results", codemap_results.len());
    assert!(!codemap_results.is_empty(), "Should find CodeMap struct");

    // Should find model structs
    let symbol_results = query_engine.search("Symbol", 10).await.unwrap();
    println!("Found 'Symbol': {} results", symbol_results.len());
    assert!(!symbol_results.is_empty(), "Should find Symbol struct");

    let file_results = query_engine.search("File", 10).await.unwrap();
    println!("Found 'File': {} results", file_results.len());
    assert!(!file_results.is_empty(), "Should find File struct");

    println!("\n=== Testing Method Queries ===\n");

    // Should find key methods
    let index_dir_results = query_engine.search("index_dir", 10).await.unwrap();
    println!("Found 'index_dir': {} results", index_dir_results.len());
    assert!(
        !index_dir_results.is_empty(),
        "Should find index_dir method"
    );

    let save_map_results = query_engine.search("save_map", 10).await.unwrap();
    println!("Found 'save_map': {} results", save_map_results.len());
    assert!(!save_map_results.is_empty(), "Should find save_map method");

    let get_context_results = query_engine.search("get_context", 10).await.unwrap();
    println!("Found 'get_context': {} results", get_context_results.len());
    assert!(
        !get_context_results.is_empty(),
        "Should find get_context method"
    );

    println!("\n=== Testing Context Retrieval ===\n");

    // Get context for a specific symbol (Indexer struct)
    if let Some(indexer_sym) = indexer_symbol {
        let id_str = match &indexer_sym.id.as_ref().unwrap().id {
            Id::String(s) => s.clone(),
            _ => panic!("Expected Id::String"),
        };

        let context = query_engine.get_context(&id_str, 1).await.unwrap();
        println!("\nContext for 'Indexer' struct:");
        println!("{}", context);

        // Context should include the struct signature
        assert!(
            context.contains("struct Indexer") || context.contains("pub struct Indexer"),
            "Context should contain struct signature"
        );
    }

    println!("\n=== Summary ===\n");
    println!("Total files indexed: {}", maps.len());

    let total_symbols: usize = maps.iter().map(|m| m.symbols.len()).sum();
    println!("Total symbols extracted: {}", total_symbols);

    // Verify we have a reasonable number of symbols
    assert!(
        total_symbols > 20,
        "Should have extracted many symbols from the codebase"
    );

    println!(
        "\n✅ Integration test passed: Successfully indexed and queried entire navisage project!"
    );
}

#[tokio::test]
async fn test_cross_file_symbol_search() {
    println!("\n=== Testing Cross-File Symbol Search ===\n");

    let src_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let temp_dir = TempDir::new().unwrap();
    let db_dir = temp_dir.path().join("db");
    let storage = Arc::new(Storage::new(&db_dir).await.unwrap());

    let indexer = Indexer::new();
    let maps = indexer.index_dir(&src_dir).unwrap();

    for map in maps {
        storage.save_map(map).await.unwrap();
    }

    let query_engine = QueryEngine::new(storage.clone());

    // Search for common function name that might appear in multiple files
    let new_results = query_engine.search("new", 20).await.unwrap();
    println!("Found 'new' constructor in {} places", new_results.len());

    // Show where 'new' appears across the codebase
    for (i, symbol) in new_results.iter().take(5).enumerate() {
        println!("  {}. {} in {:?}", i + 1, symbol.name, symbol.file_id);
        if let Some(sig) = &symbol.signature {
            println!("     Signature: {}", sig.lines().next().unwrap_or(""));
        }
    }

    assert!(
        new_results.len() >= 3,
        "Should find 'new' constructors in multiple structs"
    );

    println!("\n✅ Cross-file search test passed!");
}

#[tokio::test]
async fn test_get_related_symbols() {
    println!("\n=== Testing get_related for Graph Queries ===\n");

    let src_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let temp_dir = TempDir::new().unwrap();
    let db_dir = temp_dir.path().join("db");
    let storage = Arc::new(Storage::new(&db_dir).await.unwrap());

    let indexer = Indexer::new();
    let maps = indexer.index_dir(&src_dir).unwrap();

    for map in maps {
        storage.save_map(map).await.unwrap();
    }

    let query_engine = QueryEngine::new(storage.clone());

    // Find impl block with methods (parent with children)
    // In Rust, methods are children of impl_item, not struct_item
    let all_results = query_engine.search("Storage", 20).await.unwrap();
    println!("Found {} symbols named 'Storage'", all_results.len());

    // Look for an impl_item (impl blocks contain methods as children)
    let impl_block = all_results
        .iter()
        .find(|s| s.kind == "impl_item")
        .expect("Should find Storage impl block");

    println!("Found Storage impl block, querying related symbols...");

    // Get related symbols
    let id_str = match &impl_block.id.as_ref().unwrap().id {
        Id::String(s) => s.clone(),
        _ => panic!("Expected Id::String"),
    };

    let related = query_engine.get_related(&id_str).await.unwrap();
    println!("Found {} related symbols (child methods)", related.len());

    // The impl block should have child methods (new, save_map, etc.)
    assert!(
        !related.is_empty(),
        "Storage impl block should have related symbols (children methods)"
    );

    // Verify we have child symbols (methods)
    let has_methods = related.iter().any(|s| s.kind == "function_item");
    assert!(has_methods, "Related symbols should include child methods");

    println!(
        "✓ Verified Storage impl block has {} child method(s)",
        related.iter().filter(|s| s.kind == "function_item").count()
    );

    // Now test from child's perspective - find a method and get its siblings
    if let Some(method) = related.iter().find(|s| s.kind == "function_item") {
        println!("\nTesting from method '{}' perspective...", method.name);

        let method_id = match &method.id.as_ref().unwrap().id {
            Id::String(s) => s.clone(),
            _ => panic!("Expected Id::String"),
        };

        let method_related = query_engine.get_related(&method_id).await.unwrap();
        println!(
            "Found {} related symbols for method '{}'",
            method_related.len(),
            method.name
        );

        // Should include parent (impl block) and siblings (other methods)
        let has_parent = method_related.iter().any(|s| s.kind == "impl_item");
        assert!(
            has_parent,
            "Method's related symbols should include parent impl block"
        );
        println!("✓ Method correctly links to parent impl block");

        // Should have sibling methods
        let sibling_count = method_related
            .iter()
            .filter(|s| s.kind == "function_item" && s.name != method.name)
            .count();
        if sibling_count > 0 {
            println!("✓ Method has {} sibling method(s)", sibling_count);
        }
    }

    println!("\n✅ get_related graph query test passed!");
}
