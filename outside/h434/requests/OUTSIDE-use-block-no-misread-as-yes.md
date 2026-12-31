OUTSIDE use: the block's no in a form that cannot be read is read as a yes

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h434 (use, usability; O5.2), host x86_64, the default branch built at `9946d526c0a1c9690313d61874b846111ec8eff5` by the README's Install block, Pi 1.12.0 and OpenCode 1.19.6 behind a scripted model; each cell a data root, a configuration home and a repository of its own. Rig and records: branch `eid-outside/eid-1/outside-h434-usability`, `outside/h434/` (`rig/slip.ts`, `out/<cell>.json`, `out/rows.json`).

**What I did.** A person runs the README's setup, then writes the README's row `memory.auto_inject.enabled` (the `<project-memory>` block off, the rest of memory on) into the `memory` block of the file that setup wrote, with one slip in the value or its shape, and works a scripted hour of four sessions (two typed rules in the first; a later session; a long one; a last one). The three slips:

- `"auto_inject": { "enabled": "false" }` (the value in quotes): cells `pi-t-inj-str`, `oc-t-inj-str`, each twice (`-r2`)
- `"auto_inject": { "enabled": 0 }`: cells `pi-t-inj-num`, `oc-t-inj-num`
- `"auto_inject": false` (a false where the table's path has an object): cells `pi-o-inj`, `oc-o-inj`, each twice

Command of one cell: `bash rig/lane-slip.sh L1 18401 pi-t-inj-str`; the file as the person left it is in `out/pi-t-inj-str.json` under `userFileBehindSlip`.

**What I saw.** In 10 of 10 cells the block is in the first request of the second session (586 bytes, with both typed rules) and of the fourth (693 bytes), exactly as in the cell with no line at all (`pi-none`, `oc-none`: 586 and 693), and against 0 bytes in the cell with the no written right (`pi-ok-inj`, `oc-ok-inj`: 0 and 0). The first request of the second session of `pi-t-inj-str`, 19,414 bytes, holds, word for word:

    <project-memory>
    <PROJECT_RULES>
    mem_5115fd78d2166f04cc12185abfea6d41: User stated: We always deploy from the branch named ostrava.
    mem_8ea3c12f024cb955764fdde46c6beb52: User stated: Always name temporary files with the prefix zq17.
    </PROJECT_RULES>

What each surface said in those 10 cells:

- Pi at the start of each of 4 sessions: 0 notices of the file (the one notice of the hour is "This request went out without the project's memory: Eidnara's daemon is not up yet."). OpenCode's server: 0 toasts of the file; its terminal was not seen (limit below).
- `/eidnara-status`, 4 times a cell: no line names the block (seat h331 had that: `OUTSIDE-use-no-status-names-the-block-or-the-hint`).
- `/eidnara-memory-mark list`: `"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.`, the same sentence as in the cell with no line; with the no written right it says `... but no session is given it now: memory.auto_inject.enabled was off when this plugin was loaded.`
- `eidnara doctor --harness pi` behind the edit: `PASS user eidnara.jsonc is valid JSONC: .../eidnara.jsonc`, then `WARN [merged config] "memory": invalid nested field(s) "auto_inject.enabled", using defaults for those.` (OpenCode: `WARN [user config] ...`; for the third slip `"auto_inject"`), `Summary: PASS 7 / WARN 1 / FAIL 0`, `Nothing failed, but 1 warning stands above. Look for WARN.` The line does not say which way the default goes, nor that memory still goes into each request.
- The daemon's log: 0 lines of the key; its one line of the file is `the user's configuration file ... was read whole and leaves memory on`.
- The plugin's log: the doctor's WARN line.

The same three slips on capture's no are read as a no, and said so: `"auto_capture": "false"`, `0` and `{ "enabled": false }` give 0 extraction requests in 6 of 6 cells (25 and 29 in the controls), the doctor says `memory.auto_capture is no boolean, so the user config counts as setting it to false.`, the daemon's log `/memory/auto_capture in the user tier is not a literal boolean; it counts as false`, and the status `Automatic capture is off`. So of the two memory switches a person is most likely to write, the one that keeps text out of the store fails closed and the one that keeps stored text out of every request fails open.

The cure works once the person finds it: with the quotes taken away behind the first session (`pi-t-inj-str-fix`, `oc-t-inj-str-fix`), the second and fourth sessions carry 0 bytes of block.

**For the statement (O5.2).** Against it: context selection is offered on its own by one key, and a no to it that is written with a slip of type or shape is taken for a yes, in both harnesses, with no word in a Pi session. For it: the right form takes alone (capture 25 and 29 requests, 4 and 3 summaries, the two tools as before, 0 bytes of block).

**Sentences that the run sets against.** The README's "Configuration" says of your own file that "any key that the schema does not hold can be a misspelled no", and `docs/DECISIONS.md` gives the reason "a mistaken off costs statements that can be said again, and memory that has gone out cannot be taken back (D38)". The block is the one place where memory goes out, and its misread no is the one that is taken for a yes. The README names no behaviour for a value of another type on this key (it does for `enabled`: "read one that is no boolean as `true` with a warning, while the daemon takes it for a no").

**Where it stands.**

- `crates/daemon/src/config.rs`, `SWITCHES_OFF_IN_ANY_FORM` ("The switches that a tier turns off with anything but a `true`: a form that nobody can read can be a no"): `MemoryEnabled`, `MemoryAutoPromote`, `MemoryAutoCapture`, `AutoSearchEnabled`. `MemoryAutoInjectEnabled` is not among them, and its arm in the merge is `if let Some(enabled) = tier.pointer(pointer).and_then(Value::as_bool) { cfg.memory_auto_inject = enabled; }`: any other value leaves the default `true`, with no warning.
- `packages/opencode-plugin/src/config/index.ts`, the recovery of a failed parse: `pruneConfigLeaves` takes the leaf out and the warning says "using defaults for those"; the Pi plugin loads through the same recovery.
- `packages/pi-plugin/src/index.ts`: `warn()` is `log(...)`, and `logPiConfigLoad` hands every warning of an admitted file to it, so a Pi session shows none (the comment above the load says "`warn()` surfaces invalid-config warnings to users"). OpenCode's terminal entry shows them in a toast at its start (`showConfigWarningsOnMount` in `packages/opencode-plugin/src/tui/index.tsx`), as the README says.

**What I would change.** Read `memory.auto_inject.enabled` as the other four switches are read: off where the value, or a block on the way to it, has a form that nobody can read; say so in the words that capture already has ("... is no boolean, so the user config counts as setting it to false"); and have Pi show at its start the warnings that leave a switch other than as written, as OpenCode's terminal does. Where the seat makes a prototype of the first two, its commit is named in the request `OUTSIDE-use-block-no-prototype` and in the result note.

**Limits.** A scripted model; Pi in its RPC mode and OpenCode through `opencode serve`, so OpenCode's terminal toast, which by the code lists the first five warnings at its start, was not seen; one hour a cell, the two repeats named; the hint's switch (`memory.auto_search.enabled`) shows nothing in any run, since no hint was ever sent (0 bytes in every cell, as seats h279 and h331 had it), so its row rests on the code alone.
