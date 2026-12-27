# extensive-form

A pure-Rust library for **extensive-form games** with zero external dependencies.

## Features

- **Game trees** — Build arbitrary game trees with decision nodes, chance nodes, and terminal nodes
- **Backward induction** — Solve finite games via backward induction
- **Subgame perfect equilibrium (SPE)** — Find SPE via rollback
- **Information sets** — Describe imperfect information and check it against a tree. Games that need it are not solved
- **Sequential move analysis** — Full support for multi-stage games

## Modules

| Module | Description |
|---|---|
| `tree` | Game tree construction and traversal |
| `node` | Node types (decision, chance, terminal) |
| `information` | Information sets (described and checked, not solved) |
| `backward` | Backward induction solver |
| `subgame` | Subgame perfect equilibrium |

## Quick Start

```rust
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
```

A tree that is not a tree, or a payoff that is not finite, gives an error.

## Installation

```toml
[dependencies]
extensive-form = "0.2"
```

## Limitations

This is a 0.x research-grade crate: the API may change between minor versions, and it has not been independently audited. Where results are numerical, they are computed in floating point with tolerances, so validate against your own references before relying on them in production.

## Links

- API docs: https://docs.rs/extensive-form
- crates.io: https://crates.io/crates/extensive-form

## License

MIT
