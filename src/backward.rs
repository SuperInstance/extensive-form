//! Backward induction solver for extensive-form games.

use crate::information::InformationStructure;
use crate::node::{NodeId, NodeType};
use crate::tree::GameTree;
use std::collections::HashMap;

/// Result of backward induction: optimal action at each decision node.
pub type Strategy = HashMap<NodeId, usize>;

/// Result of backward induction: optimal action and expected payoff.
#[derive(Clone, Debug)]
pub struct BackwardResult {
    /// Optimal action index at each decision node.
    pub strategy: Strategy,
    /// Expected payoffs at each node after solving.
    pub values: HashMap<NodeId, Vec<f64>>,
}

/// Solve a game of perfect information via backward induction.
///
/// Returns one subgame-perfect equilibrium (the first best action wins a tie)
/// and the expected payoffs at each node. Every decision node is treated as
/// observed: for information sets use [`solve_with_information`].
///
/// Errors if [`GameTree::post_order`] rejects the tree.
pub fn backward_induction(tree: &GameTree) -> Result<BackwardResult, String> {
    let mut values: HashMap<NodeId, Vec<f64>> = HashMap::new();
    let mut strategy: Strategy = HashMap::new();

    for id in tree.post_order()? {
        let (value, action) = node_value(tree, id, &values, None)?;
        if let Some(a) = action {
            strategy.insert(id, a);
        }
        values.insert(id, value);
    }

    Ok(BackwardResult { strategy, values })
}

/// Like [`backward_induction`], but first checks the information sets.
///
/// A set with more than one node means imperfect information, which this
/// solver does not support: it is an error.
pub fn solve_with_information(
    tree: &GameTree,
    info: &InformationStructure,
) -> Result<BackwardResult, String> {
    info.validate(tree)?;
    if info.sets.iter().any(|s| s.nodes.len() > 1) {
        return Err("imperfect information is not supported".to_string());
    }
    backward_induction(tree)
}

/// The value of a node whose children are already in `values`. At a decision
/// node the action is the one `fixed` gives, or else the best one.
pub(crate) fn node_value(
    tree: &GameTree,
    id: NodeId,
    values: &HashMap<NodeId, Vec<f64>>,
    fixed: Option<&Strategy>,
) -> Result<(Vec<f64>, Option<usize>), String> {
    let node = tree.get_node(id).ok_or("node not found")?;
    let child = |c: &NodeId| values.get(c).ok_or("child not solved");
    Ok(match &node.node_type {
        NodeType::Terminal { payoffs } => (payoffs.clone(), None),
        NodeType::Decision { player } => {
            let action = match fixed {
                Some(s) => *s
                    .get(&id)
                    .ok_or_else(|| format!("no action for node {id}"))?,
                None => {
                    let mut best = 0;
                    for (i, c) in node.children.iter().enumerate() {
                        if child(c)?[*player] > child(&node.children[best])?[*player] {
                            best = i;
                        }
                    }
                    best
                }
            };
            let c = node
                .children
                .get(action)
                .ok_or_else(|| format!("no such action at node {id}"))?;
            (child(c)?.clone(), Some(action))
        }
        NodeType::Chance { probabilities } => {
            let mut expected = vec![0.0; tree.num_players];
            for (prob, c) in probabilities.iter().zip(&node.children) {
                for (ev, v) in expected.iter_mut().zip(child(c)?) {
                    *ev += prob * v;
                }
            }
            if !expected.iter().all(|x| x.is_finite()) {
                return Err(format!("expected payoff overflows at node {id}"));
            }
            (expected, None)
        }
    })
}

