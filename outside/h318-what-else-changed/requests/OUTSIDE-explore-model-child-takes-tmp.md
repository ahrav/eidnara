OUTSIDE explore: the daemon's own model child takes `/tmp` as its temporary directory, outside the arm and outside the run

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h318 (explore, system), host x86_64, default branch at `b21f05bf5` with the seat's recorder (`eid-outside/eid-1/outside-h318-system`). A small one, found while clearing what my runs left on the host; it belongs beside `OUTSIDE-explore-shared-scratch-directory.md`, whose prototype (an arm's own `TMPDIR`, `8cf57c435`) does not reach it.

**What I saw.** In one run alone the product made model calls of its own through the daemon's closure: run `p2c`, where the arm `fresh, eidnara_off` was given a context window of 30,000 and two requests of the caller `history_summarizer` came to the arm's closure gateway at 05:28:47 and 05:28:58 UTC. The recorder's process table of that arm (`~/research/outside/runs/p2c/procs.jsonl.xz`) holds the process that made them, beside the harness and the daemon:

| process | exe | working directory | `HOME` | `TMPDIR` | names in its environment |
| --- | --- | --- | --- | --- | --- |
| the harness | `~/.local/lib/node_modules/opencode-ai/bin/opencode.exe` | `<arm>/work` | `<arm>/home` | `/data/tsw/tmp` (the operator's) | 62 |
| the daemon | `target/debug/examples/direct_host_fixture` | `/data/tsw/checkout` | `/home/tsw` | `/data/tsw/tmp` | 57 |
| the daemon's model child | `<arm>/host-data/harness-closures/e6d62f83…/files/bin/opencode` | `<arm>/host-data/eidnara/model_execution/cwd` | `<arm>/host-data/eidnara/model_execution/runs/model_execution-opencode-…` | unset | 12 |

The model child is started with an environment of its own (12 names, a home below the arm's data), and with no `TMPDIR`, so its OpenCode takes `/tmp`. Behind the run these stood in `/tmp`, made in that minute (`ls -la`); no other of my 45 runs had a call of the product through the closure:

```
drwxr-xr-x.  2 tsw tsw 40 Dec 30 05:28 /tmp/opencode
 514960 05:28:46 /tmp/.bun-1001-71b650bef1b3e52c.node
2846400 05:28:46 /tmp/.bun-1001-89812e6e6a68aaeb.so
```

`/tmp/opencode` is the directory that OpenCode names to a model for work outside the workspace; the two files are what its runtime unpacks. So where the product folds a history or runs another call of its own, its model child shares `/tmp` with every arm of every run on the host and leaves entries outside `--out`. By the code this holds under the sandbox of a run of record too: `HermeticHostStack.start` (`packages/e2e-tests/src/rust-runner/hermetic-host.ts`) starts the daemon with `spawn` from the driver, outside the launcher that masks `/tmp` for a harness, and the model child is the daemon's. I could not run the sandbox on this host.

No figure moved by it in my runs: the summarizer's request offers no tool, and nothing read what was left. It is a second shared place of the kind that plants 13 and 14 of `OUTSIDE-explore-table-2-plants.md` showed for the harness, and one that the arm's own `TMPDIR` of the seat's prototype leaves standing, since that variable goes to the harness and not to the daemon.

**What I would change.** The model child's environment is the product's to build (the daemon's runner of a harness closure): give it a temporary directory below its run's own directory, as it has a home there. In the evaluator alone, the daemon of an arm could be started with `TMPDIR` below the arm's root, which a child with no `TMPDIR` of its own does not inherit either, so the first is the cure. I did not prototype it: the runner is the product's, outside the files of the comparison.

I removed the three entries from `/tmp` behind reading them.

Limits: one run in which the product's own model child ran; the sandbox's part is from the code alone.
