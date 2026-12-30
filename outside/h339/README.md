# Outside seat h339 (explore, fields), campaign eid-1: the isolation set, played by people

This directory stands on the seat's own branch (`eid-outside/eid-1/outside-h339-fields`) and is no part of any tree
that lands. It holds the rig and the records that the seat's requests (`~/requests/OUTSIDE-explore-*.md` on the seat's
host, copied under `requests/`) cite. No test and no benchmark of the repository stands here, and no gate runs it.

The bet (the lead's, of 10:36 UTC on 30 December 2026, taken as offered, for the source's statement O2.7): the
repository's isolation set (`crates/daemon/tests/portable_isolation`, six cases, 81 named rows) has one client of its
own. Two other fields test such a thing twice. A compiler is tested with two front ends for one meaning; a database is
tested with one set of transactions under two schedules. So each row was written as a story of real sessions and
played with what a person runs (Pi 1.12.0, OpenCode 1.19.6, the operator's commands, the gateway's tool mode) on a
build of `origin/main` at `37c95f5311c6b981de2136675ba90a37e7e700b0`, built and installed by the README's Install
block on an x86_64 host, over a scripted model: once one row after the other on one data root, and once with every
case's people at work at the same time.

## What stands here

- `set/`: the set's own run on this host at the same commit, on the fixture daemon and on a real build's daemon
  (`PORTABLE_ISOLATION_DAEMON=build`): the two logs and the 81 rows of each as the run printed them.
- `rig/people.ts`, `rig/lib.ts`, `rig/peer.ts`, `rig/eventstream.ts`, `rig/tty.ts`: a person (a home, a user file that
  names them or not, a scripted model behind a proxy of their own), a Pi session over its RPC mode, an OpenCode
  session over its own server, and the scripted model, after the rigs of seats h288 and h299
  (`eid-outside/eid-1/outside-h299-fields`, `outside/h299/rig/`). The model takes every sentence that begins
  "We always" for a rule; a typed line `Call the tool <name> with: <json>` makes the agent call that tool, and
  `with id <id>` gives the call that id; while a file `slow-capture` stands, a capture answer comes 20 s late.
- `rig/gw.ts`: the operator's seeding statement, the tool mode's server spoken to as a harness speaks to it (the
  Model Context Protocol on standard input and output), and the operator's commands.
- `rig/ctx.ts`: one playing (a World): its data roots, each with a daemon that its operator started with
  `eidnara daemon start`, its cast, and the record of what the people saw, one line a row.
- `rig/case1.ts`, `case1p.ts`, `case1q.ts`, `case1s.ts`, `case23.ts`, `case4a.ts`, `case4b.ts`, `case5.ts`,
  `case6a.ts`, `case6b.ts`: the rows. `rig/stories1.ts` to `stories3.ts`: each row as a story and whether a person
  reaches it. `rig/differs.ts`: where the two differ, in the seat's words.
- `rig/run.ts`, `rig/parts2.ts`, `rig/both.sh`: a playing by parts; a tag that begins with `c` plays the parts at the
  same time. `rig/table.ts`, `rig/cmp.ts`: the table, and two playings laid side by side.
- `rig/probe110.ts`, `rig/probe36.ts`, `rig/probe66.ts`, `rig/look.ts`, `rig/look2.ts`: three questions that the
  playings raised, and two readers of the stores.
- `rig/build.sh`, `rig/setup-home.sh`, `rig/pe.sh`: the README's Install block, its steps behind the install, and a
  person's environment written out whole.
- `out/`: `saw-<tag>.jsonl` (what the people saw, a line a row), `notes-<tag>.json` (sessions, sessions told that the
  daemon was full, launches refused as busy), `table-<n>.md`, and the logs of the playings.
- `requests/`: the seat's requests as filed.

## The playings

| Tag | What | Rows | Seconds |
|---|---|---|---|
| `s3` | every row one after the other, one shared data root and four more for the rows that ask for one each | 81 | see `out/notes-s3.json` |
| `c2` | the same parts started at the same time; row 2.4 behind them | 81 | see `out/notes-c2.json` |
| `s`, `c` | an earlier playing of each, before two changes of the rig (the people of case 6, the reading of rows 6.6 and 6.7) | 81 each | see their notes |
| `s2` | an earlier serial playing that the rig cut behind case 1 | 23 | - |

## The prototype

One commit of this branch changes the repository's own test target (`9d56af934`, four files under
`crates/daemon/tests`, 56 insertions and 14 deletions): with `PORTABLE_ISOLATION_USER_TIER` in the environment beside
`PORTABLE_ISOLATION_DAEMON=build`, the isolation target starts its real build's daemon with `XDG_CONFIG_HOME` at the
site's user tier, and the nine probes that do not run on a real build today run there. `rig/proto-runs.sh` made the
five runs whose logs stand under `set/` (`iso-build-with-user-tier.log`, `proto-tier-2.log`, `proto-tier-3.log`,
`proto-build.log`, `proto-fixture.log`); `set/rows-build-with-user-tier.txt` holds the 81 rows that a real build's
daemon prints with the user tier, equal line for line to `set/rows-fixture.txt`. It is a prototype for the lead to
weigh and opens no pull request. `requests/OUTSIDE-explore-rows-a-real-build-never-ran.md` holds what was measured.

`rig/probe-oc6.ts` (`out/probe-oc6.log`) plays rows 6.6, 6.7, 6.11 and 6.12 in OpenCode on the serial playing's data
root; `rig/stop-roots.sh` stops each daemon of the rig and removes its data root.

## To play it again

```bash
export PATH=/opt/node/line-24/bin:$PATH
# The scratch directory is written into the rig's files; change S in rig/lib.ts, rig/people.ts' imports follow it.
rig/build.sh                       # the README's Install block; then the README's package.json and npm install in $S/i
npm install -g --prefix $S/g @earendil-works/pi-coding-agent@1.12.0 opencode-ai@1.19.6
bun rig/peer.ts $S/peer-0 18339 &  # the scripted model for the setup
rig/setup-home.sh $S/hb            # pi install, eidnara setup for both harnesses; one OpenCode session warms the home
bun rig/run.ts s3 g1 p1 a1 s1 c2 full c3 c4 c5 c6
bun rig/run.ts c2 g1 p1 a1 s1 c2 full c3 c4 c5 c6
bun rig/table.ts s3 c2
```

The rig starts daemons under data roots of its own (at most 84 bytes in their paths) and uses no login, no provider
and no key. Each daemon is stopped with `eidnara daemon stop` under its operator's home when the seat ends.

## Limits

One host, one build, a scripted model that follows the capture instructions to the letter. Each playing of record
was made once; the earlier playings `s` and `c` agree with them row for row but for what the README above names. The
search of a data root is `grep -r -l -a -F` over its files and a `LIKE` over every column of the two SQLite stores: a
text that a store holds deflated is not found that way. Row 6.13 was not played. A person's harness with tool access
alone was an MCP client of the seat's own, not Claude Code.
