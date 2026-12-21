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

Release-build results (overflow checks off) are in `breakers-release.txt`.

## Each function in detail

### midpoint ([midpoint/](midpoint/))

1. **Why the Rust tests pass.** The tests use small numbers: midpoint(0, 10), midpoint(3, 7), midpoint(100, 201), midpoint(8, 8). lo + hi never gets near the u32 limit of 4,294,967,295, so every test passes, even with overflow checks on.
2. **Why Rattle refuses to build it.** Rattle adds a proof goal for every + on a u32: the sum must stay below 2^32. lo and hi can be any u32, so it can't prove lo + hi fits, and it refuses to build: goal overflow_add-result, line 8 : (args.lo + args.hi) < (2 ^ 32). It never had to run the code to see this.
3. **Breaking input.** With overflow checks on: midpoint(3000000000, 3000000000) panics: attempt to add with overflow. The right answer, 3,000,000,000, fits in a u32 fine. Release build: Same input returns 852,516,352. The sum wraps around, so the 'middle' of 3 billion and 3 billion comes out smaller than both, breaking the contract lo ≤ result.
4. **The fix Rattle proved.** Never add the two bounds. Take the gap and add half of it to the smaller one: lo + (hi - lo) / 2 (and the mirror case when lo > hi). Rattle then proves both no overflow and lo ≤ result ≤ hi for every input.

### is_leap ([leap/](leap/))

1. **Why the Rust tests pass.** The tests are 2024, 2023, 1900, 1996 and 2100. The draft gets all five right, because none of them is a multiple of 400.
2. **Why Rattle refuses to build it.** The contract writes the real calendar rule: divisible by 4 and not by 100, or divisible by 400. Rattle has to prove the code equals that rule for every year. It can't, because the code drops the 'or divisible by 400' part: goal returns, line 7.
3. **Breaking input.** With overflow checks on: is_leap(2000) returns false. 2000 was a leap year (29 February 2000 existed). So do 2400 and 1600. Release build: Same: false. No crash, just a wrong answer, which is the kind tests rarely catch.
4. **The fix Rattle proved.** Add the missing rule: (year % 4 == 0 && year % 100 != 0) || year % 400 == 0. Rattle proves it matches the contract for every u32 year.

### pay ([fee/](fee/))

1. **Why the Rust tests pass.** The tests send 1000, 500, 100, 200, 2500 and 10000 and check that the three balances still add up. For all of those amounts the two fee formulas give the same number, so the totals match and every test passes.
2. **Why Rattle refuses to build it.** The contract says no money may appear or vanish: from + to + bank stays the same. The receiver is charged amount / 50 but the bank is given amount / 100 * 2. Rattle has to prove these are equal for every amount, can't, and refuses: goal returns, line 13.
3. **Breaking input.** With overflow checks on: pay(1000, 0, 0, 150): sender 850, receiver 147, bank 2. Total 999. The receiver was charged 3, the bank got 2, and 1 rupee vanished. Release build: Same result: 999. Every amount from 50 to 99 rupees past a hundred (150, 250, 1075...) loses a rupee.
4. **The fix Rattle proved.** Compute the fee once and use the same number on both sides: let fee = amount / 50; receiver gets amount - fee, bank gets fee. Rattle proves the total never changes.

### share ([split/](split/))

1. **Why the Rust tests pass.** The tests are share(100, 4) = 25, share(90, 3) = 30, share(1000, 3) = 333 and share(50, 0) = None. All of these round down or divide exactly, so they pass.
2. **Why Rattle refuses to build it.** The contract says the group never pays more than the bill: result * people ≤ bill. Rounding to the nearest rupee can round up, so Rattle can't prove it (goal returns, line 11). It also flags that bill + people / 2 can overflow.
3. **Breaking input.** With overflow checks on: share(101, 2) returns 51. Two people pay 102 for a 101 bill. Release build: Same: 51 each, 102 paid.
4. **The fix Rattle proved.** Round down: bill / people. Rattle proves nobody overpays. The rupee left over is for the app to handle, for example the last person pays it.

