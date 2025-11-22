// examples/showcase.rs
//! Comprehensive showcase of all Navisage capabilities.
//!
//! This example demonstrates the full power of Navisage by analyzing
//! its own codebase, showing:
//! - Indexing and incremental updates
//! - Symbol search and filtering
//! - Code structure analysis
//! - Relationship discovery
//! - Statistics and metrics
//! - Various real-world use cases

use navisage::{NavisageClient, Result};

#[tokio::main]
async fn main() -> Result<()> {
    println!("╔══════════════════════════════════════════════════════════════╗");
    println!("║        Navisage Comprehensive Feature Showcase              ║");
    println!("║        Self-Analysis of Navisage Codebase                   ║");
    println!("╚══════════════════════════════════════════════════════════════╝\n");

    // ═══════════════════════════════════════════════════════════════
    // PART 1: Setup and Indexing
    // ═══════════════════════════════════════════════════════════════
    
    section_header("PART 1: Client Setup & Indexing");
    
    println!("📦 Creating Navisage client with custom configuration...");
    let client = NavisageClient::builder()
        .database_path("./showcase.db")
        .cache_size(500)  // Large cache for demo
        .build()
        .await?;
    println!("✅ Client initialized\n");
    
    println!("📂 Indexing src/ directory...");
    let stats = client.index_incremental("src").await?;
    
    println!("\n📊 Indexing Results:");
    println!("   ├─ Total files:     {}", stats.total_files);
    println!("   ├─ Newly indexed:   {}", stats.indexed);
    println!("   ├─ Updated:         {}", stats.updated);
    println!("   ├─ Skipped:         {}", stats.skipped);
    println!("   ├─ Failed:          {}", stats.failed);
    println!("   └─ Duration:        {:?}", stats.duration);
    
    if stats.has_errors() {
        println!("\n⚠️  Errors:");
        for err in &stats.errors {
            println!("   - {}: {}", err.file, err.error);
        }
    }
    
    // ═══════════════════════════════════════════════════════════════
    // PART 2: Basic Search
    // ═══════════════════════════════════════════════════════════════
    
    section_header("PART 2: Symbol Search");
    
    println!("🔍 Searching for 'Client'...");
    let results = client.search("Client", 10).await?;
    println!("Found {} symbols:\n", results.len());
    
    for (i, symbol) in results.iter().enumerate().take(5) {
        println!("{}. {} ({})", i + 1, symbol.name, symbol.kind);
        println!("   Location: lines {}-{}", symbol.start_line, symbol.end_line);
        if let Some(sig) = &symbol.signature {
            println!("   Signature: {}", sig.chars().take(60).collect::<String>());
        }
        println!();
    }
    
    // ═══════════════════════════════════════════════════════════════
    // PART 3: Symbol Types Analysis
    // ═══════════════════════════════════════════════════════════════
    
    section_header("PART 3: Symbol Type Analysis");
    
    let symbol_types = vec![
        ("struct_item", "📦 Structs"),
        ("function_item", "🔧 Functions"),
        ("impl_item", "⚙️  Implementations"),
        ("mod_item", "📁 Modules"),
        ("trait_item", "🎯 Traits"),
    ];
    
    for (kind, label) in symbol_types {
        let symbols = client.list_symbols_by_kind(kind, 100).await?;
        println!("{}: {} found", label, symbols.len());
        
        // Show first 3
        for symbol in symbols.iter().take(3) {
            println!("   - {}", symbol.name);
        }
        if symbols.len() > 3 {
            println!("   ... and {} more", symbols.len() - 3);
        }
        println!();
    }
    
    // ═══════════════════════════════════════════════════════════════
    // PART 4: Deep Dive into a Specific Symbol
    // ═══════════════════════════════════════════════════════════════
    
    section_header("PART 4: Symbol Deep Dive - NavisageClient");
    
    println!("🔬 Analyzing NavisageClient structure...\n");
    
    // Search for NavisageClient
    let clients = client.search("NavisageClient", 5).await?;
    
    for symbol in &clients {
        println!("📌 {} ({})", symbol.name, symbol.kind);
        println!("   Location: lines {}-{}", symbol.start_line, symbol.end_line);
        
        if symbol.kind == "struct_item" {
            println!("   Type: Struct definition");
            
            // Get context (documentation + code)
            if let Some(id) = &symbol.id {
                let context = client.get_context(&id.to_string(), 10).await?;
                let lines: Vec<&str> = context.lines().take(10).collect();
                println!("\n   📝 Documentation/Code preview:");
                for (i, line) in lines.iter().enumerate() {
                    println!("      {}: {}", i + 1, line);
                }
                if context.lines().count() > 10 {
                    println!("      ... ({} more lines)", context.lines().count() - 10);
                }
            }
        } else if symbol.kind == "impl_item" {
            println!("   Type: Implementation block");
            
            // Get related symbols (methods in this impl)
            if let Some(id) = &symbol.id {
                let related = client.get_related(&id.to_string()).await?;
                println!("\n   🔗 Methods/Associated items: {}", related.len());
                for method in related.iter().take(10) {
                    let visibility = if method.signature.as_ref()
                        .map(|s| s.contains("pub"))
                        .unwrap_or(false) { "public" } else { "private" };
                    let is_async = method.signature.as_ref()
                        .map(|s| s.contains("async"))
                        .unwrap_or(false);
                    
                    println!("      • {} ({}) {}", 
                        method.name, 
                        visibility,
                        if is_async { "[async]" } else { "" }
                    );
                }
                if related.len() > 10 {
                    println!("      ... and {} more methods", related.len() - 10);
                }
            }
        }
        println!();
    }
    
    // ═══════════════════════════════════════════════════════════════
    // PART 5: Database Statistics
    // ═══════════════════════════════════════════════════════════════
    
    section_header("PART 5: Codebase Statistics");
    
    let db_stats = client.stats().await?;
    
    println!("📊 Overall Statistics:");
    println!("   ├─ Total Files:    {}", db_stats.total_files);
    println!("   ├─ Total Symbols:  {}", db_stats.total_symbols);
    println!("   └─ Languages:      {}", db_stats.languages.join(", "));
    
    println!("\n📈 Symbol Distribution:");
    let mut kind_vec: Vec<_> = db_stats.symbols_by_kind.iter().collect();
    kind_vec.sort_by(|a, b| b.1.cmp(a.1));  // Sort by count descending
    
    for (kind, count) in kind_vec.iter().take(10) {
        let bar = "█".repeat((*count / 5).min(50));
        println!("   {:<20} {:>4} {}", kind, count, bar);
    }
    
    // ═══════════════════════════════════════════════════════════════
    // PART 6: Use Case Scenarios
    // ═══════════════════════════════════════════════════════════════
    
    section_header("PART 6: Real-World Use Cases");
    
    // Use Case 1: Find all public APIs
    println!("📋 Use Case 1: Finding Public API Surface\n");
    println!("Searching for public structs and traits...");
    
    let structs = client.list_symbols_by_kind("struct_item", 100).await?;
    let traits = client.list_symbols_by_kind("trait_item", 100).await?;
    
    let pub_structs: Vec<_> = structs.iter()
        .filter(|s| s.signature.as_ref().map(|sig| sig.contains("pub ")).unwrap_or(false))
        .collect();
    
    println!("Public Structs: {}", pub_structs.len());
    for s in pub_structs.iter().take(5) {
        println!("   • {}", s.name);
    }
    
    println!("\nPublic Traits: {}", traits.len());
    for t in traits.iter().take(5) {
        println!("   • {}", t.name);
    }
    
    // Use Case 2: Find async functions
    println!("\n📋 Use Case 2: Finding Async Functions\n");
    
    let functions = client.list_symbols_by_kind("function_item", 200).await?;
    let async_fns: Vec<_> = functions.iter()
        .filter(|f| f.signature.as_ref().map(|s| s.contains("async")).unwrap_or(false))
        .collect();
    
    println!("Total async functions: {}", async_fns.len());
    println!("Sampling:");
    for f in async_fns.iter().take(5) {
        println!("   • {}", f.name);
    }
    
    // Use Case 3: Module structure
    println!("\n📋 Use Case 3: Module Structure\n");
    
    let modules = client.list_symbols_by_kind("mod_item", 50).await?;
    println!("Modules found: {}", modules.len());
    for m in &modules {
        println!("   📁 {}", m.name);
    }
    
    // Use Case 4: Single file update simulation
    println!("\n📋 Use Case 4: Incremental Update Demo\n");
    println!("Simulating file update for src/client.rs...");
    
    // This would typically be called when a file changes
    match client.update_file("src/client.rs").await {
        Ok(_) => println!("✅ File re-indexed successfully"),
        Err(e) => println!("⚠️  Update skipped: {}", e),
    }
    
    // ═══════════════════════════════════════════════════════════════
    // PART 7: Advanced Queries
    // ═══════════════════════════════════════════════════════════════
    
    section_header("PART 7: Advanced Queries");
    
    println!("🔍 Case-insensitive search for 'storage'...");
    let storage_symbols = client.search("storage", 20).await?;
    println!("Found {} matches:", storage_symbols.len());
    for s in storage_symbols.iter().take(5) {
        println!("   • {} ({})", s.name, s.kind);
    }
    
    println!("\n🔍 Empty query (get all symbols, limited)...");
    let all_symbols = client.search("", 1000).await?;
    println!("Retrieved {} symbols (sample)", all_symbols.len());
    
    // ═══════════════════════════════════════════════════════════════
    // PART 8: Performance Metrics
    // ═══════════════════════════════════════════════════════════════
    
    section_header("PART 8: Performance Testing");
    
    println!("⏱️  Testing search performance with caching...\n");
    
    use std::time::Instant;
    
    // First search (cold)
    let start = Instant::now();
    let _ = client.search("NavisageClient", 10).await?;
    let cold = start.elapsed();
    println!("First search (cold):  {:?}", cold);
    
    // Second search (warm - cached)
    let start = Instant::now();
    let _ = client.search("NavisageClient", 10).await?;
    let warm = start.elapsed();
    println!("Second search (warm): {:?}", warm);
    
    if cold > warm {
        let speedup = cold.as_micros() as f64 / warm.as_micros() as f64;
        println!("Cache speedup: {:.1}x faster", speedup);
    }
    
    // ═══════════════════════════════════════════════════════════════
    // Summary
    // ═══════════════════════════════════════════════════════════════
    
    println!("\n");
    println!("╔══════════════════════════════════════════════════════════════╗");
    println!("║                       SHOWCASE COMPLETE                      ║");
    println!("╚══════════════════════════════════════════════════════════════╝");
    println!("\n✨ All Navisage features demonstrated successfully!");
    println!("   Database: ./showcase.db");
    println!("   Run again to see incremental indexing in action!\n");
    
    Ok(())
}

fn section_header(title: &str) {
    println!("\n{}", "═".repeat(66));
    println!("  {}", title);
    println!("{}\n", "═".repeat(66));
}
