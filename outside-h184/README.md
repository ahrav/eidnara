# Outside seat h184 (explore, fields): a store that release 1 wrote, read by the tip

A prototype branch of an outside seat of the campaign eid-1. Nothing under this directory is for landing; the
prototype itself is the commit below it (`crates/daemon/src/store_look.rs`, the `stores` command of `eidnara-host`,
`crates/daemon/tests/store_look.rs`). The findings and the result table are requests to the campaign's lead
(`OUTSIDE-explore-table-1` to `-3`, `OUTSIDE-explore-stores-look`, `OUTSIDE-explore-fixture-root`).

- `proxy/h184-proxy.ts`, `proxy/env.sh`: the forward proxy that stood in the way of every call that left the host
  (a CONNECT to loopback is tunnelled, every other host is answered 403 locally), after seat h181's.
- `lab/src/`, `lab/steps/`, `lab/mk.sh`, `lab/start-lab.sh`, `lab/run-step.sh`, `lab/chain.sh`, `lab/run-fx.sh`: the
  fill and the sessions, through the e2e package's own harness and scripted peers of the tree that is under test
  (release 1's tag or the tip). `mk.sh` renders the sources for one tree; a lab is one long-lived process that runs
  step modules against one shared context. `lab/release-1-tree.patch` is the change to the tag's scripted
  extractor and peer (harness code alone) that the fill needs.
- `lab/host.sh`, `lab/traced-start.sh`, `lab/real-run.sh`, `lab/killstart.sh`, `lab/restore.sh`: the real
  `eidnara-host` of release 1's pinned archive and of the tip on a copy of the stopped root, under `strace`, and
  the start that is ended with SIGKILL.
- `lab/trace-tables.ts`, `lab/dbdiff.sh`, `lab/snapdiff.sh`, `lab/filelist.sh`, `lab/wordcount.sh`: the tables: one
  line a file a system call named, one line a table with the pages read and written (by `dbstat`), rows compared
  whole between two copies, and where a word still stands.
- `lab/tools/gwread.ts`, `lab/tools/gwkeys.ts`, `lab/tools/gw.ts`, `lab/gwpair.sh`: the same Finds and Reads of
  version 1 through two builds' gateways.
- `evidence/`: the counts and differences that the requests cite (`table-rows.txt`: base2, c1, t1, r1c, tipfx;
  `killrun.jsonl`: the twenty cut starts; `blocks/`: the `<project-memory>` blocks; `proto.base2.json`: the
  prototype's answer on the release-1 root).

The paths inside the files are those of the seat's host. Every text in the fill is invented.
