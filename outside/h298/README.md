# Outside seat h298 (explore, fields), campaign eid-1: the rig and the records of the bet

This directory stands on the seat's own branch, `eid-outside/eid-1/outside-h298-fields`, and is no part of any tree that
lands. No gate and no lane runs what it holds, and it opens no pull request. Beside it the branch holds three tests in
`crates/daemon/src/transient_tests.rs` and a prototype of one rule in five files of `crates/daemon/src/` (two test files
of the crate follow a changed signature), named below.

The bet (the lead's of 23:42 UTC on 29 December 2026, taken as dealt): "what a fold forgets". The result of a tool that a
person listed in `retention.transient_tools` is followed through the changes that a long session makes to its window:
Eidnara's fold, the harness's compaction, a resume behind a restart, a fork, a step back in the tree, an edit of an
earlier message, and a change of the list (taken off, put back, unreadable, repaired), alone and in pairs. The idea is
taint tracking: fifty marked values at the source, and every durable thing asked for the mark and its digest.

## What is here

- `rig/lib.ts`: the marked values of a cell and the scan. A mark is `h298<letter><cell><nn>q`: `w` stands in a listed
  tool's result alone, `a` is repeated by the first answer, `q` by a later answer, `m` goes into a memory, `u` stands in
  an unlisted tool's result, `v` in an unlisted tool's result made under a list that cannot be read, `f` is printed by a
  listed `bash` command that fails. The scan reads every file below the cell's directory and every cell of every table
  of every SQLite file (on a copy with its log, blobs inflated too) for the marks, for the SHA-256 of each result's
  text, and for a few marks as UTF-16, hex and base64. It counts the tool results of `block_identities` that stand under
  the fixed word `transient` and under a digest.
- `rig/cell-pi.ts`, `rig/cell-oc.ts`: one cell in Pi and in OpenCode over the repository's e2e classes
  (`HermeticHostStack` with the direct-host fixture, `PiRpcClient`, `RustTestHarness`, the mock provider). A cell plants
  fifty results of the listed tool `probe` (ten a turn, each turn's answer repeating one word of each), ten results of
  the unlisted tool `plain` and one failing `bash` command; then the steps named on its command line; then a quoting
  answer, a memory written by the model, and long turns until a fold; then the scan. Steps: `fold`, `compact` (the
  person's `/compact`), `overflow` (Pi alone: the provider refuses a request as too long and Pi compacts by itself),
  `resume` (the daemon ended and started, the harness started on the session), `fork`, `tree` (Pi: back to an earlier
  line in the tree; OpenCode: an undo and a redo), `edit` (Pi: a fork before an earlier line and another line; OpenCode:
  an undo and another line), `off` and `on` (the tools taken off the list and put back), `bad` and `good` (a list that is
  no array, with ten more results of `plain`, and the list repaired). Each list change starts the harness again.
- `rig/report.ts`: the report of a cell: its scans, what the model's requests held and what the daemon's summarizer was
  shown (the fixture writes each of its requests to a file that the scan leaves out).
- `rig/batch.sh`: a batch of cells, each under a directory of its own that is removed behind it.
- `rig/table.ts`: the table of window change by sink with every sink. `rig/compact.ts`: one line a cell.
- `tables/`: the tables of the batches, one line a cell and with every sink: `pi-tip`, `oc-tip` (the default branch at
  `a611e993f`, fixture binary `016b6f02…f592`), `pi-prototype`, `oc-prototype` (the commit of the prototype, fixture
  binary `b6b96dd8…cc45`), `pi-prototype-cause`, `oc-prototype-cause` (the commit of the cause, fixture binary
  `48d8246a…5af1`), and the cells of each batch. `records/`: each cell's report, packed.
- `requests/`: the seat's requests to the lead as filed.

## Running it

```sh
export PATH=/opt/node/line-24/bin:$PATH
bun install --frozen-lockfile
cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked --release
bun run --cwd packages/opencode-plugin build
bun run --cwd packages/shm-native build && bun run --cwd packages/pi-plugin build
scratch=$(mktemp -d "$TMPDIR/h298.XXXXXX")
printf 'p01 L\np09 L off\np0a L bad good\n' > "$scratch/cells.txt"       # <tag> <arm L|U> [step...]
outside/h298/rig/batch.sh pi "$scratch" "$scratch/out" 8 "$scratch/cells.txt"
(cd outside/h298/rig && bun compact.ts "$scratch/out" pi)
```

`H298_FIXTURE=<path>` names another build of the fixture, so the tip's binary and the prototype's are held side by side.
`H298_N=1` plants one result; `H298_WINDOW=200000` gives the model a window in which the summaries' text stands in the
block of a later request (`records/wide-window-tip.tar.xz`). A run needs `opencode` 1.19.6 and Node 24 on the path. 108 cells of Pi take about three
minutes and 88 of OpenCode about five on 96 cores, fourteen at a time.

## The tests and the prototype

- `a_result_that_a_pass_withheld_stays_withheld_once_its_tool_is_off_the_list` in
  `crates/daemon/src/transient_tests.rs` states the rule. `cargo test --locked -p daemon --lib
  a_result_that_a_pass_withheld_stays_withheld_once_its_tool_is_off_the_list`: 1 failed on the default branch's tree at
  `a611e993f` with the test alone (commit `8871f8889`), 1 passed with the prototype.
- The prototype's first commit (`8cd445d7a`), one rule: what a pass has withheld stays withheld. `keep_withheld` and
  `hold_withheld` in `crates/daemon/src/transform.rs` take a tool result for transient where its stored identity holds
  the fixed word, also where the list no longer names its tool, in the pass, the additive pass and the wrap-up
  (`crates/daemon/src/lib.rs`); source capture leaves out the same results by their call ids
  (`crates/daemon/src/transient.rs`, `source_capture.rs`, `harness_sources.rs`). It is a measurement's prototype: the
  call ids stand in a map of the process, and it reads the identities once more a pass. It changes the expected value
  of one existing test that states the opposite (`a_strip_of_a_message_stays_beside_a_transient_result`).
- The prototype's second commit (`c5467e90b`), the cause of a word: a result that a pass first withheld under a list
  that could not be read, and that no readable list has named since, is not held behind the repair; a list that names
  the tool is a cause that stays. The causes stand in a map of the process too. The existing test is as the default
  branch has it again, and `a_word_of_a_list_that_could_not_be_read_does_not_hold_behind_the_repair` states the cause.
- The prototype's third commit (`cc5e3711e`), the word goes with the call: a pass takes down the ids of the calls whose
  results it holds for a cause that stays, and holds a result of such a call in any session of the store, so a session
  that a fork or an edit begins behind a change of the list holds what its parent withheld.
  `a_child_session_holds_what_its_parent_withheld` states it. A map of the process as well.
- Tables: `tables/pi-prototype.md` and `tables/oc-prototype.md` are of the first commit, `tables/pi-prototype-cause.md`
  and `tables/oc-prototype-cause.md` of the second, `tables/pi-prototype-calls.md` and `tables/oc-prototype-calls.md` of
  the third (fixture binary `3c9c1d7d…0771`).

## Limits

One run a cell; the cells say how many of fifty. The daemon is the repository's direct-host fixture in release profile,
not `eidnara-host` from a payload; its summarizer repeats every record that it is shown, and the harness's own summary
is by a scripted model that repeats every made-up word that it is shown, so the counts of summaries are those of models
that repeat all. The daemon's user file and the plugin's are two files in the rig, written together. Nothing here is a
test of the repository but the three named above: the expected values are read by a person from the tables.

The prototype's maps are of the process: the call ids for source capture are kept by the session's id alone, so
two tests of one run that share a session id can meet in that map; the causes and the withheld calls are kept beside
the store's number.
