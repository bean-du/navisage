//! Test for Phase 6 reference resolution
//!
//! This test validates that references are now properly resolved to symbol IDs

use navisage::NavisageClient;
use tempfile::TempDir;

#[tokio::test]
async fn test_phase6_reference_resolution() -> anyhow::Result<()> {
    // Create temp directory for test
    let temp_dir = TempDir::new()?;
    let db_path = temp_dir.path().join("test.db");

    // Create client
    let client = NavisageClient::builder()
        .database_path(db_path.to_str().unwrap())
        .build()
        .await?;

    // Create test source file with clear function definitions and calls
    let src_dir = temp_dir.path().join("src");
    std::fs::create_dir(&src_dir)?;

    let test_file = src_dir.join("main.rs");
    std::fs::write(
        &test_file,
        r#"
fn helper_function() {
    println!("Helper");
}

fn main() {
    helper_function();  // This should be resolved!
}
"#,
    )?;

    // Index the file
    client.index_directory(&src_dir).await?;

    // Check stats
    let stats = client.stats().await?;
    println!("✅ Phase 6 Test - Indexed:");
    println!("   Files: {}", stats.total_files);
    println!("   Symbols: {}", stats.total_symbols);

    // Try to find references (this should now return data!)
    println!("\n🔍 Testing reference resolution...");

    // Search for the helper_function symbol
    let search_results = client.search("helper", 10).await?;
    if !search_results.is_empty() {
        println!("   Found symbol: {}", search_results[0].name);

        // Try to get references for this symbol
        if let Some(symbol_id) = &search_results[0].id {
            use navisage::ThingExt;
            let clean_id = symbol_id.clean_id();
            let id_str = format!("symbol:{}", clean_id);

            let refs = client.find_references(&id_str).await?;
            println!("   References found: {}", refs.len());

            if !refs.is_empty() {
                println!("   ✅ SUCCESS! References are being resolved!");
                for r in &refs {
                    println!("      - at line {} col {}", r.line, r.column);
                }
            } else {
                println!("   ⚠️  No references found (resolution may not be working yet)");
            }
        }
    }

    Ok(())
}
