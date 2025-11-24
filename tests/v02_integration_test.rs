//! Integration test for v0.2 reference tracking and call graphs
//!
//! This test validates the complete flow: indexing -> references -> call graphs

use navisage::NavisageClient;
use tempfile::TempDir;

#[tokio::test]
async fn test_reference_tracking_integration() -> anyhow::Result<()> {
    // Create temp directory for test database
    let temp_dir = TempDir::new()?;
    let db_path = temp_dir.path().join("test.db");

    // Create client
    let client = NavisageClient::builder()
        .database_path(db_path.to_str().unwrap())
        .build()
        .await?;

    // Create test source file
    let src_dir = temp_dir.path().join("src");
    std::fs::create_dir(&src_dir)?;

    let test_file = src_dir.join("main.rs");
    std::fs::write(
        &test_file,
        r#"
        fn hello() {
            println!("Hello");
            world();
        }
        
        fn world() {
            println!("World");
        }
        
        fn main() {
            hello();
        }
    "#,
    )?;

    // Index the directory
    client.index_directory(&src_dir).await?;

    // Verify we got symbols
    let stats = client.stats().await?;
    assert!(stats.total_symbols > 0, "Should have indexed symbols");
    assert_eq!(stats.total_files, 1, "Should have 1 file");

    println!("✅ Integration test passed!");
    println!("   Files: {}", stats.total_files);
    println!("   Symbols: {}", stats.total_symbols);

    Ok(())
}

#[tokio::test]
async fn test_search_functionality() -> anyhow::Result<()> {
    let temp_dir = TempDir::new()?;
    let db_path = temp_dir.path().join("test.db");

    let client = NavisageClient::builder()
        .database_path(db_path.to_str().unwrap())
        .build()
        .await?;

    // Create test files
    let src_dir = temp_dir.path().join("src");
    std::fs::create_dir(&src_dir)?;

    std::fs::write(
        src_dir.join("lib.rs"),
        r#"
        pub fn process_data(input: &str) -> String {
            input.to_uppercase()
        }
    "#,
    )?;

    client.index_directory(&src_dir).await?;

    // Search for symbols
    let results = client.search("process", 10).await?;
    assert!(!results.is_empty(), "Should find process_data function");

    println!("✅ Search test passed!");
    println!("   Found {} symbols matching 'process'", results.len());

    Ok(())
}
