//! Phase 6 Final Integration Test
//!
//! Comprehensive test validating complete workflow:
//! - Multi-file project indexing
//! - Reference tracking (same-file and cross-file)
//! - Call graph extraction
//! - Symbol resolution

use navisage::NavisageClient;
use tempfile::TempDir;

#[tokio::test]
async fn test_phase6_complete_workflow() -> anyhow::Result<()> {
    println!("\n🚀 Phase 6 Final Integration Test\n");

    let temp_dir = TempDir::new()?;
    let db_path = temp_dir.path().join("phase6_final.db");

    let client = NavisageClient::builder()
        .database_path(db_path.to_str().unwrap())
        .build()
        .await?;

    // Create realistic multi-file project structure
    let src_dir = temp_dir.path().join("src");
    std::fs::create_dir(&src_dir)?;

    // File 1: lib.rs - Public API
    std::fs::write(
        src_dir.join("lib.rs"),
        r#"
pub mod utils;
pub mod processor;

pub fn api_function() -> String {
    "Hello from API".to_string()
}

pub fn calculate(x: i32) -> i32 {
    utils::helper(x) * 2
}
"#,
    )?;

    // File 2: utils.rs - Helper functions
    std::fs::write(
        src_dir.join("utils.rs"),
        r#"
pub fn helper(value: i32) -> i32 {
    value + 10
}

pub fn formatter(text: &str) -> String {
    format!("Formatted: {}", text)
}
"#,
    )?;

    // File 3: processor.rs - Uses other modules
    std::fs::write(
        src_dir.join("processor.rs"),
        r#"
use crate::utils;
use crate::api_function;

pub fn process_data(input: i32) -> String {
    let result = utils::helper(input);
    let msg = api_function();
    utils::formatter(&msg)
}

pub fn complex_operation() {
    let x = utils::helper(5);
    process_data(x);
}
"#,
    )?;

    // Index the project
    println!("📦 Indexing multi-file project...");
    let stats = client.index_directory(&src_dir).await?;

    println!("   Total files: {}", stats.total_files);
    println!("   Indexed: {}", stats.indexed);

    assert!(stats.indexed >= 3, "Should index at least 3 files");

    // Test 1: Symbol Search
    println!("\n🔍 Test 1: Symbol Search");
    let helpers = client.search("helper", 10).await?;
    println!("   Found {} symbols matching 'helper'", helpers.len());
    assert!(!helpers.is_empty(), "Should find helper function");

    // Test 2: Same-File References
    println!("\n🔍 Test 2: Same-File References");
    if let Some(helper_sym) = helpers.first() {
        if let Some(id) = &helper_sym.id {
            use navisage::ThingExt;
            let clean_id = id.clean_id();
            let id_str = format!("symbol:{}", clean_id);

            let refs = client.find_references(&id_str).await?;
            println!("   References to 'helper': {}", refs.len());

            // helper is called from multiple places - verify we found at least one
            assert!(
                !refs.is_empty(),
                "Should find at least one reference to helper"
            );
        }
    }

    // Test 3: Cross-File References
    println!("\n🔍 Test 3: Cross-File References");
    let api_funcs = client.search("api_function", 10).await?;
    if let Some(api_sym) = api_funcs.first() {
        if let Some(id) = &api_sym.id {
            use navisage::ThingExt;
            let clean_id = id.clean_id();
            let id_str = format!("symbol:{}", clean_id);

            let refs = client.find_references(&id_str).await?;
            println!("   Cross-file references to 'api_function': {}", refs.len());

            // api_function is imported and called from processor.rs
            assert!(!refs.is_empty(), "Should find cross-file reference");
        }
    }

    // Test 4: Call Graph
    println!("\n🔍 Test 4: Call Graph");
    let process_funcs = client.search("process_data", 10).await?;
    if let Some(proc_sym) = process_funcs.first() {
        if let Some(id) = &proc_sym.id {
            use navisage::ThingExt;
            let clean_id = id.clean_id();
            let id_str = format!("symbol:{}", clean_id);

            let graph = client.get_call_graph(&id_str).await?;
            println!("   Callers: {}", graph.callers.len());
            println!("   Callees: {}", graph.callees.len());

            // process_data calls helper, api_function, formatter
            assert!(graph.callees.len() >= 2, "Should have multiple callees");
        }
    }

    // Test 5: Verify all core functions exist
    println!("\n🔍 Test 5: Core Functions Verification");
    let all_symbols = client.search("", 100).await?;
    let symbol_names: Vec<String> = all_symbols.iter().map(|s| s.name.clone()).collect();

    println!("   Total symbols found: {}", symbol_names.len());

    let expected = vec![
        "api_function",
        "calculate",
        "helper",
        "formatter",
        "process_data",
        "complex_operation",
    ];
    for name in &expected {
        assert!(
            symbol_names.iter().any(|s| s == name),
            "Should find symbol: {}",
            name
        );
    }

    println!("\n✅ Phase 6 Integration Test PASSED!");
    println!("   All features working:");
    println!("   ✓ Multi-file indexing");
    println!("   ✓ Reference tracking");
    println!("   ✓ Cross-file resolution");
    println!("   ✓ Call graph extraction");

    Ok(())
}
