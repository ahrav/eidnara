OUTSIDE explore: table 1 of 3: every default that turns something on, the figure the documents hold for it, and what one day showed

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h290 (explore, system; the bet "every default, and what it earned", for the source's statement O6.5). Build of the default branch's tip `64398ec5b` on x86_64 (`uname -m`): the release `direct_host_fixture` and `eval_runner`, OpenCode 1.19.6, Pi 1.10.0, Node 24.24.0, Bun 1.3.14. Rig, tables and every figure's run stand on `eid-outside/eid-1/outside-h290-system` (`packages/e2e-tests/outside-h290/`, `outside/h290/tables/`).

**Where the rows come from.** `assets/eidnara.schema.json` holds 110 keys below its top (`bun outside/h290/rig/schema-classes.ts`): 14 are on by default, 13 off, 16 a number, 6 another value, 61 unset. The product's own list (`packages/opencode-plugin/src/config/keys-without-effect.ts`) calls 30 of the 110 "accepted without effect", 3 of the 14 that are on and 7 of the 16 numbers among them. Three sizes have their default in code and none in the schema: `protected_tags` (20), `project_docs.files` (two files), `history_summarizer.context_limit_tokens` (128,000). The documents I searched for a figure are README.md, docs/evaluator.md, docs/DECISIONS.md, docs/ROADMAP.md and the three harness files (`packages/e2e-tests/harnesses/`); docs/evaluator.md holds no figure of any default.

**The day.** One invented day through the repository's comparison driver (`packages/e2e-tests/src/ab-eval/compare.ts`) under its scripted model, in OpenCode (window 96,000) and in Pi (window 80,000): yesterday (3 turns), the morning (4 turns), a long midday (a statement, a note, 32 files read, one file again, the note asked for, 1 task) that passes the default threshold once, and the evening (3 tasks); 47 turns, 4 tasks, of which 2 need what an earlier session said. A variant lays one key over the file of a person who named a summarizer and changed nothing else, in the plugin's file and in the daemon's.

    cd packages/e2e-tests
    PATH=/opt/node/line-24/bin:$PATH TMPDIR=<dir> bun outside-h290/day.ts <run dir> --variant <name> [--harness pi --window 80000]
    bun outside-h290/table.ts <runs root> opencode aged

**Runs and spread.** 144 runs of the day: the defaults 8 times in OpenCode and 6 in Pi, each variant 2 or 3 times in OpenCode and 2 in Pi. At the defaults the agent's requests are equal to the byte in every run (8,063,498 bytes of history in OpenCode, 5,649,487 in Pi); every byte sent to any model varies by 0.15 percent (9,560,516 to 9,575,260; Pi 6,808,205 to 6,817,355), since the summarizer's calls fall at other moments; the sum of the turns' times varies by 2 percent in OpenCode (11,529 to 11,759 ms) and 7 in Pi (3,469 to 3,718 ms). "Nothing moves" below means: every figure of the variant's runs lies inside the range of the default's runs.

**What a run does not show.** The scripted model answers from what a request shows it: a default that works through the model's judgement can cost here and cannot earn. The gateways report no cache. The daemon is the test fixture (its search is the fixture's scan). Bytes are of the requests as sent; "tokens" in the tree's records are bytes over 2.4.

