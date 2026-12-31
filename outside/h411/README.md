# Seat h411 (outside, explore, system): a write sent again, built twice

The rig and the raw tables behind the requests `OUTSIDE-explore-retry-told-by-present-state`,
`OUTSIDE-explore-prototype`, `OUTSIDE-explore-real-harness-same-id`, `OUTSIDE-explore-retry-refused-by-source-kind`,
`OUTSIDE-explore-prototype-keeps-earlier-build`, `OUTSIDE-explore-correction-earlier-build`,
`OUTSIDE-explore-result-table-1` to `-6` and `OUTSIDE-explore-result`, for the source's
statement O5.1 (explicit authorized memory writes and corrections
work across harnesses, and a retried write takes effect once). This directory is a seat's measurement and belongs to
no tree that a ticket lands. The prototype is the six commits of this branch in
`packages/opencode-plugin/src/tools/eidnara-memory/` alone: `f771d8a002`, `70cca519b0` and `a6e8c841d8` give the
memory tool the gateway's shape for a write sent again; `c090708756`, `063b10217a` and `aacefc4264` keep a call that
the build before them delivered. The code to take is `aacefc4264`'s, or `a6e8c841d8`'s without that support; the two
between them each hold a fault that the next one mends.

Run on 31 December 2026 on x86_64 Linux (96 cores). The default branch stood at `3e3647d13c`, the open branch
`eid/eid-1/2079-gateway-serves-write` at `a499c64de8`.

## The question

The daemon replays a commit whose operation key and request digest equal a stored receipt's, ahead of its checks of
what the commit names. The digest is the client's. The memory tool of Pi and OpenCode took it from the operations
that it derives at each send; the gateway's `write` of ticket 2079 takes it from the members of the contract alone and
asks for the receipt ahead of the pair. What does each answer where something moved between a first send and the
same send again, and what does the tool answer once it has the gateway's shape?

## What stands here

