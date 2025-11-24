//! Phase 6 Day 2 - Call Graph Test

use navisage::NavisageClient;
use tempfile::TempDir;

#[tokio::test]
async fn test_call_graph_extraction() -> anyhow::Result<()> {
    println!("\n🔍 Phase 6 Day 2: Call Graph Test\n");

    let temp_dir = TempDir::new()?;
    let db_path = temp_dir.path().join("callgraph.db");

    let client = NavisageClient::builder()
        .database_path(db_path.to_str().unwrap())
        .build()
        .await?;

    // Create test file with clear call chain
    let src_dir = temp_dir.path().join("src");
    std::fs::create_dir(&src_dir)?;

    std::fs::write(
        src_dir.join("main.rs"),
        r#"
fn helper() {
    println!("helper");
}

fn process() {
    helper();  // Call from process to helper
}

fn main() {
    process(); // Call from main to process helper();  // Call from main to helper
}
"#,
    )?;

    // Index
    println!("⚙️  Indexing...");
    client.index_directory(&src_dir).await?;

    let stats = client.stats().await?;
    println!("📊 Indexed {} symbols", stats.total_symbols);

    // Search for symbols
    let results = client.search("helper", 10).await?;
    println!("\n🔍 Found symbol: {:?}", results.first().map(|s| &s.name));

    if let Some(symbol) = results.first() {
        if let Some(id) = &symbol.id {
            use navisage::ThingExt;
            let clean_id = id.clean_id();
            let id_str = format!("symbol:{}", clean_id);

            //Try get_call_graph
            println!("\n📞 Testing get_call_graph()...");
            let graph = client.get_call_graph(&id_str).await?;
            println!("   Callers: {}", graph.callers.len());
            println!("   Callees: {}", graph.callees.len());

            if !graph.callers.is_empty() || !graph.callees.is_empty() {
                println!("   ✅ SUCCESS! Call graph has data!");
            } else {
                println!("   ⚠️  Call graph is empty");
            }
        }
    }

    Ok(())
}
