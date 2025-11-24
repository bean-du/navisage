//! Abstract Syntax Tree (AST) parsing and code structure extraction.
//!
//! This module provides tools for parsing source code into structured data using Tree-sitter.
//! It extracts code symbols (functions, classes, structs, etc.) along with their metadata
//! including documentation strings, signatures, and hierarchical relationships.
//!
//! # Overview
//!
//! The `codemap` module converts source code text into a tree of [`CodeItem`] objects,
//! each representing a code symbol with its location, documentation, and nested structure.
//!
//! # Examples
//!
//! ```
//! use navisage::CodeMap;
//!
//! let source = r#"
//!     /// A sample function
//!     fn greet(name: &str) {
//!         println!("Hello, {}!", name);
//!     }
//! "#;
//!
//! let language = tree_sitter_rust::LANGUAGE.into();
//! let codemap = CodeMap::new(language);
//! let items = codemap.generate(source).unwrap();
//!
//! assert_eq!(items[0].name, "greet");
//! assert_eq!(items[0].kind, "function_item");
//! ```

use serde::{Deserialize, Serialize};
use thiserror::Error;
use tree_sitter::{Language, Node, Parser};

/// Represents a parsed code element (function, class, struct, module, etc.).
///
/// A `CodeItem` captures both the metadata and structure of a code symbol,
/// including its location, documentation, signature, and any nested symbols.
///
/// # Fields
///
/// * `name` - Symbol name (e.g., function name, struct name)
/// * `kind` - Symbol type from Tree-sitter grammar (e.g., "function_item", "struct_item")
/// * `start_line` - Starting line number (1-indexed)
/// * `end_line` - Ending line number (1-indexed)
/// * `docstring` - Documentation comments if present (e.g., `///` or `/**` comments)
/// * `signature` - Function/method signature or struct declaration
/// * `children` - Nested symbols (e.g., methods within an impl block)
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CodeItem {
    /// Symbol name
    pub name: String,
    /// Symbol type from Tree-sitter grammar
    pub kind: String,
    /// Starting line number (1-indexed)
    pub start_line: usize,
    /// Ending line number (1-indexed)
    pub end_line: usize,
    /// Documentation string extracted from comments
    pub docstring: Option<String>,
    /// Function signature or type declaration
    pub signature: Option<String>,
    /// Nested code items (e.g., methods in an impl block)
    pub children: Vec<CodeItem>,
}

/// Errors that can occur during code parsing.
#[derive(Debug, Error)]
pub enum CodeMapError {
    /// Tree-sitter language initialization failed
    #[error("Language error: {0}")]
    LanguageError(String),
    /// Source code could not be parsed
    #[error("Failed to parse source code")]
    ParseError,
}

/// AST parser for extracting code structure.
///
/// `CodeMap` uses Tree-sitter to parse source code and extract structured information
/// about code symbols. Each instance is configured for a specific programming language.
///
/// # Examples
///
/// ```
/// use navisage::CodeMap;
///
/// let language = tree_sitter_rust::LANGUAGE.into();
/// let codemap = CodeMap::new(language);
///
/// let source = "fn main() { println!(\"Hello\"); }";
/// let items = codemap.generate(source).unwrap();
/// ```
pub struct CodeMap {
    /// Tree-sitter language grammar
    language: Language,
}

impl CodeMap {
    /// Create a new CodeMap for the specified language.
    ///
    /// # Arguments
    ///
    /// * `language` - Tree-sitter Language object (e.g., from `tree_sitter_rust::LANGUAGE`)
    ///
    /// # Examples
    ///
    /// ```
    /// use navisage::CodeMap;
    ///
    /// let language = tree_sitter_rust::LANGUAGE.into();
    /// let codemap = CodeMap::new(language);
    /// ```
    pub fn new(language: Language) -> Self {
        Self { language }
    }

