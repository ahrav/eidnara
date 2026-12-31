OUTSIDE explore: a prototype in which the tool mode's Find follows the daemon's search route gives 22 of 24 their memory within 10 where the tip gives 16, changes no answer on a standard installation, and needs one sentence of the contract to move for the last six

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h390 (explore, system; for the source's statement O5.2). This is the idea behind my first finding (`OUTSIDE-explore-retrieval-roads`: where ranked search is set up the plugins' `eidnara_search` gives 22 of the repository's 24 questions their memory within 10, and the tool mode's Find 16 in both states). The built system holds retrieval twice: the daemon's `retrieval.query`, which only the plugins ask, and the gateway's scan with the reference ranking, which is all a harness with tool access alone has. The prototype makes it one for the order: the gateway asks the same route, and a Find's results follow it.

**The prototype.** Two commits on `eid-outside/eid-1/outside-h390-system`, on the default branch's `74b2e19ffc`: `ef666aed09` and `810c33f25b`, 199 lines added and 5 removed in `crates/portable-gateway/src/find.rs` and `route.rs` (about 160 of them code). No pull request.

- The gateway's seam to the daemon (`trait Daemon`, which knew `kernel.read` and `kernel.chain`) gets a third call, `retrieval.query`, on the binding's own route: the query's text, the Find's time left, `destination: local`. The daemon needs no change; it serves the route to a route of harness `cli` as it does to a plugin's.
- Behind its scan a Find of one source asks the route once, reads the ranked ids by `kernel.read` at the scan's own snapshot (at most 64), keeps the rows that the scan's own rule serves (a memory decision that counts, not expired), and lays them ahead of the scan's rows. The lookup of keys, the read of the heads and the labels are the tip's, unchanged.
- The order is set at the gateway's launch by `EIDNARA_H390_FIND_ORDER`, so one binary runs the tip and the three orders: `matching` (the route's order among the rows that hold a term of the query; every result still holds a term), `append` (`matching`, and behind every row that holds a term the route's rows that hold none), `any` (the route's order whole, as the plugins render it). Unset, or where the route answers no ranking (`disabled`, a failed call, a spent budget), the Find is the tip's.
- The second commit: on a version 2 binding the lookup of keys ranked its rows anew by the reference ranking, which knows no row without a term and no position of the route, so every row that the route alone had ranked left the answer there and the rest took the tip's order again (`roads-trace-v2.log`: 8 results on version 1, 0 on version 2, with the route's answer and "8 ids asked, read gave 8 rows" on both). Where the route ranked a row of the lookup, the rows now keep the Find's order, and equal rows alone stand in the order of their keys (`roads-trace-v2b.log`: 8 and 8).

**The runs.** The rig of the first finding (`outside/h390/rig/retrieval-roads.test.ts`), which asks the gateway's Find and the tool mode's `memory_find` under each order on the same store, in both states; and `outside/h390/rig/route-order-must-nots.test.ts`, which holds each order to six things such an order must not do. Build: the branch's head, debug profile, the development payload; host x86_64, 96 cores; OpenCode 1.19.6; scripted models. Each file ran twice, on data roots made anew: the first run on the first commit (`roads-proto-1`, `roads-must-nots-1`), the second on the second (`roads-proto-2`, `roads-must-nots-2`).

**What I saw: the counts.** How many of the 24 questions a Find at limit 32 gave their memory within the first 1, 5, 8, 10 and 32, by order (`jq -r -f outside/h390/rig/counts.jq roads-proto-2.json`; `roads-proto-1` reads the same in every cell):

| State | Road | @1 | @5 | @8 | @10 | @32 |
|---|---|---|---|---|---|---|
| ranked search set up | Find, the tip's order | 9 | 15 | 16 | 16 | 16 |
| ranked search set up | Find, `matching` | 12 | 16 | 16 | 16 | 16 |
| ranked search set up | Find, `append` | 12 | 16 | 18 | 20 | 23 |
| ranked search set up | Find, `any` | 13 | 18 | 22 | 22 | 23 |
| ranked search set up | OpenCode `eidnara_search`, limit 10 and 32 | 13 | 18 | 22 | 22 | 23 |
| standard installation | Find, each of the three orders | 9 | 15 | 16 | 16 | 16 |

Word for word from `roads-proto-2.json`, the ranks of the wanted memory for questions 1 to 24 in the ranked state:

