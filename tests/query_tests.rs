use navisage::indexer::Indexer;
use navisage::storage::Storage;
use navisage::query::QueryEngine;
use std::sync::Arc;
use tempfile::TempDir;
use std::fs;
use surrealdb::sql::Id;

#[tokio::test]
async fn test_query_engine_context() {
    // 1. Setup: Index a file
    let temp_dir = TempDir::new().unwrap();
    let file_path = temp_dir.path().join("query_test.rs");
    let code = r#"
/// Helper function
fn helper() {}

/// Main function
fn main() {
    helper();
}
"#;
    fs::write(&file_path, code).unwrap();

    let db_dir = temp_dir.path().join("db");
    let storage = Arc::new(Storage::new(&db_dir).await.unwrap());
    let indexer = Indexer::new();
    let maps = indexer.index_dir(temp_dir.path()).unwrap();
    
    for map in maps {
        storage.save_map(map).await.unwrap();
    }

    let query_engine = QueryEngine::new(storage.clone());

    // 2. Execute: Search and Get Context
    let results = query_engine.search("main", 1).await.unwrap();
    assert_eq!(results.len(), 1);
    let main_symbol = &results[0];
    
    // Extract the raw  string from the Id enum
    let symbol_id = match &main_symbol.id.as_ref().unwrap().id {
        Id::String(s) => s.clone(),
        _ => panic!("Expected Id::String"),
    };
    let context = query_engine.get_context(&symbol_id, 1).await.unwrap();

    // 3. Assert: Context should contain signature and docstring
    assert!(context.contains("fn main()"), "Context: {}", context);
    assert!(context.contains("/// Main function"), "Context: {}", context);
}

#[tokio::test]
async fn test_query_engine_definition() {
    // Similar setup...
    let temp_dir = TempDir::new().unwrap();
    let file_path = temp_dir.path().join("def_test.rs");
    let code = r#"
struct MyType;
"#;
    fs::write(&file_path, code).unwrap();

    let db_dir = temp_dir.path().join("db");
    let storage = Arc::new(Storage::new(&db_dir).await.unwrap());
    let indexer = Indexer::new();
    let maps = indexer.index_dir(temp_dir.path()).unwrap();
    for map in maps {
        storage.save_map(map).await.unwrap();
    }

    let query_engine = QueryEngine::new(storage.clone());
    
    // Search for MyType
    let results = query_engine.search("MyType", 1).await.unwrap();
    assert!(!results.is_empty(), "No results found for MyType");
    
    let symbol = &results[0];
    
    // Extract the raw string from the Id enum (avoids double-formatting from to_string())
    let symbol_id = match &symbol.id.as_ref().unwrap().id {
        Id::String(s) => s.clone(),
        _ => panic!("Expected Id::String"),
    };

    // Get definition
    let def = query_engine.get_definition(&symbol_id).await.unwrap();
    assert!(def.is_some());
    assert_eq!(def.unwrap().name, "MyType");
}
