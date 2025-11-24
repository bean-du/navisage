//! Performance benchmarks for Navisage
//!
//! Run with: cargo bench

use criterion::{BenchmarkId, Criterion, black_box, criterion_group, criterion_main};
use navisage::NavisageClient;
use std::time::Duration;
use tempfile::TempDir;

/// Helper to create test files
fn create_test_files(dir: &std::path::Path, count: usize) -> anyhow::Result<()> {
    for i in 0..count {
        let content = format!(
            r#"
pub fn function_{i}() {{
    println!("Function {i}");
}}

pub struct Struct{i} {{
    field: i32,
}}

impl Struct{i} {{
    pub fn method_{i}(&self) -> i32 {{
        self.field
    }}
}}
"#
        );
        std::fs::write(dir.join(format!("file_{}.rs", i)), content)?;
    }
    Ok(())
}

/// Benchmark indexing performance with different file counts
fn bench_indexing(c: &mut Criterion) {
    let mut group = c.benchmark_group("indexing");
    group.measurement_time(Duration::from_secs(10));

    for file_count in [10, 50, 100].iter() {
        group.bench_with_input(
            BenchmarkId::from_parameter(format!("{}_files", file_count)),
            file_count,
            |b, &count| {
                b.to_async(tokio::runtime::Runtime::new().unwrap())
                    .iter(|| async move {
                        let temp_dir = TempDir::new().unwrap();
                        let src_dir = temp_dir.path().join("src");
                        std::fs::create_dir(&src_dir).unwrap();

                        create_test_files(&src_dir, count).unwrap();

                        let client = NavisageClient::builder()
                            .database_path(temp_dir.path().join("bench.db").to_str().unwrap())
                            .build()
                            .await
                            .unwrap();

                        let stats = client.index_directory(&src_dir).await.unwrap();
                        black_box(stats);
                    });
            },
        );
    }
    group.finish();
}

/// Benchmark search performance
fn bench_search(c: &mut Criterion) {
    let runtime = tokio::runtime::Runtime::new().unwrap();

    // Setup: Create indexed database
    let (temp_dir, client) = runtime.block_on(async {
        let temp_dir = TempDir::new().unwrap();
        let src_dir = temp_dir.path().join("src");
        std::fs::create_dir(&src_dir).unwrap();

        create_test_files(&src_dir, 100).unwrap();

        let client = NavisageClient::builder()
            .database_path(temp_dir.path().join("search_bench.db").to_str().unwrap())
            .build()
            .await
            .unwrap();

        client.index_directory(&src_dir).await.unwrap();
        (temp_dir, client)
    });

    c.bench_function("search_symbols", |b| {
        b.to_async(&runtime).iter(|| async {
            let results = client.search(black_box("function_50"), 10).await.unwrap();
            black_box(results);
        });
    });

    drop(temp_dir); // Clean up
}

/// Benchmark call graph retrieval
fn bench_call_graph(c: &mut Criterion) {
    let runtime = tokio::runtime::Runtime::new().unwrap();

    // Setup: Create a project with function calls
    let (temp_dir, client, symbol_id) = runtime.block_on(async {
        let temp_dir = TempDir::new().unwrap();
        let src_dir = temp_dir.path().join("src");
        std::fs::create_dir(&src_dir).unwrap();

        // Create files with call chains
        std::fs::write(
            src_dir.join("caller.rs"),
            r#"
mod callee;

pub fn caller_function() {
    callee::callee_a();
    callee::callee_b();
    callee::callee_c();
}
"#,
        )
        .unwrap();

        std::fs::write(
            src_dir.join("callee.rs"),
            r#"
pub fn callee_a() {}
pub fn callee_b() {}
pub fn callee_c() {}
"#,
        )
        .unwrap();

        let client = NavisageClient::builder()
            .database_path(temp_dir.path().join("callgraph_bench.db").to_str().unwrap())
            .build()
            .await
            .unwrap();

        client.index_directory(&src_dir).await.unwrap();

        // Get the symbol ID for caller_function
        let symbols = client.search("caller_function", 1).await.unwrap();
        let symbol_id = symbols.first().and_then(|s| s.id.as_ref()).cloned();

        (temp_dir, client, symbol_id)
    });

    if let Some(id) = symbol_id {
        c.bench_function("get_call_graph", |b| {
            b.to_async(&runtime).iter(|| async {
                use navisage::ThingExt;
                let id_str = format!("symbol:{}", id.clean_id());
                let graph = client.get_call_graph(black_box(&id_str)).await.unwrap();
                black_box(graph);
            });
        });
    }

    drop(temp_dir); // Clean up
}

/// Benchmark find_usages performance
fn bench_find_usages(c: &mut Criterion) {
    let runtime = tokio::runtime::Runtime::new().unwrap();

    // Setup: Create indexed database with references
    let (temp_dir, client) = runtime.block_on(async {
        let temp_dir = TempDir::new().unwrap();
        let src_dir = temp_dir.path().join("src");
        std::fs::create_dir(&src_dir).unwrap();

        // Create files with many usages
        std::fs::write(src_dir.join("common.rs"), "pub fn common_function() {}").unwrap();

        for i in 0..50 {
            let content = format!(
                r#"
use crate::common;

pub fn user_{i}() {{
    common::common_function();
    common::common_function();
}}
"#
            );
            std::fs::write(src_dir.join(format!("user_{}.rs", i)), content).unwrap();
        }

        let client = NavisageClient::builder()
            .database_path(temp_dir.path().join("usages_bench.db").to_str().unwrap())
            .build()
            .await
            .unwrap();

        client.index_directory(&src_dir).await.unwrap();
        (temp_dir, client)
    });

    c.bench_function("find_usages", |b| {
        b.to_async(&runtime).iter(|| async {
            let usages = client
                .find_usages(black_box("common_function"))
                .await
                .unwrap();
            black_box(usages);
        });
    });

    drop(temp_dir); // Clean up
}

criterion_group!(
    benches,
    bench_indexing,
    bench_search,
    bench_call_graph,
    bench_find_usages
);
criterion_main!(benches);
