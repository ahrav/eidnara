# Outside seat h345 (explore, system): one path, two places

Research files of an outside seat of the campaign eid-1. They stand on this branch alone, which opens no pull request,
and enter no tree that a ticket lands. The prototype is the commit before this one and touches `crates/daemon/src`
alone.

Read at the default branch `f5f554ed339c40f1d3f6aff67c70c740f82c22ec` on 30 December 2026, host x86_64, Linux 6.12, xfs,
debug builds, Bun 1.3.14, Node 24.24.0. The findings are the requests `OUTSIDE-explore-*` that the seat filed.

The scripts name the seat's scratch directory (`/data/tsw/tmp/h345.euOxyj`) and the checkout (`/data/tsw/checkout`) by
their whole paths; a second run sets its own. They are run from `packages/e2e-tests`, whose sources they import, with
`/opt/node/line-24/bin` first on the path, after `cargo build --locked -p daemon --bin eidnara-host --example
direct_host_fixture --features direct-host-fixture`, the addon of `packages/shm-native` and both plugins' `build`.

| file | what it does |
| --- | --- |
| `waydefs.ts` | the ten ways (A to J) in which one path comes to name a second place, as file-system acts |
| `lib.ts` | a fixture daemon on a data root of its own, the gateway's lines, the seeding mode |
| `ways.ts` | each way on the gateway's road: seed, mapped Bind, Find, Read (`raw/ways-gateway-{tip,proto}.json`) |
| `talk-ways.ts` | each way in Pi: a rule typed, read for memory by the scripted peer, a new session's first request (`raw/ways-talk-pi*.json`) |
| `talk-ways-oc.ts` | the same in OpenCode (`raw/ways-talk-opencode-*.json`) |
| `witness.sh`, `reuse.sh` | what the file system says in each way, on 7 controls and 3 restores; reuse of inode numbers (`raw/witness-*.txt`) |
| `witness2.sh` | the same with a mark written on the first place, an extended attribute of its root, and six restores (`raw/witness2-*.txt`) |
| `young.ts` | the young-checkout notice as a function of age and of the block's count |
| `controls.ts` | controls and restores on the product, tip against prototype (`raw/controls-*.json`) |
| `bindtime.ts` | the time of a Bind, tip against prototype, side by side (`raw/bindtime.txt`) |
| `adopt.ts` | under the first form of the prototype: a restored folder is held, and served once its pin is removed by hand |
| `queue-check.ts` | where a sentence typed in the second place stands under the data root (`raw/queue-*.txt`) |
| `v2-check.ts` | the second form on a version 2 binding: the gateway answers `unavailable` for the second place's own record (`raw/sep-gateway-v2.txt`) |

In `raw/`, `tip` is the default branch, `proto` the first form of the prototype (`be9383d8b`, a hold) and `sep` the second
(`50673cdbd`, a project of its own). `H345_VERSIONS` lists the contract versions a Bind offers.

`H345_BIN_DIR` names a directory with `eidnara-host` and `direct_host_fixture` of one build; `H345_OUT` the file a run
writes; `H345_WAIT_MS` how long a typed rule is waited for.

`raw/*-tip2.json` are the tip's second runs, with the two steps that the second form's runs have. `raw/isolation-*.txt`
and `raw/nextest-lib-branch.txt` are the lines of the isolation target's and the crate's lib tests' runs that the
findings quote. The two probes of the isolation target stand in `crates/daemon/tests/portable_isolation/one_path.rs`.

`oc-long.ts` keeps one OpenCode open while its path comes to name another place (`raw/oc-long-*.txt`). `subdir.sh` and
`oc-subdir.ts` are the folder below a checkout's root across a branch switch that removes it and makes it again
(`raw/subdir-xfs.txt`, `raw/oc-subdir-*.txt`); `sep2` in `raw/` is the prototype with the pin of the checkout's root
(`fc0994ded`), and `run2` a second run of the same build.

`erase-road.ts` is the README's road to the memory of a deleted project (an empty directory at the old path, then
`workspace show` and `delete-memory`) on the tip and with each form of the pin (`raw/erase-road-*.txt`).

`waiting.ts` is a message that still waits for memory in the first place when the second takes the path
(`raw/waiting-*.txt`).

`notes.ts` is the agent's note written in the first place and read in the second (`raw/notes-*.txt`): a note of a
session is read by no later session on either build, and the second place's first note takes the number 2.
