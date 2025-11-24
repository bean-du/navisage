//! Call graph builder and analysis
//!
//! This module builds call graphs showing caller/callee relationships between functions.
//! It uses the extracted calls from the indexer to construct a navigable graph.

use crate::model::{CallGraph, CallSite};
use surrealdb::sql::Thing;

/// Build a call graph for a given function symbol.
///
/// Returns a CallGraph showing all callers and callees of the function.
///
/// # Arguments
/// * `symbol_id` - Database ID of the function to analyze
/// * `calls` - All extracted call sites from the codebase
/// * `symbols` - All symbols for name resolution
///
/// # Returns
/// CallGraph with callers and callees populated
#[allow(dead_code)]
pub fn build_for_function(
    symbol_id: &Thing,
    calls: &[(Thing, Thing, usize, usize)], // (caller_id, callee_id, line, col)
) -> CallGraph {
    let mut callers = Vec::new();
    let mut callees = Vec::new();

    // Find all calls where this symbol is the callee (who calls me?)
    for (caller_id, callee_id, line, col) in calls {
        if callee_id == symbol_id {
            callers.push(CallSite {
                caller_symbol_id: caller_id.clone(),
                callee_symbol_id: symbol_id.clone(),
                file_id: caller_id.clone(), // TODO: Get actual file_id
                line: *line,
                column: *col,
            });
        }
    }

    // Find all calls where this symbol is the caller (who do I call?)
    for (caller_id, callee_id, line, col) in calls {
        if caller_id == symbol_id {
            callees.push(CallSite {
                caller_symbol_id: symbol_id.clone(),
                callee_symbol_id: callee_id.clone(),
                file_id: symbol_id.clone(), // TODO: Get actual file_id
                line: *line,
                column: *col,
            });
        }
    }

    CallGraph {
        symbol_id: symbol_id.clone(),
        callers,
        callees,
    }
}

/// Get all functions that call the specified function (callers).
///
/// # Arguments
/// * `symbol_id` - The function to find callers for
/// * `calls` - All call sites in the codebase
///
/// # Returns
/// Vector of caller symbol IDs
#[allow(dead_code)]
pub fn get_callers(symbol_id: &Thing, calls: &[(Thing, Thing, usize, usize)]) -> Vec<Thing> {
    calls
        .iter()
        .filter(|(_, callee_id, _, _)| callee_id == symbol_id)
        .map(|(caller_id, _, _, _)| caller_id.clone())
        .collect()
}

/// Get all functions called by the specified function (callees).
///
/// # Arguments
/// * `symbol_id` - The function to find callees for
/// * `calls` - All call sites in the codebase
///
/// # Returns
/// Vector of callee symbol IDs
#[allow(dead_code)]
pub fn get_callees(symbol_id: &Thing, calls: &[(Thing, Thing, usize, usize)]) -> Vec<Thing> {
    calls
        .iter()
        .filter(|(caller_id, _, _, _)| caller_id == symbol_id)
        .map(|(_, callee_id, _, _)| callee_id.clone())
        .collect()
}

/// Build a call chain (transitive calls) up to a specified depth.
///
/// This shows the full call stack: A calls B calls C, etc.
///
/// # Arguments
/// * `symbol_id` - Starting function
/// * `calls` - All call sites
/// * `max_depth` - Maximum depth to traverse (prevents infinite recursion)
///
/// # Returns
/// Vector of call chains (each chain is a Vec<Thing>)
#[allow(dead_code)]
pub fn build_call_chain(
    symbol_id: &Thing,
    calls: &[(Thing, Thing, usize, usize)],
    max_depth: usize,
) -> Vec<Vec<Thing>> {
    let mut chains = Vec::new();
    let mut current_chain = vec![symbol_id.clone()];

    build_chain_recursive(
        symbol_id,
        calls,
        max_depth,
        0,
        &mut current_chain,
        &mut chains,
    );

    chains
}

#[allow(dead_code)]
fn build_chain_recursive(
    current: &Thing,
    calls: &[(Thing, Thing, usize, usize)],
    max_depth: usize,
    depth: usize,
    current_chain: &mut Vec<Thing>,
    all_chains: &mut Vec<Vec<Thing>>,
) {
    if depth >= max_depth {
        all_chains.push(current_chain.clone());
        return;
    }

    let callees = get_callees(current, calls);

    if callees.is_empty() {
        // Leaf node - save the chain
        all_chains.push(current_chain.clone());
        return;
    }

    for callee in callees {
        current_chain.push(callee.clone());
        build_chain_recursive(
            &callee,
            calls,
            max_depth,
            depth + 1,
            current_chain,
            all_chains,
        );
        current_chain.pop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_callers() {
        let func_a = Thing::from(("symbol", "func_a"));
        let func_b = Thing::from(("symbol", "func_b"));
        let func_c = Thing::from(("symbol", "func_c"));

        let calls = vec![
            (func_a.clone(), func_b.clone(), 10, 5), // A calls B
            (func_c.clone(), func_b.clone(), 20, 8), // C calls B
        ];

        let callers = get_callers(&func_b, &calls);
        assert_eq!(callers.len(), 2);
        assert!(callers.contains(&func_a));
        assert!(callers.contains(&func_c));
    }

    #[test]
    fn test_get_callees() {
        let func_a = Thing::from(("symbol", "func_a"));
        let func_b = Thing::from(("symbol", "func_b"));
        let func_c = Thing::from(("symbol", "func_c"));

        let calls = vec![
            (func_a.clone(), func_b.clone(), 10, 5), // A calls B
            (func_a.clone(), func_c.clone(), 12, 8), // A calls C
        ];

        let callees = get_callees(&func_a, &calls);
        assert_eq!(callees.len(), 2);
        assert!(callees.contains(&func_b));
        assert!(callees.contains(&func_c));
    }
}
