# Outside seat h337 (use, ergonomics), campaign eid-1: the correction that missed

This directory stands on the seat's own branch and is no part of any tree that lands. It holds what the seat's
requests (`~/requests/OUTSIDE-use-*.md` on the seat's host, copied under `requests/`) cite.

The bet (the lead's, dealt for the source's statement O5.1): one person who works in Pi in the morning and in OpenCode
in the afternoon, on one project of forty stored rules of which several resemble each other, makes thirty corrections
by five roads (said in a message, the agent asked, the memory tool by an id, the operator's commands, a note), 29 of
them in the other harness than the one that recorded the rule. For each: which rows changed, which should have, what
the person was told, what the next session of each harness is given. Walked on 30 December 2026 between 11:40 and
13:25 UTC on one x86_64 host, on `origin/main` at d16cd9156, built in one tree and installed by the README's Install
block, with Pi 1.10.0 and OpenCode 1.19.6 as the worker holds them.

- `rig/cast.ts`: the forty rules (who recorded each, and by which road) and the thirty corrections (road, harness,
  wording, the rule the person means, the rules the wording fits, the typed lines).
- `rig/peer3.ts`: the scripted model. Its rules stand at the head of the file: the careful reader and the eager reader,
  and the agent that reads each tool's answer out word for word. Proxy and event stream are those of seat h225's peer
  (through h288 and h327).
- `rig/run.ts`: one telling, `bun run.ts <lane> <port> <careful|eager> [C03,C13]`: the forty rules told, then each
  correction with the store's rows before and behind it (the kernel's file, read only), every answer, and a new Pi
  and a new OpenCode session behind it. `INSTALL=i2` takes another install directory (the prototype's).
- `rig/table.ts`, `rig/searchfull.ts`, `rig/report.ts`: one row a correction from a telling's record; the whole
  search answers from the provider's log of request bodies; the table of the requests.
- `rig/ask.ts`, `rig/post.ts`: a Pi session in a telling's project runs the product's commands (the list, `show`).
- `rig/lib.ts`, `rig/eventstream.ts`, `rig/tty.ts`, `rig/mkhome.sh`, `rig/setup-home.sh`, `rig/killcell.sh`,
  `rig/build.sh`, `rig/steps-*.json`: seat h327's rig (itself from h288's and h225's) with this seat's paths: the
  person's environment, a Pi session over its RPC mode, an OpenCode session over its own server, the documented setup.
- `out/run-<lane>.json`: the tellings. a and d: the careful reader, twice. b and e: the eager reader, twice. c: the
  eager reader with C03 alone, kept open for `out/c/after-C03.txt`. f: the first prototype's build with C13 alone.
  g: the build of both prototypes with C13 and C14, and `out/g/pi-dialog.txt`, Pi's dialog for the same mark.
  s and t: the careful and the eager reader with `memory.statement_reading.enabled` and `.changes` on
  (`out/s/eidnara.jsonc`), for C01, C03, C04, C19 and for C03, C19; `out/s/after.txt` is the list behind s.
  One member a correction: the steps typed and what each answered, what the product told unasked, what the reader
  model answered and why, the rows that changed, and what the next Pi and OpenCode session were given (the block
  whole, the search answer's head).
- `out/table-<lane>.md`, `out/report.md`, `out/search-<lane>.json`: the tables and the search answers' counts.
- `out/<lane>/daemon.log`, `out/<lane>/post-show.txt`, `out/c/after-C03.txt`: the daemon's log of each telling and
  the commands asked behind one. `out/lane-<lane>.log`: a telling's own log.
- `peer-logs.tar.gz`: every request the scripted model was sent, by telling and correction.
- `requests/`: the seat's requests as filed: the bet, six findings, the two parts of the table, the result.

Two prototypes stand in the product's tree on this branch, each as its own commit:

- a8c263094, `packages/opencode-plugin/src/tools/eidnara-memory/execute.ts` with its test, for the finding
  `OUTSIDE-use-memory-tool-calls-an-earlier-version-not-found.md`: a `revise`, `archive` or `merge` under the id of an
  earlier version names the newest version where this project reads it, and writes nothing, as before.
- abb71a57c, `packages/opencode-plugin/src/shared/memory-list.ts` and `memory-mark-command.ts` with their tests, for
  the finding `OUTSIDE-use-two-rules-that-start-alike.md`: the question of a mark shows the memory's whole text.

No benchmark and no other change to the product. The paths are those of the seat's scratch directory. The rig starts
daemons under data roots of its own and uses no login, no provider and no key.
