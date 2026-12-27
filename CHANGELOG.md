# Changelog

## 0.2.0

- `is_subgame_perfect` accepted every strategy. It now checks every one-shot deviation.
- NaN or minus infinity payoffs made the solver panic. They are now an error, as are loops, missing nodes and bad chance probabilities.
- Information sets were ignored silently. `solve_with_information` returns an error for imperfect information.
- `equilibrium_path` no longer takes the first branch of a chance node; `spe_outcome` gives expected payoffs.
- Breaking: the solving functions return `Result`; `add_action` returns `bool`; `centipede_game` and `simultaneous_game_info_sets` return `Option`.
- Licence is MIT.
