//! Real-world integration example for Navisage
//!
//! This example demonstrates practical scenarios:
//! 1. Indexing a complete project
//! 2. Visualizing the entire call graph as a tree
//! 3. Tracing call chains for specific functions
//! 4. Finding all paths between functions
//! 5. Analyzing module dependencies

use navisage::{NavisageClient, ThingExt};
use std::collections::{HashMap, HashSet, VecDeque};
use surrealdb::sql::Thing;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("🌟 Navisage Real-World Integration Example\n");
    println!("This example demonstrates practical code analysis scenarios.\n");

    // Initialize and index the project
    let client = setup_and_index().await?;

    // Scenario 1: Project Overview
    println!("\n━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("📊 SCENARIO 1: Project Overview");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");
    show_project_overview(&client).await?;

    // Scenario 2: Call Graph Tree Visualization
    println!("\n━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("🌲 SCENARIO 2: Call Graph Tree");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");
    visualize_call_tree(&client).await?;

    // Scenario 3: Call Chain Tracing
    println!("\n━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("🔍 SCENARIO 3: Call Chain Tracing");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");
    trace_call_chains(&client).await?;

    // Scenario 4: Find All Paths Between Functions
    println!("\n━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("🛤️  SCENARIO 4: Finding Call Paths");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");
    find_call_paths(&client).await?;

    // Scenario 5: Dependency Analysis
    println!("\n━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("📦 SCENARIO 5: Module Dependency Analysis");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");
    analyze_dependencies(&client).await?;

    // Scenario 6: Impact Analysis
    println!("\n━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("💥 SCENARIO 6: Impact Analysis");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━\n");
    analyze_impact(&client).await?;

    println!("\n✅ All scenarios completed successfully!");

    Ok(())
}

/// Setup: Create a realistic project structure and index it
async fn setup_and_index() -> anyhow::Result<NavisageClient> {
    use std::fs;
    use tempfile::TempDir;

    let temp_dir = TempDir::new()?;
    let src_dir = temp_dir.path().join("src");
    fs::create_dir(&src_dir)?;

    // Create a realistic multi-module project

    // Main entry point
    fs::write(
        src_dir.join("main.rs"),
        r#"
mod api;
mod service;
mod utils;

fn main() {
    let data = api::handle_request("example");
    println!("Result: {}", data);
}

fn startup() {
    utils::logger::init();
    service::initialize();
}
"#,
    )?;

    // API layer
    fs::write(
        src_dir.join("api.rs"),
        r#"
use crate::service;
use crate::utils;

pub fn handle_request(input: &str) -> String {
    utils::validator::validate(input);
    let result = service::process(input);
    utils::formatter::format_response(&result)
}

pub fn health_check() -> bool {
    service::is_healthy()
}
"#,
    )?;

    // Service layer
    fs::write(
        src_dir.join("service.rs"),
        r#"
use crate::utils;

pub fn initialize() {
    utils::config::load();
}

pub fn process(data: &str) -> String {
    let validated = utils::validator::validate(data);
    let transformed = transform(validated);
    utils::cache::store(&transformed);
    transformed
}

fn transform(input: &str) -> String {
    utils::string_utils::uppercase(input)
}

pub fn is_healthy() -> bool {
    utils::cache::is_available()
}
"#,
    )?;

    // Utils module
    fs::write(
        src_dir.join("utils.rs"),
        r#"
pub mod logger {
    pub fn init() {
        println!("Logger initialized");
    }
    
    pub fn log(msg: &str) {
        println!("LOG: {}", msg);
    }
}

pub mod validator {
    pub fn validate(input: &str) -> &str {
        if input.is_empty() {
            panic!("Empty input");
        }
        input
    }
}

pub mod formatter {
    pub fn format_response(data: &str) -> String {
        format!("{{\"data\": \"{}\"}}", data)
    }
}

pub mod config {
    pub fn load() {
        super::logger::log("Loading config");
    }
}

pub mod cache {
    use super::logger;
    
    pub fn store(data: &str) {
        logger::log(&format!("Caching: {}", data));
    }
    
    pub fn is_available() -> bool {
        true
    }
}

pub mod string_utils {
    pub fn uppercase(s: &str) -> String {
        s.to_uppercase()
    }
    
    pub fn lowercase(s: &str) -> String {
        s.to_lowercase()
    }
}
"#,
    )?;

    // Initialize client and index
    let client = NavisageClient::builder()
        .database_path(temp_dir.path().join("realworld.db").to_str().unwrap())
        .build()
        .await?;

    println!("📦 Indexing project...");
    let stats = client.index_directory(&src_dir).await?;
    println!("✓ Indexed {} files\n", stats.indexed);

    // Keep temp_dir alive by leaking it (for demo purposes)
    std::mem::forget(temp_dir);

    Ok(client)
}

