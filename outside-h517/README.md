# Outside seat h517 (use, usability; statement O6.4)

The seat's records, 1 January 2027, 07:31 UTC onward, on a host of x86_64 (`uname -m`). The target was the documented
road from the documents to a comparison's report (`bun run eval:compare`) as a person walks it who must answer "did this
run exercise each of the seven conditions?" from the documents and the run's own directory.

Every run here is a TRIAL: no `--kind`, the scripted model of the end-to-end package in the provider's place, a
workflow and labels of the seat's own making. No real model was called. No figure of a run is a quality figure.
The runs `t1` to `t11` are of the default branch at `04aa09b269`; `t13` is of `c3d6bb2bfd`.

Nothing here is a ticket's change, and the branch opens no pull request.

## What stands where

- `requests/`: the requests to the campaign's lead as they stood at the seat's end, with the lead's answers: the bet,
  the findings, the two parts of the result table and the result note. Read these first.
- `own/`: the seat's own programs. `make-files.ts` writes a workflow, its labels, the fixed inputs and the scripted
  model's truth (the README of the package says that no command writes the first two). `compare-scripted.ts` starts the
  repository's `eval:compare` whole, with the scripted model as its provider; `compare-scripted-slow.ts` holds the first
  task's answer for 50 s so that its deadline stops it. Their imports name the seat's checkout by its path.
- `files/`: what `make-files.ts` wrote, and the variants of the inputs (`inputs-naive.json` with four tools stated,
  `inputs-deadline.json` with a task deadline of 5 s, `inputs-both.json` for OpenCode and Pi).
- `road/`: the output of each command of the road, numbered in the order of the walk (`01-help.txt` to
  `22-tip-rerun.txt`), with the start and the end of the longer ones.
- `runs/`: what each run left that is small. `t1-naive` (no record of any arm), `t2-whole` (the whole trial: page,
  records, isolation records, scores), `t4-sigint` (a harness that died), `t5-stopped-by-hand` (a run stopped at the
  terminal, reported by the README's two lines), `t6-long-tmpdir` (the isolation target failed six times),
  `t8-deadline` (a task stopped in each arm), `t9-daemon-killed`, `t11-both` (OpenCode and Pi, 16 arms), `t13-tip`
  (the whole trial again at the tip), and `plants/` (the report's step by hand over `t2`'s records: a control, an off
  arm whose head counts six stored memories, a registry without two conditions). Each `fault-section.md` is the page's
  section "### Fault cases".
- `prototype/`: the records of the one prototype, the commit "Prototype: an arm with its memory off that stored a
  memory is named by the command and on the page": its test failing at `04aa09b269`, the checks run at it, its patch,
  and the two pages of the step under it.

## Limits

One host, one run of each kind, a scripted model, made-up labels, no run of record (the seat's login is refused `sudo`),
no earlier release given, no payload built. The paths in the logs and in `own/` are those of the seat's host.
