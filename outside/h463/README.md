# Seat h463 (outside, explore, fields): the same explicit create, said again

The rig and the records behind the requests `OUTSIDE-explore-bet`, `OUTSIDE-explore-said-again-stores-twice`,
`OUTSIDE-explore-said-again-real-harnesses`, `OUTSIDE-explore-check-then-act-loses`, `OUTSIDE-explore-words-id-limits`,
`OUTSIDE-explore-store-form-patch`, `OUTSIDE-explore-row-644-capture-looks-already`,
`OUTSIDE-explore-result-table` and `OUTSIDE-explore-result`, for the source's statement O5.1 (explicit authorized memory
writes and corrections work across harnesses, and a retried write takes effect once). This directory is a seat's
measurement and belongs to no tree that a ticket lands.

Run on 31 December 2026 on x86_64 Linux (96 cores, one NVMe volume), Bun 1.3.14, Node v24.24.0, release builds of
`direct_host_fixture` and `eidnara-host`. The default branch stood at `decead2c2a`.

## The question

The receipt ledger makes one delivery of one tool call take effect once. A retry that a model, a resumed turn, a second
session or the other harness makes is a new call, and a create sent as a new call stores a second memory. Other fields
close that with a key taken from what is written: a message queue's content-based deduplication, a database's unique
natural key, a compiler's hash-consing, a content-addressed store. What does the same create, said again, do by each
road at the tip; what does a key of its words do; what does that key cost and what must it not do; and where should it
stand?

## The prototype

Four commits of this branch, in `packages/opencode-plugin/src/tools/eidnara-memory/` and `packages/e2e-tests/`:

- `39c2a7641e`: a create that states a text writes under an id of its words (`wordsDigest`, `wordsId`, `standsUnder` in
  `execute.ts`). The store holds an id once, so the same words said again are refused with `already_exists`; the tool
  then answers `"outcome":"already stored"` with the memory that stands, or stores the words anew under the next id
  where that memory was archived, replaced, rejected, erased or marked stale.
- `4d523d2382`: its tests (`describe("a create of words that a memory holds already")`), and the thirteen tests that
  pinned a create's ids to its call, held to the words' ids, each worked with `sha256sum`.
- `7c84a416f4`: `packages/e2e-tests/tests/create-said-again-two-harnesses.test.ts`, a real OpenCode and a real Pi on one
  daemon.
- `f260ea567c`: a call that the build before this one delivered under the call's ids is answered as applied already.

The prototype is the measurement's vehicle. The request `OUTSIDE-explore-words-id-limits` says why its carrier, the
object id, is the wrong one (an id outlives an erase and confirms a guess of the erased text) and measures the form to
take: the same key inside the store.

