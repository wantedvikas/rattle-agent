# duel: Claude vs Proof

Ten everyday functions. Claude wrote each one the quick way first, then fixed it until Rattle could prove it safe. Every `attemptN.log` is the real compiler output of that try, in order.

| Function | Bugs caught | Compiler runs |
|---|---|---|
| transfer | 2 (balance below zero, receiver overflow) | 2 |
| average | 3 (sum overflow, empty list divides by zero, length cast) | 3 |
| biggest | 1 (`items[0]` on an empty list) | 4 |
| percent | 2 (overflow, divide by zero) | 2 |
| discount | 2 (overflow, over 100% goes negative) | 2 |
| midpoint | 1 (`(lo + hi) / 2` overflow) | 3 |
| last | 1 (empty list) | 2 |
| countdown | 1 (`while i >= 0` never ends) | 2 |
| to_seconds | 1 (overflow) | 2 |
| share | 1 (zero people) | 2 |

Not counted as bugs: one syntax slip by Claude (`midpoint/attempt1.log`) and runs that only needed a loop invariant or a one-line proof (`biggest`). The drafts were written fast on purpose, without guards, to see what the compiler catches.

Check one yourself: `scripts/rcheck duel/midpoint`. Watch it: [Claude vs Proof](https://wantedvikas.github.io/rattle-agent/duel.html).