```
plugin_opencode_10   [1,8,1,1,8,7,5,1,1,1,7,2,1,2,1,null,2,null,1,1,1,2,1,1]
find, tip's order    [1,null,1,1,null,null,null,1,8,3,null,3,1,4,1,null,3,null,null,2,2,1,1,1]
find, matching       [1,null,1,1,null,null,null,1,1,1,null,2,1,2,1,null,2,null,null,1,1,2,1,1]
find, append         [1,12,1,1,9,13,6,1,1,1,10,2,1,2,1,null,2,19,6,1,1,2,1,1]
find, any            [1,8,1,1,8,7,5,1,1,1,7,2,1,2,1,null,2,14,1,1,1,2,1,1]
```

1. **Under `any` the tool mode's Find is the plugins' search**: the same rank for all 24 questions on the same store, 22 within 10 where the tip's Find has 16. `memory_find` through `gateway --tools` answered the gateway's keys in its order under every order (`tool_equals_find` true, 72 of 72 in each state).
2. **On a standard installation nothing moves**: under each order every one of the 24 Finds answered the tip's keys in the tip's order (`equals_tip` true, 72 of 72), since the route answers `disabled` there.
3. **`matching` stays inside the contract as it is written** and still helps: no result without a term, the same 16 questions, and their memories higher (first place for 12 where the tip has 9; question 9's from place 8 to 1).
4. **`append` keeps the second ranking guarantee and gives 20 within 10 and 23 within 32**; the two that it loses against `any` within 10 (questions 2 and 6, at places 12 and 13) are what "a record that matches no term of the query never precedes one that matches" costs on this set.

**What I saw: what such an order must not do** (`roads-must-nots-2.json`, as lines in `must-nots-2.txt`; the first run reads the same but for version 2, which the second commit cured). Each cell under the tip's order and the three orders, each through a gateway of its own:

| Cell | What every order answered |
|---|---|
| The same Find five times in one process, and in two processes | the same keys in the same order (4 of 4 orders) |
| A version 2 binding beside a version 1 binding | the same keys in the same order for all 24 questions (4 of 4 orders); every report `complete`, `current` |
| Another workspace's memory with the very words of the wanted one (question 7) | the foreign key in no answer of the project's binding; the project's own memory at place 6 (`append`) and 4 (`any`) |
| A memory archived behind the projection (question 9's, place 1 under the orders) | absent at once and once the projection had caught up; one result fewer in each answer |
| A memory revised behind the projection (question 19's, place 1 under `any` and 5 under `append`; the tip's order and `matching` never hold it, since it shares no term) | at once in no answer, at neither revision; once the projection had caught up, under `append` and `any` under its key at revision 2, whose Read gives the new text; no answer behind the revise held revision 1 |
| A binding made while the project's file says `memory.enabled: false` | 0 results, `complete`; 12 to 22 results again once the file is gone |

The archived and the revised memory are left out at once because the prototype takes ids from the route and rows from `kernel.read` at the scan's snapshot: a row that the store no longer serves is no result, whatever the projection still holds.

**What I saw: the time.** A Find at limit 8, five passes of the 24 questions through one gateway, in milliseconds (`times` in `roads-proto-2.json`; debug build):

| State | Order | Median | 90th percentile | Sum of a pass (24 Finds) |
|---|---|---|---|---|
| ranked search set up | the tip's, first gateway | 5.35 | 5.64 | 118.8 to 122.4 |
| ranked search set up | the tip's, second gateway | 5.26 | 5.55 | 116.2 to 121.1 |
| ranked search set up | `matching` | 90.18 | 100.20 | 2,072 to 2,087 |
| ranked search set up | `append` | 90.64 | 100.53 | 2,081 to 2,091 |
| ranked search set up | `any` | 90.41 | 100.52 | 2,077 to 2,089 |
| standard installation | the tip's, two gateways | 5.28 and 5.38 | | 115.7 to 122.1 |
| standard installation | the three orders | 5.61 to 5.69 | | 125.3 to 130.7 |

The same build against itself stands 1.7 percent apart at the median (5.35 and 5.26 ms). Where the route is up an ordered Find costs about 85 ms more, the route's own time (the plugins' search pays the same call; the query's embedding is the larger part, which I did not split). Where the route is not set up the one refused call costs about 0.3 ms a Find.

**What each order keeps and breaks in `docs/portable-contract.md`** (line numbers at `74b2e19ffc`).

- Line 775, "Scoring is the provider's and may change between builds": all three orders are a scoring of the provider's.
- Line 790, "A record of `memory` that matches no term of the query is no result": `matching` keeps it; `append` and `any` answer such records (7 of the 24 wanted memories within 32), so they need this sentence to change, and with it line 826 ("No match is zero results in the whole answer"), the "No listing" paragraph (line 798) and the tool's own description in the README ("A standing rule is found only where a search term stands in its text", line 1369).
- Line 782, the second ranking guarantee ("a record that matches no term of the query never precedes one that matches"): `matching` and `append` keep it; `any` does not.
- Line 778, "within one build equal records ranked, query and limit ... give equal results in equal order": held in every run of one state (five passes, two processes). Between two data roots that hold the same 60 texts the route's order moved by one place in 3 of 24 questions (first finding), which the sentence does not speak of, but a case file that expects one order on every fresh store would.
- The section "What the default branch's build serves" and the one on release 1 say that the build ranks by the reference function over its terms; a build with any of the orders would have to say what it does where the route is up.

**What stood in the prototype's way, and what it leaves open.**

1. **The reports.** Every Find under every order reported `complete` and `current` (24 of 24 in each cell). That is not honest for an order taken from derived state: in the revised cell the projection was behind when the Find was asked (the new head was in no answer until it had caught up), and the answer said `current`. The contract has the word (line 727, "`stale` when it is behind them"; line 732, "Release 1 defines `stale` and no build of it reaches it"), and the gateway would need the projection's lag beside the ranking to say it. Nor does the prototype read the route's `truncated` and `degraded`: under the coverage rule (line 799) a ranking that the route cut cannot be vouched for as `complete`, and the contract has no gap word that names it.
2. **Version 2's order of equal rows** is built on the reference ranking's standing. The second commit keeps the route's order through the lookup, and I did not run two rows that the route ranks at one place with one standing, the only case in which a key would decide.
3. **Time.** About 85 ms a Find where the route is up, inside a deadline of at most 5,000 ms; a Find whose deadline is short would spend most of it on the route. The prototype gives the route the whole time left and has no share of its own for it.
4. **What the route does not rank.** The README says that a statement stored under a name is not in the ranked results; such rows, and rows the projection has not reached, come behind the route's rows from the scan, and only where they hold a term. I ran no named statement.
5. **No check of the repository sees the prototype.** The gateway crate's 45 tests and the daemon's `portable_gateway` test (373 passed) run against fixtures with no route, and pass with the order unset (`cargo test -p portable-gateway --locked`, `cargo test -p daemon --test portable_gateway --locked`; `cargo clippy -p portable-gateway --all-targets --all-features --locked` and `cargo fmt --all -- --check` are clean). A ticket would need a fixture whose route answers a ranking.

**What I would change.** Nothing on a standard installation, where the roads agree. The idea is worth a row for the day ranked search is set up on a standard installation, in two steps that can land apart:

1. *Inside the contract as written:* the gateway asks `retrieval.query` and orders the records that hold a term by it (`matching`), with `stale` where the projection is behind. It gives no new result, and on this set it moves 7 of the 16 found memories up and one down by a place.
2. *With one sentence of the contract moved under a later version or a capability that Bind lists:* a record that holds no term may be a result behind every record that holds one (`append`). On this set that is 20 of 24 within 10 and 23 within 32, against 16 and 16, with the second ranking guarantee as it stands. The plugins' own order (`any`) gives 22 within 10 and gives the guarantee up; the two questions between them are the price of keeping it.

Either way one retrieval serves both kinds of harness, and the reference ranking stays what it is today: the order where no route is up.

**Limits.** One question set of 24 over 60 short memories, written for the fused route's own test; memories written by the agent's tool alone; one project; a debug build; scripted models; two runs of each file. The counts say nothing about a store of thousands of rows (the route has bounds of its own that 60 rows do not reach), about captured statements, labels, expiry or named persons under an order, or about a real model's use of a better first result. The must-not cells are one case each.

**Records.** `~/research/outside/h390/records/` on this host and `outside/h390/records/` on the branch: `roads-proto-1.json`, `roads-proto-2.json`, `roads-must-nots-1.json`, `roads-must-nots-2.json`, `must-nots-2.txt`, `roads-trace-v2.log`, `roads-trace-v2b.log`, `test-gw.log`, `checks.log`, each run's log; the rig is `outside/h390/rig/`.
