# Records of the outside seat h369 (use, ergonomics), statement O5.5

Kept on this branch alone; no part of a tree that a ticket lands. The findings and the two result
tables stand in the campaign's requests `OUTSIDE-use-*.md`. Host x86_64, 30 December 2026, default
branch at `e39478d2bd6974257ac84d897780a223775d3544`.

- `runs/<name>/`: one run each of `packages/e2e-tests/scripts/typed-walk.ts` or of the example
  `resumed_task`: `stdout.log` and `stderr.log` (each line with the second it came), `status`, and
  where there is one the commit, the planted break and `dump.jsonl`, the record of what a cell read.
  - `green1`, `dump1`, `dump2`: the tip, whole (twice) and three cells.
  - `before-2308`, `after-2308`: the first parent and the merge of #2308.
  - `refusals`, `no-pi-dist`: one prerequisite of the header missing.
  - `plant-p1`, `plant-p2`, `plant-p2-told`, `plant-p3`: one clause broken on purpose.
  - `sigint`: the walk stopped in its second cell.
  - `notices`, `list`, `show`, `toasts`, `toasts2`: what Pi told its user behind a correction, and
    the person's `list` and `show` there; OpenCode's toasts through its server.
  - `task-by-hand`: the state files of `resumed_task` against the pinned build of release 1.
  - `prototype`, `by-script`: the tip with this branch's first commit.
  - `fresh`, `fresh-walk`: the header's five lines and the walk on a second tree of the tip with no `node_modules`.
  - `strace`: the addresses that two cells connected to.
- `plants/`: the three planted breaks, each a patch against the tip.
- `h369-dump-instrumentation.patch`: the recording lines, as a patch against this branch's first commit, that the runs with a `dump.jsonl` had in
  the walk; they change no act and no reading of a cell unless `H369_LIST` or `H369_EXTRA_TURN`
  is set, and `H369_LATE_LIST` adds the list and `show` behind a late reading (`runs/late-list`); `H369_OC_LOG` names the
  file of the OpenCode plugin's log (`runs/oc-log`).
- `scripts/`: the shell around each run. `logs/`: the build times and the local checks.
