# Outside seat h505 (explore, fields): the order of writing, which a Find's results do not carry

The seat's bet, 03:51 to 07:51 UTC on 1 January 2027, for the source's statement O1.2: an authorized caller finds
candidates in existing memory and reads one specific result, each with its source, revision, scope, freshness and
coverage gaps where permitted. Host x86_64, the default branch at `19d5f0b1c2`.

The idea comes from fields in which a value is not used without its time or its order: a sample of a control system
carries its timestamp, a response of HTTP its `Last-Modified` and `Age`, a row of a system-versioned table its start,
and `make` decides by which of two files is the newer. The kernel store holds both for every revision
(`commit_log.recorded_at` and each object's creating commit); an answer of the portable contract carries neither.

No model is called by any file here. Nothing here is a product change; the prototype stands in the branch's own
commit on `crates/portable-contract`, `crates/portable-gateway`, `crates/portable-conformance`, the daemon's gateway
tests and `docs/portable-contract.md`.

## What stands here

| File | What it is |
| --- | --- |
| `env.sh` | The rig's shell: one data root, one configuration directory and one home of the seat's own for every process it starts. |
| `gateway.ts` | A client of one `eidnara-host gateway` process: one request line at a time, each answer kept as the line that arrived. |
| `driver.ts` | Sends a Bind and the request lines of a file, and prints each line sent and each answer line. |
| `factworld.ts` | Writes the evaluator's stale-fact world into one workspace by `put`, one a turn, and asks each of its 128 subjects in five wordings at four limits. |
| `alternate.sh` | Asks the same 2,560 Finds of the tip's build and of the prototype's, in turns, four times each, over one store. |
| `tidy.ts`, `tidy-all.sh` | A host that tidies a workspace through the contract alone: one Find a subject, a Read of each result, and a `retire` of one of two statements of the subject, by the list's order or by `recency`. |
| `twins.ts` | Two workspaces that a reader sees alike and that differ in what it may not see (another principal's own notes, and another workspace's records written between the turns), asked the same 2,560 Finds and compared answer by answer. |
| `capture.ts` | A host with no model on the contract's `capture`: each statement and then each restatement offered as a part of `user`, each leased piece answered with an extraction output that the script writes in the conformance crate's form, then a Find of each subject in two wordings and a Read of each result. |
| `mutants/` | Four wrong builds of `place_by_writing`, the script that ran each against the three gateway tests of the branch, its lines (`result.txt`) and the logs. |
| `world.json` | `fact_world(0x5EED_B000_0000_0002, 128)` of `crates/eval-core/src/stale.rs`, printed by `crates/eval-core/examples/fact_world_json.rs` on this branch. |
| `world-seed-3.json` | The same world under the seed `0x5EED_B000_0000_0003`. |
| `keys-fw-1.json` | The key and the revision that each of the 384 `put`s answered, in the order of the turns. |
| `keys-tidy-<cell>.json` | The same for the workspace of each tidying. |
| `runs/tidy-<cell>-tidy-*` | One tidying: a row a pair (what was kept, what was retired), the counts, and the first pair's lines. |
| `runs/tidy-<cell>-after-*` | The 2,560 Finds asked of the tidied workspace. |
| `runs/proto-twins.txt`, `runs/proto-twins-commits.txt`, `runs/proto-twins-keys.json` | The twins' counts, the creating commits of three turns in each workspace, and the keys of both. |
| `runs/tip-capture-*`, `runs/proto-capture-*` | The capture road on the tip's build and on the prototype's: one row a Find, the counts, the first pair's lines, and on the tip's build the lines of a host's `retire` and `correct` of one captured statement. |
| `runs/<run>-rows.tsv` | One row a Find: wording, limit, subject, results, the place of the earlier and of the later statement, their `recency`, which one a caller meets first, which one `recency` names, the source's outcome and freshness, the time. |
| `runs/<run>-summary.tsv` | The counts of a run by wording and limit. |
| `runs/tip-1-lines.jsonl.gz`, `runs/proto-2-lines.jsonl.gz` | Every request line and answer line of one run on each build. |
| `runs/tip-1-read-back.txt`, `runs/tip-1-store-times.txt` | The two Reads of the first pair, and what the kernel store holds of the two records. |
| `runs/times.tsv` | The times of the eight runs taken in turns. |
| `checks/` | The logs of the checks that were run on the branch. |
| `requests/` | The seat's requests to the lead as they stood when the branch's last commit was made, with the lead's answers. |

The runs: `tip-1`, `tip-2` (the tip's build, twice, rows equal), `proto-1` (the prototype's build on the same store,
ahead of `cargo fmt` and of its tests), `proto-2` (the build of the prototype's commit `dcbba93538`; rows equal to
`proto-1` in every column but the time), `tip-t1` to `tip-t4` and `proto-t1` to `proto-t4` (the two builds in turns),
`tip-imported-1` (the tip's build on a second data root that took the workspace by `workspace export` and
`workspace import`; rows equal to `tip-1` in every column but the time, and its results name no author, as the
README says of an import that names no person).

The tidyings: `oq` (by the list's order, the world's own question), `os` (by the list's order, the question of a
caller that holds the earlier value), `rq` and `rs` (the same two wordings by `recency`), all four on the prototype's
build; `os-tip` and `rs-tip` on the tip's build, where `rs-tip` is the control that decides nothing.

Two runs more on the prototype's build: `proto-seed-3` (the world of the second seed, workspace `fw-s3`), and
`proto-corrected` (the control: the first world with each restatement sent as a `correct` of its subject's first
statement, `factworld.ts seed-correct`, workspace `fw-corrected`).

On a version 1 binding (`H505_VERSIONS=1`): `proto-version-1` (the prototype's build, first data root) and
`tip-imported-version-1` (the tip's build, the imported copy); the answer lines of the two are byte for byte equal.

Two runs on the product's newest release, the build of the tag `eidnara-2026.12.29` from its GitHub release, on a data
root of its own: its gateway serves no `write`, so the world went in by the seeding mode (`factworld.ts seed-marker`,
`keys-release-fw-1.json`), and `release-2026.12.29` is the 2,560 Finds there.

`mutants/result.txt` ends with a fifth trial, of the standing lane of generated sequences and not of the branch's
tests: given the member to compare, the lane passes a scripted provider whose places are reversed.

## To run it again

Build as the README's Install block says, with the eight locked inputs taken from the release `eidnara-2026.12.29` on
GitHub in the place of `bun run inputs:fetch`, and keep the payload beside a copy of its manifest:

```bash
. ./env.sh <build dir with payload/ and payload-manifest.json> r1
host start --payload-dir "$BUILD" --payload-manifest-digest "$(digest_of)" < /dev/null
bun factworld.ts seed "$BUILD/payload/bin/eidnara-host" "$ROOT" world.json fw-1 keys-fw-1.json
bun factworld.ts ask "$BUILD/payload/bin/eidnara-host" "$ROOT" world.json fw-1 keys-fw-1.json runs tip-1
host stop
```

`env.sh` names the seat's scratch directory in its first line; change it to a directory of your own whose path with
`/r1/data` holds 84 bytes or fewer.