`store-form.patch` is that form, built: 30 lines in `crates/kernel/src/envelope.rs` (a look for a live decision of
equal scope, category, summary and rationale, inside the envelope's transaction), 50 in
`crates/daemon/src/kernel_routes/commit.rs` (where one stands and is not stale, the insert writes nothing and the
commit's token names it) and 13 in the default branch's `execute.ts` (the tool reads that token). It applies to
`decead2c2a` and is on no commit of code, since it turns 36 tests of the daemon that it does not mend. The request
`OUTSIDE-explore-store-form-patch` holds its table: all thirteen roads store one, the seeding roads among them.

## What stands here

- `rig/env.sh`: a fixture daemon under a data root of its own (after seat h411's), and the read-only look into the
  kernel store. It reads `~/research/outside/scratch-path.txt` for the scratch directory; the default branch's
  `packages`, `docs` and `release` are unpacked under `<scratch>/tip` (`ARM=tip`), the checkout is `ARM=proto`, and
  `ARM=store` is a copy of the tip's with the patch's 13 lines. The release binaries are copied to `<scratch>/bin/tip`
  and, built with the patch's Rust, to `<scratch>/bin/store`.
- `rig/tool.ts`: one process where a harness with the plugin stands (seat h411's driver, with a search, a
  read-and-compare create, a fill, a shared instant and the time of each step).
- `rig/said-again.ts`: the table by road, 27 cells: thirteen roads of the same create, seven other writes, six cells
  behind a correction, and a revise into equal words. `results/said-again-{tip,proto}.jsonl` and `.log` (every answer
  word for word); `results/run1/` is the first run of both builds, `results/at-39c2a7641e/` the prototype's second run
  ahead of its last commit, `results/said-again-*-revise-into-equal.jsonl` the cell added last.
- `rig/race.ts`: several writers at one instant, and apart by a set time. `results/race-*.jsonl`.
- `rig/cost.ts`, `rig/old-rows.ts`: the time of one create by the project's size, and words that an old memory holds.
  `results/cost-{1k,10k,100k}-pass{1,2}.jsonl`, `results/old-rows.jsonl`; `results/first-cost-run/` holds an earlier run
  whose 10,000-row pass reused its session names and is void.
- `rig/store-key.sh`: a key of the words in the store, by SQL on a copy of a store of 100,000 memories.
  `results/store-key.log`, `results/store-key-setup.log`, `results/store-bytes-by-table.txt`.
- `rig/crowd.sh`, `results/crowd.log`: what five copies of one rule cost a later session's search.
- `results/e2e-files-that-create-at-the-prototype.txt`: the 17 end-to-end files of the tree in which the agent creates
  a memory, run once at the prototype's bundles (80 pass, 10 skip, 0 fail).
- `results/limits-masked.log`: a made-up value of a token's shape, which the store kept as sent in both builds.
- `results/said-again-store.*`, `results/race-store-*`, `results/cost-store-*`, `results/real-harnesses-store-*`,
  `results/store-form-rust-tests-*.txt`, `results/store-form-daemon-suite-*.txt`, `results/store-index.log`: the store
  form's table, races, times, end-to-end runs, the daemon's tests (four files, then the whole crate) and an index made by hand
  that the daemon refused.
- `results/limits-erase.log`, `results/limits-builds.log`: the id of an erased memory against three guesses of its text,
  and a create across the tip's build and the prototype.
- `results/real-harnesses-*.log`: the end-to-end test, three runs at the tip's `execute.ts`, three at `39c2a7641e`
  and three at the branch's head.
- `results/new-tests-at-the-tips-source.log`: the prototype's first five tests at the default branch's `execute.ts`.
- `results/e2e-unit-tests-at-the-head.txt`: `bun test scripts src` of `packages/e2e-tests` at the branch's head.
- `results/check-repo-at-the-head.txt`: `bun run check:repo` at `15f79b01db`, exit 0.
- `results/portable-isolation-at-the-branch.log`: the daemon's tests that read the vector `memory-tool-ids.json`, at the
  branch (34 passed).

## The figures, in one place

- The same create said again as a new call: twelve of thirteen roads store a second memory at the tip (five calls store
  five); with the prototype three do (a rejected approach and the two seeding roads). Seven other writes and six cells
  behind a correction are equal in both builds, but for one duplicate less. Every cell ran twice a build.
- Four rules of a word and a fifth created five times: a later search at limit 5 delivers the fifth rule five times at
  the tip and the five rules once each with the prototype.
- A real OpenCode 1.19.6 and a real Pi 1.10.0 on one daemon: four creates of the same words leave `4|4` rows at the tip
  and `1|1` with the prototype; the test fails 3 of 3 and passes 3 of 3.
- Two and four writers at one instant, 40 trials an arm: the tip 2 and 4 rows, a read-and-compare in the client 2 and 4
  rows, the prototype 1 row, each in 40 of 40. Read-and-compare doubles where the second send is within 5 ms.
- In a project of 100,000 memories read-and-compare sees 8,192 rows and stores 20 of 20 old texts again; the prototype
  none.
- One create, median: 4.2 to 4.6 ms at the tip, first and again; 4.4 to 4.5 ms first and 1.6 ms again with the
  prototype; 34 to 106 ms first with read-and-compare. The same build against itself differs by up to 3.2 percent.
- A key of the words in the store, on a copy of a real store: a lookup of 12 to 26 ms without an index, 1.4
  microseconds with a partial index of 204 bytes a live row; nothing of an erased memory stays in it.
- The store form as a patch: all thirteen roads store one; 1 row in 40 of 40 races; a create of 4.5 ms at 1,000 rows
  and 10.1 ms at 10,000 with no index; 36 of the daemon's 8,427 tests fail with it, and pass without it.

## What the runs leave unestablished

The texts were equal in bytes but for blanks at their ends: nothing here measures how often a model's own retry is.
The daemon is the fixture, with the plugins' snapshot scan as its search. The store-level key is measured as SQL and
built as a patch that leaves 36 of the daemon's tests failing and has no index. One host, one volume; the times are of
one operation and belong to no file of the tree.

## The lead's rulings (20:15 UTC on 31 December)

The requests were read whole and ruled on; the answers stand beside them. In brief:

- The finding is carried by ticket #2324, which was dealt on 29 December and starts from seat h249's commits: a look by
  the words in the plugins. It closes roads 2 to 10 and differs from this prototype on purpose: it does not compare the
  reason. No new ticket comes of this seat.
- No id is derived from a memory's words: an id outlives the erase and confirms a guess of the text. The prototype of
  this branch is a measurement and is not to be taken.
- The store form is row 644 of the lead's list and no ticket now; a revise into equal words is row 645, a rejected
  approach row 646. The races (40 of 40, the 5 ms) are the first figures for the window that #2324 states as a limit.
- `packages/e2e-tests/tests/create-said-again-two-harnesses.test.ts` is run once at #2324's head ahead of its review
  round, and does not land with it.
- Two corrections of the seat's text: the contract's "a new one would store the text anew" tells a caller not to send
  an erased text again and speaks of no lost answer; and "A rule stored again has a new id." is an answer of the mark's
  command (`memory-mark-command.ts`), not a sentence of the README. The requests are left as they were read.

A last request, `OUTSIDE-explore-row-644-capture-looks-already` (20:27 UTC), names what the seat read too late: decision
D25 of `docs/DECISIONS.md`. The capture road already looks by the words inside its commit (`statement_text`,
`STATEMENT_SCAN`, `MATCHED_RECORDS` in `crates/daemon/src/memory_capture.rs`), so a look in `kernel.commit` has that one
to extend, with one meaning of "the same words" for capture, the plugins and the daemon.
