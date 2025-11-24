//! Reference extraction using Tree-sitter queries
//!
//! This module provides functionality to extract code references (function calls,
//! variable usages, type references) from source code using Tree-sitter queries.

use crate::error::Result;
use crate::model::{Reference, ReferenceType};
use anyhow::anyhow;
use surrealdb::sql::Thing;
use tree_sitter::{Language, Parser, Query, QueryCursor, StreamingIterator};

/// Extract references from Rust source code using Tree-sitter queries
///
/// This implementation uses Tree-sitter's query system to identify:
/// 1. Function and method calls
/// 2. Identifier usages
/// 3. Type references
///
/// # Arguments
/// * `source` - Source code as bytes
/// * `language` - Tree-sitter language grammar
/// * `file_id` - Database ID for the source file
///
/// # Returns
/// Vector of Reference objects with location and type information
pub fn extract_rust_references(
    source: &[u8],
    language: &Language,
    file_id: &Thing,
) -> Result<Vec<Reference>> {
    // Parse the source code
    let mut parser = Parser::new();
    parser
        .set_language(language)
        .map_err(|e| crate::error::NavisageError::Other(anyhow!("Language error: {:?}", e)))?;

    let tree = parser
        .parse(source, None)
        .ok_or_else(|| crate::error::NavisageError::Other(anyhow!("Failed to parse source")))?;

    let root_node = tree.root_node();

    // Query pattern for Rust function calls and references
    // Using S-expression syntax to match AST nodes
    let query_source = r#"
        ; Function calls
        (call_expression
          function: (identifier) @function.call) @call
        
        ; Scoped function calls (e.g. module::func)
        (call_expression
          function: (scoped_identifier
            name: (identifier) @function.call)) @call

        ; Method calls
        (call_expression
          function: (field_expression
            field: (field_identifier) @method.call)) @call
        
        ; Macro invocations (like println!)
        (macro_invocation
          macro: (identifier) @macro.call) @call
        
        ; Variable/identifier usage
        (identifier) @usage
        
        ; Type references in annotations
        (type_identifier) @type.ref
    "#;

    let query = Query::new(language, query_source)
        .map_err(|e| crate::error::NavisageError::Other(anyhow::anyhow!("Query error: {:?}", e)))?;
    let mut cursor = QueryCursor::new();

    let mut references = Vec::new();

    // QueryMatches doesn't implement Iterator, use next() in while loop
    let mut matches = cursor.matches(&query, root_node, source);
    while let Some(query_match) = matches.next() {
        for capture in query_match.captures {
            let node = capture.node;
            let start_pos = node.start_position();
            let capture_name = query.capture_names()[capture.index as usize];

            // Determine reference type based on capture name
            let ref_type = match capture_name {
                "function.call" | "method.call" | "macro.call" => ReferenceType::Call,
                "type.ref" => ReferenceType::TypeRef,
                "usage" | _ => ReferenceType::Usage,
            };

            // Extract the symbol name from the source code
            let target_name = node.utf8_text(source).ok().map(|s| s.to_string());

            // Create reference with a generated ID
            let ref_id = uuid::Uuid::new_v4().to_string();

            let reference = Reference {
                id: Some(Thing::from(("reference", ref_id.as_str()))),
                source_symbol_id: file_id.clone(), // Will be resolved later
                target_symbol_id: file_id.clone(), // Placeholder - will be resolved later
                file_id: file_id.clone(),
                line: start_pos.row,
                column: start_pos.column,
                reference_type: ref_type,
                target_name,
            };

            references.push(reference);
        }
    }

    Ok(references)
}

/// Extract only function call references
///
/// Simplified version focusing only on function and method calls
#[allow(dead_code)]
pub fn extract_function_calls(
    source: &[u8],
    language: &Language,
    file_id: &Thing,
) -> Result<Vec<Reference>> {
    let mut parser = Parser::new();
    parser
        .set_language(language)
        .map_err(|e| crate::error::NavisageError::Other(anyhow!("Language error: {:?}", e)))?;

    let tree = parser
        .parse(source, None)
        .ok_or_else(|| crate::error::NavisageError::Other(anyhow!("Failed to parse source")))?;

    let root_node = tree.root_node();

    // Query only for function calls
    let query_source = r#"
        (call_expression
          function: (identifier) @function) @call
        
        (call_expression
          function: (scoped_identifier
            name: (identifier) @function)) @call

        (call_expression
          function: (field_expression
            field: (field_identifier) @method)) @call
    "#;

    let query = Query::new(language, query_source)
        .map_err(|e| crate::error::NavisageError::Other(anyhow::anyhow!("Query error: {:?}", e)))?;
    let mut cursor = QueryCursor::new();

    let mut references = Vec::new();

    // Use while let pattern for QueryMatches
    let mut matches = cursor.matches(&query, root_node, source);
    while let Some(query_match) = matches.next() {
        for capture in query_match.captures {
            let node = capture.node;
            let start_pos = node.start_position();

            let target_name = node.utf8_text(source).ok().map(|s| s.to_string());

            references.push(Reference {
                id: None,
                source_symbol_id: file_id.clone(),
                target_symbol_id: file_id.clone(),
                file_id: file_id.clone(),
                line: start_pos.row,
                column: start_pos.column,
                reference_type: ReferenceType::Call,
                target_name,
            });
        }
    }

    Ok(references)
}

#[cfg(test)]
mod tests {
    use super::*;
    use surrealdb::sql::Thing;

    fn make_test_thing() -> Thing {
        Thing::from(("file", "test"))
    }

    #[test]
    fn test_extract_rust_references() {
        let source = r#"
            fn main() {
                println!("Hello");
                let x = 42;
                foo(x);
            }
            
            fn foo(n: i32) {}
        "#;

        let language = tree_sitter_rust::LANGUAGE.into();
        let file_id = make_test_thing();
        let result = extract_rust_references(source.as_bytes(), &language, &file_id);

        assert!(result.is_ok());
        let refs = result.unwrap();
        assert!(refs.len() > 0, "Should extract some references");

        // Check that we got different types
        let has_calls = refs.iter().any(|r| r.reference_type == ReferenceType::Call);
        assert!(has_calls, "Should have at least one function call");
    }

    #[test]
    fn test_extract_function_calls_specific() {
        let source = b"fn main() { foo(); bar.baz(); }";
        let language = tree_sitter_rust::LANGUAGE.into();
        let file_id = make_test_thing();

        let result = extract_function_calls(source, &language, &file_id);
        assert!(result.is_ok());

        let refs = result.unwrap();
        assert!(
            refs.len() >= 2,
            "Should find at least 2 calls (foo and baz)"
        );

        // All should be Call type
        assert!(refs.iter().all(|r| r.reference_type == ReferenceType::Call));
    }
}
