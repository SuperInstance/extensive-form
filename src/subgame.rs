//! Subgame perfect equilibrium analysis.

use crate::backward::{self, BackwardResult, Strategy};
use crate::node::NodeId;
use crate::tree::GameTree;

/// A subgame starting at a given node.
#[derive(Clone, Debug)]
pub struct Subgame {
    /// The root node of this subgame.
    pub root: NodeId,
    /// All nodes in this subgame.
    pub nodes: Vec<NodeId>,
}

/// The most node entries [`find_subgames`] lists over all subgames.
pub const MAX_SUBGAME_ENTRIES: usize = 10_000_000;

/// The subgame at every decision node of a game of perfect information.
///
/// Errors if the tree is invalid or the lists would pass
/// [`MAX_SUBGAME_ENTRIES`].
pub fn find_subgames(tree: &GameTree) -> Result<Vec<Subgame>, String> {
    let order = tree.post_order()?;
    let mut size = std::collections::HashMap::new();
    let mut total = 0usize;
    for &id in &order {
        let node = tree.get_node(id).ok_or("node not found")?;
        let n: usize = 1 + node.children.iter().map(|c| size[c]).sum::<usize>();
        size.insert(id, n);
        if node.is_decision() {
            total += n;
            if total > MAX_SUBGAME_ENTRIES {
                return Err("the subgame lists would be too large".to_string());
            }
        }
    }

    let mut subgames = Vec::new();
    for &root in order.iter().rev() {
        if !tree.get_node(root).is_some_and(|n| n.is_decision()) {
            continue;
        }
        let mut nodes = vec![root];
        let mut next = 0;
        while next < nodes.len() {
            let node = tree.get_node(nodes[next]).ok_or("node not found")?;
            nodes.extend(&node.children);
            next += 1;
        }
        subgames.push(Subgame { root, nodes });
    }
    Ok(subgames)
}

/// Is the strategy a subgame perfect equilibrium of this game of perfect
/// information?
///
/// Uses the one-shot deviation principle: at no decision node may another
/// action give its player more, with everyone following the strategy below.
/// A difference within rounding (one part in 10^12) is a tie.
///
/// Errors if the tree is invalid or the strategy has no valid action for some
/// decision node.
pub fn is_subgame_perfect(tree: &GameTree, strategy: &Strategy) -> Result<bool, String> {
    let mut values = std::collections::HashMap::new();
    let mut perfect = true;
    for id in tree.post_order()? {
        let (value, action) = backward::node_value(tree, id, &values, Some(strategy))?;
        let node = tree.get_node(id).ok_or("node not found")?;
        if action.is_some() {
            let p = node.player();
            let slack = 1e-12 * value[p].abs();
            perfect &= node.children.iter().all(|c| {
                values
                    .get(c)
                    .is_some_and(|v: &Vec<f64>| v[p] <= value[p] + slack)
            });
        }
        values.insert(id, value);
    }
    Ok(perfect)
}

/// Compute a subgame perfect equilibrium via backward induction.
///
/// This is the primary entry point for finding SPE.
pub fn subgame_perfect_equilibrium(tree: &GameTree) -> Result<BackwardResult, String> {
    backward::backward_induction(tree)
}

/// The expected payoffs at the root under the equilibrium.
pub fn spe_outcome(tree: &GameTree) -> Result<Vec<f64>, String> {
    let result = subgame_perfect_equilibrium(tree)?;
    tree.root
        .and_then(|r| result.values.get(&r).cloned())
        .ok_or_else(|| "the tree has no root".to_string())
}

/// Solve, then check the answer with [`is_subgame_perfect`].
pub fn spe_with_rationality_check(tree: &GameTree) -> Result<(BackwardResult, bool), String> {
    let result = subgame_perfect_equilibrium(tree)?;
    let is_rational = is_subgame_perfect(tree, &result.strategy)?;
    Ok((result, is_rational))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::GameTree;

    #[test]
    fn test_find_subgames_simple() {
        let tree = GameTree::ultimatum_game(10.0);
        let subgames = find_subgames(&tree).unwrap();
        // Root (P1 decides), P2-high, P2-low = 3 subgames
        assert!(subgames.len() >= 3);
    }

    #[test]
    fn test_spe_ultimatum() {
        let tree = GameTree::ultimatum_game(10.0);
        let outcome = spe_outcome(&tree).unwrap();
        assert_eq!(outcome.len(), 2);
        assert!(outcome[0] > 0.0);
        assert!(outcome[1] > 0.0);
    }

    #[test]
    fn test_spe_rationality() {
        let tree = GameTree::ultimatum_game(10.0);
        let (_, rational) = spe_with_rationality_check(&tree).unwrap();
        assert!(rational);
    }

    #[test]
    fn test_centipede_spe() {
        let tree = GameTree::centipede_game(4, 1.0, 1.0).unwrap();
        let result = subgame_perfect_equilibrium(&tree).unwrap();
        let root = tree.root.unwrap();
        // SPE: Take immediately
        assert_eq!(result.strategy[&root], 0);
    }

    #[test]
    fn test_subgame_perfect_is_nash() {
        let tree = GameTree::ultimatum_game(10.0);
        let result = subgame_perfect_equilibrium(&tree).unwrap();
        let is_spe = is_subgame_perfect(&tree, &result.strategy).unwrap();
        assert!(is_spe);
    }

    #[test]
    fn test_spe_outcome_centipede() {
        let tree = GameTree::centipede_game(2, 1.0, 1.0).unwrap();
        let outcome = spe_outcome(&tree).unwrap();
        assert_eq!(outcome.len(), 2);
        // With 2 rounds: P1 prefers Pass (1.5) over Take (1.4), so P0 prefers Pass (1.5) over Take (0.7)
        assert!((outcome[0] - 1.5).abs() < 1e-10, "P0 gets {}", outcome[0]);
        assert!((outcome[1] - 1.5).abs() < 1e-10, "P1 gets {}", outcome[1]);
    }
}
