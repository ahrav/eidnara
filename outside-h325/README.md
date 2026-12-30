# A stranger's host, from the release alone (outside seat h325, lens use, word usability)

This directory is the prototype of one outside seat of the campaign eid-1. It opens no pull request and belongs to
no ticket. The branch is cut from where the seat's checkout stood (ec3143933c), which is older than the portable
contract; nothing here builds against this tree. It builds against a clone of the release's tag.

What it holds:

- `src/`: a host of the portable contract in TypeScript for Bun 1.3.14, written from `docs/portable-contract.md`
  of the tag `eidnara-2026.12.29` and not from the reference client's source. `host.ts` binds, finds, reads and
  writes (`put`, `correct`, `retire`), reaches and ends; `gateway.ts` keeps the client rules (pairing by request id,
  discards, the host's own `unavailable` at the deadline plus 250 ms, the end of the output); `answers.ts` and
  `requests.ts` are the document's tables and its section Evolution as code; `filter.ts` is the host as a program
  between a caller's lines and its gateway; `walk.ts` is the host's own walk with a joint record of its own.
- `suite/`: the harness of a second repository, as the README's section "The contract release's pinned build"
  gives it. `tests/joint.rs` runs one directory of case files on one provider, at the interface, through the host's
  program behind `ThroughProgram`, or with the program in the gateway's place behind `launch.sh`, and writes the
  suite's report as JSON. `tests/support/through_host.rs` is the seat's own form: what `ThroughProgram` is, in
  small, with a far end that carries version 2 (`reach`, `end`, `write`).
- `replay-c.ts`, `replay-d.ts`: two replays by hand against a real gateway whose daemon is stopped.
- `joint/`: the joint result of each run, as the suite serialized it, and the host's own records of its walks.

To run it again: make a scratch root `R` with this directory copied as `R/host`, the tag cloned as `R/rel`
(`git clone --depth 1 --branch eidnara-2026.12.29 <repository> R/rel`), and the directories `R/runs`, `R/dr` (mode
700) and `R/config`. Then, with `H325_ROOT=R`:

```
./run.sh iface-scripted-v1 scripted v1                          # the suite alone on the scripted provider
./run.sh prog-build-v1 build v1 bun run R/host/src/filter.ts    # the pinned build, through the host's program
H325_FORM=host ./run.sh form-scriptedwrite-v2 scripted-write v2 bun run R/host/src/filter.ts   # version 2, the seat's form
./walk.sh R/runs/walk-scripted.json                             # the host's own walk on the scripted provider
```

`provider` is `scripted`, `scripted-both`, `scripted-write`, `build` (the pinned build, by
`BuildProvider::from_build_file`) or `launcher` (`BuildProvider::new` over `H325_LAUNCHER` and `H325_START_ARGS`).
`H325_VARIED` names the suite's variations for a run behind `ThroughProgram`. The findings and the table stand in
the seat's requests to the lead (`OUTSIDE-use-*.md`), not here.

`diff/` lays this host's reading beside the contract crate's on generated lines: `gen.ts` and `gen-answers.ts` write
the request lines and the answer lines, `mine.ts` and `mine-answers.ts` give this host's verdicts, and the tests
`verdicts` and `answer_verdicts` of `suite/tests/joint.rs` give the crate's (`H325_CORPUS` or `H325_ANSWERS` names the
generated file, `H325_VERDICTS` the file to write). `decodability-before.tsv` holds the 305 answer rows on which the
two readers parted at the host's first pass: this host's reading, the crate's, and the row's label.

`joint/final/` holds the table's runs at one revision of the host (`final.sh`; `host_revision` in each report names
the commit): `<road>-<provider>-<set>.json`, where the road is `iface` (the suite alone), `prog` (`ThroughProgram`),
`form` (the seat's form), `place` (the program in the gateway's place) or `varied` (`ThroughProgram` under all ten
variations), the provider is `scripted`, `pinned` (the release's pinned build) or `source` (a debug build of the
release's source), and the set is `v1` (`fixtures/`) or `v2` (`fixtures-version-2/`). `answers-place-*.jsonl` are the
answer lines that the real gateway wrote to the host in the `place` runs. `walk-*.json` are the host's own records.
`joint/dev/` holds the runs that the seat's findings cite by name, made while the host was written.

The host's last revision also hands on a `capture` (`offer`, and `work` with no member), and the seat's form carries
an `offer`. `joint/final-d8e1b4dcf/` is the table at the revision before that, which the seat's first table cites;
`joint/final/` is the table at the last revision.

`diff/probe.ts` sends every generated request line to one real gateway and `diff/expect.ts` writes what the document
has that build answer; `probe-pinned-diffs.tsv` (empty) and `probe-source-diffs.tsv` (one row, which the document
names) are the lines on which a build answered otherwise.

`joint/tip-38b35e57a/` holds one further set of runs: the same host, written from the release's document, under the
suite and the scripted provider of the default branch as it stood at 38b35e57a. `suite/tip.patch` is what the harness
needed for that suite's public interface (the form of a `SentCapture`, a member of `Statement::Workspace`, the paths).

Beside each report `<label>.json` the harness writes `<label>.joint.json`, the seat's own joint record: the host's
revision, the build as the run names it and as the suite names it, the contract version of each Bind that was bound
with its count (taken by `suite/tests/support/recording.rs`, a provider that stands next to the real one), the
version the suite's report states, the case set with a digest of its files, the road and the counts.

The provider `package` in `joint/final/` is `payload/bin/eidnara-host` of `eidnara-host-linux-x64-gnu-0.1.0.tgz` from
the release's page (its sum in `release-page-SHA256SUMS`), started as the pinned build's block starts its build, with
the unpacked package as `--payload-dir`. `walk-package.json`, the two `replay-*-package.gatewaylog` and
`diff/probe-package-diffs.tsv` are the walk, the replays and the probe on that build.
