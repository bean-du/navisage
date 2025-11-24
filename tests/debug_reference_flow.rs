//! Debug test for reference data flow
//!
//! This test debugs exactly where references are lost in the data pipeline

use navisage::NavisageClient;
use tempfile::TempDir;

#[tokio::test]
async fn test_reference_data_flow_debug() -> anyhow::Result<()> {
    println!("\n🔍 DEBUG: Reference Data Flow Test\n");

    // Setup
    let temp_dir = TempDir::new()?;
    let db_path = temp_dir.path().join("debug.db");

    let client = NavisageClient::builder()
        .database_path(db_path.to_str().unwrap())
        .build()
        .await?;

    // Create simple test file
    let src_dir = temp_dir.path().join("src");
    std::fs::create_dir(&src_dir)?;

    std::fs::write(
        src_dir.join("test.rs"),
        r#"
fn foo() {
    println!("foo");
}

fn bar() {
    foo();  // This is a reference!
}
"#,
    )?;

    println!("📁 Created test file");

    // Index
    println!("⚙️  Indexing...");
    client.index_directory(&src_dir).await?;

    // Check what was indexed
    let stats = client.stats().await?;
    println!("📊 Stats after indexing:");
    println!("   Files: {}", stats.total_files);
    println!("   Symbols: {}", stats.total_symbols);

    // Search for symbols
    println!("\n🔍 Searching for symbols...");
    let results = client.search("foo", 10).await?;
    println!("   Found {} symbols matching 'foo'", results.len());

    if !results.is_empty() {
        println!("   Symbol details:");
        for s in &results {
            println!("     - {} (kind: {})", s.name, s.kind);
            if let Some(id) = &s.id {
                println!("       ID: {:?}", id);

                // Try to find references
                use navisage::ThingExt;
                let clean_id = id.clean_id();
                let id_str = format!("symbol:{}", clean_id);

                println!("\n   🔎 Querying references for {}...", id_str);
                let refs = client.find_references(&id_str).await?;
                println!("   ❓ References found: {}", refs.len());

                if refs.is_empty() {
                    println!("   ⚠️  NO REFERENCES FOUND!");
                    println!("   This means:");
                    println!("     1. References not extracted, OR");
                    println!("     2. References not resolved, OR");
                    println!("     3. References not saved to DB, OR");
                    println!("     4. Query is broken");
                } else {
                    println!("   ✅ SUCCESS! References found:");
                    for r in &refs {
                        println!("      - Line {}, Col {}", r.line, r.column);
                    }
                }
            }
        }
    }

    Ok(())
}
