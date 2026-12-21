# demo/sift

A small crate with two functions, `small` (keep the items below a limit) and `find` (index of a key), each with a contract. It comes from the example in Anthropic's Rattle skill (Apache-2.0).

## Try the bug

Change line 24 of `src/lib.rt` from `while i < items.len()` to `while i <= items.len()` and run `scripts/rcheck demo/sift`. The compiler refuses to build it ([broken.log](broken.log)):

    goal in_bounds-items, line 25 : loop-i.i < (length args.items.now)
    ERROR: Build did NOT complete successfully

It can't prove that `items[i]` stays inside the list, because when `i` equals the length it doesn't. Put `<` back and the build passes ([fixed.log](fixed.log)). No test had to find this: the proof did.
