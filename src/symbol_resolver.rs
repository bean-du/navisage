//! Symbol resolution for reference extraction
//!
//! This module handles resolving extracted reference names to actual symbol IDs
//! in the database. This enables cross-file reference tracking.

use crate::error::Result;
use crate::model::{Reference, Symbol};
use std::collections::HashMap;
use surrealdb::sql::Thing;

/// Resolve reference names to symbol IDs
///
/// Takes extracted references (with placeholder IDs) and resolves them by:
/// 1. Extracting the actual identifier name from AST
/// 2. Matching reference names to symbols in the same file
/// 3. Updating reference target_symbol_id fields
///
/// # Arguments
/// * `references` - Extracted references with placeholder IDs
/// * `symbols` - All symbols from the indexed file
/// * `source` - Original source code for extracting reference text
///
/// # Returns
/// Updated references with resolved target_symbol_id where possible
pub fn resolve_references(
    references: &mut [Reference],
    symbols: &[Symbol],
    source: &[u8],
) -> Result<()> {
    // Build lookup map: symbol name -> symbol ID
    // Handle multiple symbols with same name by using Vec
    let mut symbol_map: HashMap<String, Vec<Thing>> = HashMap::new();
    for symbol in symbols {
        if let Some(id) = &symbol.id {
            symbol_map
                .entry(symbol.name.clone())
                .or_insert_with(Vec::new)
                .push(id.clone());
        }
    }

    // Resolve each reference
    for reference in references.iter_mut() {
        // Use existing target_name or extract it from source
        let ref_name = if let Some(name) = &reference.target_name {
            Some(name.clone())
        } else {
            extract_identifier_at_position(source, reference.line, reference.column)
        };

        if let Some(name) = ref_name {
            // Ensure target_name is set
            if reference.target_name.is_none() {
                reference.target_name = Some(name.clone());
            }

            // Look up in symbol_map
            if let Some(symbol_ids) = symbol_map.get(&name) {
                // For now, use the first matching symbol
                // TODO: Implement scope-based disambiguation for multiple matches
                if let Some(symbol_id) = symbol_ids.first() {
                    reference.target_symbol_id = symbol_id.clone();
                }
            }
            // If not found in same file, leave as placeholder for cross-file resolution
        }
    }

    Ok(())
}

/// Extract identifier text from source at given position
///
/// Helper function to extract the actual identifier name from source code
/// at a specific line and column position.
fn extract_identifier_at_position(source: &[u8], line: usize, column: usize) -> Option<String> {
    // Convert to 0-indexed
    let target_line = line;
    let target_col = column;

    // Find the line
    let mut current_line = 0;
    let mut line_start = 0;

    for (i, &byte) in source.iter().enumerate() {
        if byte == b'\n' {
            if current_line == target_line {
                // Found our line, extract identifier starting at column
                let line_bytes = &source[line_start..i];
                if target_col < line_bytes.len() {
                    return extract_identifier_from_bytes(line_bytes, target_col);
                }
                return None;
            }
            current_line += 1;
            line_start = i + 1;
        }
    }

    // Handle last line (no trailing newline)
    if current_line == target_line {
        let line_bytes = &source[line_start..];
        if target_col < line_bytes.len() {
            return extract_identifier_from_bytes(line_bytes, target_col);
        }
    }

    None
}

/// Extract identifier from byte slice starting at column
fn extract_identifier_from_bytes(line: &[u8], start_col: usize) -> Option<String> {
    let mut end = start_col;

    // Find end of identifier (alphanumeric + underscore)
    while end < line.len() {
        let ch = line[end] as char;
        if !ch.is_alphanumeric() && ch != '_' {
            break;
        }
        end += 1;
    }

    if end > start_col {
        String::from_utf8(line[start_col..end].to_vec()).ok()
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_identifier_at_position() {
        let source = b"fn main() {\n    println!(\"test\");\n}";

        // Extract "println" at line 1, column 4
        let result = extract_identifier_at_position(source, 1, 4);
        assert_eq!(result, Some("println".to_string()));
    }

    #[test]
    fn test_extract_identifier_from_bytes() {
        let line = b"    println!(\"test\");";
        let result = extract_identifier_from_bytes(line, 4);
        assert_eq!(result, Some("println".to_string()));
    }
}
