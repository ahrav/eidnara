# Outside seat h450 (use, usability), campaign eid-1: the rig and the records of "the editor's door"

This directory stands on the seat's own branch and is no part of any tree that lands. It holds what the seat's
requests (`OUTSIDE-use-*.md`, copied under `requests/`) cite, so that a reader can check a cell or run it again.
The branch opens no pull request. Its one commit outside this directory is a prototype for the finding
`OUTSIDE-use-editor-off-with-no-word` (four files of `packages/opencode-plugin/src/shared/`).

The bet (the seat's own, for the source's statement O5.2, "where the host supports them"): a person who meets
OpenCode 1.19.6 with `@eidnara/opencode` from an editor, that is through `opencode acp`, and never from OpenCode's
terminal. Walked on 31 December 2026 from 15:01 UTC on a build of `origin/main` at
`0c8b9e4804b92669dc511758c4ad47831fb3e77d`, installed by the README's Install block (`rig/build.sh`), with Node.js
24.24.0 and Bun 1.3.14 on an x86_64 host, behind a scripted model.

## What is here

- `rig/`: the rig of seats h229, h252, h279, h331, h410 and h434 (`lib.ts`, `peer.ts`, `tty.ts`, the keys typed at
  setup; taken from the branch `eid-outside/eid-1/outside-h434-usability`), with this seat's parts:
  - `acp.ts`: a client of the Agent Client Protocol as an editor speaks it to `opencode acp` (newline-delimited
    JSON-RPC on standard input and output): `initialize`, `session/new`, `session/load`, `session/set_model`,
    `session/prompt` with text, embedded resources and resource links; every line in both directions is kept.
  - `hour.ts`: one cell of the hour, `acp-<setting>` or `serve-<setting>`, with the setting one of `all`, `cap`,
    `sel`, `sum`, `edit`, `none`. `sum.ts`: one row a cell into `out/rows.json` and `out/table-1.md`.
  - `cmd.ts`: ten command lines through the editor and through `opencode serve`. `peek.ts`: the server inside
    `opencode acp` asked from outside while an editor's session runs.
  - `door.ts`: two projects in one editor process; the README's sentences on attachments; a slash that names no
    command. `extra.ts`: three slash-led rules by door, OpenCode's `/compact` in the editor, the shell lines.
  - `aug.ts`: `/eidnara-aug` with the researcher on (`oc-aug.json`: the keys typed at that setup). `stay.ts`: typed
    parts that open with a line in brackets, and an attachment in a message that capture had not read when the
    editor ended.
  - `leave.ts`: a rule typed and the agent process ended at once. `cold.ts`: a new session behind
    `eidnara daemon stop`. `many.ts`: eighteen processes on one data root.
  - `lane.sh`: `bash lane.sh <lane> <port> <script.ts> <cell> [<cell> ...]`, a scripted model of the lane's own and
    each cell in turn; `H450_INSTALL=i2` ahead of it takes the install directory of the prototype's build.
  - `build.sh`, `harness-install.sh`, `check.sh`, `check2.sh`: the README's Install block in the build tree, OpenCode under a
    prefix of its own, and the repository's TypeScript gate on the prototype commit (in the first clone and in a second
    one whose path holds no letters of the logger test's made-up secret). `move-notice.ts`: the one edit of the
    prototype that a script made.
- `out/<cell>.json`: the whole record of a cell. The cells: `acp-*` and `serve-*` with a setting (the hour, twelve
  cells); `cmd1` and `cmd2-proto`; `aug2`; `door1`; `extra1`; `stay1`; `acp-leave`, `serve-leave`; `acp-cold`,
  `serve-cold`;
  `acp-many`, `serve-many`, `acp-many-proto` (the prototype commit in its first form), `acp-many-proto-r2` (in its
  last). `out/rows.json`, `out/table-1.md`: the hour, one row a cell.
- `records/sessions.tar.gz`: by cell and session, every line that the editor's client sent and was handed, and for
  the control every request and answer of the server (`<cell>/<label>.jsonl`). `records/screens.tar.gz`: the
  screens of setup and of the doctor by cell. `records/peek2-lane.log`: the failed prototype's two lines.
  `records/acp-many-plugin.log`, `records/serve-many-plugin.log`, `records/acp-many-proto-r2-plugin.log`: the
  plugin's log of the eighteen processes.
  `records/check.log`, `records/check2.log`: the repository's TypeScript gate on the prototype commit, without the
  lines of tests that passed: in the first clone (the commit's first form; three failures, two of the path and one
  that the commit's last form mends), and in the second (status 0).
- `requests/`: the seat's requests to the lead as filed, with the lead's answers as they had arrived.

## What it is not

No benchmark and no test of the repository. The paths in the rig are those of the seat's scratch directory and
have to be changed to run it elsewhere. The rig starts daemons under data roots of its own and uses no login, no
provider and no key: the keys in `lib.ts` are made-up words of no account. The model is a script, so the records
show what the product hands a model and a client, and not what a real model answers. The editor is a client of the
seat's own: no editor's screen was seen. The scripted model's request logs hold OpenCode's own prompt and are not
here; they stand in `~/research/outside/h450-request-logs.tar.gz` on the seat's host.
