# Outside seat h264 (explore, system), campaign eid-1: the rig and the records of the bet

This directory stands on the seat's own branch, `eid-outside/eid-1/outside-h264-system`, and is no part of any tree
that lands. It opens no pull request. Beside it the branch holds three tests and a prototype in
`crates/daemon/src/source_capture.rs` and `source_capture_tests.rs`, and one test in
`crates/daemon/tests/portable_gateway/host_records.rs`, named below.

The bet (the lead's, of 13:12 UTC on 29 December 2026, taken as "a source that may only be pointed at"): what the
product keeps of content that it may read or point at and is not told to hold, and what a permission that is taken
back leaves. Walked on `origin/main` at `c7abf6afca63`, x86_64, OpenCode 1.19.6 and Pi 1.10.0 through the
repository's own end-to-end harness (`packages/e2e-tests/src`) over `direct_host_fixture`, behind a scripted model.

## What is here

- `rig/markers.ts`: forty marked texts, each with three made-up words of its own (S silent, Q quoted, K a handle).
- `rig/model.ts`: the scripted model, one matcher of the mock provider for both harnesses. It answers the newest
  typed message alone; `h264:{...}` in a message orders a tool call, a quotation of a line that the request shows,
  or a fixed answer.
- `rig/lib.ts`: the workspace of a cell, the user's file, what a request shows, the snapshot.
- `rig/walk-oc.test.ts`, `rig/walk-pi.test.ts`: the walk of a cell (the roads, a fold, a daemon restart, a second
  session, snapshot 1, the change of permissions, snapshot 2, in OpenCode the delete of a session and snapshot 3).
  `H264_CELL` is `oc-off`, `oc-on`, `pi-off` or `pi-on`; `H264_VARIANT=keep` leaves capture on at the change;
  `H264_VARIANT=stale` (Pi) adds forty short turns behind the change; `H264_C2_FILLS` and `H264_C2_WAIT_MS` set the
  filler turns of the second fold and a wait where none came.
- `rig/walk-search.test.ts`: one OpenCode cell over the fixture's production query route, with a snapshot before the
  change, behind it and behind `search.lifecycle.rebuild`. It needs a built payload (`bun run inputs:fetch`,
  `bun run payload:dev`).
- `rig/scan.ts` (after seat h235's): every file and every value of every table of a snapshot, for each word, pieces
  of it, the SHA-256 of each text and its byte count. `rig/report.ts`, `rig/compact.ts`, `rig/reqcount.ts`: the
  tables.
- `records/tip/<cell>/`, `records/prototype/<cell>/`: each cell's steps (what each request showed and what the
  model answered), facts (the kernel's live descriptors, counters, the search lifecycle's status) and scans;
  `records/tip/*.md`: the tables; `records/fold/`: the runs on the second fold; `records/logs/`: the ends of the
  cargo runs; `records/requests-to-the-model.tar.xz`: every request the scripted model received.
- `requests/`: the seat's requests to the lead as filed.

## To run a cell

From `packages/e2e-tests`, with Node 24 first on the path and the fixture built
(`cargo build --locked -p daemon --features direct-host-fixture --example direct_host_fixture`):

```bash
H264_OUT=<dir> H264_CELL=oc-on EIDNARA_E2E_MODE=rust \
  EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN=<target>/debug/examples/direct_host_fixture \
  bun test ../../outside/h264/rig/walk-oc.test.ts --timeout 900000
cd ../../outside/h264/rig && H264_OUT=<dir> bun scan.ts oc-on <dir>/oc-on/snap1 snap1 > <dir>/oc-on/scan-snap1.json
H264_OUT=<dir> bun report.ts oc-on
```

`lib.ts` names the seat's scratch directory as the default of `H264_OUT`; give your own.

## The tests and the prototype of the branch

- `a_document_taken_off_the_list_retires_with_its_evidence`, `an_emptied_list_retires_every_captured_document`,
  `a_missing_documents_evidence_retires_with_its_row` (`crates/daemon/src/source_capture_tests.rs`): 3 failed at
  `c7abf6afc` and at the commit `bcbda8b78` that adds them.
- `f4ae263e6`: the prototype, `crates/daemon/src/source_capture.rs` +75 -11, with which the three pass; one existing
  test turns. `cargo nextest run --profile ci -p daemon --all-features --locked --lib`: 4481 passed, 19 skipped.
- `a_finds_candidates_leave_no_byte_under_the_data_root` (`crates/daemon/tests/portable_gateway/host_records.rs`):
  passes at the tip; the contract cell of the table.

## What it is not

No benchmark and no change of a ticket. The daemon is the fixture build of the tip's library, whose History
Summarizer repeats its input; the model is a script. The rig starts daemons under data roots of its own and uses no
login, no provider and no key.

## The prototype's second commit

`995d564d1`: the sweep of documents off the list is asked at every pass that composed its block and keeps no memo,
so that between two routes whose bindings froze different lists the one that composed last decides
(`the_list_of_the_pass_that_composed_last_decides_between_two_routes`, which failed on `f4ae263e6`). The prototype is
`crates/daemon/src/source_capture.rs` +62 -11 against the tip; `cargo nextest run --profile ci -p daemon
--all-features --locked --lib`: 4482 passed, 19 skipped. `records/prototype-2/` holds the three cells run with it,
`records/tip-run2/` and `records/prototype-run2/` the second runs of the cells.

## The message that a memory cites

`rig/walk-cited.test.ts` (after `packages/e2e-tests/tests/standing-rules-opencode.test.ts`): OpenCode on the
repository's Bedrock peer, whose scripted extractor quotes one sentence of a typed message of two; with
`H264_CAPTURE=0` and `1` it shows what the kernel keeps of the rest. It needs `XDG_CACHE_HOME` set to a scratch
directory, where the harness installs its pinned Pi. Records: `records/tip/oc-cited-off`, `oc-cited-on` and the same
under `records/prototype-2/` (the run on the branch's fixture).

## A store that the tip left, and two open sessions with different lists

`rig/walk-upgrade.test.ts` (`H264_TIP_BIN`, `H264_PROTO_BIN`): the tip's daemon retires a deleted document's row, then
the branch's daemon opens the same data root. Record: `records/prototype-2/oc-upgrade`.

`rig/walk-two-lists.test.ts` (`H264_ROUNDS`, the fixture by `EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN`): a session opens
under the list of four, the daemon's user file is rewritten with one document off the list while every process goes
on, a second session opens, and the two compose in turn. Records: `records/tip/oc-two-lists`, `-run2`, `-10-rounds`
and the same under `records/prototype-2/`.

## The prototype's third commit

`06204e250`: the list of the route bound last decides what the capture holds of a project's documents
(`SourceCapture::listed_documents`, the offer's `bind_seq`). Records of the walk of two lists on its fixture:
`records/prototype-3/oc-two-lists`, `-run2`, `-10-rounds`; the ends of its checks' logs: `records/logs/prototype-3/`.
