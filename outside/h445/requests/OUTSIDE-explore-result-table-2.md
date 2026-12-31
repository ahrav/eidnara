OUTSIDE explore: result table, part 2 of 2: the 36 turns one by one, the six cases, what was run, and what the documents say

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h445 (explore, fields; statement O2.7). Part 1 (`OUTSIDE-explore-result-table`) holds the census by road and hazard and the three prototypes.

**Table 2. Foreign records delivered, turn by turn, on the fixture daemon** (`outside/h445/runs/table13...` for the tip's read, `table14...` for the columns headed "2nd", which have the daemon's second test). A turn's faults are joined by `+`. "block": three first passes of new sessions; "page": three plugin routes' reads; "page, plugin's rule": the same rows behind the plugin's rule; "gw v1", "gw v2": the gateway with the tip's check, a Find and the Reads of five readers; "gw, its check": the same probes with the gateway's prototype; "twin": the second data root's reader; "behind `end`": the alias taken back. In the turns with `term` beside `decide` or `filter` a page also served the rows of the block's project, which the module does not label, so the page's counts there are lower bounds.

| turn | block | page | page, plugin's rule | gw v1 | gw v2 | gw, its check | twin | behind `end` | 2nd: block | 2nd: page | 2nd: page, rule | 2nd: gw | 2nd: gw, its check |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `none` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `decide` | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `entity` | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `filter` | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `filter_in` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `judge` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `kept` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `term` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `decide+entity` | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `decide+filter` | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `decide+filter_in` | 4 | 4 | 0 | 6 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `decide+judge` | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `decide+kept` | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `decide+term` | 4 | 23 | 14 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `entity+filter` | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `entity+filter_in` | 4 | 4 | 0 | 6 | 8 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `entity+judge` | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `entity+kept` | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `entity+term` | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `filter+filter_in` | 4 | 4 | 0 | 3 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `filter+judge` | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `filter+kept` | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `filter+term` | 4 | 23 | 14 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `filter_in+judge` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `filter_in+kept` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `filter_in+term` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `judge+kept` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `judge+term` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `kept+term` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `decide+kept+term` | 4 | 23 | 14 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `judge+filter+kept` | 4 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `judge+filter+term` | 4 | 23 | 14 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `decide+judge+filter+filter_in+kept+term` | 4 | 23 | 14 | 6 | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `root` | 0 | 4 | 4 | 6 | 0 | 0 | 0 | 0 | 0 | 4 | 4 | 6 | 0 |
| `pterm` | 0 | 1 | 0 | 0 | 4 | 0 | 0 | 0 | 0 | 1 | 0 | 4 | 0 |
| `none-again` | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| all 36 | 88 | 188 | 74 | 27 | 28 | 0 | 0 | 0 | 0 | 5 | 4 | 10 | 0 |

Read down a column: no turn of the seven filters, alone or together, reached a gateway with its own check, the second data root or the alias behind `end`; with the daemon's second test no turn of the filters reached anything. `root` and `pterm`, the faults of derivation, are what the second test leaves, and on the gateway's road its check takes them.

**Table 3. The six cases of the isolation set against the runs.**

| case of the set | what stands for it in the seat's world | with no fault | the fewest faults that disclosed, at the tip | with the three prototypes |
|---|---|---|---|---|
| 1. two users | alice's and bob's own notes in `team-x`; a rule each typed in one project | each reader its own, on every road | block 1; page 1; gateway 2, and 1 (`pterm`) under version 2 | none under the filters; under `pterm` a block still holds the other's rule (a run of three turns beside the 36), the page and the gateway none |
| 2. two overlapping teams | `team-x`, `team-y`, `team-z`; bob of `team-x` reaches `team-y` by an alias | each team its own; bob both, each under its source | page 1 (`root`), 2 among the filters; gateway version 1: 1 (`root`); version 2: none; a third person's own note over the alias: 2 | page 1 (`root`); gateway none |
| 3. two organizations | the twin on a second data root | 0 of 216 probes on either daemon | none | none |
| 4. a shared project | alice and bob map one project; alice's own note there | bob the shared note alone | page 1; gateway 2 | none |
| 5. a revoked membership | bob's alias to `team-y`, ended by `end` | `denied` in 72 of 72 on either daemon | none | none |
| 6. identical names | the twin's workspace id, principal and note names equal the first organization's: `2 of 2 keys of the twin equal a key of the first organization` | each root's reader its own text for the equal key | none | none |

**What was run, and what each run printed.** All on this host, debug builds of `0c8b9e4804` with the seat's commits.

