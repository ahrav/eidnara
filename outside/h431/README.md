# Outside seat h431: use, ergonomics, for the source's statement O3.4

The records of one bet of 31 December 2026 on the default branch at `d52946016b`: what the product tells the
engineer who operates a host whose one query spans local memory and a changing external source. Nothing here is
part of the product, and this branch opens no pull request.

- `requests/`: the bet, the findings, the result table in three parts and the result note, as filed.
- `drive.ts`: sends the request lines of a case file to one `eidnara-host gateway` and records each answer line, the
  gateway's standard error and its exit status. Run as `bun drive.ts <case> specs/<case>.json`. It names this seat's
  own paths: the build under `packages/host-linux-x64-gnu`, the scratch directory in
  `~/research/outside/scratch-path`, and `~/research/outside/cases` for what it writes.
- `specs/`: the case files. The large ones are made by `gen-bounds.ts` (s08), `gen-long.ts` (s09), `gen-edge.ts`
  (s10) and `gen-heavy.ts` (s22, s23); `gen-match.ts` and `gen-same.ts` made s26 and s28.
- `cases/<case>.txt`: a case as it ran. `>` is a line sent, `<` the answer line, `$` a command of the seat's own
  between two lines, `!` a line of the gateway's standard error, `=` the exit status. A line of more than 700 bytes
  is cut in the middle and says how long it was. `cases/<case>.answers.json` holds the answers whole. The cases
  `p-…` are the refused lines of s07 to s11 and s31 sent to the pinned build of release 1, and `r-s18` is the second
  run of s18; neither is in a count.
- `logs/`: the repository's own tests as they ran on the seat's host: the cases of version 2 on a real build, and the
  two tests that read the README, behind the prototype.
- `table.md`, by `bun table.ts`: one row for each different answer of each case, and the counts. `audit.ts` holds
  every recorded answer against the rules of the contract's section "Find's answer" and its request. `count.ts` counts
  the reports of `host_records`. `match-table.md`, by `bun match-table.ts`: case s26, the same fifteen texts as
  memories and as live records.

The one change to the product's tree on this branch is a prototype for the finding
`OUTSIDE-use-candidate-refusals`: the README's bullet "The gateway" names the nine words of a refused line's
`fault`, and a test of the contract crate holds that list.
