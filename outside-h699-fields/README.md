# Outside seat h699 (explore, fields): the runs behind the custody table

The seat asked, for the source's statement O2.5, what tag one typed sentence still carries at five hand-overs (read and
stored, corrected by somebody else, exported, found by a search, shown in a block) for four properties (speaker, whom it
applies to, who may read, when said). These are its programs and what they printed, on a release build of
`82266fc3867a48761d4e347161375b82691a5d8a` on an x86_64 host, with a scripted reading and no real model. The table and
the findings stand in the seat's requests to the lead (`OUTSIDE-explore-custody-table`, `OUTSIDE-explore-result`).

| File in `runs/` | What it is |
| --- | --- |
| `host.sh`, `host2.sh` | the build under the seat's two data roots, each with a home and a configuration directory of its own |
| `gw.ts` | a line client for `eidnara-host gateway` and its tool mode; prints each line sent and answered |
| `run-a.ts`, `run-a.log`, `run-a-seen.json`, `run-a-works.jsonl` | one workspace, alice, bob and a version 1 reader: `capture` (offer, work, result), `put`, a second person's `correct`, Find and Read by each |
| `export-a.jsonl`, `sheet-a.txt` | `workspace export` of that workspace, and the custody sheet made of it |
| `run-tools.ts`, `run-tools.log`, `run-tools-seen.json` | the same records through `gateway --tools` |
| `run-c.ts`, `run-c.log` | one person's typed sentence against the workspace's note of another (`duplicate_of`, `replaces`) |
| `run-d.ts`, `run-d1.log`, `run-d2.log`, `run-e.ts`, `run-e1.log`, `run-e2.log` | a `retire` by somebody else; a `correct` and a `retire` of a person's own note; a workspace record of another lineage |
| `custody-pi-seen2.json`, `custody-pi-seen3-tip.json`, `custody-pi3-tip.log` | `packages/e2e-tests/tests/custody-pi.test.ts` on the tip: what two named people are handed in Pi |
| `custody-pi-seen4-proto.json`, `custody-pi4-proto.log` | the same test on the prototype commit |
| `roads-phase1.json`, `run-roads.ts`, `run-roads.log`, `export-roads.jsonl`, `sheet-roads.txt`, `roads-phase2.json` | one project on a daemon of the built payload: Pi, then the gateway and the export, then Pi again |
| `custody-sheet.ts` | the sheet: one entry for each revision of an export file, `not recorded` where the file holds no tag |
| `two-people-pi-baseline.log` | the repository's own `two-people-pi` test on the same build: 23 pass, 0 fail |
| `probe1.ts`, `probe1.log`, `work1.json` | the first look at the work that `capture` hands out |
| `run-f.ts`, `run-f.log` | a reading that names the user as the speaker of the assistant's sentence |
| `run-tools2.ts`, `run-tools2.log`, `run-tools2-seen.json`, `tools-list.ts`, `tools-list.json` | the tool mode's `memory_write` on a person's own note and on the workspace's; the listing of the three tools |
| `export-c.jsonl`, `sheet-c.txt`, `export-roads2.jsonl`, `sheet-roads2.txt` | the export behind a `retire` by somebody else, and behind a person's `correct` and `retire` of her own note |
| `roads-phase1b.json`, `roads-phase1b.log` | a second note of Pi's memory tool for the tool mode's run |
| `custody-pi-seen5-proto.json`, `custody-pi5-proto.log` | the Pi run with the answers of the two `create` calls |
| `roads-phase3.json`, `roads-phase3.log`, `roads-phase4.json`, `roads-phase4.log`, `run-g.ts`, `run-g.log`, `export-roads3.jsonl` | tovik marks the project's note stale in Pi: mirel's list (three pages), search and `get`, the gateway's Find and Read, the export |
| `custody-pi-seen6.json`, `custody-pi6.log`, `custody-pi-seen8-head.json`, `custody-pi8-head.log` | the Pi run with the mark on the prototype commit: the search says `trust=[stale]`, `get` does not (one test fails and states it) |
| `custody-pi-seen7-proto2.json`, `custody-pi7-proto2.log` | the same run with `../get-says-stale.patch` applied: three tests pass |

`get-says-stale.patch` is a patch that was tried and is not on the head: it makes `get` ask the daemon which of its rows a person marked stale, and three unit tests that hold `get` to its present calls fail with it (see the request `OUTSIDE-explore-get-drops-the-stale-mark`).

## The generated runs

