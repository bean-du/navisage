use navisage::NavisageClient;
use std::fs;
use std::thread;
use std::time::Duration;
use tempfile::TempDir;

#[tokio::test]
async fn test_navisage_client_basic_workflow() {
    println!("\n=== Testing NavisageClient Basic Workflow ===\n");

    let temp_dir = TempDir::new().unwrap();
    let db_dir = temp_dir.path().join("db");
    let src_dir = temp_dir.path().join("src");
    fs::create_dir_all(&src_dir).unwrap();

    // 创建测试文件
    fs::write(src_dir.join("test.rs"), "pub struct MyStruct {}").unwrap();

    // 使用统一 API
    let client = NavisageClient::builder()
        .database_path(db_dir.to_str().unwrap())
        .build()
        .await
        .unwrap();
    println!("✓ Client initialized");

    // 索引
    let stats = client.index_directory(&src_dir).await.unwrap();
    assert_eq!(stats.indexed, 1);
    assert_eq!(stats.total_files, 1);
    println!("✓ Indexed {} file(s)", stats.indexed);

    // 查询
    let results = client.search("MyStruct", 10).await.unwrap();
    assert!(!results.is_empty());
    println!("✓ Found {} result(s)", results.len());

    println!("\n✅ Basic workflow test passed!");
}

#[tokio::test]
async fn test_incremental_indexing() {
    println!("\n=== Testing Incremental Indexing ===\n");

    let temp_dir = TempDir::new().unwrap();
    let db_dir = temp_dir.path().join("db");
    let src_dir = temp_dir.path().join("src");
    fs::create_dir_all(&src_dir).unwrap();

    let client = NavisageClient::builder()
        .database_path(db_dir.to_str().unwrap())
        .build()
        .await
        .unwrap();

    // 第一次索引
    fs::write(src_dir.join("file1.rs"), "pub struct A {}").unwrap();
    let stats1 = client.index_incremental(&src_dir).await.unwrap();
    assert_eq!(stats1.indexed, 1);
    assert_eq!(stats1.updated, 0);
    assert_eq!(stats1.skipped, 0);
    println!("✓ First indexing: {} new file(s)", stats1.indexed);

    // 再次索引（无变化）
    let stats2 = client.index_incremental(&src_dir).await.unwrap();
    assert_eq!(stats2.skipped, 1);
    assert_eq!(stats2.indexed, 0);
    assert_eq!(stats2.updated, 0);
    println!(
        "✓ Second indexing: {} file(s) skipped (unchanged)",
        stats2.skipped
    );

    // 添加新文件
    fs::write(src_dir.join("file2.rs"), "pub struct B {}").unwrap();
    let stats3 = client.index_incremental(&src_dir).await.unwrap();
    assert_eq!(stats3.indexed, 1);
    assert_eq!(stats3.skipped, 1);
    println!(
        "✓ Added new file: {} new, {} skipped",
        stats3.indexed, stats3.skipped
    );

    // 修改文件（需要更长的睡眠时间以确保 mtime 变化）
    thread::sleep(Duration::from_millis(1000));
    fs::write(src_dir.join("file1.rs"), "pub struct A_Modified {}").unwrap();
    let stats4 = client.index_incremental(&src_dir).await.unwrap();
    println!(
        "Modification stats: indexed={}, updated={}, skipped={}",
        stats4.indexed, stats4.updated, stats4.skipped
    );
    assert!(
        stats4.updated >= 1 || stats4.indexed >= 1,
        "File should be re-indexed after modification"
    );
    assert_eq!(stats4.skipped, 1);
    println!(
        "✓ Modified file: {} updated or re-indexed, {} skipped",
        std::cmp::max(stats4.updated, stats4.indexed),
        stats4.skipped
    );

    // 验证新内容可以被搜索到
    let results = client.search("A_Modified", 10).await.unwrap();
    assert!(!results.is_empty());
    println!("✓ Updated content is searchable");

    // 删除文件并重新索引
    fs::remove_file(src_dir.join("file1.rs")).unwrap();
    let stats5 = client.index_incremental(&src_dir).await.unwrap();
    assert_eq!(stats5.deleted, 1);
    println!("✓ Deleted file: {} removed from index", stats5.deleted);

    println!("\n✅ Incremental indexing test passed!");
}

#[tokio::test]
async fn test_client_query_methods() {
    println!("\n=== Testing Client Query Methods ===\n");

    let temp_dir = TempDir::new().unwrap();
    let db_dir = temp_dir.path().join("db");
    let src_dir = temp_dir.path().join("src");
    fs::create_dir_all(&src_dir).unwrap();

    // 创建带方法的结构体
    fs::write(
        src_dir.join("test.rs"),
        r#"
pub struct Calculator {
    value: i32,
}

impl Calculator {
    pub fn new(val: i32) -> Self {
        Self { value: val }
    }
    
    pub fn add(&self, x: i32) -> i32 {
        self.value + x
    }
}
"#,
    )
    .unwrap();

    let client = NavisageClient::builder()
        .database_path(db_dir.to_str().unwrap())
        .build()
        .await
        .unwrap();
    client.index_directory(&src_dir).await.unwrap();

    // 测试 search
    let results = client.search("Calculator", 10).await.unwrap();
    assert!(!results.is_empty());
    println!("✓ search() found {} result(s)", results.len());

    // 测试 get_context
    let impl_block = results
        .iter()
        .find(|s| s.kind == "impl_item")
        .expect("Should find impl block");

    if let Some(id) = &impl_block.id {
        let id_str = match &id.id {
            surrealdb::sql::Id::String(s) => s.clone(),
            _ => id.id.to_string(),
        };

        let context = client.get_context(&id_str, 1).await.unwrap();
        assert!(context.contains("Calculator") || context.contains("impl"));
        println!("✓ get_context() returned context");

        // 测试 get_related
        let related = client.get_related(&id_str).await.unwrap();
        assert!(!related.is_empty(), "Should have child methods");
        println!("✓ get_related() found {} related symbol(s)", related.len());

        // 测试 get_definition
        let definition = client.get_definition(&id_str).await.unwrap();
        assert!(definition.is_some());
        println!("✓ get_definition() found definition");
    }

    println!("\n✅ Query methods test passed!");
}
