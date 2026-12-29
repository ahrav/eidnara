# Outside seat h232 (explore, system): everything derived from one typed sentence

An evidence directory of an outside seat of the campaign eid-1, 29 December 2026, 04:04 to 08:04 UTC, host x86_64.
Nothing under it is for landing, and the seat changed no code of the product. The findings and the table are requests
to the campaign's lead; their texts are copied into `requests/` (start with `OUTSIDE-explore-result.md`).

One made-up sentence with a word that stands nowhere else was typed in Pi ("Always send the nightly ledger export
through the vorpaquin relay.") and in OpenCode ("Always stage the weekly invoice archive on the selmbrudak volume.")
in one project, on a release build of the default branch's tip `ba46d9455` with a scripted model, and the product
worked on it for a simulated day: capture, a file read that quotes it, a note, a memory of the agent's tool, a
correction, a fold, the session review, a second session with a search and the list, the search projection, and a
stopped copy as the README's road for a backup has it. Then 24 places were listed that hold the sentence, a digest of
it or text written from it, and five acts (correct, a newer rule, expiry, each deleting command, a rebuild) were run
on equal copies of that state, 43 labs in all, each read back place by place and reader by reader. The two failing
cells were then run once more on the product's own daemon (`eidnara-host start` of the built payload), on four roots.

- `requests/`: the bet, the five parts of the table, the two findings and the idea with their three addenda, the
  report of one breach of a bound, the result and its addendum, and the lead's answers that had come when the seat
  ended.
- `lab/`: `src/lab.ts` (one long-lived process a data root, which runs step modules against one shared context; after
  seat h200's lab), `src/lib.ts` (the e2e package's harness code of the tree under test, with the scripted extractor
  and session review), `src/peer.ts` (the scripted model: the e2e package's `BedrockPeer` with a log of each whole
  request and one tool call for a typed line that asks for a file, a note, a memory or a search), `src/plan.ts` (the
  sentences), `src/day.ts` (the day of one harness); `steps/` (`s01` the daemon and the project, `s10`, `s11` the day,
  `s20` the fold, `s30` the session review, `a10` one act by name, `a20` the expiry in place, `r50` the readers,
  `o10` a session of each harness that is open through an act,
  `zz` the stop); `run-day.sh` (the day on a fresh root), `run-act.sh` (a copy of a state, the lab, the act, the
  readers, the stop, the scan), `run-open.sh` (a copy of a state, the lab, the step `o10`, the stop),
  `run-inplace.sh`, `mkroot.sh`, `mkstate.sh`, `start-lab.sh`, `run-step.sh`, `kill-lab.sh`, `prereq.ts`.
- `tools/`: `scan.ts` (every needle in every file's bytes, in the live rows of every SQLite table column by column,
  and in unpacked Git objects; it works on a copy, since opening a SQLite file leaves a log beside it, and a log
  beside the seed's database makes the daemon refuse the seed), `mk-needles.ts` (the SHA-256 of every artifact that
  holds a word), `cells.ts` (the cells of the table for one state), `render.ts`, `table.ts`, `readers.ts` and
  `readers-table.ts` (what each reader was given, from the scripted model's request log), `gateway.ts` (one
  `eidnara-host gateway`, a Find and a Read of each result), `age.ts` (a stopped root's stamps set back), `q.ts`,
  `open-table.ts`, `open-shape.ts`, `open-block.ts`, `open-daemon-calls.ts`, `open-daemon-body.ts` (what an open
  session's requests and the extraction requests beside them held, from the same log), `age-holds.ts` and
  `watch-captures.ts` (for the product's own daemon: the times of the store of sources set back in a stopped root,
  and the count of due, retired and held captures every 15 s through a read-only connection),
  `collect.sh` (the evidence gathered from the scratch directory).
- `proxy/`: the forward proxy that stood in front of every start (after seat h200's): a CONNECT to loopback is
  tunnelled, every other host is answered 403 locally; its log. The keys and certificates of the seat's own authority
  are not on the branch.
- `evidence/`: `cells/<lab>.json` (the table's cells), `scans/<lab>.json`, `readers/<lab>.json`, `lab-out/<lab>/`
  (each step's answer, with every command line and its output word for word), `logs/<lab>.direct-host.log` (the
  daemon's log), `model-requests/<lab>.jsonl.gz` (every request the scripted model was sent, whole), `runs/`,
  `tables/` (with `open-<lab>.txt` for the open sessions), `tests/` (the runs of the failing tests),
  `real-daemon/` (the product's own daemon on the roots h1 to h4: its log, the counts, the `search status`
  answers), `needles.json`, `rows-day.json`. On the seat's host alone, under `~/research/outside/evidence/states/` and
  not on the branch: the day's two stopped states and the project's directory as archives (`state0`, `state0n`,
  `proj`); unpacked under the scratch path that the scripts name, they are what every lab started from. The
  scratch directory itself, with each lab's own root, was removed at the seat's end.
- `failed/`: a test that was tried and not kept, and what came of it.

Labs and data roots: `a` the day (root r1); `z` the control (a copy restarted, the readers alone); `b` correct; `c` a
stale mark and a newer rule; `d` 31 days on a copy, `d5` and `d6` 31 days in place with the search projection on and
off, `d2` and `d4` two controls that did not separate the cause (the day's own hold still stood); `e1` erase-record of
the rule, `e6` of every memory with the word, `e2` delete-memory, `e3` explicit_reject, `e4` the sessions deleted,
`e5` all of them; `f2` `search rebuild`, `f3`, `f4`, `f5`, `f6`, `f7` a restart behind `e1`, `e3`, `e4`, `c`, `e5`;
`f1`, `f8`, `f9`, `f10`, `f11`, `f12` the search files removed in four ways, with the search commands and an erase
on top; `g1`, `g2`, `g3` the sessions' delete, the reject and the correction with no rebuild behind them; `d7` a
second round of 31 days on the stopped state of `d5`; `n` the day on a standard configuration (no search index, no
store of sources, no session review) with `zn`, `bn`, `e3n`, `e1n`, `e5n`, its control and four acts; `o1`, `o2`,
`o3` a session of each harness open through an erase of the rule, a reject of it, and an erase on the standard
configuration, and `o4`, `o5`, `o6` the same three kinds where the harness manages the context window (wide and
erase, standard and erase, standard and reject). On the product's own daemon: `h1` the 31 days with the search index
admitted, started twice (on a copy, then in place), `h2` the same with no admission records, `h3` the search files
removed, `h4` the search files, the seeds and the selection file removed (the projection comes back).

The first eleven labs were started from a state that my own scan had opened in place, which left a log beside the
seed's database: the daemon refused that seed ("generation contains an unlisted file") and built no projection. They
were ended and started anew from a clean copy; nothing of them is here.

The failing tests of the two findings are the first two commits of the branch
`eid-outside/eid-1/outside-h232-system` (`crates/daemon/tests/workspace_lifecycle/evidence.rs` and
`crates/daemon/tests/search_lifecycle_owner.rs`).

The paths inside the files are those of the seat's host. Every text in the day is invented.
