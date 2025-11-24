//! Advanced analysis example for Navisage
//!
//! This example demonstrates:
//! - Cross-file reference tracking
//! - Call graph generation and analysis
//! - Finding all callers/callees of a function

use navisage::{NavisageClient, ThingExt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("📊 Navisage Advanced Analysis Example\n");

    // Initialize client
    println!("Initializing client...");
    let client = NavisageClient::builder()
        .database_path("./navisage_analysis.db")
        .build()
        .await?;

    // Index the project
    println!("Indexing project...");
    let stats = client.index_directory("./src").await?;
    println!(
        "✓ Indexed {} files in {:?}\n",
        stats.indexed, stats.duration
    );

    // === PART 1: Cross-File References ===
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("📍 PART 1: Cross-File Reference Tracking");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");

    // Find a commonly used type
    let symbols = client.search("Storage", 10).await?;
    if let Some(symbol) = symbols.first() {
        println!("Analyzing references to '{}'...", symbol.name);

        let usages = client.find_usages(&symbol.name).await?;
        println!("✓ Found {} references across the codebase", usages.len());

        // Group by file
        use std::collections::HashMap;
        let mut by_file: HashMap<String, usize> = HashMap::new();
        for usage in &usages {
            let count = by_file.entry(format!("{:?}", usage.file_id)).or_insert(0);
            *count += 1;
        }

        println!("  References distribution:");
        for (file, count) in by_file.iter().take(5) {
            println!("    • {} references in {}", count, file);
        }
        println!();
    }

    // === PART 2: Call Graph Analysis ===
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("📞 PART 2: Call Graph Analysis");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");

    // Find a function to analyze
    let functions = client.search("index_directory", 10).await?;
    if let Some(func) = functions.first() {
        if let Some(id) = &func.id {
            println!("Analyzing call graph for '{}'...", func.name);
            let clean_id = id.clean_id();
            let id_str = format!("symbol:{}", clean_id);

            let graph = client.get_call_graph(&id_str).await?;

            println!("\n📤 Functions calling '{}':", func.name);
            if graph.callers.is_empty() {
                println!("  (no callers found)");
            } else {
                for caller in graph.callers.iter().take(5) {
                    println!("  • Caller at line {}", caller.line);
                }
            }

            println!("\n📥 Functions called by '{}':", func.name);
            if graph.callees.is_empty() {
                println!("  (no callees found)");
            } else {
                for callee in graph.callees.iter().take(5) {
                    println!("  • Callee at line {}", callee.line);
                }
            }
            println!();
        }
    }

    // === PART 3: Dependency Analysis ===
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("🔗 PART 3: Symbol Relationships");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");

    // Find a public struct or type
    let types = client.search("NavisageClient", 5).await?;
    if let Some(type_symbol) = types.first() {
        if let Some(id) = &type_symbol.id {
            println!("Analyzing '{}' relationships...", type_symbol.name);
            let clean_id = id.clean_id();
            let id_str = format!("symbol:{}", clean_id);

            let related = client.get_related(&id_str).await?;
            println!("✓ Found {} related symbols:", related.len());

            for (i, rel) in related.iter().take(10).enumerate() {
                println!("  {}. {} ({})", i + 1, rel.name, rel.kind);
            }
            println!();
        }
    }

    // === PART 4: Code Metrics ===
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("📈 PART 4: Code Metrics");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");

    // Get database stats
    let db_stats = client.stats().await?;
    println!("Total symbols indexed: {}", db_stats.total_symbols);
    println!("Total files indexed: {}", db_stats.total_files);
    println!("\nSymbols by type:");
    for (kind, count) in db_stats.symbols_by_kind.iter() {
        println!("  • {}: {}", kind, count);
    }
    println!();

    println!("✅ Analysis complete!");
    println!("   Database: ./navisage_analysis.db");

    Ok(())
}