/// Scenario 1: Show project overview with statistics
async fn show_project_overview(client: &NavisageClient) -> anyhow::Result<()> {
    let stats = client.stats().await?;

    println!("Total Symbols: {}", stats.total_symbols);
    println!("Total Files: {}", stats.total_files);
    println!("\nSymbols by Type:");

    for (kind, count) in &stats.symbols_by_kind {
        println!("  {:20} {}", kind, count);
    }

    // List all top-level functions
    println!("\n📋 All Functions:");
    let all_symbols = client.search("", 1000).await?;
    let functions: Vec<_> = all_symbols
        .iter()
        .filter(|s| s.kind.contains("function"))
        .collect();

    for func in functions.iter().take(20) {
        println!("  • {} (line {})", func.name, func.start_line);
    }

    if functions.len() > 20 {
        println!("  ... and {} more", functions.len() - 20);
    }

    Ok(())
}

/// Scenario 2: Visualize call graph as a tree
async fn visualize_call_tree(client: &NavisageClient) -> anyhow::Result<()> {
    // Start from main function
    let main_symbols = client.search("main", 10).await?;

    if let Some(main_func) = main_symbols.iter().find(|s| s.name == "main") {
        if let Some(id) = &main_func.id {
            println!("Call Tree from main():\n");
            print_call_tree(client, id, "main", 0, &mut HashSet::new()).await?;
        }
    }

    Ok(())
}

/// Iterative function to print call tree (avoids async recursion)
async fn print_call_tree(
    client: &NavisageClient,
    start_id: &Thing,
    start_name: &str,
    _depth: usize,
    _visited: &mut HashSet<String>,
) -> anyhow::Result<()> {
    // Use iterative approach with queue
    let mut queue: VecDeque<(Thing, String, usize)> = VecDeque::new();
    let mut visited = HashSet::new();

    queue.push_back((start_id.clone(), start_name.to_string(), 0));

    while let Some((symbol_id, symbol_name, depth)) = queue.pop_front() {
        let indent = "  ".repeat(depth);
        let prefix = if depth == 0 { "🌳" } else { "├─" };

        println!("{}{} {}", indent, prefix, symbol_name);

        let id_str = format!("symbol:{}", symbol_id.clean_id());

        // Avoid infinite loops
        if visited.contains(&id_str) || depth >= 3 {
            if visited.contains(&id_str) {
                println!("{}   └─ (circular reference)", indent);
            }
            continue;
        }
        visited.insert(id_str.clone());

        // Get callees
        if let Ok(graph) = client.get_call_graph(&id_str).await {
            for callee in graph.callees.iter().take(5) {
                // Try to find the symbol name for this callee
                if let Ok(symbols) = client.search("", 1000).await {
                    if let Some(callee_symbol) = symbols.iter().find(|s| {
                        if let Some(ref s_id) = s.id {
                            s_id == &callee.callee_symbol_id
                        } else {
                            false
                        }
                    }) {
                        queue.push_back((
                            callee.callee_symbol_id.clone(),
                            callee_symbol.name.clone(),
                            depth + 1,
                        ));
                    }
                }
            }
        }
    }

    Ok(())
}

