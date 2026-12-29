# The case files of the outside seat h289

These files belong to `../outside_h289_differential.rs`, a prototype of an outside seat of the campaign `eid-1`
(explore, fields) on a branch of its own. No ticket lands this directory.

The lane holds the conformance suite's two providers against each other: `ScriptedProvider::both_versions()` and a
`BuildProvider` over this checkout's `eidnara-host`. A seeded generator writes case files inside the loader's grammar,
the suite's own `run` plays each on both providers behind a recorder, and the two answer streams are compared once
keys, revisions, handles and the provider's root are replaced by the case's own names.

## Running it

Build once, then start the test's program with the environment that names what to do (`<hash>` is what cargo prints):

```bash
cargo build --locked --workspace --all-features --example test_seeder
cargo test --locked --workspace --all-features --test outside_h289_differential --no-run
export EIDNARA_TEST_SEEDER_BIN=$PWD/target/debug/examples/test_seeder
lane=target/debug/deps/outside_h289_differential-<hash>

# The generated cases of the seeds a..b: one line a seed in <out>/summary-<a>.tsv, a record of each parting in <out>/parted/.
H289_OUT=<out> H289_MODE=run H289_SEEDS=5000000..5000300 $lane --exact differential
# One case file on both providers, with every call and both answers printed.
H289_OUT=<out> H289_MODE=replay H289_CASE=crates/daemon/tests/outside_h289/lost-empty-complete.json $lane --exact differential --nocapture
# Every case file of a directory, one line a file.
H289_OUT=<out> H289_MODE=dir H289_CASE=crates/daemon/tests/outside_h289 $lane --exact differential --nocapture
# A generated case cut down to the steps that keep its parting.
H289_OUT=<out> H289_MODE=shrink H289_NAME=<a name> H289_CASE=<out>/cases/seed-5000184.json $lane --exact differential
# The suite once on each provider and fixture directory, with each report kept whole in <out>/joint/.
H289_OUT=<out> H289_MODE=joint $lane --exact differential --nocapture
# The control: one provider held against itself, H289_PAIR=real-real or H289_PAIR=scripted-scripted beside any of the above.
H289_PAIR=real-real H289_OUT=<out> H289_MODE=run H289_SEEDS=5000000..5000300 $lane --exact differential
# The pinned build of release 1 against this checkout's build, or the scripted provider against the pinned build.
H289_PAIR=pinned-real H289_OUT=<out> H289_MODE=run H289_SEEDS=6000000..6000100 $lane --exact differential
H289_PAIR=scripted-pinned H289_OUT=<out> H289_MODE=run H289_SEEDS=6000000..6000100 $lane --exact differential
# Two gateways of the real build written to by hand, with no provider between, behind the loss of their daemon.
H289_OUT=<out> H289_MODE=hand $lane --exact differential --nocapture
```

A workspace name in a file here holds the word `UNIQ`, which each run replaces, since one real build refuses a
workspace id that is stated twice over its life.

## The seeds

| Seeds | Profile |
| --- | --- |
| from 0 | plain words, one to three workspaces and principals, up to four gateways, both versions, `reach`, `end`, restarts |
| from 1,000,000 | the same with one kind of text a thousand seeds (thirteen kinds: letter case, punctuation, digits, letters outside ASCII, other scripts, short terms, a term in a longer word, stop words, white space, a term across two fields, long texts, forty terms, rejected approaches that expire) |
| from 2,000,000 | the same with calls out of their ranges, refused Binds, workspaces that do not resolve, and at times the loss of the store |
| from 3,000,000 | the same with workspaces and principals whose names look equal |
| from 4,000,000 | one workspace with twelve to eighteen memories of three words, corrected, retired, found and read |
| from 5,000,000 | the plain profile cut short by the loss of the store, with every kind of call behind it |
| from 6,000,000 | what the pinned build of release 1 serves: version 1 and `memory` alone, no author, at times one kind of text and the loss of the store |
| from 7,000,000 | the crowded profile with each Find sent at a larger limit and again at a smaller one under `prefix_of` |
| from 8,000,000 | version 2 alone: two or three workspaces and principals, each binding with two aliases mapped at once, most memories written in a principal's name |
| from 9,000,000 | the same under a scan bound of one to four rows, every text and query with one word in common, every Find with a limit above the bound |
| from 10,000,000 | a control: a scan bound with neither of those two rules, where the documents say the two providers may differ |
| from 11,000,000 | the profile of the lost store without the four places at which the two providers part there |

## The files

- `lost-*.json`: six hand-written cases of the four places at which the two providers part behind a lost store.
  The counts in the seat's requests were taken at the commits up to `338fb6ca3`. The commit behind it is a prototype
  in `crates/portable-conformance/src/build_provider.rs` that closes one of the four places: with it
  `lost-malformed-candidates.json` answers alike on both providers, and the other five files part as before.
- `shrunk/`: generated cases as the lane's `shrink` left them, one for each signature it met.
- `probes/`: hand-written cases that answer alike on both providers (shapes and bounds of Bind, two faults in one
  request, calls behind the loss), and those of them that part, which the `lost-*.json` files restate.