| Default | The documents' figure | OpenCode: off against the defaults | Pi: off against the defaults | Reading |
|---|---|---|---|---|
| `enabled` true (control: the harness alone) | README: "Pi alone answers 8% correctly, Pi with Eidnara 80%" (build of 2 December, Pi 0.80.2, "not measured again on this release"); ROADMAP: "Pi alone against Pi with Eidnara: 37 and 45 of 100"; release 1's commit: "67, 67 and 77 of 100 ... Pi alone did not run beside it". OpenCode: none found | 2/4 against 4/4; bytes sent -23.0%; turns 8,831 against 11,655 ms; 11 tools against 15 | 2/4 against 4/4; -29.3%; 710 against 3,566 ms; 4 tools against 9 | agrees in direction; the figure is Pi's alone |
| `memory.enabled` true | none of its own | 2/4; -7.0%; 47 capture calls fewer; daemon's disk -37.5% | 2/4; -9.8%; turns -26% | earned 2 of 4 tasks |
| `memory.auto_capture` true | cost alone: "the extraction cost about 0.05 USD per user turn and the sorting about 0.002 USD per session" (2 December, Opus 5.5) | 2/4; -7.1%; one capture call a typed message (47) gone | 2/4; -9.7%; turns -26% (929 ms over 47 turns) | earned 2 of 4 |
| `memory.auto_promote` true | none found | as capture off in every figure | as capture off | the day cannot tell it from capture |
| `memory.auto_inject.enabled` true | none found | 2/4 while capture goes on: the same 53 calls of the product, 6 statements stored, -0.7% | 2/4; -1.1% | earned 2 of 4; off, the day pays capture for nothing |
| `memory.auto_search.enabled` true | none found (the README says what it does) | 4/4; 0 hints against 11 (4,653 bytes) in the long session's last request; +0.1% | 4/4; 0 against 8 (3,384 bytes); -0.4% | changed no task; `OUTSIDE-explore-hint-on-what-the-request-holds.md` |
| `compaction.enabled` true | none: README "None of these sessions was long enough for a summary, so the figure says nothing about folded history"; ROADMAP "no chain reached a summary" | 4/4; +2.1% bytes; 0 summarizer calls against 6; daemon's processor time -52%; 14 tools (`eidnara_reduce` goes); the short morning -6.3% | 4/4; +0.5%; 0 against 4; -38%; morning -4.7% | saved 2.1% and 0.5% of the bytes as counted, and costs 60% more than no fold under a cache's prices; `OUTSIDE-explore-threshold-and-cache.md` |
| `system_prompt_injection.enabled` true | DECISIONS D9 for Pi: "Adding about 2,000 tokens of instructions to each Pi session is a behavior change with no measurement behind it"; OpenCode: none found | 4/4; -6.5%; system prompt 9,831 against 19,141 bytes | nothing moves: the text is OpenCode's alone | cost and could not earn; `OUTSIDE-explore-guidance-one-harness.md` |
| `temporal_awareness` true | none found | nothing moves; with one wait of 320 s in the long session, 420 bytes fewer over the day | nothing moves; with the wait, 532 bytes fewer | a few hundred bytes behind one wait; changed no task |
| `todowrite.enabled` true (Pi alone) | none found (README: "Pi has no to-do list, and Eidnara brings one") | not run: no effect there by the schema | 4/4; 8 tools against 9; -2.0% (864 bytes of system prompt and 954 of tool text a request) | cost and could not earn |
| `todowrite.overlay` true (Pi alone) | none found | not run | nothing moves; the overlay needs a terminal, the driver has none | not exercised |
| `commit_cluster_trigger.enabled`, `storage.enforce_private_permissions`, `fail_closed_blocking` true | the schema: "Accepted without effect" | variant `inert` (these three off, six of the seven numbers of that kind lowered and `memory.git_commit_indexing.enabled` turned on, at once): nothing moves | nothing moves | agrees |
| no summarizer named (`history_summarizer.model` unset: the file that `eidnara doctor --force` writes holds `$schema` alone) | the harness files: capture and history editing "yes", "once a summarizer model is named at `eidnara setup`" | 2/4; 94 messages wait in the queue and none is read; no fold; 14 tools; -4.9% | 2/4; 94 wait; -8.9% | agrees: two defaults that are on do nothing until a third, unset, is set |

Read with: table 2 (sizes, counts, times, and what stands outside the schema) and table 3 (the four counts, the support table's cells, and the check of the README's sentence "The defaults are the measured configuration").
