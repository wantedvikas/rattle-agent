---
name: rattle-agent
description: Write and prove Rattle programs from any machine. Use when the user wants a Rattle crate checked, a proof goal closed, or a bug that Rattle's compiler refused explained and fixed.
---

# rattle-agent

Rattle only runs on x86_64 Linux and its compiler takes hours to build, so it lives in a GitHub Codespace (see the repo README). You edit files locally and check them with `scripts/rcheck`.

## Before you start

1. Either `RATTLE_CODESPACE` is set (`gh codespace list` shows the name), or the user is on x86_64 Linux with Rattle built by `scripts/setup.sh`, and you run `RATTLE_LOCAL=1 scripts/rcheck`. If `rcheck` says neither is set, ask the user which one.
2. Read Anthropic's own skills once, from the codespace, and follow them: they hold the language rules, imports and tactics.

       gh codespace ssh -c "$RATTLE_CODESPACE" -- cat ~/rattle/skills/rattle/SKILL.md
       gh codespace ssh -c "$RATTLE_CODESPACE" -- cat ~/rattle/skills/antt/SKILL.md

   Locally, read `~/rattle/skills/rattle/SKILL.md` and `~/rattle/skills/antt/SKILL.md` directly.

   Any other Rattle file can be read the same way (`~/rattle/rattle/docs/GUIDE.md`, `~/rattle/rattle/tests/programs/...`).

## The loop

1. A crate is a folder with `BUILD.bazel`, `src/lib.rt`, `specs/Lib.antt`, `proofs/Lib.antt` and `proofs/Invariants.antt`. Copy `demo/sift` to start. Its `BUILD.bazel` depends on `//library/std` (rcheck builds inside Rattle's repo).
2. Run `scripts/rcheck path/to/crate`. Exit 0 means every proof holds.
3. Otherwise read each `goal NAME, line N : CLAIM` and the facts printed above it. Decide if the claim is TRUE:
   - **False:** it is a real bug in the code. Fix the code (or a too weak invariant), never the contract. Tell the user, in one line, what input would have broken it.
   - **True:** answer the goal in `proofs/` with the text rcheck prints, or add a lemma to `default_tactic`.
4. Repeat. Expect many runs; each takes seconds.

## Never

- Never get a pass by weakening an `ensures`, strengthening a `requires`, or adding `proved = False`, `unproved` or `axioms`, unless the user asked.
- Never claim a program is verified unless `rcheck` exited 0 on the files you show.
- Rattle is a research preview with known holes (its THREAT_MODEL.md). Don't call anything production-safe.
