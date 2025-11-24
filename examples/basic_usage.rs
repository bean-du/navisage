//! Basic usage example for Navisage
//!
//! This example demonstrates the core functionality:
//! - Initializing a client
//! - Indexing a directory
//! - Searching for symbols
//! - Getting symbol context

use navisage::NavisageClient;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("🚀 Navisage Basic Usage Example\n");

    // 1. Initialize the client
    println!("1️⃣  Initializing Navisage client...");
    let client = NavisageClient::builder()
        .database_path("./navisage_demo.db")
        .build()
        .await?;
    println!("   ✓ Client initialized\n");

    // 2. Index a directory (use current project as example)
    println!("2️⃣  Indexing directory...");
    let stats = client.index_directory("./src").await?;
    println!("   ✓ Indexed {} files", stats.indexed);
    println!("   ✓ Skipped {} files", stats.skipped);
    println!("   ✓ Duration: {:?}\n", stats.duration);

    // 3. Search for symbols
    println!("3️⃣  Searching for symbols...");
    let results = client.search("NavisageClient", 10).await?;
    println!(
        "   Found {} symbols matching 'NavisageClient':",
        results.len()
    );
    for (i, symbol) in results.iter().enumerate().take(3) {
        println!(
            "   {}. {} ({}) at line {}",
            i + 1,
            symbol.name,
            symbol.kind,
            symbol.start_line
        );
    }
    println!();

    // 4. Get context for a symbol
    if let Some(first_symbol) = results.first() {
        if let Some(id) = &first_symbol.id {
            println!("4️⃣  Getting context for '{}'...", first_symbol.name);
            use navisage::ThingExt;
            let clean_id = id.clean_id();
            let id_str = format!("symbol:{}", clean_id);

            let context = client.get_context(&id_str, 5).await?;
            println!("   ✓ Context: {}...", &context[..context.len().min(100)]);
            println!();
        }
    }

    // 5. Find usages
    println!("5️⃣  Finding usages of 'NavisageClient'...");
    let usages = client.find_usages("NavisageClient").await?;
    println!("   Found {} references", usages.len());
    println!();

    // 6. Get call graph (if any functions found)
    let func_results = client.search("index_directory", 5).await?;
    if let Some(func) = func_results.first() {
        if let Some(id) = &func.id {
            println!("6️⃣  Analyzing call graph for '{}'...", func.name);
            use navisage::ThingExt;
            let clean_id = id.clean_id();
            let id_str = format!("symbol:{}", clean_id);

            let graph = client.get_call_graph(&id_str).await?;
            println!("   ✓ {} callers", graph.callers.len());
            println!("   ✓ {} callees", graph.callees.len());
            println!();
        }
    }

    println!("✅ Example completed successfully!");
    println!("   Database saved at: ./navisage_demo.db");
    println!("   You can delete it with: rm -rf navisage_demo.db");

    Ok(())
}
