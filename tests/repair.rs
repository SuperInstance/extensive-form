use extensive_form::backward::{backward_induction, equilibrium_path, solve_with_information};
use extensive_form::information::InformationStructure;
use extensive_form::node::NodeId;
use extensive_form::subgame::{find_subgames, is_subgame_perfect, spe_outcome};
use extensive_form::tree::GameTree;
use std::collections::HashMap;

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

fn grow(t: &mut GameTree, r: &mut Rng, depth: u64, decisions: &mut Vec<(NodeId, usize)>) -> NodeId {
    if depth == 0 || r.below(4) == 0 {
        return t.add_terminal(vec![r.below(5) as f64, r.below(5) as f64], "t");
    }
    let player = r.below(2) as usize;
    let id = t.add_decision(player, "d");
    let n = 1 + r.below(2) as usize;
    decisions.push((id, n));
    for _ in 0..n {
        let c = grow(t, r, depth - 1, decisions);
        t.add_action(id, "a", c);
    }
    id
}

/// Payoffs from `id` when everyone follows `s`.
fn play(t: &GameTree, s: &HashMap<NodeId, usize>, id: NodeId) -> Vec<f64> {
    let n = t.get_node(id).unwrap();
    if n.is_terminal() {
        n.payoffs().to_vec()
    } else {
        play(t, s, n.children[s[&id]])
    }
}

/// Every strategy profile of small random games, against the definition: in
/// every subgame, no player gains by any change of their whole plan.
#[test]
fn subgame_perfection_matches_the_definition() {
    let mut r = Rng(5);
    let mut rejected = 0;
    for _ in 0..300 {
        let mut t = GameTree::new("r");
        let mut d = Vec::new();
        let root = grow(&mut t, &mut r, 3, &mut d);
        t.root = Some(root);
        let mut profiles = vec![HashMap::new()];
        for &(id, n) in &d {
            profiles = profiles
                .iter()
                .flat_map(|p| {
                    (0..n).map(move |a| {
                        let mut q = p.clone();
                        q.insert(id, a);
                        q
                    })
                })
                .collect();
        }
        for s in &profiles {
            let want = d.iter().all(|&(at, _)| {
                (0..2).all(|player| {
                    let own = |id: &NodeId| t.get_node(*id).unwrap().player() == player;
                    profiles
                        .iter()
                        .filter(|q| q.iter().all(|(id, a)| own(id) || s[id] == *a))
                        .all(|q| play(&t, q, at)[player] <= play(&t, s, at)[player])
                })
            });
            assert_eq!(is_subgame_perfect(&t, s), Ok(want));
            rejected += usize::from(!want);
        }
        let solved = backward_induction(&t).unwrap();
        assert_eq!(is_subgame_perfect(&t, &solved.strategy), Ok(true));
    }
    assert!(rejected > 100);
}

#[test]
fn bad_trees_are_errors() {
    for bad in [f64::NAN, f64::NEG_INFINITY] {
        let mut t = GameTree::new("b");
        let d = t.add_decision(0, "d");
        let a = t.add_terminal(vec![bad, 0.0], "a");
        t.add_action(d, "a", a);
        assert!(backward_induction(&t).is_err());
    }
    let mut t = GameTree::new("loop");
    let a = t.add_decision(0, "a");
    let b = t.add_decision(1, "b");
    assert!(t.add_action(a, "x", b));
    assert!(t.add_action(b, "y", a));
    assert!(backward_induction(&t).is_err());
    assert!(find_subgames(&t).is_err());
    assert!(t.depth(a) <= 2);
    assert!(backward_induction(&GameTree::new("empty")).is_err());
}

#[test]
fn a_simultaneous_move_is_not_solved_as_sequential() {
    let mut t = GameTree::new("pennies");
    let root = t.add_decision(0, "p0");
    let a = t.add_decision(1, "a");
    let b = t.add_decision(1, "b");
    for (n, pay) in [(a, [1.0, -1.0]), (b, [-1.0, 1.0])] {
        let h = t.add_terminal(pay.to_vec(), "h");
        let l = t.add_terminal(vec![-pay[0], -pay[1]], "t");
        t.add_action(n, "H", h);
        t.add_action(n, "T", l);
    }
    t.add_action(root, "H", a);
    t.add_action(root, "T", b);
    let mut info = InformationStructure::new();
    info.add_set(1, vec![a, b], vec!["H".into(), "T".into()]);
    assert!(solve_with_information(&t, &info).is_err());
}

#[test]
fn chance_is_averaged_and_long_games_do_not_overflow() {
    let mut t = GameTree::new("c");
    let c = t.add_chance(vec![0.25, 0.75], "c");
    let a = t.add_terminal(vec![8.0, 0.0], "a");
    let b = t.add_terminal(vec![0.0, 4.0], "b");
    t.add_action(c, "a", a);
    t.add_action(c, "b", b);
    assert_eq!(spe_outcome(&t), Ok(vec![2.0, 3.0]));
    let r = backward_induction(&t).unwrap();
    assert_eq!(equilibrium_path(&t, &r), vec![c]);
    let long = GameTree::centipede_game(100_000, 1.0, 1.0).unwrap();
    assert!(backward_induction(&long).is_ok());
    assert!(find_subgames(&long).is_err());
    assert!(GameTree::centipede_game(usize::MAX, 1.0, 1.0).is_none());
}
