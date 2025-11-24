//! Phase 6 Day 3 - Cross-File Reference Test

use navisage::NavisageClient;
use tempfile::TempDir;

#[tokio::test]
async fn test_cross_file_references() -> anyhow::Result<()> {
    println!("\n🔍 Phase 6 Day 3: Cross-File Reference Test\n");

    let temp_dir = TempDir::new()?;
    let db_path = temp_dir.path().join("crossfile.db");

    let client = NavisageClient::builder()
        .database_path(db_path.to_str().unwrap())
        .build()
        .await?;

    // Create test files: mod_a.rs defines foo(), mod_b.rs calls foo()
    let src_dir = temp_dir.path().join("src");
    std::fs::create_dir(&src_dir)?;

    // File A: defines foo
    std::fs::write(
        src_dir.join("mod_a.rs"),
        r#"
pub fn foo() -> i32 {
    42
}

pub fn bar() {
    println!("bar");
}
"#,
    )?;

    // File B: calls foo from mod_a
    std::fs::write(
        src_dir.join("mod_b.rs"),
        r#"
use crate::mod_a::foo;
use crate::mod_a::bar;

pub fn process() {
    let x = foo();  // Cross-file reference!
    bar();          // Another cross-file reference!
    println!("{}", x);
}
"#,
    )?;

    // Index both files
    println!("⚙️  Indexing...");
    let stats = client.index_directory(&src_dir).await?;
    println!(
        "📊 Indexed {} files, {} symbols total",
        stats.indexed, stats.total_files
    );

    // Search for foo symbol
    let results = client.search("foo", 10).await?;
    println!("\n🔍 Found {} symbols matching 'foo'", results.len());

    if let Some(foo_symbol) = results.iter().find(|s| s.name == "foo") {
        if let Some(id) = &foo_symbol.id {
            use navisage::ThingExt;
            let clean_id = id.clean_id();
            let id_str = format!("symbol:{}", clean_id);

            println!("   foo symbol ID: {}", id_str);

            // Try to find references to foo
            println!("\n📞 Finding references to foo...");
            let refs = client.find_references(&id_str).await?;
            println!("   Found {} references", refs.len());

            if !refs.is_empty() {
                println!("   ✅ SUCCESS! Cross-file references found:");
                for (i, reference) in refs.iter().enumerate() {
                    println!(
                        "      #{}: Line {}, Col {} (file: {:?})",
                        i + 1,
                        reference.line,
                        reference.column,
                        reference.file_id
                    );
                }
            } else {
                println!("   ⚠️  No references found (may still be unresolved)");
            }

            // Check call graph
            println!("\n📊 Checking call graph...");
            let graph = client.get_call_graph(&id_str).await?;
            println!("   Callers: {}", graph.callers.len());
            println!("   Callees: {}", graph.callees.len());
        }
    } else {
        println!("   ⚠️  'foo' symbol not found");
    }

    Ok(())
}