- `rig/env.sh`: a fixture daemon under a data root of its own, the read-only look into the kernel store.
- `rig/tool.ts`: one process where a harness with the plugin stands; it runs the plugins' own `eidnara_memory`
  body and `/eidnara-memory-mark` (after seat h395's driver).
- `rig/drift.ts`: the tool's table, 42 cells: a call takes effect, something moves, the same call is sent again
  with its tool-call id, then under a new one (`results/drift-tip*.jsonl`, `drift-proto*.jsonl`, each run twice; the
  `.log` beside each holds every answer word for word; `results/table-tool.md` lays the two builds side by side).
  With `H411_FIRST_SRC` the first send is another build's (`drift-tipfirst`, `drift-protofirst`); with
  `H411_GW_HOST` the other hand is a `write` of the contract (`drift-x2079tip`, `drift-x2079proto`).
- `rig/gw.ts`, `rig/gwdrift.ts`: a real `eidnara-host gateway` of the build of 2079, by the lines of
  `docs/portable-contract.md`; 21 cells of a `write` sent again under its `write_id` (`results/gwdrift-w2079*.jsonl`,
  run twice; `results/table-gateway.md`).
- `rig/seeddrift.sh`: the seeding mode at the tip, 11 cells of a statement sent again (`results/seeddrift-seed.tsv`).
- `rig/bench.ts`: the time of four kinds of call at both builds against a release daemon, three runs each by turns
  (`results/bench.jsonl`, `results/table-bench.md`). A timing of one operation; it stays here.
- `rig/same-id-pi.test.ts`, `rig/same-id-opencode.test.ts`: one tool-call id delivered twice by a real Pi 1.10.0 and
  a real OpenCode 1.19.6 with the suite's mock provider, three runs a harness and a build
  (`results/same-id-*.log`).
- `rig/kinds.sh`: a revise and a merge of records whose source kind is not `assistant`, delivered again with nothing
  moved, at the tip, at the tip with `tip-probe-source-kind.patch`, and at the prototype (`results/kinds.tsv`,
  `results/kinds-*.log`).
- A call that the tip's build delivered first and the branch's delivers again: `results/drift-tipfirst.jsonl` (the
  prototype alone, `a6e8c841d8`), `results/drift-tipfirst-shim*.jsonl` (the branch's code at `aacefc4264`),
  `results/kinds-tipfirst-shim.txt` and `results/other-words-tipfirst-shim.txt` (at `063b10217a`);
  `results/drift-shim.jsonl` is the whole table at `aacefc4264`.
- `rig/histories.ts`: 300 generated histories of a call, zero to three changes by other hands and the call again (two
  seeds of 150; `results/histories-*.jsonl` and `.log`): the tip tells 174 of 300 that the call took effect, the
  branch's head 300 of 300; no second delivery wrote at either. `results/histories-tipfirst*.jsonl`: the same
  histories with the first send by the tip's source and the second by the branch at `aacefc4264`: 174 of 300, the
  tip's own answer in every history (at `063b10217a` seed 411 gave 62 where the tip gives 84).
  `results/histories-alice-*.jsonl`: seed 411 with every hand under one name of the user's configuration: the tip 84
  of 150, the head 150, a call of the tip's build 84, the tip's own answer in every history.
- `results/e2e-proto.log`: six files of the tree's end-to-end suite on bundles built from `a6e8c841d8`; `rig/e2e-both.sh`
  and `results/e2e-both.log`: eleven files on bundles of the branch's head and on bundles with the tip's `execute.ts`
  (38 pass, 6 skip, 0 fail on each, equal file by file); `results/e2e-head-aacefc4264.log`: the eleven files and the two
  real-harness files once more at `aacefc4264` (38 pass, 6 skip, 0 fail; `already applied` in both harnesses).

The scripts read the seat's scratch directory from `~/research/outside/scratch-path.txt` and their own files from
`~/research/outside/rig/`; `env.sh` names the checkout and takes the daemon's binaries from `$S/bin/<build>/`.

## Builds

Debug, but for the timing: `cargo build --locked -p daemon --bin eidnara-host`, `cargo build --locked -p daemon
--example direct_host_fixture --features direct-host-fixture`, `cargo build --release -p shm-native --locked` copied
to `packages/shm-native/shm_native.node`. The build of 2079 came from a worktree of that branch. The plugin source of
the tip's column is `git archive origin/main packages/opencode-plugin release docs/host-wire-protocol.md`, with the
checkout's `node_modules` linked in.

One thing to know before a second build: a worktree of another branch built into this checkout's `target` directory
leaves a daemon of mixed crates behind the next build from the checkout (Cargo held `host-runtime` for fresh, and the
daemon published the other branch's wire word, so every plugin refused it as "not confirmed as this install's"). No
run kept here used such a daemon: the binaries of each build were copied out as it finished, and after `cargo clean`
of the workspace's crates the checkout's build has the SHA-256 of the first one again (`cd32df20...` for
`eidnara-host`, `652c51e7...` for the fixture). Give a second checkout a target directory of its own.

## What the runs showed

| | tool at `3e3647d13c` | tool at the prototype | gateway `write` at `a499c64de8` | seeding mode at `3e3647d13c` |
|---|---|---|---|---|
| the same send again is answered as the first | 22 of 42, and 1 "the change stands" | 34 of 42 | 18 of 21 | 11 of 11 |
| of the rest | 8 under another name; 11 behind another hand's change or the user's reject | 8 under another name | 3 under another principal | |
| the second send itself wrote | 0 of 42 | 0 of 42 | 1 of 21 (a `put` under another principal, as the contract states) | 0 of 11 |

At the tip, 6 of the tool's refusals say "Nothing was written. To change it, revise <newer id>"; that revise, sent
with the same words, was applied in each, and the other hand's correction was no longer live behind it. A real Pi
and a real OpenCode showed the same in 3 of 3 runs each, and `already applied` in 3 of 3 with the prototype.

At the tip, a revise or a merge of a record of the source kind `model`, `user` or `memory_classifier` is refused
when it is delivered again with nothing moved (6 of 6): the probe rebuilds the first send's bytes without its source
kind. Two lines mend that at the tip (`tip-probe-source-kind.patch`, 8 of 8); the prototype rebuilds no bytes (8 of
8).

A call that the tip's build delivered first is refused by the prototype alone (0 of 7 known again) and known again
at the branch's head (7 of 7, and over 300 generated histories told what the tip's own second delivery tells in
every one), which sends the tip's bytes behind a spent key: a create's own operations, an archive's, and for a
revise and a merge the successor rebuilt from the row under the call's id where that row reads as the call states.
`execute.ts` has 1,260 lines at the tip, 1,201 with the prototype alone and 1,319 at the branch's head.

## Limits

Debug builds but for the timing; one host; the plugins' tool body driven by a script in the model's place but for
the two real-harness files, whose provider is the suite's mock; the gateway's `write` is an open ticket's head. The
classes of an answer are read from its words by `drift.ts`. The support for an earlier build's calls took three
commits: `c090708756` told a revise or a merge of other words under a used tool-call id that it was applied
(mended by `063b10217a`), and `063b10217a` refused an earlier build's create behind another hand's change of its
memory, which the tip answers from the receipt (mended by `aacefc4264`). Both were found by runs against the real
daemon, the second by the generated histories.
