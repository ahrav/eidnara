# Records of the outside seat h386 (use, usability), statement O5.5

Kept on this branch alone; no part of a tree that a ticket lands. The findings and the result table stand in the
campaign's requests `OUTSIDE-use-*.md`. Host x86_64, 31 December 2026, default branch at
`f33db02f65648f12846cb86cc0eedf018649dc23`.

The instrument is `packages/e2e-tests/scripts/h386-named-walk.ts`: the story of `typed-walk.ts` for one person who
names herself in the user file (`"principal": "alice"`), with the name set at each moment of the story. Its header says
how it is run. A cell is `<schedule>:<first harness>:<place>`; the schedule has a letter for each of the three sessions,
`a` where the user file names alice and `n` where it names nobody.

- `runs/run1/`: the first form of the instrument (`h386-named-walk.v1.ts` there), 13 cells; `between` is `naa`, `start`
  is `aaa`, `late` is `nna`, `none` is `nnn`.
- `runs/run2/`: all 32 cells. The four cells with an `error` took every reading and then waited for a notice of Pi that
  its RPC mode does not send; `run3` has them whole.
- `runs/run3/`: `naa` and `ana` with the README's cure (`mark_stale`), and `naa` and `nan` with the correction said
  once more with no name (`*-restate.json`).

One JSON file a cell: `steps` (each act with its second, and what each harness showed its user), `before` and `after`
(the memory block of the second harness's first request and of the first harness's behind the correction), `rows_*`
and `list_3` (what the person's list holds), `tools_v1` and `tools_v2` (one Find and its Reads by the tool mode, bound
as `walker` under version 1 and as `alice` under versions 1 and 2), `begin_*`, `resume_<begun>_<started again>` and
`late_*` (the starts of the example `resumed_task`, `n` without `--principal` and `p` with `--principal alice`, each
with its command, status, standard output and standard error), `extractions` (what the scripted extractor was offered
and answered), and `cure` with the same readings behind the cure. `logs/` holds the line that each cell printed.
