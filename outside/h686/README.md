# Outside seat h686 (use, usability), campaign eid-1: the rig and the records of "the version column of the table of harnesses"

This directory stands on the seat's own branch, `eid-outside/eid-1/outside-h686-usability`, and is no part of any tree
that lands. It holds what the seat's requests (`OUTSIDE-use-*.md`, copied under `requests/`) cite, so that a reader can
check a cell or run a day again. It changes no code of the product, opens no pull request and is no test of the
repository.

The bet (the seat's own, for the source's statement O6.5; 4 hours from 06:54 UTC on 2 January 2027): the first column
of the README's table "Supported harnesses and platform", the releases by which a person finds the row that is theirs,
and the first value behind each edge: Pi 1.7.0, 1.8.0, 1.9.0, 1.9.1, 1.10.0, 1.11.0 and 1.12.0, Pi 1.12.0 under
Node.js 26.15.1, OpenCode 1.19.5 and 1.19.6, Claude Code 2.1.350, 2.1.357 and 2.1.358, each through the capability
cells of its row. Walked on a build of the default branch's tip `3bd90f28e8d701aa9edf150a848b85218fb250d1`, installed by
the README's Install block (the eight locked inputs from the release `eidnara-2026.12.29` on GitHub, 8 of 8 sums equal
to the lock, not by `bun run inputs:fetch`), with Node.js 24.24.0 and Bun 1.3.14 on an x86_64 host, behind a scripted
model. No real model was asked.

## What is here

- `rig/`: the rig of the seats h229, h252, h279 and h319 (`lib.ts`, `peer.ts`, `tty.ts`; taken from the branch
  `eid-outside/eid-1/outside-h319-ergonomics`) with this seat's changes.
  - `peer.ts`: the scripted model, a peer that answers Amazon Bedrock's converse-stream behind a CONNECT proxy. This
    seat runs it under Node.js with `node:http2`'s secure server and HTTP/1.1 allowed (under Bun's `node:https` the
    first connection of the daemon's own Pi got no answer, and since the daemon's runs have Pi's own retry off the
    fold failed there: a fault of the rig, not of the product), logs each CONNECT, and answers the daemon's sorting
    call ("You sort statements …") as `block_order`.
  - `cellenv.sh`, `setup-pi.sh`, `setup-oc.sh`, `steps-*.json`, `tty.ts`, `tty2.ts`: the person's shell of one cell
    (a HOME, a configuration home and a data root of its own) and the README's commands in it, `eidnara setup` at a
    pseudo terminal with scripted keys. `tui.sh`: Pi's own terminal in a cell.
  - `vday.ts`, `day.sh`: one scripted day in one cell: `rig/day.sh <cell> <port> <pi|opencode> <harness bin> [node bin]`.
    Three sessions: the tools and a write by the tool, two typed rules, a note and a to-do; a long session of turns of
    80 KB until a summary stands in a request; the next session (the block, a search, the tool's memory by its id).
    `H686_MODE=limit` runs the long session alone for fourteen turns, to the model's window; `H686_MODE=sort` types ten
    long rules under a block of 500 tokens; `H686_CONFIG_CELL=<cell>` takes the HOME and the user file of another cell.
  - `brief.sh`, `grid.sh`, `line.sh`: a record in short.
- `out/<cell>.json`: the records. `pi-<release>` and `oc-<release>` are the days; `-r2` the same day a second time;
  `-limit` the long session to the model's window; `-yes` a cell whose setup was continued behind its warning;
  `-node26` Pi 1.12.0 under Node.js 26.15.1; `-nosum` no summarizer named; `-edits` with `compaction.edits: true`;
  `-sort` the ten rules; `oc-1.19.6-badsum-limit` a summarizer whose answer is no summary.
- `logs/`: what `pi install`, `eidnara doctor` and `eidnara setup` printed in each cell (`install-*.txt`, `setup-*.txt`),
  Pi's terminal (`tui-*.txt`), the repository's script of the third row on three releases of Claude Code
  (`claude-row-*.log`), the build.
- `requests/`: the seat's requests to the lead as filed.

Every request that the scripted model was sent, and each cell's `store.db`, stand under `~/research/outside/h686/` on
the seat's host.

## What it is not

No benchmark and no change to the product. The paths in the rig are those of the seat's scratch directory and have to
be changed to run it elsewhere. The rig starts daemons under data roots of its own and uses no login, no provider and
no key: the keys in `cellenv.sh`, `lib.ts` and `vday.ts` are made-up words of no account. One or two runs a cell; the
model is a script, so the records show what the product does with what a model answers, and not what a real model
answers.

## Added behind the first commit

- `rig/term.sh`, `rig/tty3.ts`, `rig/gen-steps.ts`: a harness's own terminal at a pseudo terminal, the long session typed key by key; what the terminal drew stands in `logs/term-<cell>.raw.txt` with the second of each key
  (`pi-1.9.1-term`, `oc-1.19.5-term`).
- `rig/mix.sh`: one data root, two releases (`out/mix-pi191.json`, `out/mix-node26.json`, and their `-seed` days).
- `rig/words.ts`: the words of the start's warning by the rule of `wordsIn`.
- `out/oc-1.19.5-remedy-limit.json`, `out/pi-1.9.1-compoff-limit.json`: the long session with `compaction.enabled: false`
  beside the summarizer, the road that the notices name. `out/pi-1.9.1-slow.json`: the long session over eleven minutes.
- One test in the product's tree, which fails at the default branch on purpose:
  `packages/opencode-plugin/src/shared/credential-notice.test.ts`, "a Pi of a release outside the lock is shown how to
  let Pi compact by itself" (the request `OUTSIDE-use-pi-start-warning-drops-the-road`). Every other change of this
  branch stands under `outside/h686/`.
