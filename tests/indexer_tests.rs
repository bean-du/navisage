use navisage::advanced::Indexer;
use std::fs;
use tempfile::TempDir;

#[test]
fn test_indexer_metadata_extraction() {
    // 1. Setup: Create a temporary directory with a sample Rust file
    let temp_dir = TempDir::new().unwrap();
    let file_path = temp_dir.path().join("test_code.rs");

    let code = r#"
/// This is a docstring for the struct.
pub struct MyStruct {
    field: i32,
}

impl MyStruct {
    /// This is a docstring for the method.
    pub fn new(val: i32) -> Self {
        Self { field: val }
    }
}
"#;
    fs::write(&file_path, code).unwrap();

    // 2. Execute: Index the directory
    let indexer = Indexer::new();
    let maps = indexer.index_dir(temp_dir.path()).expect("Indexing failed");

    // 3. Assert: Verify the extracted data
    assert_eq!(maps.len(), 1);
    let map = &maps[0];

    // Verify File metadata
    assert!(map.file.path.ends_with("test_code.rs"));
    assert_eq!(map.file.language, "rs");

    // Verify Symbols
    // Expect: MyStruct, new
    let struct_symbol = map
        .symbols
        .iter()
        .find(|s| s.name == "MyStruct")
        .expect("MyStruct not found");
    assert_eq!(struct_symbol.kind, "struct_item");
    assert_eq!(
        struct_symbol.docstring.as_deref(),
        Some("/// This is a docstring for the struct.")
    );

    let method_symbol = map
        .symbols
        .iter()
        .find(|s| s.name == "new")
        .expect("new method not found");
    assert_eq!(method_symbol.kind, "function_item"); // or method_item depending on tree-sitter
    assert_eq!(
        method_symbol.docstring.as_deref(),
        Some("/// This is a docstring for the method.")
    );
    // Signature assertion (exact match might be tricky with whitespace, so checking containment)
    assert!(
        method_symbol
            .signature
            .as_deref()
            .unwrap()
            .contains("fn new(val: i32) -> Self")
    );
}