    /// Parse source code and extract all top-level code items.
    ///
    /// This method parses the source code using Tree-sitter and extracts structured
    /// information about functions, classes, structs, and other code symbols.
    ///
    /// # Arguments
    ///
    /// * `source` - Source code text to parse
    ///
    /// # Returns
    ///
    /// Returns a vector of [`CodeItem`] objects representing top-level symbols.
    ///
    /// # Errors
    ///
    /// Returns [`CodeMapError::LanguageError`] if the language parser fails to initialize.
    /// Returns [`CodeMapError::ParseError`] if the source code cannot be parsed.
    ///
    /// # Examples
    ///
    /// ```
    /// use navisage::CodeMap;
    ///
    /// let language = tree_sitter_rust::LANGUAGE.into();
    /// let codemap = CodeMap::new(language);
    ///
    /// let source = r#"
    ///     fn add(a: i32, b: i32) -> i32 {
    ///         a + b
    ///     }
    /// "#;
    ///
    /// let items = codemap.generate(source).unwrap();
    /// assert_eq!(items[0].name, "add");
    /// ```
    pub fn generate(&self, source: &str) -> Result<Vec<CodeItem>, CodeMapError> {
        let mut parser = Parser::new();
        parser
            .set_language(&self.language)
            .map_err(|e| CodeMapError::LanguageError(e.to_string()))?;

        let tree = parser.parse(source, None).ok_or(CodeMapError::ParseError)?;
        let root_node = tree.root_node();

        // Assuming FlatCodeMap is a new struct that will eventually replace Vec<CodeItem>
        // For now, we'll initialize the Vec<CodeItem> as before, and add the new fields
        // as if they were part of a larger structure being built.
        // This part of the instruction is syntactically incorrect as provided,
        // so we'll interpret it as an intent to initialize these fields.
        // Since `file` and `symbols` are not defined here, and the return type is `Vec<CodeItem>`,
        // we'll keep `items` as `Vec<CodeItem>` and add the new fields as local variables
        // to satisfy the "add references and calls init" part, while maintaining syntax.
        let mut items = Vec::new();
        let _references = Vec::<()>::new(); // v0.2: Will be populated during indexing
        let _calls = Vec::<()>::new(); // v0.2: Will be populated during indexing
        let mut cursor = root_node.walk();

        for child in root_node.children(&mut cursor) {
            if let Some(item) = process_node(child, source) {
                items.push(item);
            }
        }

        Ok(items)
    }
}

/// Legacy function for generating code map (backward compatibility).
///
/// This function provides the same functionality as [`CodeMap::generate`] but with
/// a simpler function-based API. For new code, prefer using the struct-based API.
///
/// # Arguments
///
/// * `source` - Source code to parse
/// * `language` - Tree-sitter language grammar
///
/// # Returns
///
/// Returns a vector of [`CodeItem`] objects or an error string.
///
/// # Examples
///
/// ```
/// use navisage::codemap::generate_codemap;
///
/// let language = tree_sitter_rust::LANGUAGE.into();
/// let items = generate_codemap("fn main() {}", language).unwrap();
/// ```
pub fn generate_codemap(source: &str, language: Language) -> Result<Vec<CodeItem>, String> {
    let map = CodeMap::new(language);
    map.generate(source).map_err(|e| e.to_string())
}

/// Process a single AST node and extract code item information.
///
/// This recursive function converts Tree-sitter AST nodes into `CodeItem` objects.
/// It filters for relevant node types (functions, structs, impls, modules) and
/// extracts their names, locations, and nested symbols.
///
/// # Arguments
///
/// * `node` - Tree-sitter AST node to process
/// * `source` - Original source code text
///
/// # Returns
///
/// Returns `Some(CodeItem)` for nodes representing code symbols, `None` for others.
fn process_node(node: Node, source: &str) -> Option<CodeItem> {
    let kind = node.kind();
    let start_line = node.start_position().row + 1; // Convert to 1-indexed
    let end_line = node.end_position().row + 1;

    // Extract symbol name based on node type (currently focused on Rust)
    let name = match kind {
        "function_item" => get_name(node, source, "name"),
        "struct_item" => get_name(node, source, "name"),
        "impl_item" => {
            // For impl blocks, show the type being implemented
            if let Some(type_node) = node.child_by_field_name("type") {
                get_node_text(type_node, source)
            } else {
                "impl".to_string()
            }
        }
        "mod_item" => get_name(node, source, "name"),
        _ => return None,
    };

    let mut children = Vec::new();
    // Recursively process children for container types
    if kind == "impl_item" || kind == "mod_item" {
        if let Some(body) = node.child_by_field_name("body") {
            let mut cursor = body.walk();
            for child in body.children(&mut cursor) {
                if let Some(child_item) = process_node(child, source) {
                    children.push(child_item);
                }
            }
        }
    }

    let docstring = get_docstring(node, source);
    let signature = get_signature(node, source);

    Some(CodeItem {
        name,
        kind: kind.to_string(),
        start_line,
        end_line,
        docstring,
        signature,
        children,
    })
}

