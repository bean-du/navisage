use navisage::indexer::Indexer;
use navisage::storage::Storage;
use navisage::watcher::WatcherService;
use navisage::query::QueryEngine;
use std::sync::Arc;
use std::fs;
use tempfile::TempDir;
use tokio::time::{sleep, Duration};

#[tokio::test]
async fn test_watcher_service_reindexing() {
    println!("\n=== Testing WatcherService Re-indexing ===\n");
    
    // Setup temp directory with database
    let temp_dir = TempDir::new().unwrap();
    let db_dir = temp_dir.path().join("db");
    let src_dir = temp_dir.path().join("src");
    fs::create_dir_all(&src_dir).unwrap();
    
    let storage = Arc::new(Storage::new(&db_dir).await.unwrap());
    let indexer = Arc::new(Indexer::new());
    let query_engine = QueryEngine::new(storage.clone());
    
    // Create initial file
    let test_file = src_dir.join("test.rs");
    fs::write(&test_file, "pub struct OldStruct {}").unwrap();
    
    println!("Created initial test file with OldStruct");
    
    // Index initially
    let maps = indexer.index_dir(&src_dir).unwrap();
    for map in maps {
        storage.save_map(map).await.unwrap();
    }
    
    // Verify initial state
    let results = query_engine.search("OldStruct", 10).await.unwrap();
    assert_eq!(results.len(), 1, "Should find OldStruct initially");
    println!("✓ Initial indexing verified: found OldStruct");
    
    // Start watcher in background
    let watcher = WatcherService::new(indexer.clone(), storage.clone());
    let src_dir_clone = src_dir.clone();
    
    tokio::spawn(async move {
        let _ = watcher.watch(&src_dir_clone).await;
    });
    
    // Wait for watcher to start
    sleep(Duration::from_millis(200)).await;
    println!("Watcher started");
    
    // Modify file
    fs::write(&test_file, "pub struct NewStruct {}").unwrap();
    println!("Modified file: replaced OldStruct with NewStruct");
    
    // Wait for re-indexing (watcher needs time to detect and process)
    sleep(Duration::from_millis(800)).await;
    
    // Verify new symbol exists
    let new_results = query_engine.search("NewStruct", 10).await.unwrap();
    assert!(!new_results.is_empty(), "Should find NewStruct after file modification");
    println!("✓ Re-indexing verified: found NewStruct");
    
    println!("\n✅ WatcherService test passed!");
}

#[tokio::test]
async fn test_watcher_service_new_file() {
    println!("\n=== Testing WatcherService New File Detection ===\n");
    
    // Setup
    let temp_dir = TempDir::new().unwrap();
    let db_dir = temp_dir.path().join("db");
    let src_dir = temp_dir.path().join("src");
    fs::create_dir_all(&src_dir).unwrap();
    
    let storage = Arc::new(Storage::new(&db_dir).await.unwrap());
    let indexer = Arc::new(Indexer::new());
    let query_engine = QueryEngine::new(storage.clone());
    
    // Start with empty directory (no initial files)
    println!("Starting with empty directory");
    
    // Start watcher
    let watcher = WatcherService::new(indexer.clone(), storage.clone());
    let src_dir_clone = src_dir.clone();
    
    tokio::spawn(async move {
        let _ = watcher.watch(&src_dir_clone).await;
    });
    
    sleep(Duration::from_millis(200)).await;
    println!("Watcher started");
    
    // Create new file
    let new_file = src_dir.join("new_module.rs");
    fs::write(&new_file, "pub fn hello_world() {}").unwrap();
    println!("Created new file with hello_world function");
    
    // Wait for indexing
    sleep(Duration::from_millis(800)).await;
    
    // Verify the new file was indexed
    let results = query_engine.search("hello_world", 10).await.unwrap();
    assert!(!results.is_empty(), "Should find hello_world function from new file");
    println!("✓ New file indexing verified: found hello_world");
    
    println!("\n✅ New file detection test passed!");
}
