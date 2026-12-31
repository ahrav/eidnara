# Outside seat h464 (use, usability): "this file must not be kept"

The rig and the records of one walk for the source's statement O3.3. Every earlier seat under that statement started
from a tool that was already listed in `retention.transient_tools`. This seat started from a file: one file of the
project must not be kept, the person lists every tool that can show its lines, and the file's lines then reach a
session by each road that Pi and OpenCode give a person or an agent on an ordinary day. This directory is evidence of
an outside seat and lands nowhere.

## What was run

- The product: origin/main `decead2c2a03ff694a7ee275d9bad12f61e38a5e` (31 December 2026), built and installed as the
  README's Install block says, with one difference: `bun run inputs:fetch` asks huggingface.co, so the eight locked
  inputs were taken from the host tarball of the release `eidnara-2026.12.29` on GitHub (checked against the release's
  `SHA256SUMS`) into `target/host-inputs/`, and `bun run inputs:fetch` then verified each against the lock and fetched
  nothing. `run/tarballs.sha256` holds the sums of the five tarballs.
- Host: x86_64 Linux, 96 cores. Pi 1.10.0, OpenCode 1.19.6, Node.js 24.24.0, Bun 1.3.14.
- The model: `rig/peer.ts`, the scripted Bedrock peer of seats h276, h415 and h441, with two additions: a line
  `CALLB64 <tool> <base64 of the call's JSON>` is answered with that call, so that a call can hold a text which the
  person's message does not; and the scripted capture model also quotes the sentence "Harbor Supply pays within N
  days." (N from 31 to 39) from each message of the user that holds it. No request left the machine.
- Two persons, each with a home, a configuration directory, a data root and a temporary directory of its own
  (`rig/penv.sh` Pi, `rig/oenv.sh` OpenCode).

## How a case is made

`rig/case.sh p|o NAME 'TOP'` clears the person's data root, writes one file a road under `w/pf/` (three lines, the
second with the made-up word `zq<person><NAME><road>`), writes the person's own file with `TOP` in it, runs
`eidnara doctor`, drives one day through the real harness (`rig/pi-drive.ts` Pi in RPC mode, `rig/oc-drive.ts`
`opencode serve` through its SDK), and calls `rig/after.sh`, which asks the doctor and the daemon's status again and
writes `run/<person><NAME>.scan`: the notices, and for each road's word the files under the data root that hold it,
the rows by table and column (`rig/rows.ts`) and the requests that the scripted model received with it, by caller
(`rig/peerscan.ts`); `.rows` holds the start of each such row, `.shown` what Eidnara's own models were shown around
the word (`rig/reqshow.ts`). `rig/sum.sh CASE...` prints one line a road, `rig/cell.sh CASE ROAD` one cell.

`rig/tui.sh p|o NAME 'TOP'` has the person's own `@file` typed at a real terminal (a pty of `script`): in OpenCode
`How many customers does @pf/NAME-i`, Tab, ` hold?`, Enter; in Pi `pi @pf/NAME-i.csv 'How many customers does this
list hold?'` at the shell. The same session then goes on through the driver. `rig/tui2.sh` is the same with a notes
file whose second line reads like a fact of the project, a list of the memories and a search in a second session.

The roads: `a` the agent's read, `b` its `cat` in the shell, `g` its grep (OpenCode), `m` the person's `@file` (`pi -p
@file` in Pi; the terminal's parts through the SDK in OpenCode), `i` the same at the real terminal, `f` `opencode run
-f`, `c` a command whose text names `@file`, `s` a command whose text holds a shell line in backquotes behind `!`,
`x` the person's own `!` line, `y` the person's own `!!` line (Pi), `e` an edit and `w` a write whose call holds the
line, `t` a subagent that reads the file (OpenCode), `p` the lines pasted into a message, `h` a shell command of the agent
whose own text holds the line (from the case `q2` on).

The cases on the default branch's build: `f1`, `f2` the day under the full list; `n1`, `n2` under no list; `r1` under
`["read"]`; `g1` the terminal under the full list, `g0` under none; `h1`, `h2` the notes file at the terminal under the
full list; `t0` a short first trial (OpenCode's ran with Eidnara off, since setup had not yet turned OpenCode's own
compaction off).

The cases on the prototype's builds (the branch's commits "Prototype: ..."), each installed from its tarballs over the
same install directory: on the first commit `q1`, `q2` the day under the full list (from `q2` on with the road `h`),
`k1`, `k2` the terminal under the full list, `z1` the day under no list, `u1` the day under the full list with
`source_capture.enabled`; on the second commit `h5`, `h6` the notes file at the terminal, `k5` the terminal and `q5`
the day, all under the full list. `h3`, `h4`, `k3`, `q3` ran on an install whose daemon and plugins were built from
two texts of `docs/host-wire-protocol.md` (the seat's own slip between two builds): Eidnara was off in them
(`incompatible_daemon`), and their records show what a person is told then and nothing of the prototype.

## The records

- `run/<person><case>.scan`, `.shown`, `.rows`, `.out` (the session as the driver saw it), `.json` (the steps),
  `.userfile`, `.doctor0` and `.doctor1`, `.dstatus`, `.dlog` and `.plog` (the daemon's and the plugin's log).
- `run/og1.typescript`, `run/pg1.typescript` and those of `g0`, `h1`, `h2`: the real terminals. `run/og1.export.json`:
  OpenCode's own record of the message that its terminal sent. `run/ph1.sentence`, `ph2.sentence`, `oh1.sentence`,
  `oh2.sentence`: where the notes file's sentence stands.
- `run/events.tar.xz` (the harnesses' own events of each case), `run/stores.tar.xz` (each case's `store.db`, closed),
  `run/peer-requests.tar.xz` (every request that the scripted model received).
- `requests/`: the bet, the findings, the table and the result note as they stood at the seat's end.
- `checks/`: the logs of the checks that the prototype's two commits were held to on this host, with a note of its own.