/// Scenario 3: Trace call chains for a specific function
async fn trace_call_chains(client: &NavisageClient) -> anyhow::Result<()> {
    // Pick a function to analyze
    let target = "process";
    println!("Analyzing call chains for: {}\n", target);

    let symbols = client.search(target, 10).await?;

    if let Some(func) = symbols.first() {
        if let Some(id) = &func.id {
            let id_str = format!("symbol:{}", id.clean_id());

            // Get callers (who calls this function)
            let graph = client.get_call_graph(&id_str).await?;

            println!("⬆️  Who calls {}:", target);
            if graph.callers.is_empty() {
                println!("  (no callers found)");
            } else {
                for caller in &graph.callers {
                    if let Ok(all_symbols) = client.search("", 1000).await {
                        if let Some(caller_symbol) = all_symbols.iter().find(|s| {
                            if let Some(ref s_id) = s.id {
                                s_id == &caller.caller_symbol_id
                            } else {
                                false
                            }
                        }) {
                            println!("  ⬅️  {} (line {})", caller_symbol.name, caller.line);
                        }
                    }
                }
            }

            println!("\n⬇️  What {} calls:", target);
            if graph.callees.is_empty() {
                println!("  (no callees found)");
            } else {
                for callee in &graph.callees {
                    if let Ok(all_symbols) = client.search("", 1000).await {
                        if let Some(callee_symbol) = all_symbols.iter().find(|s| {
                            if let Some(ref s_id) = s.id {
                                s_id == &callee.callee_symbol_id
                            } else {
                                false
                            }
                        }) {
                            println!("  ➡️  {} (line {})", callee_symbol.name, callee.line);
                        }
                    }
                }
            }
        }
    }

    Ok(())
}

/// Scenario 4: Find all paths between two functions
async fn find_call_paths(client: &NavisageClient) -> anyhow::Result<()> {
    let start = "main";
    let end = "validate";

    println!("Finding all call paths from '{}' to '{}':\n", start, end);

    let start_symbols = client.search(start, 10).await?;
    let end_symbols = client.search(end, 10).await?;

    if let (Some(start_sym), Some(end_sym)) = (
        start_symbols.iter().find(|s| s.name == start),
        end_symbols.iter().find(|s| s.name == end),
    ) {
        if let (Some(start_id), Some(end_id)) = (&start_sym.id, &end_sym.id) {
            let paths = find_paths_bfs(client, start_id, end_id).await?;

            if paths.is_empty() {
                println!("❌ No path found from {} to {}", start, end);
            } else {
                println!("✅ Found {} path(s):\n", paths.len());
                for (i, path) in paths.iter().enumerate() {
                    println!("Path {}:", i + 1);
                    for (j, symbol_name) in path.iter().enumerate() {
                        let prefix = if j == path.len() - 1 {
                            "└─"
                        } else {
                            "├─"
                        };
                        println!("  {} {}", prefix, symbol_name);
                    }
                    println!();
                }
            }
        }
    }

    Ok(())
}

/// BFS to find all paths between two functions
async fn find_paths_bfs(
    client: &NavisageClient,
    start_id: &Thing,
    end_id: &Thing,
) -> anyhow::Result<Vec<Vec<String>>> {
    let mut paths = Vec::new();
    let mut queue: VecDeque<(Thing, Vec<String>)> = VecDeque::new();

    // Get all symbols once for lookup
    let all_symbols = client.search("", 1000).await?;
    let symbol_map: HashMap<String, String> = all_symbols
        .iter()
        .filter_map(|s| {
            s.id.as_ref()
                .map(|id| (format!("symbol:{}", id.clean_id()), s.name.clone()))
        })
        .collect();

    let start_name = symbol_map
        .get(&format!("symbol:{}", start_id.clean_id()))
        .cloned()
        .unwrap_or_else(|| "unknown".to_string());

    queue.push_back((start_id.clone(), vec![start_name]));

    // Limit search depth to avoid infinite loops
    let max_depth = 5;

    while let Some((current_id, path)) = queue.pop_front() {
        if path.len() > max_depth {
            continue;
        }

        // Check if we reached the end
        if current_id == *end_id {
            paths.push(path);
            continue;
        }

        // Get callees of current function
        let id_str = format!("symbol:{}", current_id.clean_id());
        if let Ok(graph) = client.get_call_graph(&id_str).await {
            for callee in &graph.callees {
                let callee_id_str = format!("symbol:{}", callee.callee_symbol_id.clean_id());

                // Avoid revisiting nodes in this path
                if let Some(callee_name) = symbol_map.get(&callee_id_str) {
                    if !path.contains(callee_name) {
                        let mut new_path = path.clone();
                        new_path.push(callee_name.clone());
                        queue.push_back((callee.callee_symbol_id.clone(), new_path));
                    }
                }
            }
        }
    }

    Ok(paths)
}

