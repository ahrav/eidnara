# Every door, green and red (outside seat h381, lens use, word ergonomics, for the source's statement O4.4)

This directory is the record and the scratch work of one outside seat of the campaign eid-1. It opens no pull request
and belongs to no ticket. The branch is cut from the default branch at `33bded449b`, not from where the seat's checkout
stood (`ec3143933c`), which is older than the portable contract.

The seat's question: where does the joint test result of the shared acceptance cases reach the engineer who runs them,
on the terminal, in the log and on disk, when the run is green and when it is red, and does it name the host revision,
the Eidnara build and the contract version there. The findings and the tables stand in the seat's requests to the lead
(`requests/OUTSIDE-use-*.md` here are copies as filed).

What it holds:

- `records/green`, `records/red-case`, `records/red-refused`, `records/red-build`: what each door printed, word for
  word, at the default branch (`33bded449b`), and the report that one lane kept. `records/red-case-first-try` is a
  first run in which one of two changed files was refused by the loader; `records/red-case-version-2` is version 2's
  two lanes under one changed expectation of a shared-case file of that directory; `records/other` holds the README's block run
  against the default branch's crates, the block with the report kept, and the run with an empty host revision.
  Each `planted.diff` is the one change of its condition.
- `records/prototype`: the same doors on the prototype (the commit `1e31e0c1b9` of this branch), with what each lane
  kept under `target/tmp/` in `kept/`, and the README's block as the prototype words it against the tag's crates.
- `second/`, `second-tip/`: the README's second repository, typed as written, with the crates at the tag
  `contract-release-1` and at the default branch's commit. `tests/d2.rs` is the block as written, `d3.rs` the block for
  a client that is a program, `d2red.rs` and `d3red.rs` the same over a launcher or a program that changes one text of
  the build's answers, `d2keep.rs` the block with the report printed as JSON, `d2empty.rs` with an empty host revision,
  `d2proto.rs` the block as the prototype's README words it. The paths in `d2red.rs` and in `faulty-launcher.sh` are
  the seat's scratch directory and the pinned build unpacked there as the README's first block unpacks it.
- `doors.sh`, `doors-build.sh`, `doors2.sh`: the commands of the tree's doors, as an engineer types them, with the
  output of each kept under a label.

The doors:

| | Door | Command |
|---|---|---|
| D1 | the release's check on the pinned build | `cargo test --locked -p portable-conformance --test release` |
| D2 | the README's block of a second repository | `cargo test --test d2` in `second/` |
| D3 | the README's block for a client that is a program | `cargo test --test d3` in `second/` |
| D4 | the conformance crate's lanes on the scripted provider | `cargo test --locked -p portable-conformance` |
| D5 | the lanes on a build of the checkout | `cargo test --locked -p daemon --test portable_build` |
| D6 | the lanes through the gateway library | `cargo test --locked -p daemon --test portable_gateway` |
| D7 | the joint lanes as CI's profile runs them | `cargo nextest run --profile ci …` with the filter of `doors2.sh` |

The conditions: green; `red-case`, one expectation changed in `fixtures/shared-case-3-replay-and-fresh-work.json`
(`"count": 0` to `1` at step 7); `red-refused`, two shared-case files changed so that the loader refuses them;
`red-build`, one fault in the build's answers (for a build of the checkout, `request.revision != revision` to
`request.revision > revision` in `crates/portable-gateway/src/read.rs`; for the pinned build, one text changed by a
launcher or a program in front of it).

The prototype on this branch (one commit, `1e31e0c1b9`): `impl Display for Report` in the conformance crate, one line
that names the three and counts the cases; `crates/daemon/tests/portable_gateway/kept.rs`, which names a lane's host
revision by the checkout's commit and keeps a lane's result under `target/tmp/`; the lanes of the release's cases, of
version 2's and of the shared-case files that use both; and the README's block and its paragraph on the result to keep.

To run a door again: `doors2.sh <label>` from any directory, with the checkout at `/data/tsw/checkout` (the scripts
hold that path), and for `second/` a `CARGO_TARGET_DIR` of its own, since a second checkout in the workspace's target
directory makes cargo build the workspace's units anew.
