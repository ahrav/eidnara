# Seat h207 (outside, explore, system): a repository that is large

Campaign eid-1, 28 December 2026, default branch at `61d414d03`, host x86_64 (96 cores, 369 GB of memory, XFS on one
NVMe disk). This directory holds the programs and the evidence of the seat. The findings are requests to the campaign's
lead (`OUTSIDE-explore-*`). The product code that this branch changes is the prototype that `OUTSIDE-explore-prototype`
describes, in two commits: `ce9038654` (the start of both plugins and their tools) and `0bcc6904b` (a Pi child's search). Nothing here is a ticket's change, and the
branch opens no pull request.

## The programs (`rig/`)

- `mkrepos.ts` (Bun): the four made-up repositories, `r100` (100 files), `r10k` (10,000), `r100k` (100,000 files in a
  deep tree with a `node_modules` and a `build` that `.gitignore` names) and `r100kd` (the third again with 5,000
  changed files, one untracked file of 500 MB and two links that point outside the root), each with the list of the
  200 files a session reads and edits.
- `mkhistory.ts`, `history.sh`: linear made-up histories of 10,000 to 3,000,000 commits through `git fast-import`, and
  the time of `git rev-list --max-parents=0 HEAD` on each.
- `cell.ts` (Bun): one cell. One process holds the scripted model (the repository's Bedrock peer and TLS front with
  the seat's own answers: reads, edits and notes as tool calls, memory capture by rule), and one harness with the
  installed plugin: Pi 1.10.0 over RPC or `opencode serve` 1.19.6; the daemon is the one the harness starts from the
  installed payload. It runs a first session (a rule is typed), a second one (30 turns over 200 files, an idle
  window, 1,000 files changed by a script, in `r100kd` a read of the large file), stops the daemon and runs a third.
  It samples the daemon's and the harness's processes from `/proc`, and at the end the store's files, tables and the
  file markers under the data root. `H207_STRACE=1` traces the daemon and the harness's tree; `H207_NOTE=1` has the
  model write two notes; `H207_WORK_LONG`, `H207_WORK_NAME` place the project at a long path or an odd name;
  `H207_INST` names the install (the tip's or the prototype's); `H207_SEARCH_GAP_S` has the model search memory
  twice on either side of a wait; `H207_TOUCH_REVERSE=1` begins with the files behind the link and under the ignored
  trees. For OpenCode the cell reads the server's health route every 25 ms (`oc-starts.jsonl`), since the runner's
  own poll can hang for 2 s.
- `run-cell.sh`, `wave1.sh` (the table: 4 repositories by 2 harnesses by 2 switch sets, and 4 controls without the
  plugin), `wave2.sh` (three runs a cell, for the spread), `wave3.sh` and `wave3b.sh` (the tip's install beside the
  prototype's on the long histories), `wave5.sh` (OpenCode alone, three runs), `wave6.sh` (OpenCode's start read
  every 25 ms: alone, tip, prototype), `more-repos.sh` (a million commits with old documents; 200,000 packed tags).
- `table.ts`, `table2.ts`: the tables of the requests from the cells' `cell.json`. `trace.ts`: the path calls under
  the project's root from a cell's `strace` files.
- `h207_snapshot.rs`: a probe of `kernel::applicability::snapshot_checkout`, built as an example of the kernel crate
  and never committed there.
- `env.sh`, `prereq.ts`, `build-rest.sh`, `checks.sh`, `checks2.sh`, `tests.sh`, `cleanup.sh`: the driver's
  environment (a `HOME`, cache and temporary directory of its own), the README's Install steps behind the cargo
  build, the repository's local checks on the prototype, and what frees a finished cell's large files.

The paths in these files are the seat's scratch paths and have to be changed to run them.

## The evidence

- `runs/<cell>/`: `cell.json` (every figure of the cell), `requests.jsonl` (one line a model request: phase, ms since
  the harness's spawn, bytes, whether the stored rule and the documents stood in it), `samples.jsonl.gz` (the `/proc`
  samples), `driver.log`, and for the traced cells `trace.txt`. Cells: `pi-…`, `oc-…` (wave 1), `w2-…` (the spread),
  `hi-…` (the histories), `w3-…`, `w4-…` (tip beside prototype; `w4` is the prototype's last build), `st-…` (traced),
  `fd-…` (90 turns, the descriptors), `nl-…`, `long-…` (a newline in the root's name, a root of 4,080 bytes),
  `nf-…` (Pi's named files in the ignored trees and behind the link), `w5-…` (OpenCode alone), `x-…` (the million
  commits with old documents, the 200,000 tags), `gap-…`, `ngap-…` (a search, a note on either side of 330 s), `w6-…` (the exact start
  of OpenCode).
- `logs/`: `history.log`, `history-cg.log` (the Git command alone), `snapshot-first.log`, `snapshot-warm.log` (the
  probe), `table-wave1.md`.

## What a pass leaves unestablished

One host; every file in the page cache; a scripted model that answers at once, so no fold and no wait; one run a cell
but where a request names three. The unpacked cells with the plugins' and the daemons' logs stand under
`~/research/outside/h207/` on the seat's host.
