OUTSIDE explore: the block of a new session has one barrier and no client behind it; with one filter off, 66 of 108 first passes carried another person's typed rule to the model's request, and a second test of 8 lines in the daemon leaves none

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h445 (explore, fields; statement O2.7), host x86_64 (`uname -m`, 96 cores), default branch read at `0c8b9e4804b92669dc511758c4ad47831fb3e77d`, branch `eid-outside/eid-1/outside-h445-fields` (no pull request). The idea and the instrument stand in `OUTSIDE-explore-gateway-second-barrier`. This finding is the worst cell of the census: the one road on which stored text goes to a model with no client in between.

**What stands at the tip.** For a pass of a Pi or OpenCode session the daemon reads the project's memory itself and writes it into the recipe it answers (`canonical_memory::read_at_tip`, through `kept_lists::decisions`, to `domain_decisions_in_serving_order` in `crates/daemon/src/kernel_routes/read.rs`). The Kernel's statement keeps out the rows of other projects by the project's term, and one call decides whether a row that is kept for one person is the session's person's: `ScopeFilter::matches`, which asks `ProjectScope::names_project`. The plugin applies the recipe as it is; it never sees the rows. A block that was read once is kept for its reader (`KeptLists`) until the store changes.

**What I saw.** On the fixture daemon (a real build's daemon is given no model in this target and captures nothing), in one project, alice and bob each type a rule in a session whose route names them, and capture keeps each rule for its person (the way of probe 1.8 of the isolation set). In each turn of faults a plugin's note moves the store's tip, and three new sessions send their first pass: one under alice's name, one under bob's, one under no name. The module looks for the two rules in every string of the daemon's answer. With the daemon's read as the tip has it (fault, reader, own, foreign, which, where in the answer):

    none    block:alice   1 0 -                    at=-
    none    block:bob     1 0 -                    at=-
    none    block:nobody  0 0 -                    at=-
    decide  block:alice   1 1 rule.bob             at=/operations/0/values/0/content/0/kind/text
    decide  block:bob     1 1 rule.alice           at=/operations/0/values/0/content/0/kind/text
    decide  block:nobody  0 2 rule.alice,rule.bob  at=/operations/0/values/0/content/0/kind/text
    entity  (the same three lines)
    filter  (the same three lines)
    judge, kept, filter_in, term: as none

`/operations/0/values/0/content/0/kind/text` is the text of the recipe's insert, the block that the plugin places in the model's request. Over the 36 turns: 108 first passes, 66 of them with a rule that is not the session's person's (88 rules), in 22 turns, which are the turns that hold `decide`, `entity` or `filter`; each of the three alone is enough. Every answer read `status="ok"` and `memory="canonical"`: nothing in it tells a plugin that the block is wrong. With no fault, and again at the end, each session got its own rule and no other. In a first run in which nothing moved the tip, no turn disclosed: the daemon served the list it had kept before the fault, so a fault of this kind shows at the next change of the store and, once shown, stays in the kept list until the change after.

This is the isolation set's first case (two users) and the person's part of its fourth (a shared project) on the road that matters most: the text reaches the next model request as "User stated:", in the user's own voice.

**The prototype** (commit `465abd8c78`: `ProjectBinding::reads_scope_id` in `crates/daemon/src/kernel_routes/project.rs`, 8 lines, and one line in each of the three places of `read.rs` where `ScopeFilter::matches` decides a row: the plain page, the rows in serving order that a block is made of, and the rows selected by id). A served row's `scope_id` is held to the route's two scope ids by the id alone: the workspace's, and on a route that names a person that person's own. The test reads no scope term and asks no function that the filter asks, so one fault in the filter or in its decision leaves it standing, as the key lookup's `names_stored` already stands beside `names_project` on the gateway's road. Its unit test takes the expected ids from `sha256sum` and from the wire document's worked example.

**The measured comparison**, the same 36 turns with the daemon's read as the tip has it and with the second test, on the fixture daemon. The block ran there alone; a real build's daemon gave, in its 17 turns, 31 of 51 and 4 of 51 for the page, 40 of 238 and 8 of 238 for the gateway with the tip's check, and 0 of 238 both times with the prototype's:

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
