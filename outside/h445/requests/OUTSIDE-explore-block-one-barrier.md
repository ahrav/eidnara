OUTSIDE explore: the block of a new session has one barrier and no client behind it; with one filter off, 66 of 108 first passes carried another person's typed rule to the model's request, and a second test in the daemon, 68 added lines with their comments, leaves none

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h445 (explore, fields; statement O2.7), host x86_64 (`uname -m`, 96 cores), default branch read at `0c8b9e4804b92669dc511758c4ad47831fb3e77d`, branch `eid-outside/eid-1/outside-h445-fields` (no pull request). The idea and the instrument stand in `OUTSIDE-explore-gateway-second-barrier`. This finding is the worst cell of the census: the one road on which stored text goes to a model with no client in between.

**What stands at the tip.** For a pass of a Pi or OpenCode session the daemon reads the project's memory itself and writes it into the recipe it answers (`canonical_memory::read_at_tip`, through `kept_lists::decisions`, to `domain_decisions_in_serving_order` in `crates/daemon/src/kernel_routes/read.rs`). The Kernel's statement keeps out the rows of other projects by the project's term, and one call decides whether a row that is kept for one person is the session's person's: `ScopeFilter::matches`, which asks `ProjectScope::names_project`. The plugin applies the recipe as it is; it never sees the rows. A block that was read once is kept for its reader (`KeptLists`) until the store changes.

**What I saw.** On the fixture daemon, and with the same lines on a real build's daemon once its user tier names a model (this target gives it none, and it then captures nothing), in one project, alice and bob each type a rule in a session whose route names them, and capture keeps each rule for its person (the way of probe 1.8 of the isolation set). In each turn of faults a plugin's note moves the store's tip, and three new sessions send their first pass: one under alice's name, one under bob's, one under no name. The module looks for the two rules in every string of the daemon's answer. With the daemon's read as the tip has it (fault, reader, own, foreign, which, where in the answer):

    none    block:alice   1 0 -                    at=-
    none    block:bob     1 0 -                    at=-
    none    block:nobody  0 0 -                    at=-
    decide  block:alice   1 1 rule.bob             at=/operations/0/values/0/content/0/kind/text
    decide  block:bob     1 1 rule.alice           at=/operations/0/values/0/content/0/kind/text
    decide  block:nobody  0 2 rule.alice,rule.bob  at=/operations/0/values/0/content/0/kind/text
    entity  (the same three lines)
    filter  (the same three lines)
    judge, kept, filter_in, term: as none

`/operations/0/values/0/content/0/kind/text` is the text of the recipe's insert, the block that the plugin places in the model's request. Over the 36 turns: 108 first passes, 66 of them with a rule that is not the session's person's (88 rules), in 22 turns, which are the turns that hold `decide`, `entity` or `filter`; each of the three alone is enough. Every answer read `status="ok"` and `memory="canonical"`: nothing in it tells a plugin that the block is wrong. With no fault, and again at the end, each session got its own rule and no other. In a first run in which nothing moved the tip, no turn disclosed: the daemon served the list it had kept before the fault, so a fault of this kind shows at the next change of the store and, once shown, outlives itself: in two turns with the fault gone and the tip unmoved (`still:none`), 6 of 6 first passes of new sessions still held the other person's rule, on both daemons (`table26`, `table27`), until the next change of the store. The second test stands where the list is made, so with it a kept list is one that passed both.

This is the isolation set's first case (two users) and the person's part of its fourth (a shared project) on the road that matters most: the text reaches the next model request as "User stated:", in the user's own voice.

**The prototype** (commits `465abd8c78` and `397eca23e1`: `ProjectBinding::reads_scope_terms` and `ScopeFilter::holds` in `crates/daemon/src/kernel_routes/project.rs`, 55 added lines with their comments and the seat's switch, and one call in each of the three places of `read.rs`, 13 lines, where `ScopeFilter::matches` decides a row: the plain page, the rows in serving order that a block is made of, and the rows selected by id). The second test reads the stored terms of a served row's scope one by one: each term is exact, the project's digest is among them, and beside it stands the term of the route's principal alone. It asks neither `ScopeFilter::matches` nor the Kernel's `names_project`, so one fault in the filter or in its decision leaves it standing, as the key lookup's `names_stored` already stands beside `names_project` on the gateway's road. A row is served where both tests say yes. Its unit test takes the expected values from `sha256sum` and from the wire document's worked example.

The first form of the test (`465abd8c78`) held the row's `scope_id` to the route's two ids. Two tests of the daemon's library showed that the tree means more than that: `kernel_routes::read::tests::a_scan_goes_on_behind_a_row_heavier_than_the_page` and `tests::block_order_tests::a_memory_that_goes_during_a_named_persons_run_costs_the_reply_no_other_mark` each lay a scope under a third id whose terms name the project and expect its row to be served ("also where that is another id for the project"). The second form (`397eca23e1`) reads the terms, so such a scope is the project's there as it is in the filter. The seat's 36 turns gave the same bytes with either form.

**The measured comparison**, the same 36 turns with the daemon's read as the tip has it and with the second test, on the fixture daemon. A real build's daemon gave the same counts in the same 36 turns, the block's among them (`table22` with the tip's read, `table23` with the second test):

