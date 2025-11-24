//! Simplified performance example (not a full benchmark)
//!
//! Run with: cargo run --example performance_demo --release
//!
//! For actual benchmarks, see benches/ (requires nightly features)

use navisage::NavisageClient;
use std::time::Instant;
use tempfile::TempDir;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("📊 Navisage Performance Demo\n");

    // Setup test environment
    let temp_dir = TempDir::new()?;
    let src_dir = temp_dir.path().join("src");
    std::fs::create_dir(&src_dir)?;

    // Create test files
    println!("Creating test files...");
    for i in 0..50 {
        let content = format!(
            r#"
pub fn function_{i}() {{
    println!("Function {i}");
}}

pub struct Struct{i} {{
    field: i32,
}}
"#
        );
        std::fs::write(src_dir.join(format!("file_{}.rs", i)), content)?;
    }

    // Initialize client
    let client = NavisageClient::builder()
        .database_path(temp_dir.path().join("perf.db").to_str().unwrap())
        .build()
        .await?;

    // Benchmark indexing
    println!("\n━━━ Indexing Performance ━━━");
    let start = Instant::now();
    let stats = client.index_directory(&src_dir).await?;
    let duration = start.elapsed();

    println!("✓ Indexed {} files in {:?}", stats.indexed, duration);
    println!("  Average: {:?} per file", duration / stats.indexed as u32);

    // Benchmark search
    println!("\n━━━ Search Performance ━━━");
    let start = Instant::now();
    let results = client.search("function_25", 10).await?;
    let search_time = start.elapsed();

    println!("✓ Found {} results in {:?}", results.len(), search_time);

    // Benchmark call graph
    if let Some(symbol) = results.first() {
        if let Some(id) = &symbol.id {
            use navisage::ThingExt;
            let id_str = format!("symbol:{}", id.clean_id());

            println!("\n━━━ Call Graph Performance ━━━");
            let start = Instant::now();
            let graph = client.get_call_graph(&id_str).await?;
            let cg_time = start.elapsed();

            println!("✓ Retrieved call graph in {:?}", cg_time);
            println!(
                "  Callers: {}, Callees: {}",
                graph.callers.len(),
                graph.callees.len()
            );
        }
    }

    println!("\n✅ Performance demo complete!");

    Ok(())
}