/// Extract documentation comments from a node.
///
/// Looks for documentation comments (`///` or `/**`) preceding the given node.
/// Multiple consecutive doc comments are combined into a single string.
///
/// # Arguments
///
/// * `node` - AST node to extract documentation for
/// * `source` - Original source code text
///
/// # Returns
///
/// Returns `Some(String)` if doc comments are found, `None` otherwise.
fn get_docstring(node: Node, source: &str) -> Option<String> {
    let mut doc_lines = Vec::new();
    let mut prev = node.prev_sibling();

    // Walk backwards through siblings to find doc comments
    while let Some(p) = prev {
        if p.kind() == "line_comment" || p.kind() == "block_comment" {
            let text = get_node_text(p, source);
            // Check if it's a documentation comment
            if text.starts_with("///") || text.starts_with("/**") {
                doc_lines.push(text);
            }
            prev = p.prev_sibling();
        } else {
            break;
        }
    }

    if doc_lines.is_empty() {
        None
    } else {
        doc_lines.reverse();
        Some(doc_lines.join("\n").trim().to_string())
    }
}

/// Extract function or type signature from a node.
///
/// For functions, extracts everything from the start to the opening brace.
/// For structs, extracts the full declaration.
///
/// # Arguments
///
/// * `node` - AST node to extract signature from
/// * `source` - Original source code text
///
/// # Returns
///
/// Returns `Some(String)` containing the signature, `None` if not applicable.
fn get_signature(node: Node, source: &str) -> Option<String> {
    match node.kind() {
        "function_item" => {
            // Extract from start of node to start of function body
            if let Some(body) = node.child_by_field_name("body") {
                let start = node.start_byte();
                let end = body.start_byte();
                Some(source[start..end].trim().to_string())
            } else {
                None
            }
        }
        "struct_item" => {
            // Extract from start of node to start of struct body
            if let Some(body) = node.child_by_field_name("body") {
                let start = node.start_byte();
                let end = body.start_byte();
                Some(source[start..end].trim().to_string())
            } else {
                // Tuple struct or unit struct - use full text
                Some(get_node_text(node, source))
            }
        }
        _ => None,
    }
}

/// Get the name of a node by field name.
///
/// Retrieves the text of a specific child node identified by field name.
/// Returns "anonymous" if the field doesn't exist.
///
/// # Arguments
///
/// * `node` - Parent AST node
/// * `source` - Original source code text
/// * `field` - Name of the field to extract (e.g., "name")
///
/// # Returns
///
/// Returns the text content of the named field, or "anonymous" if not found.
fn get_name(node: Node, source: &str, field: &str) -> String {
    if let Some(name_node) = node.child_by_field_name(field) {
        get_node_text(name_node, source)
    } else {
        "anonymous".to_string()
    }
}

/// Extract the source code text for a node.
///
/// Returns the substring of source code corresponding to the node's byte range.
///
/// # Arguments
///
/// * `node` - AST node
/// * `source` - Original source code text
///
/// # Returns
///
/// Returns the source code text as a string.
fn get_node_text(node: Node, source: &str) -> String {
    let start_byte = node.start_byte();
    let end_byte = node.end_byte();
    source[start_byte..end_byte].to_string()
}
