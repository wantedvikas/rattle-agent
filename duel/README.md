# duel: tests passed, Rattle said no

Eight everyday functions written by Claude. Each one looks right and passes its normal tests in plain Rust (`test.rs`, run with `rustc -C debug-assertions=on`). Rattle refused to build all eight. `breakers.rs` runs one input per draft that breaks it, and `breakers.txt` is its output:

| Function | Rust tests | Rattle | Breaking input |
|---|---|---|---|
| midpoint | pass | rejected | `midpoint(3000000000, 3000000000)` crashes |
| is_leap | pass | rejected | `is_leap(2000)` says false |
| pay (2% fee) | pass | rejected | `pay(1000, 0, 0, 150)`: 1 rupee vanishes |
| share (split bill) | pass | rejected | `share(101, 2)`: 102 paid for a 101 bill |
| is_sorted | pass | rejected | `is_sorted(&[])` crashes |
| checkout | pass | rejected | `checkout(100, 100, 10)` crashes |
| search (binary) | pass | rejected | `search(&[1, 3, 5], 0)` crashes |
| average | pass | rejected | `average(&[3000000000, 3000000000])` crashes |

`attempt1.log` is Rattle on the draft, `attempt2.log` on the fix (all eight proved). Rattle shows the goal it can't prove, not the breaking input; the inputs were found from those goals.

Watch it: https://wantedvikas.github.io/rattle-agent/duel.html
