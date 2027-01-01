OUTSIDE explore: the lift's part alone, as a patch with its cases, for the page of row 947

## What I need

Nothing. This is an outside seat's finding for the lead, behind the ruling of 02:22 UTC that a helper's page for ticket #2624 lands the lift's part of the prototype.

## What I have

Seat h486 (explore, fields), 1 January 2027, branch `eid-outside/eid-1/outside-h486-fields` at `fd87606bac`. The ruling takes the refused lift as work and the two other lines as a row, and the prototype's commits hold the three lines together. So the lift's part now stands alone, built on the tip's product code and run there, as one patch: `outside/h486/lift-alone.patch` on the branch (also `~/research/outside/records/lift-alone.patch`). I wrote no line on a ticket's branch.

What the patch holds, against the tip (`git diff --numstat`; it applies to `origin/main` at `479679e536` and at `103c6626f2`: `git apply --cached --check` in a scratch index exits 0):

- `crates/daemon/src/history_open_items.rs` (+27): `unconfirm_lifts`, which words a `Lifted` line as `Unconfirmed lift (key): …` where the claims that its segment stores hold no evidence of a lift for its key, and six lines of module text.
- `crates/daemon/src/history_summarizer_validate.rs` (+16): the validator words such lines so in `content` and `<p1>` to `<p4>`, behind the claims.
- `crates/daemon/src/history_summarizer_citations.rs` (+11 -1): `check_claim_set` drops the claim of a refused lift whole (a claim whose offered anchor reads as a `Lifted` line and is not kept).
- `crates/daemon/src/history_open_items_tests.rs` (+29 -16): the expectations that read a refused lift: its line as an unconfirmed one (2 places), and that a refused lift stores no claim (6 places).
- No line of the prompt, of the renderer, or of a constraint's or a decision's path; +54 -1 production lines.

The two cases the ruling names are on the branch as they stand, and they hold under the patch alone:

- `a_lifted_line_is_served_as_the_users_lift_only_where_it_lifts` (`crates/daemon/src/outside_h486_constraint_set_tests.rs`): the sixteen places; the `Lifted` line in its form in 1 of 31 cells (`records/lift-alone-lifted.txt`).
- `the_request_behind_a_refused_lift_tells_of_no_lift` (same file): two folds through the production handler; behind a tool's words the request and the next rebuilt baseline hold `Constraint (policy.baseline-fixes): …` and `Unconfirmed lift (policy.baseline-fixes): …`, no line of the form `Lifted` and no value of the key; the typed lift's three lines are as at the tip (`records/lift-alone-lift-request.txt`). Its first fold carries a constraint's claim only where the build needs one (`a_set_needs_its_claim`), so the case reads the tip, the patch and the whole prototype alike.
- A third, through a daemon process and a model child over the wire (`crates/daemon/tests/outside_h486_process.rs`, `a_daemon_process_tells_no_lift_that_it_refused`; `records/process-lift-alone.txt`): under the patch the sixth answer behind a tool's lift reads `["Constraint (policy.baseline-fixes): No product bug fixes during the baseline measurement.", "Unconfirmed lift (policy.baseline-fixes): The no-fixes rule is lifted; the user wants each bug fixed in its own pull request."]`, and behind the typed lift `["Constraint (…)", "[corrections: policy.baseline-fixes = fix each of these bugs in its own pull request @89]", "Lifted (…)"]`.

The runs on the tip's product code with the patch applied, word for word:

- `cargo test -p daemon --lib --locked history_open_items`: `55 passed; 4 failed; 1 ignored`. The four are the seat's cases on the two other lines, which the patch leaves as the tip has them; the 52 cases of `history_open_items_tests.rs`, the two cases above and the seat's limit case pass.
- `cargo test -p daemon --lib --locked history_summarizer`: `393 passed; 0 failed; 1 ignored`.
- `cargo test -p daemon --test outside_h486_process --features direct-host-fixture --locked`: `1 passed; 1 failed`: the lift's case passes, and the constraint's case fails as at the tip.
- `cargo clippy -p daemon --all-targets --all-features --locked -- -D warnings`: `Finished`, exit 0; `rustfmt --check` of the four files: no output.

What it leaves to the page: the catalog's sentence "a claim whose anchor violates an anchor rule … is kept and stores no anchor" (`docs/properties/summary-supersession/catalog.md`) and its evidence files, which state the rule that the patch changes for a `Lifted` anchor; the daemon crate's lib cases whole and its integration tests under the patch (not run; the whole prototype's lib cases ran whole, part 1 of the result table, row 9); a row that an earlier build stored, which keeps its line and its claim; and the count over real summaries, since the patch also drops the claim of a typed lift whose anchor the summarizer words wrongly, a lift that takes no effect at the tip either.
