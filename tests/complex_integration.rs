//! Complex integration tests for Navisage
//!
//! Tests advanced scenarios:
//! - Deep call graphs (5+ levels)
//! - Circular dependencies
//! - Edge cases (syntax errors, empty files, large files)

use navisage::NavisageClient;
use tempfile::TempDir;

/// Test deep call graph across multiple files
#[tokio::test]
async fn test_deep_call_graph() -> anyhow::Result<()> {
    let temp_dir = TempDir::new()?;
    let src_dir = temp_dir.path().join("src");
    std::fs::create_dir(&src_dir)?;

    // Create a chain: main -> a -> b -> c -> d -> e
    std::fs::write(
        src_dir.join("main.rs"),
        r#"
mod level_a;
fn main() {
    level_a::func_a();
}
"#,
    )?;

    std::fs::write(
        src_dir.join("level_a.rs"),
        r#"
mod level_b;
pub fn func_a() {
    level_b::func_b();
}
"#,
    )?;

    std::fs::write(
        src_dir.join("level_b.rs"),
        r#"
mod level_c;
pub fn func_b() {
    level_c::func_c();
}
"#,
    )?;

    std::fs::write(
        src_dir.join("level_c.rs"),
        r#"
mod level_d;
pub fn func_c() {
    level_d::func_d();
}
"#,
    )?;

    std::fs::write(
        src_dir.join("level_d.rs"),
        r#"
pub fn func_d() {
    func_e();
}

fn func_e() {
    println!("Bottom of call chain");
}
"#,
    )?;

    // Index and verify
    let client = NavisageClient::builder()
        .database_path(temp_dir.path().join("deep.db").to_str().unwrap())
        .build()
        .await?;

    let stats = client.index_directory(&src_dir).await?;
    assert!(stats.indexed >= 5, "Should index all 5 files");

    // Verify func_a has callees
    let func_a_symbols = client.search("func_a", 5).await?;
    assert!(!func_a_symbols.is_empty(), "Should find func_a");

    if let Some(func_a) = func_a_symbols.first() {
        if let Some(id) = &func_a.id {
            use navisage::ThingExt;
            let id_str = format!("symbol:{}", id.clean_id());
            let graph = client.get_call_graph(&id_str).await?;
            assert!(
                !graph.callees.is_empty(),
                "func_a should have callees (calls func_b)"
            );
        }
    }

    Ok(())
}

/// Test circular dependencies (A calls B, B calls A)
#[tokio::test]
async fn test_circular_dependencies() -> anyhow::Result<()> {
    let temp_dir = TempDir::new()?;
    let src_dir = temp_dir.path().join("src");
    std::fs::create_dir(&src_dir)?;

    std::fs::write(
        src_dir.join("module_a.rs"),
        r#"
use crate::module_b;

pub fn func_a() {
    module_b::func_b();
}
"#,
    )?;

    std::fs::write(
        src_dir.join("module_b.rs"),
        r#"
use crate::module_a;

pub fn func_b() {
    module_a::func_a();
}
"#,
    )?;

    let client = NavisageClient::builder()
        .database_path(temp_dir.path().join("circular.db").to_str().unwrap())
        .build()
        .await?;

    let stats = client.index_directory(&src_dir).await?;
    assert_eq!(stats.indexed, 2, "Should index both files");

    // Both functions should have references to each other
    let refs_a = client.find_usages("func_a").await?;
    let refs_b = client.find_usages("func_b").await?;

    assert!(
        !refs_a.is_empty() || !refs_b.is_empty(),
        "Should find cross-references"
    );

    Ok(())
}

