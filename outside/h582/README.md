# Seat h582 (use, ergonomics; O3.2): why a hand-in was not taken, and what it left

Research of an outside seat of the campaign eid-1. It stands on the seat's own branch alone and enters no tree that a
ticket lands. Build under test: the default branch at `4660e6fa98`, `cargo build --locked -p daemon --bin eidnara-host`
(debug) on an x86_64 host; the daemon runs over a development payload (a directory with `bin/tool` and `notices.txt`,
as the daemon crate's own tests make one) under a data root of the run's own.

- `run-all.sh <eidnara-host> <scratch dir> <out dir>` makes one whole run: it starts the daemon, drives every session
  of `cases/` through `eidnara-host gateway`, turns memory off and archives the workspace for the sessions that need
  it, reads and deletes as an operator, searches the data root and the logs, stops the daemon and searches once more.
- `drive.sh` drives one gateway a line at a time and pairs each answer with the gateway's log line of its request id.
- `mk-cases.sh` writes the cases of the cause table (`cases/a.tsv` to `h.tsv`); `mk-forms.sh` writes the sessions of
  the identifier forms (`cases/i.tsv` from `forms.txt` and `pairs.txt`, `cases/j.tsv` from `forms-labels.txt`);
  `cases/k.tsv` and `cases/l1.tsv` to `l3.tsv` are written by hand. Every secret-looking string is made up.
- `bisect.sh` shows what a host has to send to learn which field of `record-port-1234.txt` is refused.
- `scan.sh` searches files as bytes for the markers of `markers-1.tsv`, `markers-j.tsv` and `markers-l.tsv`; it leaves
  `connection.json`, which holds the daemon's key, unread.
- `run-n.sh <eidnara-host> <scratch dir> <out dir>` makes the session `n` on a data root of its own (a deadline of 1 ms,
  a stop of the daemon under the binding, an operator's export), and `out/run-n-1` and `out/run-n-2` are its two runs,
  on the build of the first commit of this branch, as `out/run1` to `out/run3` are. `out/run4-prototype` is one run of
  `run-all.sh` on the build of the prototype commit.
- `out/run5-release` and `out/run-n-3-release` are one run of each script on a release build of the same source, installed
  by the README's Install block with the payload that `bun run payload:release` made (`H582_PAYLOAD_DIR` and
  `H582_PAYLOAD_DIGEST` name it); `walk-release.sh` says how it was typed, and `out/walk-release` holds the first
  `written` refer of that build. `result-rows.sh` makes the rows of the result table from a run's `table.tsv`.
- `forms-table.sh` makes `out/<run>/forms.tsv` and `forms-labels.tsv` from a run's answers.
- `out/run1` is the first run, made by hand with the same case files; `out/run2` and `out/run3` are two runs of
  `run-all.sh` on fresh data roots. `table.tsv` of a run holds every case: id, name, the answer with its request id
  and handle taken out, and the gateway's log line with its request id and its two times taken out.

The findings, the result table in four parts and the result stand in the seat's requests to the lead (`OUTSIDE-use-*`);
`requests/` holds them as they stood at the seat's end, with the lead's answers that had come. Further scripts: `run-one.sh`
runs named sessions on a data root of its own (`o` from `mk-bounds.sh`, `q` from `mk-grid.sh` with `grid-table.sh`, `r1`
to `r3`, `s`), and `out/run-o-*`, `out/run-q-*`, `out/run-r-1`, `out/run-s-1`, `out/tool-mode` and the release and
prototype runs hold what they gave.
