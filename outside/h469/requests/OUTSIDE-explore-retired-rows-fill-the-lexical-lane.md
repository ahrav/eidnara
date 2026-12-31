OUTSIDE explore: behind a retirement that the projection has not caught up with, the ranked route's lexical lane keeps the retired rows ahead of its cut: at its scan bound the answer is empty and says degraded

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h469 (explore, fields), host x86_64, default branch at 77cc66a2066f25e6b247a503f3099ffd30109e1d, release build of the test. Statement O3.1, the window in which a retirement or a deletion has reached the kernel and not yet the index derived from it.

**What I saw.** The route never serves a retired row: the kernel refuses each (the tree's own cases hold that: "a retired row earns no lane position", "a retired row consumes no union slot"). But the lexical lane keeps a fixed number of matches by rank before the kernel judges any (`crates/retrieval/src/lexical/retrieve.rs`, head of the file: "One request keeps at most `RetrievalBounds::scan_rows` distinct lexical matches across all of its probes", `IncompleteReason::ScanBound`: "lower-ranked hits were never seen"). Where the retired rows that still stand in the projection rank ahead of the live ones and number the bound, the kept matches are retired rows alone, the kernel refuses them all, and the live rows behind them are never judged. The dense lane is built the other way (`crates/retrieval/src/dense/candidates.rs`, head of the file: "the kernel judges them best first in bounded batches before any is admitted, until the pool holds `R` eligible rows or the winners run out. A rejected row takes no place in the pool and never ends the scan").

**The run.** `crates/daemon/tests/h469_route_lag.rs` on the branch `eid-outside/eid-1/outside-h469-fields`, over the fixture of the tree's own `query_route` tests: two live records whose summary holds `zeta` once in a sentence of seventeen words; `retired` records whose summary is `zeta zeta zeta <n>`, which the lexical ranking puts ahead of both; the projection built over all of them; then each of those records retired in the kernel by the fixture's `retire`, which leaves the projection's rows in place; the query `zeta`; the fixture's limits but for `lexical_scan_rows`; no dense lane, no exact lane. Each record stands in the projection as two rows, so the two live records are four entries. Command:

`cargo test --release --locked -p daemon --test h469_route_lag -- --ignored --nocapture` (`test result: ok. 1 passed`)

| scan bound (`lexical_scan_rows`) | retired records (two rows each) | live entries in the answer | `degraded` | lexical lane |
|---|---|---|---|---|
| 8 | 0 | 4 of 4 | false | complete |
| 8 | 2 | 4 of 4 | false | complete |
| 8 | 4, 6, 8, 12, 16 | 0 of 4 | true | incomplete, `scan_bound` |
| 16 | 0, 2, 4, 6 | 4 of 4 | false | complete |
| 16 | 8, 12, 16 | 0 of 4 | true | incomplete, `scan_bound` |
| 256 | 0, 2, 4, 6, 8, 12, 16 | 4 of 4 | false | complete |

One line as printed: `h469-route scan_rows=8 retired=4 live=0 of 2 retired_in_answer=0 entries=0 degraded=true truncated=false lanes={"dense":{"status":"undeclared"},"exact":{"status":"undeclared"},"lexical":{"reason":"scan_bound","status":"incomplete"}} statuses=[Undeclared, Incomplete { reason: "scan_bound", also: [] }, Undeclared] ms=0.798` (the line's "of 2" counts records; the entries are rows). The answer loses every live entry exactly where the retired rows number the bound (8 rows at a bound of 8, 16 at 16), and holds no retired one.

**What it means for the product.** Production's bound is 4,096 (`QueryRouteLimits::production`, `lexical_scan_rows`). So the case needs 4,096 rows of retired or deleted sources that hold a word of the query, rank ahead of the live rows and still stand in the projection: the messages of a deleted session (class `messages`), a project's memory deleted whole, or the sources that one sweep ends at their retention, asked about before the projection has caught up. The search tool then answers no memory and reads no stored row: it goes to the scan of the stored rows only for the terminals `disabled` and `lane_unavailable` (`route-search.ts`), not for a degraded answer. Run through the tool's entry with the route's answer of the cells above (no entry, `degraded`, the lexical lane `incomplete` at `scan_bound`) over the tree's fake kernel, which holds two live memories of the word (`bun test src/tools/eidnara-search/h469-stale-places.test.ts -t "the tool's words"` from `packages/opencode-plugin`; at the branch's commit 2ea0515cc6, whose `route-search.ts` is the default branch's): the one call is `retrieval.query`, and the answer is, word for word:

```
Memory: the fused ranking is degraded: lexical incomplete (scan_bound).

No results found for "zeta" in the memories of /tmp/h469.
```

**What a pass leaves unestablished.** The fixture has no dense lane; an installation with ranked search has one, and by its own rule it would still answer its neighbours, so the loss there is of the lexical lane's share and the answer is degraded, not empty. I did not run production's bound: the fixture's own bounds (64 rows a commit for its materializer, 64 references a hold) end at 16 retired records (`Unadmitted { references: 69, encoded_bytes: 1506 }` at 24). I did not measure how long the window is on a daemon; seat h418 measured how fast a deletion reaches the captured sources.

**What I would change.** Give the lexical lane the dense lane's rule. For the probes it ranks, the lane already holds every match in memory before it cuts (`scan_ranked` reads the matches of each ranked probe, up to `lexical_rank_budget`, 15,000 in production, and only then keeps `scan_rows` of them), and admission judges lazily, until `max_accepted` rows are accepted. So the cut could bound the rows that admission judges and not the rows the scan keeps: read on in rank order past refused rows until the accepted rows fill, the ranked matches end or a bound on judged rows is met. The run's last row is that rule at a small size: with a bound of 256 the 32 retired rows are judged first and the four live entries are answered (7.2 ms against 6.3 ms with none retired). Or, smaller and in the tool alone: read the stored rows where the ranked answer holds no memory and its lexical lane says `scan_bound`.

**A further avenue, one line.** By the same reading a row that the kernel refuses for another reason stands among the kept matches as well and no catch-up ever removes it: the rows of every other project of the data home (one projection a data home, and the lane's statements name no project). The numbers above are what prompted it (0 of 4 live entries once 8 refused rows rank ahead at a bound of 8); it belongs under the statements on isolation and I did not run it.

**The smaller change, built.** The commit "Prototype (outside seat h469): an empty ranking whose lexical lane stopped at its scan bound goes to the stored rows" (b58c34a0c9) on the branch: `route-search.ts` (+19) answers a fallback with the reason `scan_bound` where the ranking holds no memory decision and the lexical lane is `incomplete` at `scan_bound`, and `execute.ts` (+4, -2) says so in the answer's first line. The same call of the tool as above, before and with it:

| | calls | memories answered | first line |
|---|---|---|---|
| the default branch's `route-search.ts` | `retrieval.query` | 0 of 2 | "Memory: the fused ranking is degraded: lexical incomplete (scan_bound)." |
| with the prototype | `retrieval.query`, `kernel.read`, `kernel.chain` | 2 of 2 | "Memory: the ranking held no memory and its lexical lane stopped at its scan bound, so rows that the store no longer serves can stand ahead of the ones it does; this answer reads the stored rows." |

A case in `route-search.test.ts` holds it with a control: a lane that is `incomplete` for `common_terms` keeps its empty ranking as the answer. The case fails on the default branch's `route-search.ts` (`0 pass 1 fail`) and passes with the prototype; the directory's tests `370 pass 0 fail`, the package's suite `7822 pass 0 fail`, the Pi plugin's `1835 pass 0 fail`, `bun run typecheck` and `bun run lint` exit 0. It is the tool's share alone: it serves the memory search where the ranking is empty, costs one read of the stored rows there, and leaves a ranking that the retired rows only thinned as it is; the cause stands with the lane.

**A trial of the lane's side, not on the branch.** One line of `crates/retrieval/src/lexical/retrieve.rs`: `scan` hands `scan_ranked` the rank budget in the place of the scan bound, so the lane keeps every ranked match and admission judges on past the refused rows (`outside/h469/trial-lane-rank-budget.patch`). With it the run above is full in every cell: 4 of 4 live entries at bounds of 8 and 16 with 4 to 16 retired records, `complete`, not degraded, 6.7 to 7.2 ms against 6.3 ms with none retired (`trial-route-lag-rank-budget`). It is no prototype, because the tree holds the rule it breaks as its own: of the retrieval crate's tests 435 pass and 18 fail, and of the daemon's four route test programs 64 pass and 1 fails (`each_bound_saturates_before_its_protected_work`). The 18 are the lexical lane's cases of its bound, among them by name `a_dead_row_inside_the_window_still_counts_toward_the_bound`, `tombstoned_rows_inside_the_scan_bound_are_dropped_without_replacement`, `dead_rows_inside_a_distinct_rank_probe_keep_their_window_slots` and `dead_rows_in_a_large_tie_group_keep_their_window_slots` (`crates/retrieval/tests/lexical_retrieval.rs`). So that a dead row keeps its slot is a rule the lane was built to, for a row that the projection itself holds as dead; the run above is what the same rule costs where the row is dead in the kernel and not yet in the projection. A change of the lane would be a bound on the rows it judges beside the bound on the rows it keeps, and those cases would have to say which of the two they hold.