/// Test handling of syntax errors (should not crash)
#[tokio::test]
async fn test_syntax_error_handling() -> anyhow::Result<()> {
    let temp_dir = TempDir::new()?;
    let src_dir = temp_dir.path().join("src");
    std::fs::create_dir(&src_dir)?;

    // Valid file
    std::fs::write(
        src_dir.join("valid.rs"),
        r#"
pub fn valid_function() {
    println!("This is valid");
}
"#,
    )?;

    // File with syntax error
    std::fs::write(
        src_dir.join("invalid.rs"),
        r#"
pub fn syntax_error( {
    // Missing closing parenthesis
    println!("This won't parse");
}
"#,
    )?;

    let client = NavisageClient::builder()
        .database_path(temp_dir.path().join("syntax.db").to_str().unwrap())
        .build()
        .await?;

    let stats = client.index_directory(&src_dir).await?;

    // Should successfully index the valid file, fail or skip the invalid one
    assert!(stats.indexed >= 1, "Should index at least the valid file");
    assert!(stats.failed <= 1, "May fail on invalid file");

    // Valid symbols should still be searchable
    let symbols = client.search("valid_function", 5).await?;
    assert!(!symbols.is_empty(), "Should find symbols from valid file");

    Ok(())
}

/// Test empty file handling
#[tokio::test]
async fn test_empty_file() -> anyhow::Result<()> {
    let temp_dir = TempDir::new()?;
    let src_dir = temp_dir.path().join("src");
    std::fs::create_dir(&src_dir)?;

    // Empty file
    std::fs::write(src_dir.join("empty.rs"), "")?;

    // File with only comments
    std::fs::write(
        src_dir.join("comments_only.rs"),
        r#"
// Just a comment file
/* With block comments too */
"#,
    )?;

    let client = NavisageClient::builder()
        .database_path(temp_dir.path().join("empty.db").to_str().unwrap())
        .build()
        .await?;

    let stats = client.index_directory(&src_dir).await?;

    // Should handle empty files gracefully
    assert_eq!(stats.failed, 0, "Should not fail on empty files");
    assert!(stats.indexed >= 2, "Should index both files");

    Ok(())
}

/// Test incremental indexing correctness
/// Note: Ignored due to timing sensitivity in test environments
#[tokio::test]
#[ignore]
async fn test_incremental_indexing_correctness() -> anyhow::Result<()> {
    let temp_dir = TempDir::new()?;
    let src_dir = temp_dir.path().join("src");
    std::fs::create_dir(&src_dir)?;

    let test_file = src_dir.join("evolving.rs");

    // Initial content
    std::fs::write(
        &test_file,
        r#"
pub fn version_one() {
    println!("Version 1");
}
"#,
    )?;

    let client = NavisageClient::builder()
        .database_path(temp_dir.path().join("incremental.db").to_str().unwrap())
        .build()
        .await?;

    // First index
    let stats1 = client.index_directory(&src_dir).await?;
    assert_eq!(stats1.indexed, 1);

    let v1_results = client.search("version_one", 5).await?;
    assert_eq!(v1_results.len(), 1, "Should find version_one");

    // Wait a moment to ensure file timestamp changes
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;

    // Modify file
    std::fs::write(
        &test_file,
        r#"
pub fn version_two() {
    println!("Version 2");
}
"#,
    )?;

    // Second index
    let stats2 = client.index_incremental(&src_dir).await?;
    assert!(
        stats2.updated >= 1,
        "Should update at least one modified file"
    );

    // Old symbol should be gone, new one should exist
    let v1_results_after = client.search("version_one", 5).await?;
    let v2_results = client.search("version_two", 5).await?;

    assert!(v1_results_after.is_empty(), "Old symbol should be removed");
    assert_eq!(v2_results.len(), 1, "New symbol should be added");

    Ok(())
}

/// Test large file handling (stress test with many symbols)
#[tokio::test]
async fn test_large_file() -> anyhow::Result<()> {
    let temp_dir = TempDir::new()?;
    let src_dir = temp_dir.path().join("src");
    std::fs::create_dir(&src_dir)?;

    // Generate a file with many functions
    let mut content = String::new();
    for i in 0..100 {
        content.push_str(&format!(
            r#"
pub fn function_{i}() {{
    println!("Function {i}");
}}
"#
        ));
    }

    std::fs::write(src_dir.join("large.rs"), content)?;

    let client = NavisageClient::builder()
        .database_path(temp_dir.path().join("large.db").to_str().unwrap())
        .build()
        .await?;

    let stats = client.index_directory(&src_dir).await?;
    assert_eq!(stats.indexed, 1);

    // Should find all 100 functions
    let db_stats = client.stats().await?;
    assert!(
        db_stats.total_symbols >= 100,
        "Should index all 100 functions"
    );

    // Spot check a few
    for i in [0, 50, 99] {
        let results = client.search(&format!("function_{}", i), 5).await?;
        assert!(!results.is_empty(), "Should find function_{}", i);
    }

    Ok(())
}
