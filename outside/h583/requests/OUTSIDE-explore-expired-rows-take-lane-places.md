OUTSIDE explore: from 125 expired rejected approaches on a ranked search loses rows of a live memory, and from 128 on it answers nothing

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h583 (explore, fields), for the source's statement O3.1 ("expiry ... reach[es] the data derived from it"). Build: the default branch at `4660e6fa98794ec18b45ca6887db35b3507e9959` (the tip at 20:04 UTC on 1 January), host x86_64, Rust 1.98.1. Branch `eid-outside/eid-1/outside-h583-fields`; the logs stand there under `outside/h583/` and on this host under `~/research/outside/h583/`.

**What I saw.** #2766 (landed 18:02 UTC today) gave the daemon's ranked search, `retrieval.query`, the expiry rule of a rejected approach. It applies the rule in `select` (`crates/daemon/src/query_route.rs`, `canonical_references` and `validate_claims`), behind the lexical lane's cut: the lane accepts at most `lexical_accepted` rows, 128 at `QueryRouteLimits::production()`, and an expired approach that the lane ranks ahead of a live memory holds one of the 128 until `select` drops it. So the rule "takes no place in the answer" holds for the answer's 32 rows and not for the lane's 128. With 124 expired approaches ahead of two live memories the search still answers both; with 125 it loses one row, with 126 one of the two memories, with 128 both, and the answer is empty.

**The run.** Test `h583_expired_sweep_prints_what_a_search_answers`, which I added to `crates/daemon/tests/query_route.rs` on my branch. It uses the fixture of the ticket's own test `forty_expired_records_hide_neither_live_one_at_the_production_limits` unchanged but for the count: two live memories (`live-1` "The gateway retries a zeta call once.", `live-2` "A zeta handler ends in Handler.") and E rejected approaches with the text of that test's `rejected_approach(NOW_MS)` ("Trigger: zeta zeta\nRejected strategy: zeta zeta\nRejection reason: zeta zeta\nExpires at: 1700000000000"). It searches `zeta` at the production limits a millisecond before the approaches expire (`before`) and at the instant they have (`at`), 31 runs each.

Command (release build; run twice, so the second column pair is the same build against itself):

`H583_RUNS=31 cargo test --release --locked -p daemon --test query_route h583_expired_sweep -- --nocapture --test-threads=1`

