# Outside seat h293 (explore, system), campaign eid-1: the rig and the records of "the edit without the summary"

This directory stands on the seat's own branch and is no part of any tree that lands. It holds what the seat's
requests (`OUTSIDE-explore-*.md`, copied under `requests/`) cite, so that a reader can check a cell or run a day
again. The branch also holds a prototype in three commits of product code and two lines of test code; nothing else
here changes the product. It opens no pull request.

The bet (the lead's, of 20:46 UTC on 29 December 2026): `eidnara_reduce` offered and its drops served in a session
that Eidnara does not summarize (no summarizer model, `history_summarizer.disable`, `compaction.enabled` false), in
Pi and in OpenCode, while the harness's own compaction stays the one that summarizes; one scripted day of 25 turns
with heavy tool output without the prototype, with it, and with the fold on; a table of request by what left it and
a table of the ways in which it can go wrong. Walked on builds of `origin/main` at
`619d64fd7887b3d73877a3e33c18314499c895f2`, installed by the README's Install block, with Pi 1.12.0, OpenCode
1.19.6, Node.js 24.24.0 and Bun 1.3.14 on an x86_64 host, behind a scripted model.

## The prototype

- `e620f5029`: the user's key `compaction.edits`. The daemon's `eidnara_folds()` is true where the key is, so the
  fold engine serves the session with its marks and drops and makes no summary; Pi and OpenCode offer the tool by
  `isReduceOffered()`; every other gate on `compactionOff` stays.
- `85370488d`: in `apply_once`, a session that no fold has covered counts as holding its boundary for `classify`,
  so a queued drop rides a soft pass under pressure and not only a hard pass behind a pause.
- `a4084fb32`: where `compaction.edits` stands with no summarizer (`DaemonConfig::edits_alone`) the pass hands the
  selection no pressure, no supersession and no emergency class, so it takes the agent's own drops and no output
  by itself.
- `971359851` makes the daemon's tests compile with the key (two lines in test code) and adds this directory.

Build T is the tip, A the first commit, B the first two, C all three, D the first and the third (C with the second
reverted in the tree and not committed: `records/build-D.patch`; `records/builds-c-d.txt` says how C and D were
installed).

## What is here

- `rig/`: seat h229's rig as seat h279 left it (`lib.ts`, `peer.ts`, `tty.ts`, `person-env.sh`, `steps-6.json`,
  `oc-3.json`; branch `eid-outside/eid-1/outside-h279-system`) with this seat's changes (`patch-*.ts` are those
  changes in order). `peer.ts` is the scripted model: it answers Amazon Bedrock's `converse-stream` under Bedrock's
  host name behind a CONNECT proxy, writes every request to a file, and measures each: its tokens as bytes/4, the
  prefix it shares with the conversation's request before it (cache points left out), the heavy tool outputs that
  stand in it, and which step's output stands anywhere in it. A typed line `STEP n` gets two `bash ./gen.sh n a|b`
  calls and, in the same message, `eidnara_reduce` with the tags of every earlier output; `LOOK n p r` asks for one
  row of an earlier output. With the file `reasons` in its directory the agent reasons ahead of its tool calls and
  writes no text beside them; with `nodrops` it never calls `eidnara_reduce`; with `halfdrop` it names the first
  output of each step (`./gen.sh n a`) and keeps the second; with `saytext` it writes a line of text ahead of its
  calls.
- `rig/day.ts`, `rig/lane.sh`, `rig/matrix.sh`, `rig/matrix-reasons.sh`: one day in one cell (a data root, a configuration home and a
  repository of its own): `bun day.ts <lane> <port> <pi|opencode> <on|offc|offd|offn|offce|offde|offne> [cell]
  [turns]`; `H293_VARIANT=2|3|4|5` runs build A, B, C or D; `H293_TTL` and `H293_PAUSE` make the day with pauses;
  `H293_PT` sets `protected_tags`.
- `rig/probe.ts`, `rig/plane.sh`: one way in which a drop can go wrong, on build B: `restart`, `kill`, `compact`,
  `undo`, `refold`, `unapplied`; `rig/plane-tip.sh` with the probe `dead` runs the tip with the fold on until the
  provider refuses, and then what a person can do.
- `rig/table.ts`, `rig/sum.ts`, `rig/psum.ts`, `rig/pairs.ts`, `rig/left.ts`: the tables, one cell's day, one
  probe, the reading of every kept request for a call without its result, and which outputs left each request of a
  cell, by a pass of Eidnara's (named by the half-drop agent or kept by it) or behind the harness's compaction.
- `rig/apply-ts.ts`: the prototype's TypeScript edits as they were applied; `rig/build.sh`,
  `rig/harness-install.sh`: the README's Install block as it was run.
- `out/pi-N.md`, `out/pi-P.md`, `out/oc-N.md`, `out/oc-P.md`, `out/pi-three.md`, `out/oc-three.md`,
  `out/pi-sens.md`, `out/oc-sens.md` (`protected_tags` and the threshold), `out/pi-reasons.md`,
  `out/oc-reasons.md` (the agent that reasons), `out/pi-half-N.md`, `out/oc-half-N.md`, `out/pi-half-P.md`,
  `out/oc-half-P.md` (the agent that drops one output of two, and the one that asks for nothing, on builds A to D),
  `out/pt5-D.md`, `out/pi-long-D.md`, `out/oc-long-D.md` (build D with `protected_tags` 5 and at 60 turns):
  the tables as `table.ts` printed them. `out/left.md`: which outputs left those cells, by whom. `out/records-out.tar.gz`: the records `out/<cell>.json` of every cell. `<pi|oc>-<T|A|B>-<arm>-<N|P>`
  are the matrix (N the day with no pause, P the day with four pauses), `-pt5` with `protected_tags` 5,
  `-x85` with `execute_threshold_percentage` 85, `-reasons`, `-nodrops` and `-half` with those files of the scripted
  model (`-halfdrop` is a first trial of 14 turns), `-r2` the second run of a cell of the matrix, `-60` the day of
  60 turns, `<pi|oc>-T-dead` the tip with the fold on until the provider refuses, `<pi|oc>-B-<probe>` the probes, the names in small letters the first trials (measured before the cache points
  were left out of the comparison, so their cached figures differ).
- `records/`: `spread-two-runs.txt` (the two runs of each cell of the matrix), `build-D.patch` and
  `builds-c-d.txt`; `pi-B-offce-N-half-requests-33-34.tar.gz` (the request ahead of the pass that took eleven
  kept outputs and the request behind it, whole); the daemon's store behind 12 turns with the fold on (`pi-t-on-dg-store.txt`, read with `sqlite3`,
  read-only) and its log; the request behind a drop by role and block; the head of each compaction request that a
  person asked for behind a drop, with the outputs that stand in it.
- `requests/`: the seat's requests to the lead as filed.

The scripted model's logs of all lanes (6.9 MB packed) stand under `~/research/outside/h293/` on the seat's host.

## What it is not

No benchmark and no test of the repository. The paths in the rig are those of the seat's scratch directory and
have to be changed to run it elsewhere. The rig starts daemons under data roots of its own and uses no login, no
provider and no key: the keys in `person-env.sh` and `lib.ts` are made-up words of no account. The model is a
script, so the records show what the product does with what a model answers, and not what a real model answers.
The cache figures are an ideal prefix cache of the seat's own and no provider's bill.