/// The path from the root under the strategy. It ends at a terminal node, or at
/// the first chance node, since what happens there is not decided by anyone.
pub fn equilibrium_path(tree: &GameTree, result: &BackwardResult) -> Vec<NodeId> {
    let mut path = Vec::new();
    let mut current = tree.root;

    while let Some(node_id) = current {
        let Some(node) = tree.get_node(node_id) else {
            break;
        };
        path.push(node_id);
        if path.len() > tree.node_count() {
            break;
        }
        current = result
            .strategy
            .get(&node_id)
            .and_then(|&a| node.children.get(a).copied());
    }

    path
}

/// Get the action labels along the equilibrium path.
pub fn equilibrium_actions(tree: &GameTree, result: &BackwardResult) -> Vec<String> {
    equilibrium_path(tree, result)
        .iter()
        .skip(1)
        .filter_map(|&id| tree.get_node(id)?.incoming_action.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::GameTree;

    #[test]
    fn test_simple_backward() {
        let mut tree = GameTree::new("Simple");
        let root = tree.add_decision(0, "Choose");
        let left = tree.add_terminal(vec![1.0, 3.0], "L");
        let right = tree.add_terminal(vec![2.0, 1.0], "R");
        tree.add_action(root, "L", left);
        tree.add_action(root, "R", right);

        let result = backward_induction(&tree).unwrap();
        // P0 prefers R (payoff 2 > 1)
        assert_eq!(result.strategy[&root], 1);
        let root_val = &result.values[&root];
        assert!((root_val[0] - 2.0).abs() < 1e-10);
    }

    #[test]
    fn test_ultimatum_backward() {
        let tree = GameTree::ultimatum_game(10.0);
        let result = backward_induction(&tree).unwrap();
        // P2 should accept both offers (positive > 0)
        // P1 should offer low (keeps more)
        let root = tree.root.unwrap();
        let root_val = &result.values[&root];
        // P1 gets at least some positive payoff
        assert!(root_val[0] > 0.0);
    }

    #[test]
    fn test_centipede_backward() {
        let tree = GameTree::centipede_game(3, 1.0, 1.0).unwrap();
        let result = backward_induction(&tree).unwrap();
        let root = tree.root.unwrap();
        // In centipede, backward induction says Take immediately
        assert_eq!(result.strategy[&root], 0); // Take
    }

    #[test]
    fn test_equilibrium_path() {
        let mut tree = GameTree::new("Path");
        let root = tree.add_decision(0, "Root");
        let left = tree.add_terminal(vec![5.0, 0.0], "L");
        let right = tree.add_terminal(vec![0.0, 5.0], "R");
        tree.add_action(root, "L", left);
        tree.add_action(root, "R", right);

        let result = backward_induction(&tree).unwrap();
        let path = equilibrium_path(&tree, &result);
        assert_eq!(path.len(), 2);
        assert_eq!(path[0], root);
        assert_eq!(path[1], left); // P0 chooses L for payoff 5
    }

    #[test]
    fn test_multi_level_backward() {
        let mut tree = GameTree::new("Two Level");
        let root = tree.add_decision(0, "P0");
        let left = tree.add_decision(1, "P1-Left");
        let right = tree.add_decision(1, "P1-Right");
        let ll = tree.add_terminal(vec![3.0, 1.0], "LL");
        let lr = tree.add_terminal(vec![0.0, 2.0], "LR");
        let rl = tree.add_terminal(vec![2.0, 2.0], "RL");
        let rr = tree.add_terminal(vec![1.0, 3.0], "RR");

        tree.add_action(root, "L", left);
        tree.add_action(root, "R", right);
        tree.add_action(left, "L", ll);
        tree.add_action(left, "R", lr);
        tree.add_action(right, "L", rl);
        tree.add_action(right, "R", rr);

        let result = backward_induction(&tree).unwrap();
        // P1 at left: prefers R (payoff 2 > 1) → (0, 2)
        // P1 at right: prefers R (payoff 3 > 2) → (1, 3)
        // P0 at root: prefers right path (payoff 1 > 0) → (1, 3)
        assert_eq!(result.strategy[&root], 1); // R
    }
}