/// Scenario 5: Analyze module dependencies
async fn analyze_dependencies(client: &NavisageClient) -> anyhow::Result<()> {
    println!("Module dependency graph:\n");

    // Find all module-level functions
    let all_symbols = client.search("", 1000).await?;

    // Group by file/module
    let mut module_calls: HashMap<String, HashSet<String>> = HashMap::new();

    for symbol in all_symbols.iter().filter(|s| s.kind.contains("function")) {
        if let Some(id) = &symbol.id {
            let id_str = format!("symbol:{}", id.clean_id());
            if let Ok(graph) = client.get_call_graph(&id_str).await {
                for callee in &graph.callees {
                    // Find callee symbol
                    if let Some(callee_sym) = all_symbols.iter().find(|s| {
                        if let Some(ref s_id) = s.id {
                            s_id == &callee.callee_symbol_id
                        } else {
                            false
                        }
                    }) {
                        // Extract module names (simple heuristic)
                        let caller_module = extract_module(&symbol.name);
                        let callee_module = extract_module(&callee_sym.name);

                        if caller_module != callee_module {
                            module_calls
                                .entry(caller_module.clone())
                                .or_insert_with(HashSet::new)
                                .insert(callee_module);
                        }
                    }
                }
            }
        }
    }

    for (module, dependencies) in &module_calls {
        println!("📦 {} depends on:", module);
        for dep in dependencies {
            println!("   └─ {}", dep);
        }
    }

    Ok(())
}

fn extract_module(name: &str) -> String {
    // Simple heuristic: if name contains ::, take the first part
    name.split("::").next().unwrap_or(name).to_string()
}

/// Scenario 6: Impact analysis - what would be affected if we change a function?
async fn analyze_impact(client: &NavisageClient) -> anyhow::Result<()> {
    let target = "validate";
    println!("Impact analysis for changing '{}':\n", target);

    let symbols = client.search(target, 10).await?;

    if let Some(func) = symbols.first() {
        if let Some(id) = &func.id {
            let _id_str = format!("symbol:{}", id.clean_id());

            // Find all callers recursively
            let mut affected = HashSet::new();
            find_all_callers(client, id, &mut affected).await?;

            println!(
                "⚠️  Changing '{}' would affect {} function(s):\n",
                target,
                affected.len()
            );

            let all_symbols = client.search("", 1000).await?;
            for affected_id in affected.iter().take(20) {
                if let Some(sym) = all_symbols.iter().find(|s| {
                    if let Some(ref s_id) = s.id {
                        &format!("symbol:{}", s_id.clean_id()) == affected_id
                    } else {
                        false
                    }
                }) {
                    println!("  ⚠️  {}", sym.name);
                }
            }
        }
    }

    Ok(())
}

/// Recursively find all callers of a function
async fn find_all_callers(
    client: &NavisageClient,
    symbol_id: &Thing,
    affected: &mut HashSet<String>,
) -> anyhow::Result<()> {
    let id_str = format!("symbol:{}", symbol_id.clean_id());

    if affected.contains(&id_str) {
        return Ok(()); // Already visited
    }

    affected.insert(id_str.clone());

    let graph = client.get_call_graph(&id_str).await?;

    for caller in &graph.callers {
        Box::pin(find_all_callers(client, &caller.caller_symbol_id, affected)).await?;
    }

    Ok(())
}
