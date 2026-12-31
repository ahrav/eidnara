# Records of the outside seat h386 (use, usability), statement O5.5

Kept on this branch alone; no part of a tree that a ticket lands. The findings and the result table stand in the
campaign's requests `OUTSIDE-use-*.md`. Host x86_64, 31 December 2026, default branch at
`f33db02f65648f12846cb86cc0eedf018649dc23`.

The instrument is `packages/e2e-tests/scripts/h386-named-walk.ts`: the story of `typed-walk.ts` for one person who
names herself in the user file (`"principal": "alice"`), with the name set at each moment of the story. Its header says
how it is run and names each variant. A cell is `<schedule>:<first harness>:<place>`; the schedule has a letter for each
of the three sessions:
`a` where the user file names alice, `n` where it names nobody, `s` where the harness ran while the name was written,
and `r` the same with a restart of the daemon behind the writing. A fourth part of a cell's name is `restate` (the
correction said once more with no name) or `contest` (a trial of the extractor's answer).

- `runs/run1/`: the first form of the instrument (`h386-named-walk.v1.ts` there), 13 cells; `between` is `naa`, `start`
  is `aaa`, `late` is `nna`, `none` is `nnn`.
- `runs/run2/`: the 32 cells of the eight schedules of `a` and `n`. The four cells with an `error` took every reading and
  then waited for a notice that Pi's RPC mode does not send; `run3` has them whole.
- `runs/run3/`: `naa` and `ana` with the README's cure (`mark_stale`), and `naa` and `nan` with the correction said
  once more with no name (`*-restate.json`).
- `runs/run4/`: sixteen cells again, with each session's `/eidnara-status`, and the first cells of `asa` and `nas`.
- `runs/run5/`, `runs/run6/`: `asa`, `nas`, `ara` and `nar` in both orders. In `run5` three cells ended at a wait, which
  the requests name; `run6` has them with the instrument waiting for the harness's status behind the restart.
- `runs/run7/`: the trial `contest`, and two cells again, with the example of this branch's third commit, whose task
  refuses a second start under another principal.
- `runs/run8/`: two cells with what Pi set in its footer.
- `runs/run9/`: `naa` with an extractor that names no rule that it may not replace (`*-obeys.json`), and `naa` with
  the correction said once more under the person's name (`*-again.json`).
- `runs/run10/`: `naa` with `explicit_reject` in the place of `mark_stale` (`*-reject.json`).
- `runs/run11/`: three cells with the example of this branch's last commit on it: a task that was begun under no name
  goes on under one, and a task that was begun under a name is refused under another or under none.
- `runs/run12/`: eight cells in which the person stays one more turn and ten seconds in the session of the correction
  (`*-linger.json`), with what that session showed her in `told_2`.
- `runs/run13/`: the 32 cells of `a` and `n` with a daemon whose own user file names alice wherever the harness's file
  does (`*-onefile.json`).
- `typed-walk-at-the-tip/`: one run of the tree's own `typed-walk.ts` at the same tip, as a control.
- `summary.jq`, `summary.txt` (runs 1 to 6, the table of the requests) and `summary-all.txt` (runs 1 to 13, 169 records): one line a
  record, counted, as `for f in runs/run*/*.json; do jq -r -f summary.jq $f; done | sort | uniq -c` gives it.
- `requests/`: the seat's requests as filed, the lead's answer to the bet among them.
- `resumed-task-checks-its-name.patch`: the two commits of this branch on the example and its tests as one patch against
  the default branch's tip.

One JSON file a cell: `steps` (each act with its second, and what each harness showed its user), `before` and `after`
(the memory block of the second harness's first request and of the first harness's behind the correction), `rows_*`,
`list_3` and `status_*` (what the person's list and status hold), `tools_v1` and `tools_v2` (one Find and its Reads by
the tool mode, bound as `walker` under version 1 and as `alice` under versions 1 and 2), `begin_*`,
`resume_<begun>_<started again>` and `late_*` (the starts of the example `resumed_task`, `n` without `--principal` and
`p` with `--principal alice`, each with its command, status, standard output and standard error), `extractions` (what
the scripted extractor was offered and answered), and `cure` with the same readings behind the cure. `logs/` holds the
line that each cell printed.
