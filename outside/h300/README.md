# Outside seat h300 (use, usability), campaign eid-1: "do what it says"

This directory stands on the seat's own branch and is no part of any tree that lands. It holds what the seat's requests
(`~/requests/OUTSIDE-use-*.md` on the seat's host, copied under `requests/`) cite.

The bet (the lead's, of 23:43 UTC on 29 December 2026, for the source's statement O5.1): every sentence of advice that
the product prints at a refusal or a notice, reached in Pi or OpenCode over a scripted model and then done to the
letter. Walked on `origin/main` at `a611e993f0d3`, built and installed by the README's Install block, with Pi 1.10.0 and
OpenCode 1.19.6, on an x86_64 host, between 00:11 and about 02:00 UTC on 30 December 2026.

- `table-notes.md`: the table, one row a sentence: where it is printed, its words, what was typed, what was seen, the
  outcome (C cures, N cannot be followed as written, L costs something it does not name, O a second refusal, I names
  no act, - no sentence was printed). `requests/OUTSIDE-use-table-*.md` are the same rows as filed.
- `requests/`: the seat's requests as filed: the bet, one finding a file, the table's parts and the result.
- `sentences-helper.md`: a catalogue of 76 sentences of advice with their source lines, read from the sources by a
  helper of the seat; nothing in it was run by the helper.
- `rig/`: the scripted model and the session tools of seats h225 and h288 (`eid-outside/eid-1/outside-h288-usability`,
  `outside/h288/rig/`) with this seat's paths. `peer.ts` adds a typed line `CALL <tool> <json>` that makes the scripted
  agent call that tool with those arguments, a line `SAY <text>` that makes it report `OBSERVED: <text>`, and
  families of rules for the scripted extractor. `say.ts` types lines
  into one Pi (RPC mode) or OpenCode (`opencode serve`) session; a line `!sh …` runs a shell command as the person and
  `!rpc …` sends a Pi RPC command. `pe.sh` is the person's shell, `mkcell.sh` and `endcell.sh` make and end a cell (a
  home copied from the base home, a data root of its own, a small repository), `told.sh` prints what Pi told the
  person in a cell's newest session, `tty.ts` types scripted keys into `eidnara setup`.
- `out/`: what each run printed, named `<cell>-<step>-<what>.txt`; the requests name the files they cite.
- `records.tar.gz`: every event of each Pi and OpenCode session (one JSONL file a session).
- `peer-logs.tar.gz`: every request that the scripted model was sent.

No test of the repository, no benchmark and no change to the product. The paths are those of the seat's scratch
directory. The rig starts daemons under data roots of its own and uses no login, no provider and no key.