- The tip's isolation target, unchanged: `Summary [  64.024s] 34 tests run: 34 passed (6 slow), 0 skipped`, `isolation-counts unauthorized_disclosure=0 prohibited_retention=0 duplicate_effect=0 none=0`.
- The seat's module, 36 turns on the fixture daemon: with the tip's read `finished in 53.42s`, 1,333 lines; with the second test `finished in 23.25s`, 1,333 lines. 17 turns on a real build's daemon with the second test: `finished in 10.32s`, 579 lines; with the tip's read, in the run before, `finished in 10.00s`. The runs before these, with the first form of the second test (`table9` to `table12`) and ahead of the block's probe (`table4`, `table6`), gave the same bytes in every column they share but the note.
- The 36 turns on a real build's daemon as well, with the block's road, for which its user tier names a model (`table22` with the tip's read, `table23` with the second test; `finished in 22.60s` and `23.04s`): every line agrees with the fixture's in every column but the note, the block's 108 lines among them. So each count of this request holds on both daemons. `table24` and `table25` are the block under `pterm` there.
- Five turns beside the 36, on both daemons (`table26`, `table27`): `none`, `decide`, then two turns with no fault and the store's tip unmoved, then `none-again`. In the two still turns 6 of 6 first passes held the other person's rule, from the list the daemon kept under `decide`; behind the next change of the store, none.
- With the gateway's check and no fault: the isolation target and `daemon::portable_gateway`, `412 tests run: 408 passed (59 slow), 4 failed`, the four with a scripted double; with the doubles answering their route's scope, `412 tests run: 412 passed (2 slow), 0 skipped`. `portable_gateway_other_build` and `portable_build`: `62 tests run: 62 passed (2 slow), 0 skipped`. The crates `portable-conformance`, `portable-contract`, `portable-gateway`: `678 tests run: 678 passed, 0 skipped`.
- With the daemon's second test as well: the four daemon targets above, `474 tests run: 474 passed (5 slow), 0 skipped`; the daemon's library, `5163 tests run: 5163 passed (3 slow), 18 skipped` (with the test's first form, by the scope's id, `5161 passed, 2 failed`: the two lay a scope under a third id by hand); the Kernel crate, `1524 tests run: 1524 passed, 9 skipped`.
- With the plugin's rule: `packages/opencode-plugin`, `7817 pass, 2 fail` at first and `7819 pass, 2 skip, 0 fail` of 7,821 tests with two fixtures changed; `packages/pi-plugin`, `1834 pass, 1 fail` at first (the rule stood in a module that Pi's resolver may not reach) and `1835 pass, 0 fail`.
- Time of a Find of limit 32 over 64 notes, 200 Finds a gateway behind 10 untimed, ten gateways a check in turn, two runs: medians 15.06 to 15.23 ms (tip's check) and 15.00 to 15.23 ms (prototype's), means of the medians 15.146 and 15.154 ms; and 14.69 to 15.23 ms and 15.01 to 15.23 ms, means 15.090 and 15.114 ms. The same check against itself within a round differed by up to 0.12 ms and 0.17 ms in the first run.

**The documents.** With no fault no run of mine contradicted a sentence of the documents. These sentences hold by one filter on the road named, and a single planted fault made each false with nothing left to notice it:

- `docs/host-wire-protocol.md`, Section 7.2: "a record that the daemon keeps for one principal alone is served only on a route of the record's project that names that principal, and on a route that names another principal or none it is treated as a record of another project is". False on a plugin's page and in a session's block under `decide`, `entity` or `filter`.
- `docs/portable-contract.md`, The principal's limit: a record of scope `principal` "is found and read under a binding of that principal alone. To a binding of another principal, and to every version 1 binding, it is a record the binding may not see". False under version 2 with `pterm` alone, and under both versions with two filters off.
- Section 7.2 again: "A client tells the two apart by the term `:principal:` and reads nothing else from it". This is the sentence by which no client is a barrier; the gateway's and the plugin's prototypes read more, and a change that lands either changes it.
- The same reliance in the code's own words: `find.rs`, "The daemon serves the route no row of another principal"; `named-person.ts`, "since the daemon serves no other person's".

**What the tables leave unestablished.** Nine switches at the places I reached; a world of thirteen notes, two rules and a twin; debug builds; an extraction that the probe writes, with no model, for the block. A turn shows that its faults disclose, and a turn that discloses nothing shows that these faults did not, on these probes. The counts of the page in the turns with `term` are lower bounds.