### is_sorted ([sorted/](sorted/))

1. **Why the Rust tests pass.** The tests check [1, 2, 3], [3, 1, 2], [5] and [2, 2, 9]. None of them is empty, so items.len() - 1 is always fine.
2. **Why Rattle refuses to build it.** items.len() - 1 is a subtraction on an unsigned number. Rattle needs to prove len ≥ 1 there and can't, because the list may be empty: goal overflow_sub-len, line 6 : 1 ≤ len.result.
3. **Breaking input.** With overflow checks on: is_sorted(&[]) panics: attempt to subtract with overflow. Release build: Still crashes: 0 - 1 wraps to the largest number, the loop runs, and items[0] on an empty list panics (index out of bounds).
4. **The fix Rattle proved.** Move the + 1 to the other side: while i + 1 < items.len(). Nothing is subtracted, and an empty list returns true. Rattle proves every index stays in bounds.

### checkout ([checkout/](checkout/))

1. **Why the Rust tests pass.** The tests are 1000 with 10% and a ₹50 coupon (850), 500 with a ₹100 coupon (400), 999 with 20% (800), and a coupon bigger than the price (None). The guard coupon > price looks like it covers the coupon case.
2. **Why Rattle refuses to build it.** The guard checks the coupon against the original price, but the coupon is taken off the discounted price. Rattle needs coupon ≤ price - price * off / 100 and can't prove it: goal overflow_sub-result-2, line 9.
3. **Breaking input.** With overflow checks on: checkout(100, 100, 10): 100% off then a ₹10 coupon. Panics: attempt to subtract with overflow. Release build: Same input returns ₹4,294,967,286. The customer gets a bill of 4.29 billion rupees.
4. **The fix Rattle proved.** Apply the discount first, then check the coupon against what is left: if coupon > after_off return None. Rattle proves the subtraction is always safe.

### search ([search/](search/))

1. **Why the Rust tests pass.** The tests search [1, 3, 5, 7, 9] for 5, 1, 9, 4 and 10, and search an empty list. Every key is inside the range or bigger than everything, so hi never has to go below 0.
2. **Why Rattle refuses to build it.** In the else branch hi = mid - 1 is an unsigned subtraction. Rattle needs mid ≥ 1 there and can't prove it: goal overflow_sub-hi-else-items-key, line 18 : 1 ≤ mid.result.
3. **Breaking input.** With overflow checks on: search(&[1, 3, 5], 0), a key smaller than every item: mid reaches 0, hi = 0 - 1 panics: attempt to subtract with overflow. Release build: Still crashes: hi wraps to the largest number, the loop goes on, and items[mid] panics (index out of bounds).
4. **The fix Rattle proved.** Use a half-open range: hi = items.len(), loop while lo < hi, and set hi = mid instead of mid - 1. Nothing is ever subtracted below 0. With a loop invariant (hi ≤ len) Rattle proves every index is in bounds and the loop ends.

### average ([average/](average/))

1. **Why the Rust tests pass.** The tests are [2, 4, 6], [], [70, 80, 90, 100] and [7]. The sums are tiny, so the u32 sum never overflows.
2. **Why Rattle refuses to build it.** sum += x is a + on a u32 inside a loop. Rattle can't prove the running sum stays below 2^32 (goal overflow_add-sum, line 10). It also flags the cast of the list length to u32 (goal cast-result).
3. **Breaking input.** With overflow checks on: average(&[3000000000, 3000000000]) panics: attempt to add with overflow. Release build: Same input returns 852,516,352: the average of two numbers that are both 3 billion comes out under 1 billion.
4. **The fix Rattle proved.** Check before adding: if sum > u32::MAX - x return None. Also return None when the list is too long for u32. Rattle proves the sum and the cast are safe.

Watch it: https://wantedvikas.github.io/rattle-agent/duel.html