| File in `runs/` | What it is |
| --- | --- |
| `run-h.ts`, `run-h-699.*`, `run-h-701.*`, `run-h-702.*` | one Find over two scopes against a ledger: records of two people, a third, and a second workspace under equal names, written in one random order; every answer compared with the ledger's ranking. 612 of 612 Finds equal, 0 results of another's |
| `run-h-703-mutant.*` | the same with a ledger that is wrong on purpose (a third person's records counted as the reader's): 27 of 204 Finds differ, so a difference is seen |
| `run-i.ts`, `run-i-699.*`, `run-i-701.*` to `run-i-703.*` | a random sequence of `put`, `correct` and `retire` by two people on each other's records and of typed sentences and typed changes, then every reader's Find for every word against the ledger: text, `scope`, `author`, `applies_to` |
| `run-i-711.*` to `run-i-713.*`, `export-i-711.jsonl` to `export-i-713.jsonl` | the same, and the workspace's export against the ledger: the digest of the hand that wrote each revision, in order, with its state |
| `run-i-704-mutant.*` | the same with a ledger that keeps the first writer behind a correction: 20 of 36 sets differ |
| `custody-pi-seen9-merge.json`, `custody-pi9-merge.log` | the Pi run with a merge of a person's own note and the project's note, refused with and without `forProject` |
| `custody-pi-seen12-more.json`, `custody-pi12-more.log` | the Pi run with nine sentences of each person: each block against what was typed, 9 of 9 and 9 of 9. `custody-pi-seen10-more.*` and `custody-pi-seen11-more.*` are two runs in which the seat's scripted reading was wrong (it answered nothing for sentences it should have read) and are no finding about the build |
| `custody-opencode-seen1.json`, `custody-opencode1.log` | `packages/e2e-tests/tests/custody-opencode.test.ts` on the prototype commit: the same marks in OpenCode |
| `custody-opencode-seen2-tip.json`, `custody-opencode2-tip.log` | the same test with the four source files of the plugin as the default branch has them: 0 of 3 and 0 of 1 |
| `run-j.ts`, `run-j.log` | what a `write_id` tells one person of another's write |
| `run-k.ts`, `run-k.log` | a typed sentence that waits, and who is handed it as work |
| `run-n.ts`, `run-n-offer*.log`, `run-n-work*.log`, `roads-phase10-drop.*`, `eidnara-projects-d2.txt` | a host's sentence that waits for mirel, her `drop-waiting` in Pi ("No message of this project in Pi … waits"), the host's work afterwards, and what `eidnara projects` prints of it: `waiting: 1 (cli)` |
| `run-o.ts`, `run-o-offer.log`, `run-o-projects.txt`, `roads-phase12-drop.*`, `run-o-work.log` | the same in one order with a sentence of its own (cq14, host session `g-o`): `eidnara projects` reads `waiting: 1 (cli)` before the offer and `waiting: 2 (cli)` after it, after mirel's drop in Pi and after the host's work was handed back `cancelled` |
| `roads-phase11-status.*` | `/eidnara-status` in mirel's Pi session beside the host's waiting sentence: no word of what waits |
| `roads-phase8.*` | a reader who names nobody on the same daemon: none of the two people's own memories |
| `roads-phase9-proto.*` | `show` with the second prototype built |
| `run-m.ts`, `run-m.log`, `export-m.jsonl` | two sentences under one part id |
| `roads-phase5.json`, `roads-phase6.json`, `roads-phase7.json` (with their logs), `run-l.ts`, `run-l.log`, `custody-pi-seen13-show.json`, `custody-pi13-show.log` | what `/eidnara-memory-mark show` says of a memory's source: a sentence that Pi captured, one that a host handed in through the gateway (as the user's, as another's words, as the assistant's), a note of the memory tool, a record that a gateway wrote or corrected, a seeded record of another lineage |

## The prototypes on this branch, and what fails by design

| Commit | What it changes | What was measured |
| --- | --- | --- |
| `535a727dbc` | four files of the plugins' search and `get`: a search's header ends `(for this user alone)` and `get` holds `"keptFor":"this user alone"` on the reader's own rows | marked rows in Pi: 0 of 3 and 0 of 2 on the tip, 3 of 3 and 2 of 2 with it; in OpenCode 0 of 3 and 0 of 1, then 3 of 3 and 1 of 1 |
| `03ae86d23c` | `packages/opencode-plugin/src/shared/memory-show.ts`: `show` ends the answer for a sentence that a host handed in with what is known of its time, and no longer sends its reader to Pi's session file or to `opencode export` | its unit test: 60 pass and 1 fail on the tip's source, 61 pass with it; `roads-phase9-proto.json` holds the answers in Pi |

Two tests fail by design and state a gap that no commit of this branch closes: "says in get that a memory is marked
stale, as a search's answer says it" in `packages/e2e-tests/tests/custody-pi.test.ts` and in
`packages/e2e-tests/tests/custody-opencode.test.ts`. `get-says-stale.patch` makes the Pi one pass and breaks three unit
tests, so it stayed a patch. The live tests under `packages/e2e-tests/tests/` are no part of `bun run check:repo`,
which passes on this branch.
