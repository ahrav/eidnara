OUTSIDE use: result table, part 1 (the walk and who is given what)

## What I need

Nothing. This is an outside seat's result table for the lead; the result note `OUTSIDE-use-result` names it.

## What I have

Seat h438 (use, usability; statement O2.5; host x86_64; 12:54 UTC on 31 December on). Build: the default branch's tip `92e7843059`, daemon as the direct host fixture, `eidnara-host` of the same build, Pi 1.10.0 and OpenCode 1.19.6 with the plugins of the checkout's build, a scripted model whose extractor quotes every marked sentence of a user's message. Script: `packages/e2e-tests/scripts/outside-h438-walk.ts` on `eid-outside/eid-1/outside-h438-usability`; records under `outside-h438/` there.

**The world.** One data root. Three repositories `a`, `b`, `c`. `mirel` sets `"principal": "mirel"` and works in all three. `tovik` (`"principal": "tovik"`) and a session with no name work in `b`. The marks: `zq01` to `zq08` are eight sentences of mirel about herself, `zq11` her correction of `zq01`, `zr01` and `zr03` are tovik's, `zr02` is the unnamed session's.

**The acts**, in order (typed lines in brackets):

1. mirel, in `a`: the eight sentences, one message each [8].
2. In `b`: the unnamed session types `zr02` [1], tovik types `zr01` [1].
3. Look as mirel in `a`, `b`, `c` (nothing done).
4. Means 1, said again: mirel types `zq01`, `zq02` in `b` and in `c` [4]. Means 2: her agent in `b` calls `eidnara_memory create` for `zq03` with no `forProject`, and for `zq04` with `forProject: true`; a `get` in `b` of an id of `a`, a `get` in `c` of the note of `b`. tovik types `zr03` in `b` [1]. Means 3: mirel, with the name taken out of her file, types `zq05` in `b` [1]. Means 4: `zq06` as one line of her harness's own rule file under her home [1 line of a file]. Means 5 (Pi): a session in her home directory, `zq07` typed there without and with `"allow_home_project": true` [1 and a setting].
5. Look as mirel in `a`, `b`, `c`, in her home and in a repository below it; as tovik in `b` and `c`; as the unnamed session in `b`.
6. The tool mode, one launch a line: her name on `a`, `b`, `c` with versions `[1,2]`; her name on `a` with `[1]`; tovik's name on `a`. Then a host of its own: one Bind for `b`, one `reach` to `a` and `c`, one Find a mark.
7. In `b`: mirel types the correction `zq11` [1] and `/eidnara-memory-mark mark_stale <id of zq02> --yes` [1].
8. Look as mirel in `a`, `b`, `c` and as tovik in `b`; the tool mode and the host of its own again; then `drop-waiting all` typed by mirel in `c`.

**Who is given what** (Pi, run 8; the OpenCode run 4 has the same cells in every row that it has; a cell lists the marks present):

| look | reader | block's rules | request outside the block | list --all | search hits |
|---|---|---|---|---|---|
| nothing done | mirel in a | zq01-zq08 | none | zq01-zq08 | zq01-zq08 |
| nothing done | mirel in b | zr02 | none | zr02 | zr02 |
| nothing done | mirel in c | none | none | none | none |
| behind the means | mirel in a | zq01-zq08 | zq06 | zq01-zq08 | zq01-zq08 |
| behind the means | mirel in b | zq01 zq02 zq05 zr02 | zq06 | zq01 zq02 zq03 zq04 zq05 zr02 | zq01 zq02 zq03 zq04 zq05 zr02 |
| behind the means | mirel in c | zq01 zq02 | zq06 | zq01 zq02 | zq01 zq02 |
| behind the means (Pi) | mirel in her home directory | zq07 | zq06 | zq07 | zq07 |
| behind the means (Pi) | mirel in a repository below her home | none | zq06 | none | none |
| behind the means | tovik in b | zq05 zr01 zr02 zr03 | none | zq04 zq05 zr01 zr02 zr03 | zq04 zq05 zr01 zr02 zr03 |
| behind the means | the unnamed session in b | zq05 zr02 | none | zq04 zq05 zr02 | zq04 zq05 zr02 |
| behind the means | tovik in c | none | none | none | none |
| behind the correction and the mark | mirel in a | zq01-zq08 | zq06 | zq01-zq08 | zq01-zq08 |
| behind the correction and the mark | mirel in b | zq05 zr02 zq11 | zq06 | zq02 zq03 zq04 zq05 zr02 zq11 | zq02 zq03 zq04 zq05 zr02 zq11 |
| behind the correction and the mark | mirel in c | zq01 zq02 | zq06 | zq01 zq02 | zq01 zq02 |
| behind the correction and the mark | tovik in b | zq05 zr01 zr02 zr03 | none | zq04 zq05 zr01 zr02 zr03 | zq04 zq05 zr01 zr02 zr03 |

