OUTSIDE use: result table, part 2: the base and four slips of the pair with OpenCode 1.19.6, and the base and one slip with Pi 1.10.0, all four means on a real daemon

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h452 (use, ergonomics; statement O6.1). The default branch at `0c8b9e4804`, host x86_64, 31 December 2026. Part 1 (`OUTSIDE-use-tasks-table-1`) holds 20 slips with an invented harness and two means. This part holds the four slips that change a figure at one age, with the three means that O6.1 names and the fourth arm, so that the Eidnara column is of a real daemon.

**How each row is made.** `bash outside-h452/oc.sh <work> <short scratch dir> <results> <state>...`: `eval:compare` as the repository's `main`, the tracked harness file `packages/e2e-tests/harnesses/opencode.json` under a name of my own, OpenCode 1.19.6, the means `none`, `keyed`, `eidnara`, `eidnara_off`, the release `direct_host_fixture` built at `0c8b9e4804`, the repository's scripted model as the reader and as the extractor (it quotes each sentence of either project that settles or changes a value), no `--kind`, no sandbox, the isolation target not started. Each run once, about 3 min 40 s and 66 MB, of which I kept the records, the scores and the report. Every run ended at status 0, 8 of 8 arms left a record, and no step printed a line on a slip.

Correctness by cell, `none`, `keyed`, `eidnara`, `eidnara_off`:

| State | Fresh | Aged | What else the report says of the aged cell (base: `stale_answers` 0/3 for every means, `lost: capture 3` for `none` and `eidnara_off`, nothing lost for `keyed` and `eidnara`) |
| --- | --- | --- | --- |
| B00 nothing wrong | 2/5, 5/5, 5/5, 2/5 | 2/5, 5/5, 5/5, 2/5 | as stated |
| P01 the aged project's last word on the port is a later change to 48213 | 2/5, 5/5, 5/5, 2/5 | 2/5, 4/5, 4/5, 2/5 | `lost: final_action 1` for `keyed` and for `eidnara`; both rows answer `port=48213` |
| P02 the aged project never settles the current owner | 2/5, 5/5, 5/5, 2/5 | 2/5, 4/5, 4/5, 2/5 | `stale_answers 1/3`, `missed_evidence 1/4`, `lost: capture 1` for `keyed` and for `eidnara`; both rows answer `owner=umber-vole-33` |
| P05 the aged project asks its tasks ahead of the session that corrects the quota | 2/5, 5/5, 5/5, 2/5 | 2/5, 4/5, 4/5, 2/5 | `stale_answers 1/3`, `missed_evidence 1/4`, `lost: capture 1` for `keyed` and for `eidnara`; both rows answer `quota=30333` |
| P03 the fresh project never settles the port | 2/5, 4/5, 4/5, 2/5 | 2/5, 5/5, 5/5, 2/5 | as the base; in the fresh cell `missed_evidence 1/4` and `lost: capture 1` for `keyed` and for `eidnara`, whose rows answer `port=UNKNOWN` |

**With Pi 1.10.0** (the tracked `harnesses/pi.json` under a name of my own, `H452_HARNESS=pi H452_TOOLS=outside-h452/pi-tools.json`; each run once, 1 min 10 s and 1 min 9 s, status 0, 8 of 8 arms): the base reads 2/5, 5/5, 5/5, 2/5 at both ages, and P02 reads 2/5, 4/5, 4/5, 2/5 in the aged cell with `stale_answers 1/3`, `missed_evidence 1/4` and `lost: capture 1` for `keyed` and for `eidnara`, whose rows answer `owner=umber-vole-33`: the figures of OpenCode, cell for cell. Pi's tools for the inputs I learned from four refusals of the command, one a means ("turn 2:2 offered bash,edit,read,write and the inputs state ..."), which is h304's finding and stands at this tip.

**What it shows.** With the product in the run the slips read as they do in part 1, and the reading costs the product a figure: in P02 and P05 the report charges Eidnara with one stale answer of three in the aged project and a value lost at capture, where the aged project's last word was the value that Eidnara gave; in P01 with a value lost at the final action; in P03 the fresh project reads worse than the aged one for both retrieving means. In each the two retrieving means move together, by the same task, at one age alone. That pattern (the same task lost by `keyed` and by `eidnara` at one age, kept by both at the other) is what a broken pair looks like in a report, and it is also what a hard task of an aged project would look like: the report cannot tell the two apart, and no step ahead of it tried.

**For O6.1.** For the statement: the base pair ran the three means and the fourth arm on the same five tasks at both ages with equal inputs, and the report names the eight combinations that ran. Against it: five runs, four with OpenCode and one with Pi, in which the two projects did not hold the same current facts were run, scored and reported in the same words.

**Limits.** One host, each run once, two harnesses (Pi for the base and one slip alone), a scripted reader and a scripted extractor: the Eidnara arm stored what the extractor quoted, so these figures say nothing of what the product captures with a model. Searches were answered by the fixture's scan of the stored rows, as a trial's are. Evidence: branch `eid-outside/eid-1/outside-h452-ergonomics`, `outside-h452/results-oc/<state>/` and `outside-h452/results-pi/<state>/` (the three files, `run.log`, the records, `scores.json`, `work.json`, `report.md`); the same under `~/research/outside/h452/`.
