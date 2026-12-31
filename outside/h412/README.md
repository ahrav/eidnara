# Records of the outside seat h412 (use, ergonomics), statement O5.5

Kept on this branch alone; no part of a tree that a ticket lands. Host x86_64, 31 December 2026, 05:09 UTC on. The
default branch stood at `3e3647d13c315b07269661fe9cf0387a148b221d`. The findings and the table stand in the campaign's
requests `OUTSIDE-use-*.md`, of which `requests/` holds a copy as they stood at the seat's end.

The seat's target: the second start of the host's task (the example `resumed_task`) as an operator's supervisor gives
it behind a restart, with one thing changed a start. The instrument is `packages/e2e-tests/scripts/h412-second-start.ts`.

- `out/<run>/`: one run of the instrument over the four tellings (Pi first and OpenCode first, a checkout's root and a
  directory with no repository): `commit`, `began`, `ended`, `status`, `stdout.log` (one line a start), one JSON file a
  telling with each start's arguments, environment, working directory, status and both streams whole, and `table.tsv`,
  which `scripts/table.jq` makes of them.
  - `run1`, `run2`: the tip, 32 starts a telling.
  - `p1`, `p2`: the first form of the prototype (`4b7aaf2e43`), 33 starts.
  - `p3`: the same with the start `e4`, the gateway of the release tag `eidnara-2026.12.29` (`5ca47bb6d8`).
  - `p4`, `p5`: the prototype as it stands (`b2c90831d4`), 34 starts.
  - `control`, `control-prototype`: the tree's own `typed-walk.ts` at the tip and with the prototype, which read alike.
- `out/pinned-by-hand/`: the example against the real daemon of release 1's pinned build, started by the README's block
  with a home and a configuration directory of its own: the task beside `host start` (`at-the-start.txt`), a relative
  state file (`relative-state.txt`), the tip's gateway against that daemon and no daemon (`another-build-and-no-daemon.txt`).
- `out/tip-daemon-by-hand/`: the same against the tip's real daemon over a development payload, as the daemon crate's
  lane `portable_build` starts it: the tip's example and the prototype's beside `host start`
  (`at-the-start-*.txt`), the daemon stopped and killed (`no-daemon.txt`), each form of the state file read by the
  other build of the example (`state-forms.txt`), memory turned off between the two starts (`memory-off.txt`), and
  the task started again with a neighbouring folder whose rule was seeded (`other-folder.txt`).
- `scripts/`: the shell around the runs. `runall.sh` names the scratch directory of the seat's host; `build-old.sh`
  built the older gateway in the checkout's one target directory, behind which the checkout's own crates had to be
  touched to be built again, since Cargo took the other worktree's libraries for theirs.
- `logs/`: the build, the local checks (`local-checks-final.log` is the whole set at `cff71fb8cb`), and the first run
  of `portable_build resumed` against the prototype, whose two failures show which pinned lines the prototype moved.

No real cron and no systemd unit started a task; the environments are the ones their manuals give. The daemon of the
tellings is the typed walk's fixture; the gateway and the task are the tree's own programs.