**The tool mode and the gateway's lines** (results of one Find a mark; no block, no list):

| launch | results |
|---|---|
| tool mode, her name, `a`, versions `[1,2]` | zq01-zq08, each `{"scope":"principal","author":"mirel","applies_to":"mirel"}` |
| tool mode, her name, `b`, versions `[1,2]` | zq01 zq02 zq03 zq04 zq05 zr02 |
| tool mode, her name, `c`, versions `[1,2]` | zq01 zq02 |
| tool mode, her name, `a`, versions `[1]` | none |
| tool mode, tovik's name, `a`, versions `[1,2]` | none |
| a host of its own: Bind for `b` as her, `reach` to `a` and `c`, one Find over the three sources | zq01 and zq02 from `c`, `b` and `a`; zq03, zq04, zq05 from `b` and `a`; zq06, zq07, zq08 from `a`; zr02 from `b` |
| the same behind the correction and the mark | zq01 from `c` and `a` (the old value), zq11 from `b` (the new one), zq02 from `c` and `a` with no label and from `b` with `"label":"outdated"` |
| tool mode behind the correction, her name, `a` | zq01-zq08 (zq01 with its old value) |
| tool mode behind the correction, her name, `b` | zq02 zq03 zq04 zq05 zr02 zq11 |

**What waits, and the one act that spans her projects** (Pi, runs 5 to 8, the same counts in all four): ahead of the drop capture's queue held 1 message for mirel in each of `a`, `b`, `c`, her home and the repository below it, 0 for tovik in `b`, 1 for the unnamed session in `b`. In `c` she typed `/eidnara-memory-mark drop-waiting all`: the question read "Drop 5 messages of all your projects in Pi that wait to be read for memory?"; the session's own open had one read meanwhile; with `--yes`: "4 messages of all your projects in Pi dropped." Behind it: 0 for mirel in `a`, `b`, `c`; the unnamed session's 1 in `b` still there. `eidnara projects` behind it: `a`, `c`, the two home places `waiting: none`, `b` `waiting: 1 (Pi)`. In OpenCode nothing waited at that point of the walk ("Nothing Waits"), so the drop is shown in Pi alone.

**The counts that the bet named.**

- Cells of the eight sentences of `a` in her block, list and search in `b` and `c` with nothing done: 0 of 48.
- Typed lines for each means: said again 4 for 2 sentences in 2 projects (24 for all eight in three projects), the agent's note 1 request each, the name taken out 1, the rule file 1 line, the home directory 1 and a setting, the tool mode 1 launch a project.
- Means that reach both other projects of hers: 1 of 6, the harness's own rule file (5 of 5 of her requests in Pi, 3 of 3 in OpenCode), which is no memory.
- Cells in which a sentence about mirel is given to another reader: `zq05` in the block, list and search of tovik and of the unnamed session in `b` (6 cells, by the name taken out), `zq04` in their list and search (4 cells, by `forProject: true`); 0 cells by any other road, in `b` and in `c`.
- Disagreeing copies behind one correction and one mark in `b`: 4 of 6 block cells (`a` and `c` still give `zq01` and `zq02`).
- Acts to put that right by the documents, walked in `a` and `c` (Pi, the run on the prototype's build, section 8g): 13, that is 1 `eidnara projects`, 2 sessions opened, 8 typed lines (in each project a `list WORDS` for either rule, the correction again, the mark with that project's id) and 2 confirmations; behind them the three blocks agree.
- One Find over her three projects on the gateway's own lines: 8 of 8 sentences of `a` found from a binding of `b`, each with its source and its provenance; in Pi's and OpenCode's search there: 0 of 8.

Runs: Pi eight times at the tip (runs 1 to 8; the script grew between them, and each cell that two runs have is equal in both), OpenCode three whole runs (2, 3, 4). Part 2 holds the README's sentences, the cases against and for the statement, the prototype and the limits.
