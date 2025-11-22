// src/utils.rs
//! Utility functions and extensions for the navisage crate.

use surrealdb::sql::{Id, Thing};
use std::borrow::Cow;

/// Extension trait for SurrealDB `Thing` to extract clean IDs.
///
/// SurrealDB uses a `Thing` type with special characters (⟨⟩\) in its string representation.
/// This trait provides methods to extract clean UUID-like strings suitable for queries.
pub trait ThingExt {
    /// Extract a clean ID string, filtering out special characters.
    ///
    /// Removes all non-alphanumeric characters except hyphens, which are common in UUIDs.
    ///
    /// # Returns
    ///
    /// - `Cow::Borrowed` if the ID is already clean
    /// - `Cow::Owned` if filtering was needed
    ///
    /// # Examples
    ///
    /// ```ignore
    /// use navisage::utils::ThingExt;
    ///
    /// let thing = Thing { /* ... */ };
    /// let clean_id = thing.clean_id();
    /// ```
    fn clean_id(&self) -> Cow<'_, str>;
}

impl ThingExt for Thing {
    fn clean_id(&self) -> Cow<'_, str> {
        match &self.id {
            Id::String(s) => {
                // Check if string needs cleaning
                if s.chars().all(|c| c.is_alphanumeric() || c == '-') {
                    Cow::Borrowed(s.as_str())
                } else {
                    // Filter out special characters
                    let cleaned: String = s
                        .chars()
                        .filter(|c| c.is_alphanumeric() || *c == '-')
                        .collect();
                    Cow::Owned(cleaned)
                }
            }
            id => Cow::Owned(id.to_string()),
        }
    }
}

/// Clean an ID string by removing special characters.
///
/// This is a convenience function for cleaning raw ID strings without a `Thing`.
///
/// # Examples
///
/// ```
/// use navisage::utils::clean_id_string;
///
/// let id = "⟨symbol:123-abc⟩";
/// let clean = clean_id_string(id);
/// assert_eq!(clean, "symbol123-abc");
/// ```
pub fn clean_id_string(id: &str) -> String {
    id.chars()
        .filter(|c| c.is_alphanumeric() || *c == '-')
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clean_id_string() {
        assert_eq!(clean_id_string("abc-123"), "abc-123");
        assert_eq!(clean_id_string("⟨symbol:123⟩"), "symbol123");
        assert_eq!(clean_id_string("test⟨⟩\\"), "test");
    }
}
