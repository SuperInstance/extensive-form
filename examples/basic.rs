fn main() {
    use extensive_form::backward::{backward_induction, equilibrium_actions};
    use extensive_form::tree::GameTree;

    let mut tree = GameTree::new("Entry");
    let entrant = tree.add_decision(0, "Entrant");
    let out = tree.add_terminal(vec![0.0, 2.0], "Out");
    let incumbent = tree.add_decision(1, "Incumbent");
    let fight = tree.add_terminal(vec![-1.0, -1.0], "Fight");
    let share = tree.add_terminal(vec![1.0, 1.0], "Share");
    tree.add_action(entrant, "Stay out", out);
    tree.add_action(entrant, "Enter", incumbent);
    tree.add_action(incumbent, "Fight", fight);
    tree.add_action(incumbent, "Share", share);

    let result = backward_induction(&tree).unwrap();
    assert_eq!(equilibrium_actions(&tree, &result), ["Enter", "Share"]);
}
