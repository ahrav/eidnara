# Outside seat h434 (use, usability), campaign eid-1: the rig and the records of "the no that was written wrong"

This directory stands on the seat's own branch and is no part of any tree that lands. It holds what the seat's
requests (`OUTSIDE-use-*.md`, copied under `requests/`) cite, so that a reader can check a cell or run it again.
The branch opens no pull request. Its one commit outside this directory is a prototype for the finding
`OUTSIDE-use-block-no-misread-as-yes` (four files; see `requests/OUTSIDE-use-block-no-prototype.md`).

The bet (the seat's own, for the source's statement O5.2, "each offered on their own"): a person who wants exactly
one of automatic capture, context selection (the block, the search hint), summarization and history edits off,
writes that one no into the file that `eidnara setup` wrote, from the README's section "Configuration" alone, and
makes one ordinary slip that is not a misspelled key name: a value of another type, another shape, the same block
twice, a file that is not read for the key, a file that does not parse. Walked on 31 December 2026 from 11:55 UTC
on a build of `origin/main` at `9946d526c0a1c9690313d61874b846111ec8eff5`, installed by the README's Install block
(`rig/build.sh`), with Node.js 24.24.0 and Bun 1.3.14 on an x86_64 host, Pi 1.12.0 and OpenCode 1.19.6, behind a
scripted model.

## What is here

- `rig/`: the rig of seats h229, h252, h279, h331 and h410 (`lib.ts`, `peer.ts`, `tty.ts`, the keys typed at
  setup; taken from the branch `eid-outside/eid-1/outside-h410-usability`), with this seat's walk:
  - `slip.ts`: one cell. `SLIPS` at its head is the list of slips and controls, each with what the person wrote.
    A cell is `pi-<slip>` or `oc-<slip>`; `-r<n>` behind it is a repeat on fresh roots, `-fix` mends the line
    behind the first session (the quotes taken away), `-proto` is a run on the prototype's build. The hour behind
    the slip is seat h410's `hour.ts`: two typed rules, one explicit memory and two searches; a later session; a
    long session with a tool's output, the mark on it and turns of 40 KB until a summary stands in a request; a
    last session.
  - `lane-slip.sh`: `bash lane-slip.sh <lane> <port> <cell> [<cell> ...]`, a scripted model of the lane's own and
    each cell in turn. `run-matrix.sh`: the 68 cells of the first round on 24 lanes.
  - `sumslip.ts`: one row a cell from `out/<cell>.json` into `out/rows.json`. `tableslip.ts`: the two tables.
    `show.mjs`: one row, whole.
  - `build.sh`, `harness-install.sh`: the README's Install block in the build tree, and the two harnesses under a
    prefix each.
- `out/rows.json`: one row a cell (102 cells: 88 on the build of the tip, 14 on the prototype's): the counts of the scripted model's request log (extraction
  requests, summarizer requests, the block's bytes in the first request of the second and the fourth session, the
  tools offered), the rows of the capture queue at the end, and the words of each surface (what was told at a
  session's start, the status lines, the doctor's WARN and FAIL lines, setup's second run, the configuration lines
  of the daemon's and the plugin's log).
- `out/table-1.md`: the counts by slip (the request `OUTSIDE-use-table-1`). `out/table-2.md`: every row's words,
  slip by slip and harness by harness (the request `OUTSIDE-use-table-2` has them by pattern).
- `out/cells-json.tar.gz`: the whole record of each cell (`<cell>.json`: every step, what the model was sent
  request by request, the files as the person left them).
- `out/cells-screens.tar.gz`: by cell, the whole screens of setup, of the doctor behind the slip and at the end,
  and of setup's second run.
- Where a request names `out/<cell>.json` or `out/<cell>/6-doctor-behind-slip.txt`, the file stands in one of the
  two archives: `tar -xzf out/cells-json.tar.gz -C out` and `tar -xzf out/cells-screens.tar.gz -C out` bring them
  out. `out/pi-t-inj-str.json`, the cell that the first finding cites, stands beside them as it is.
- `requests/`: the seat's requests to the lead as filed, with the lead's answers as they had arrived.

## What it is not

No benchmark and no test of the repository. The paths in the rig are those of the seat's scratch directory and
have to be changed to run it elsewhere. The rig starts daemons under data roots of its own and uses no login, no
provider and no key: the keys in `lib.ts` are made-up words of no account. The model is a script, so the records
show what the product does with what a model answers, and not what a real model answers. OpenCode runs through
`opencode serve` and Pi through its RPC mode: no terminal of either was seen, so OpenCode's toast and dialog at a
terminal's start are not in the records.
