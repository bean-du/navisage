//! Simplified file watcher example (conceptual)
//!
//! Note: The WatcherService is an internal component.
//! This example demonstrates the intended usage pattern.

use navisage::NavisageClient;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("👁️  Navisage File Watcher Concept\n");

    // Initialize client
    println!("Initializing client...");
    let client = NavisageClient::builder()
        .database_path("./navisage_watcher.db")
        .build()
        .await?;

    // Perform indexing
    println!("Performing initial index...");
    let stats = client.index_directory("./src").await?;
    println!("✓ Indexed {} files\n", stats.indexed);

    // For automatic re-indexing on file changes, use incremental indexing
    // in a loop or on a schedule
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("File Watching Pattern");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");

    println!("For file watching, you can:");
    println!("1. Use external file watcher (notify crate)");
    println!("2. Call client.index_incremental() when files change");
    println!("3. The WatcherService is available via NavisageClient::advanced module\n");

    // Show database stats
    let db_stats = client.stats().await?;
    println!("Current stats:");
    println!("  - {} symbols indexed", db_stats.total_symbols);
    println!("  - {} files tracked\n", db_stats.total_files);

    println!("✅ Example complete");
    println!("   Database: ./navisage_watcher.db");

    Ok(())
}
