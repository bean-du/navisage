//! Language parser registry for multi-language support.
//!
//! This module manages Tree-sitter parsers for different programming languages,
//! controlled by feature flags for optimal binary size.

use tree_sitter::Language;
use std::collections::HashMap;

/// Registry of supported programming languages.
///
/// Maps file extensions to Tree-sitter language parsers. Languages are enabled
/// via feature flags to keep the binary size minimal when not all languages are needed.
///
/// # Examples
///
/// ```
/// use navisage::advanced::LanguageRegistry;
///
/// let registry = LanguageRegistry::new();
/// let extensions = registry.supported_extensions();
/// println!("Supported extensions: {:?}", extensions);
/// ```
pub struct LanguageRegistry {
    parsers: HashMap<&'static str, Box<dyn Fn() -> Language + Send + Sync>>,
}

impl LanguageRegistry {
    /// Create a new language registry with all enabled languages.
    ///
    /// Languages are included based on cargo feature flags:
    /// - `rust` - Always enabled
    /// - `python` - Python support
    /// - `javascript` - JavaScript support
    /// - `typescript` - TypeScript support
    /// - `go` - Go support
    /// - `java` - Java support
    /// - `c` - C support
    /// - `cpp` - C++ support
    pub fn new() -> Self {
        let mut parsers: HashMap<&'static str, Box<dyn Fn() -> Language + Send + Sync>> = HashMap::new();
        
        // Rust (always available)
        parsers.insert("rs", Box::new(|| tree_sitter_rust::LANGUAGE.into()));
        
        // Python
        #[cfg(feature = "python")]
        parsers.insert("py", Box::new(|| tree_sitter_python::LANGUAGE.into()));
        
        // JavaScript
        #[cfg(feature = "javascript")]
        {
            parsers.insert("js", Box::new(|| tree_sitter_javascript::LANGUAGE.into()));
            parsers.insert("jsx", Box::new(|| tree_sitter_javascript::LANGUAGE.into()));
            parsers.insert("mjs", Box::new(|| tree_sitter_javascript::LANGUAGE.into()));
            parsers.insert("cjs", Box::new(|| tree_sitter_javascript::LANGUAGE.into()));
        }
        
        // TypeScript
        #[cfg(feature = "typescript")]
        {
            parsers.insert("ts", Box::new(|| tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()));
            parsers.insert("tsx", Box::new(|| tree_sitter_typescript::LANGUAGE_TSX.into()));
        }
        
        // Go
        #[cfg(feature = "go")]
        parsers.insert("go", Box::new(|| tree_sitter_go::LANGUAGE.into()));
        
        // Java
        #[cfg(feature = "java")]
        parsers.insert("java", Box::new(|| tree_sitter_java::LANGUAGE.into()));
        
        // C
        #[cfg(feature = "c")]
        {
            parsers.insert("c", Box::new(|| tree_sitter_c::LANGUAGE.into()));
            parsers.insert("h", Box::new(|| tree_sitter_c::LANGUAGE.into()));
        }
        
        // C++
        #[cfg(feature = "cpp")]
        {
            parsers.insert("cpp", Box::new(|| tree_sitter_cpp::LANGUAGE.into()));
            parsers.insert("cc", Box::new(|| tree_sitter_cpp::LANGUAGE.into()));
            parsers.insert("cxx", Box::new(|| tree_sitter_cpp::LANGUAGE.into()));
            parsers.insert("hpp", Box::new(|| tree_sitter_cpp::LANGUAGE.into()));
            parsers.insert("hxx", Box::new(|| tree_sitter_cpp::LANGUAGE.into()));
        }
        
        Self { parsers }
    }
    
    /// Get a language parser for the given file extension.
    ///
    /// Returns `None` if the extension is not supported.
    ///
    /// # Examples
    ///
    /// ```
    /// # use navisage::advanced::LanguageRegistry;
    /// let registry = LanguageRegistry::new();
    /// if let Some(lang) = registry.get_language("rs") {
    ///     println!("Rust parser found");
    /// }
    /// ```
    pub fn get_language(&self, extension: &str) -> Option<Language> {
        self.parsers.get(extension).map(|f| f())
    }
    
    /// Get all supported file extensions.
    ///
    /// Returns a sorted list of extensions (without the leading dot).
    pub fn supported_extensions(&self) -> Vec<&'static str> {
        let mut extensions: Vec<_> = self.parsers.keys().copied().collect();
        extensions.sort();
        extensions
    }
    
    /// Check if a file extension is supported.
    ///
    /// # Examples
    ///
    /// ```
    /// # use navisage::advanced::LanguageRegistry;
    /// let registry = LanguageRegistry::new();
    /// assert!(registry.supports("rs"));
    /// ```
    pub fn supports(&self, extension: &str) -> bool {
        self.parsers.contains_key(extension)
    }
    
    /// Get statistics about supported languages.
    ///
    /// Returns counts of file extensions for each language family.
    pub fn language_stats(&self) -> LanguageStats {
        let mut stats = LanguageStats::default();
        
        for ext in self.parsers.keys() {
            match *ext {
                "rs" => stats.rust += 1,
                "py" => stats.python += 1,
                "js" | "jsx" | "mjs" | "cjs" => stats.javascript += 1,
                "ts" | "tsx" => stats.typescript += 1,
                "go" => stats.go += 1,
                "java" => stats.java += 1,
                "c" | "h" => stats.c += 1,
                "cpp" | "cc" | "cxx" | "hpp" | "hxx" => stats.cpp += 1,
                _ => stats.other += 1,
            }
        }
        
        stats
    }
}

impl Default for LanguageRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Statistics about supported languages.
///
/// Counts how many file extensions are supported for each language family.
#[derive(Debug, Default, Clone)]
pub struct LanguageStats {
    /// Number of Rust extensions (.rs)
    pub rust: usize,
    /// Number of Python extensions (.py)
    pub python: usize,
    /// Number of JavaScript extensions (.js, .jsx, .mjs, .cjs)
    pub javascript: usize,
    /// Number of TypeScript extensions (.ts, .tsx)
    pub typescript: usize,
    /// Number of Go extensions (.go)
    pub go: usize,
    /// Number of Java extensions (.java)
    pub java: usize,
    /// Number of C extensions (.c, .h)
    pub c: usize,
    /// Number of C++ extensions (.cpp, .cc, .cxx, .hpp, .hxx)
    pub cpp: usize,
    /// Number of other/unknown extensions
    pub other: usize,
}

impl LanguageStats {
    /// Calculate total number of supported extensions.
    pub fn total(&self) -> usize {
        self.rust + self.python + self.javascript + self.typescript + 
        self.go + self.java + self.c + self.cpp + self.other
    }
}