(At the branch's head a second test shares the prefix, so the filter there is `h583_expired_sweep_prints`; the figures below are of the branch's first commit, `63a588ae9d`, which holds the tip's code unchanged.)

What it printed, `at` lines (entries of the answer, the live memories it names, `degraded`, the lexical lane's status, median microseconds of run 1 and run 2):

| E expired | entries | live memories named | degraded | lexical lane | median µs, run 1 / run 2 |
| --- | --- | --- | --- | --- | --- |
| 0 | 4 | live-1, live-2 | false | Complete | 626 / 649 |
| 40 | 4 | live-1, live-2 | false | Complete | 3,892 / 3,899 |
| 96 | 4 | live-1, live-2 | false | Complete | 8,196 / 8,216 |
| 124 | 4 | live-1, live-2 | false | Complete | 10,273 / 10,296 |
| 125 | 3 | live-1, live-2 | true | Incomplete accepted_bound | 10,217 / 10,292 |
| 126 | 2 | live-2 | true | Incomplete accepted_bound | 10,170 / 10,338 |
| 127 | 1 | live-2 | true | Incomplete accepted_bound | 10,294 / 10,355 |
| 128 | 0 | none | true | Incomplete accepted_bound | 10,166 / 10,201 |
| 129 | 0 | none | true | Incomplete accepted_bound | 10,057 / 10,164 |
| 160 | 0 | none | true | Incomplete accepted_bound | 10,331 / 10,424 |
| 250 | 0 | none | true | Incomplete accepted_bound | 10,858 / 11,024 |

(Each memory stands in the answer with two entries, so 4 entries are the two memories whole.) The `before` lines answer 32 entries of the approaches, `truncated=true`, at every E from 40 on, as the ticket's test holds for 40.

The whole answer at E = 128, word for word, from the failing test below:

`{"degraded":true,"entries":[],"kind":"fused","lanes":{"dense":{"status":"undeclared"},"exact":{"status":"undeclared"},"lexical":{"reason":"accepted_bound","status":"incomplete"}},"truncated":false}`

A failing test on my branch holds the sentence where the lane cuts: `h583_as_many_expired_records_as_the_lexical_lane_accepts_hide_no_live_one` plants `lexical_accepted` (128) expired approaches beside the two live memories and expects both in the answer. At the tip: `assertion left == right failed ... left: {} right: {"live-1", "live-2"}`. Command: `cargo test --locked -p daemon --test query_route h583_as_many -- --nocapture`.

**What the agent and the person are told.** The search tool of Pi and OpenCode asks this route first (`searchThroughRoute`, `packages/opencode-plugin/src/tools/eidnara-search/route-search.ts`). For the answer above it returns no result with the one note that `degradedNote` makes of the lanes: "Memory: the fused ranking is degraded: lexical incomplete (accepted_bound)." A `ranked` answer ends the pass (`searchPass` in `execute.ts`), so the snapshot scan, which leaves expired approaches out before it ranks (`isSearchableMemoryRow` in `kernel-memory-search.ts`), is not run; I did not run that scan over this store. `accepted_bound` stands in no sentence of the README or of the system documents directly in `docs/`; two property catalogs under `docs/properties/` name it for the evaluator and for the route's bounds (corrected at 21:36 UTC: my first text said "of `docs/`"). Nothing says that the places went to records whose time has run out.

**Sentences that the run contradicts.** (1) The comment of the ticket's own test `an_expired_rejected_approach_takes_no_result_row_from_a_live_record`: "The contract's Find leaves an expired rejected approach out ahead of its cut at the limit (\"an expired memory never takes a place a live one would hold\", `docs/portable-contract.md`), and so does the route". The route does so for up to 124 expired approaches at the production limits. (2) `docs/search-projection.md`: "its row stays in the index and takes no place in the answer". True of the answer's rows; the place it takes is one of the lexical lane's 128, and from 128 on that is every place.

**What each request pays.** An expired approach is scanned, accepted, admitted, fused, then read from the store and parsed (`load_rejected_approach_summary`, `crates/kernel/src/claim_facts.rs`) and dropped, at every request, for as long as the store stands: "its row stays in the index". With none the search takes 0.63 ms; with 124 it takes 10.3 ms for the same four entries, about 78 µs for each expired approach ((10,273 - 626) / 124), and 3.1 ms more than the same 124 cost a millisecond earlier while they were live (7,205 µs), since then the validation stops at 33 survivors. Spread of the same build against itself: the two runs' medians differ by at most 3.5 percent (E = 0) and by less than 2 percent from E = 40 on.

**How a project comes to the count.** The memory tool stores each create of a rejected approach anew (README: "a rejected approach (`REJECTED_APPROACH`) is stored each time"). Each lives 90 days where the agent names no time. None leaves the store or the index when it expires. From that day the tool's `get`, the list and every search no longer show it (its `get` answers `missingObjectIds`; see the finding OUTSIDE-explore-born-expired), so a later session has no way to learn its id; a revise or an archive of an id that the agent still holds is applied. An agent that meets the same dead end in a later session creates the approach again, and the same create is stored as a second row. So the count of expired approaches of a project only grows, but for those that an agent archives by an id it kept. (Corrected at 21:32 UTC: my first text said that the tool can no longer revise or archive an expired approach. A run shows that it can: `h583-born-expired.test.ts`, its last test, 91 days behind a create: `get` answered `missingObjectIds`, a revise `"outcome":"applied"`, an archive `"outcome":"applied"`, and the same create again `"outcome":"applied"` with 2 rows standing.)

**Limits.** The fixture's text is made so that every expired approach outranks the live memories in the lexical lane (six `zeta` against one). I did not measure how often a real project has 125 expired approaches that rank ahead of a live memory for a query's words. The fixture declares no dense lane; at production the dense lane (k = 64) can bring a live memory back where its vector is among the 64 nearest. The run is the in-process fixture of the daemon's tests, not a daemon behind its socket; times are of this host, a release build, 31 runs.

**The idea from another field, and what I would change, smallest first.**

1. A database applies a visibility check inside the scan, ahead of the limit: PostgreSQL asks the heap whether a tuple is dead before an index entry counts toward `LIMIT`, Lucene collects through its live-documents bits, and pgvector's iterative scan goes on reading the index until enough rows pass the filter. Here: the lexical lane goes on accepting until `lexical_accepted` rows stand that final use can serve. The smallest form is a second pass: where `select` dropped n expired rows and the lane ended at `accepted_bound`, ask the lanes once more with `lexical_accepted` and `fused_union` wider by n. I measured a stand-in for it, the same search at limits wider by E (the test's `wider` lines): both live memories come back whole at every E, with `Complete`, for 10,463 µs at E = 125, 10,721 µs at E = 128, 13,627 µs at E = 160 and 20,885 µs at E = 250 (run 2: 10,474, 10,781, 13,697, 21,172). A second pass costs that on top of the first.
2. A database keeps a time to live as a typed column and drops what expired at compaction (Cassandra's cell TTL, RocksDB's TTL filter, a partial index over the live rows). Here: parse the `Expires at` line once, when the write is accepted, keep the instant as a number beside the decision, carry it into the projection's row, let the lane's own statement leave out what has expired, and let a rebuild, which every start of the daemon runs, not index it. Then a request pays the E = 0 line, 0.63 ms. I did not build this one; it needs a column in the Kernel store and in the projection.
3. A sentence in place of the word `accepted_bound` in the tool's note, and in `docs/search-projection.md` the count from which the sentence "takes no place in the answer" stops holding.

The same cut takes rows for every other state that `select` drops behind it; h469 showed it for records marked stale before the route had an expiry.

**Added at 21:20 UTC: the words the agent reads, by a run.** Test `packages/opencode-plugin/src/tools/eidnara-search/h583-what-the-agent-reads.test.ts` on my branch gives `searchThroughRoute` the answer at E = 128 word for word and packs its result as the search tool does (`packSearchResults`). Command: `bun test src/tools/eidnara-search/h583-what-the-agent-reads.test.ts` in `packages/opencode-plugin`. It printed:

`Memory: the fused ranking is degraded: lexical incomplete (accepted_bound).`

`No results found for "zeta" in the memories of /home/me/project.`

and `reads of the store behind the route's answer: 0`. The second sentence is the tool's own, and the run contradicts it: two memories of that project that stand say `zeta`.

**Added at 21:20 UTC: the dense lane.** The finding OUTSIDE-explore-dense-lane-cut runs the same store with a dense lane over made-up vectors: the dense lane (k of 64) is cut ahead of the expiry as well, and a live record that it alone can bring is lost from 64 expired approaches on, with both lanes `Complete` and `degraded: false`. The measured comparison of a prototype stands in OUTSIDE-explore-second-pass-prototype.

**Added at 21:34 UTC: which searches of the tool take this route, and what its other pass gives.** The plugins' search sends a query of up to 16 words through the route first (`MAX_QUERY_ATOMS`, `prepareExplicitQuery` in `eidnara-search/bounds.ts`: "Prose with more operands than the fused route takes goes to the snapshot scan alone"), so the cut meets the short queries and the ids. The scan is the tool's other pass, and it leaves expired approaches out before it ranks. Run, the second test of `h583-what-the-agent-reads.test.ts`, over the same kind of store in the plugin's fake Kernel (128 approaches of the sweep's text whose time has run out, and the two live memories): `H583 the scan: rows read 130; results 2: A zeta handler ends in Handler. | The gateway retries a zeta call once.` So for one store and one query the tool's first pass says "No results found" and its second pass, which is not run behind a `ranked` answer, would name both. A fourth small change follows from it, on the plugin's side alone: where the route's answer is `degraded` by `accepted_bound` and holds fewer results than the limit, run the scan as well. I did not build it.

**Added at 21:36 UTC: the tree already holds the property that this finding asks for, for another cause.** `docs/properties/lexical-retrieval/evidence/eligibility-before-accepted-slots.md` (#391 AC3): "bounded canonical eligibility batches run before accepted-slot or heap use", and of `admit_batches` in `crates/retrieval/src/lexical/retrieve.rs`: "An ineligible leader therefore consumes judgment work and no slot", held by the test `an_ineligible_leader_is_excluded_without_taking_an_accepted_slot`. That is the database's rule, the visibility check inside the scan, and the lexical lane keeps it for the Kernel's eligibility verdict; the dense lane judges each page that it scores in the same way. The expiry of a rejected approach, and with it a claim's stale or hidden state, is judged one stage later, in `select`, so a leader that has expired consumes a slot. This names the smallest home for a change that mends both lanes at once and needs no second pass: judge the expiry in that admission batch, so that an expired leader is excluded as an ineligible one is. It needs the claim's decision in the batch, which the lane does not read today (its candidates are source descriptors, `srcdesc:...`); my two prototypes go around that, and I did not build this one.

**Added at 22:14 UTC.** A change in the admission batch, like the typed field in the lanes, gives each survivor its position among the rows that stand; #2766's test holds the positions and scores that the lanes gave with the expired rows in place. The second pass keeps those. OUTSIDE-explore-second-pass-prototype says more of it.
