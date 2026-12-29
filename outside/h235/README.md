# Outside seat h235 (explore, fields), campaign eid-1: the rig and the records of the bet

This directory stands on the seat's own branch, `eid-outside/eid-1/outside-h235-fields`, and is no part of any tree
that lands. It holds what the seat's requests (`OUTSIDE-explore-*.md`, copied under `requests/`) cite, so that a
reader can check a cell or run the walk again. It opens no pull request. Beside this directory the branch holds three
failing tests in the product's own test files and one prototype of 14 lines in the Pi plugin, named below.

The bet (the lead's, of 02:58 UTC on 29 December 2026, taken as dealt): the result of a tool that a person listed in
`retention.transient_tools` (ticket #2054, pull request #2123), followed through everything a session does in Pi and
in OpenCode, and looked for in every file and in every later request. Walked on a build of `origin/main` at
`ede865e16ba4` (it holds #2123 as `ba46d9455`), installed by the README's Install block, with Pi 1.12.0, OpenCode
1.19.6, Node.js 24.24.0 and Bun 1.3.14 on an x86_64 host, behind a scripted model.

## What is here

- `rig/peer.ts`: the scripted model, after seat h229's. It answers Amazon Bedrock's `converse-stream` under Bedrock's
  host name behind a CONNECT proxy and writes every request whole. A typed line `CALL <tool> <json>` gets that tool
  call and "Done." behind its result; `CALLQ` has the model quote the result in its answer, `CALLN` has it write a
  note about it, `CALLM` a memory; `FILL <n> <word>` gets n KB of prose. As History Summarizer it repeats each
  made-up word that it is shown; as extractor it keeps a user's sentence with "always" and, where the file
  `keepassistant` stands, an assistant's sentence "The answer of the tool is ... today."; as the harness's own
  summarizer (Pi's compaction, OpenCode's `/compact`) it keeps the first line of each tool result that it is shown.
  A request over 800,000 bytes is refused as Bedrock refuses it.
- `rig/canary-pi.ts`, `rig/canary-mcp.ts`: the listed tool, `canary_say`, as a Pi extension and as an MCP server of
  OpenCode. Its arguments name a kind and its result is the text of `canary/<kind>.txt`, so the made-up word stands
  in the result and in no call. `canary-pi.ts` also holds the command `/h235-tree`, the seat's stand-in for `/tree`
  with a summary.
- `rig/lib.ts` (h229's, with the seat's paths), `rig/walk.ts`, `rig/cell.sh`: one cell: a harness with one user file
  on a data root, a configuration home and a repository of its own. Phases: T (each kind of result and of
  quotation), L (long turns until a fold), R (`eidnara daemon restart` under the open session), F (a fork), U (two
  subagents, OpenCode), C (the harness's own compaction asked for), B (Pi's branch summary), S (a next session), K
  (one result in a session of its own), E (the end). Variants of the user's file: `list`, `rv` (the list and
  `memory_reviewer.enabled`), `bad` (a list that is no array), `nolist`, `nosum` (the list and no summarizer model,
  with OpenCode's own compaction on).
- `rig/scan.ts`: the look through every file and every cell (raw bytes, each table of each SQLite file on a copy
  with its write-ahead log, inflated cells, UTF-16, base64, hex, SHA-256, SHA-1 and MD5 of each result's text, the
  length of the large result). `rig/matrix.ts`: a scan as a table of word by place.
- `rig/reqscan.ts`, `rig/reqlist.ts`, `rig/counts.ts`, `rig/sumlines.ts`: the requests that the scripted model
  received: where a made-up word stands in them, one line a request, the counts of the table, and what the History
  Summarizer was shown of each tool result.
- `rig/gw.ts`: Bind, Find and Read through a build's gateway, mapped to the cell's project; used with release 1's
  pinned build on the same data roots.
- `rig/taint.ts`: the prototype of the taint check, run over the recorded requests, with its timing;
  `rig/taint-summary.ts`: the same check on the lines of the harness's own summary.
- `rig/tty.ts` (h225's), `rig/*-steps.json`: a pseudo terminal with typed keys, for setup and for the two screens.
- `canary/`: the texts of the results. `large.txt` is 206,747 bytes.
- `out/<cell>.json`: each cell's record, step by step; `out/pi-bad-tty.txt`, `out/oc-bad-tty.txt`: the two screens.
- `scans/<cell>.txt`, `scans/<cell>.matrix.md`: each cell's scan; `scans/tmp-lane-*.txt`: the temporary directories.
- `peer-logs.tar.xz`: every request that the scripted model was sent, whole, by cell and session.
  `session-records.tar.xz`: what each harness printed, and each cell's repository.
- `requests/`: the seat's requests to the lead as filed.

## The cells

`pi-tr`, `oc-tr` (T, L, R, F, and U in OpenCode, then the backup and release 1's pinned build); `pi-rv`, `oc-rv` (the
session review); `pi-bad`, `oc-bad` (a list that cannot be read); `pi-chg`, `oc-chg` (the list written between
sessions); `pi-long` (a long Pi session; its compaction request was answered with prose); `pi-cmp`, `oc-cmp`,
`pi-cmp2`, `oc-cmp2` (the harness's own summary); `oc-auto` (OpenCode compacts by itself, no summarizer model
named); `pi-cmd` (Pi's `/compact` by hand); `pi-tree` (Pi's branch summary); `pi-as`, `oc-as` (an extractor
that keeps the model's sentence); `pi-nol` (the long Pi session with no list); `pi-bad2` (the Pi prototype under a
list that is no array); `pi-def`, `oc-def` (the harness's own summary with `source_capture` left off, variant `def`; their
requests and records are in `peer-logs-2.tar.xz` and `session-records-2.tar.xz`); `pi-bang`, `oc-bang` (`bash` listed, the
agent's call and the person's own shell line, phase X, variant `bashlist`; in `peer-logs-3.tar.xz` and
`session-records-3.tar.xz`); `pi-smoke` (the first trial).

## The three failing tests of the branch, and the one prototype

- `packages/pi-plugin/src/index-transient-unread.test.ts`: a Pi session says once that the list cannot be read
  (`bun test src/index-transient-unread.test.ts` in `packages/pi-plugin`: 1 fail, 1 pass at `ede865e16` and at the
  commit `a331783ca` that adds it). The commit `c20f5a091` is the prototype of the notice, 14 lines in
  `packages/pi-plugin/src/config/index.ts` and `packages/pi-plugin/src/index.ts`; with it the test passes.
- `a_harness_summary_carries_no_listed_tools_result_into_a_row` in `crates/daemon/src/transient_tests.rs`, for Pi's
  compaction summary and for OpenCode's (`cargo test --locked -p daemon --lib
  a_harness_summary_carries_no_listed_tools_result_into_a_row`: 1 failed, at `3db3a82df` for Pi and at `6b98fbcfe`
  for both).
- `a_shell_line_of_the_persons_own_is_kept_as_a_result_of_bash_is` in the same file (1 failed at `b47db69e5`): Pi's
  `bashExecution` under a listed `bash`; it states the seat's proposal.

## What it is not

No benchmark and no change of a ticket. The paths in the rig are those of the seat's scratch directory and have
to be changed to run it elsewhere. The rig starts daemons under data roots of its own and uses no login, no provider
and no key. The model is a script, so the records show what the product does with what a model answers, and not
what a real model answers.