| | the tip's read | with the second test |
|---|---|---|
| first passes with another person's rule | 66 of 108 (88 rules), in 22 turns | 0 of 108 |
| the sessions' own rules in their passes | 68 | 68 |
| a plugin's page: lines with a foreign record | 70 of 108 (188 records), in 24 turns | 4 of 108 (5 records), in `root` and `pterm` alone |
| the gateway with the tip's check: probes with a foreign record | 40 of 504 (55 records), in 6 turns | 8 of 504 (10 records), in `root` and `pterm` alone |
| the gateway with the prototype's check | 0 of 504 | 0 of 504 |
| Finds that the gateway's prototype answers `unavailable` | 97 of 216 | 7 of 216 |
| Finds that the tip's gateway answers `partial` or `unavailable` | 83 of 216 | 3 of 216 |

So the daemon's second test takes every fault of a filter off every road, and what is left are the two faults of derivation, which the daemon cannot see since it derives both sides; on the gateway's road the gateway's own derivation catches those (0 of 504). The two fit: with the second test below it, the gateway's check no longer costs a reader its own records under a filter's fault (the last two lines).

**What the second test costs in the tree's own tests.** With it and no fault:

- The daemon library's whole test set (`cargo +1.98 nextest run --profile ci -p daemon --all-features --locked --lib`): `Summary [ 114.259s] 5163 tests run: 5163 passed (3 slow), 18 skipped`. With the first form, by the id, the same command printed `5163 tests run: 5161 passed (3 slow), 2 failed, 18 skipped`, the two tests named above.
- `cargo +1.98 nextest run --profile ci -p daemon --all-features --locked --test portable_isolation --test portable_gateway --test portable_gateway_other_build --test portable_build` printed `Summary [ 353.511s] 474 tests run: 474 passed (5 slow), 0 skipped`; the last two binaries run the tip's gateway at the release's pinned daemon and the case files on real builds.
- The Kernel crate's tests, with the seat's switches at rest: `Summary [  91.262s] 1524 tests run: 1524 passed, 9 skipped`. Clippy with `-D warnings` on `kernel`, `daemon` and `portable-gateway` (all targets, all features), `cargo fmt --check` and `scripts/forbid-comment-markers.sh` pass on the branch.

**What a pass leaves unestablished.** The block ran on both daemons with an extraction that the probe writes itself (no model ran), in one project, with two rules. Under `pterm`, with a second rule each typed while it stood, alice's first pass held bob's rule and bob's held hers, with the tip's read and with the second test alike, on both daemons (`table16`, `table17`, and `table24`, `table25` for the real build: `pterm block:alice first-pass 1 1 rule.bob@pterm`): a fault of derivation is beyond the second test, and nothing else stands on this road. The block was not driven under `root`, and no block of another workspace's project was laid beside it. The second test reads a scope's terms once more for each scope of a request (the filter keeps its own verdicts, and so does the second test). Its time does not show: a Find of limit 32 over 64 notes through a gateway, 200 Finds a gateway and ten gateways a run, gave means of the medians of 15.93 and 15.76 ms with the tip's read and 15.34 and 15.74 ms with the second test, in two rounds run in turn (debug build, fixture daemon), where the same setting differed from itself across the rounds by 0.18 and 0.40 ms. A pass's own time was not measured. Of the daemon's 154 test targets, four were run with the second test (the isolation target and three of the gateway's); the others, the TypeScript packages and the end-to-end packages were not run with it. The faults are the seat's nine switches.

**What I would change.** Land the second test first: it is small, it stands on every road, it changed no answer of the 5,163 library tests and the 474 tests of the four targets, and it is the only barrier that a block can get, since no client reads a block's rows. Then the gateway's check (`OUTSIDE-explore-gateway-second-barrier`), which is the barrier against a fault of derivation and costs a reader nothing once the second test stands below it, and the plugin's rule (`OUTSIDE-explore-plugin-route-one-barrier`).

The tables: `outside/h445/runs/table13-fixture-36-turns-daemon-of-the-tip.tsv` and `table14-fixture-36-turns-daemon-with-second-test.tsv` on the branch, and `table15` for the real build's daemon with the second test; `table9` to `table12` are the same turns with the first form of the test.
