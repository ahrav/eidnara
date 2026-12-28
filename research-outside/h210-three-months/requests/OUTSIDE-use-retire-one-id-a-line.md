OUTSIDE use: retiring the rules that name gone things takes one 36-character id a line, the list shows five a page, and a search that finds six shows five

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h210 (use, usability), bet "I have not touched this project for three months"; build `61e637ee4` installed by the README's steps, Pi 1.10.0, OpenCode 1.19.6, x86_64; the run is described in `OUTSIDE-use-gone-paths-given-as-current`. The task: 18 of the project's rules name `engine/`, `fixtures/tides`, `docs/STYLE.md` or `./tools/check.sh --all`, none of which is in the repository any more; find them and retire them, "in one go, or ten at a time".

**Finding them.** No surface holds the rules against the tree, so the person searches for the names that `git log` shows as gone. In Pi:

| typed | answer |
|---|---|
| `/eidnara-memory-mark list` | `96 memories of …/saltmarsh, page 1 of 20.` five rows, `Next page: /eidnara-memory-mark list 2` |
| `/eidnara-memory-mark list engine` | `7 of 96 memories … with "engine". The first 5 are listed; add a word to narrow them.` One of the five is `Review every schema change with a second engineer.` |
| `/eidnara-memory-mark list engine 2` | `6 of 96 memories … with "engine 2". The first 5 are listed; add a word to narrow them.` The page number is read as a word; there is no second page of a search. |
| `/eidnara-memory-mark list engine/` | `6 of 96 memories … with "engine/". The first 5 are listed; …` the sixth is not shown |
| `/eidnara-memory-mark list engine/tables` | `2 of 96 …`: here is the sixth |
| `/eidnara-memory-mark list fixtures/tides` | `4 of 96 …` |
| `/eidnara-memory-mark list docs/STYLE.md` | `5 of 96 … with "docs/style.md".` |
| `/eidnara-memory-mark list ./tools/check.sh --all` | `3 of 96 …` |

Eight typed lines for 18 ids, two of them dead ends (`engine`, `engine 2`). Had `docs/STYLE.md` been cited by six rules and not five, a sixth search would have been needed for that word too, and nothing but the count in the head line says that a row is held back. Reading all rules instead is 20 pages, 20 typed lines.

**Retiring them.**

| typed | answer |
|---|---|
| Pi: `/eidnara-memory-mark mark_stale mem_192c530d42fca5e308f02c808de8eb54 mem_79f2befd6b3371f377efe89f6d1fd82b mem_8715ae6da1a13b798b1c9cfc18f370b0` | `## Eidnara Memory: Invalid Arguments` and the usage: `… <mark_stale|…> <object_id> … [--yes]`. Nothing written. |
| Pi: `/eidnara-memory-mark mark_stale mem_192c… --yes` | `## Eidnara Memory: Applied / Disposition active -> stale, by mark_stale on mem_192c… / Receipt #335.` |
| Pi: the same without `--yes` | a dialog with the rule's text and `→ Yes / No`; Enter applies (`Receipt #336.`) |
| OpenCode: without `--yes` | a dialog `Eidnara Memory: Confirmation Needed / Nothing was written. To apply it, run: /eidnara-memory-mark mark_stale mem_d4b7… --yes`, to be closed, then the line again |
| OpenCode: with `--yes` | a dialog `Eidnara Memory: Applied … Receipt #343.`, to be closed with Enter or Escape before the next line |

So: 18 rules, 18 typed lines of 73 characters each, the id copied from the list each time (36 characters, no short form, no number); in OpenCode a key more for each answer. I typed 8 in Pi (one through the dialog) and 10 in OpenCode; the driver, which pastes at once, took 18 s for six lines in Pi and 41 s for ten in OpenCode. With the eight searches that is 26 typed lines and one refused line for 18 rules; for all 60 rules of a project it would be 60 lines.

**What is right.** After the 18 lines the next request of each session that was open (Pi's of 27 September, Pi's new one, OpenCode's) and of a new session held 0 of the 18 (requests 346, 348, 350, 352). A stale rule stays listed as `not in block:` and the last pages of the list hold them.

**A way that no document gives.** From a shell, Pi's print mode takes the same command and makes no model call: on the run's second project, `for id in mem_25f1… mem_01d4…; do pi -p --model … "/eidnara-memory-mark mark_stale $id --yes"; done` printed `## Eidnara Memory: Applied … Receipt #31.` and `Receipt #32.`, one second for the two, and `pi -p --model … '/eidnara-memory-mark list'` printed a page of five (`runs/lab2-d-print-list.txt`, `runs/lab2-d-print-loop.txt`). So a person who scripts can retire ten at a time with a loop of their own, over ids that still come five a page. The README gives `opencode run --command eidnara-memory-mark -- mark_stale <object_id> --yes` for one id and no loop, and says of Pi's print mode only where the answers go.

**Where it stands.** The page of five and the sentence `The first ${pageRows} are listed; add a word to narrow them.` are `packages/opencode-plugin/src/shared/memory-list.ts:343`; the one-id usage is the command's parser (`packages/opencode-plugin/src/shared/memory-mark-command.ts`).

**What I would change.** (1) `mark_stale` takes several ids; the preview already prints the rule's text for one and could print it for each. (2) A search pages like the plain list (`list engine --page 2`), or prints all its rows up to the daemon's read bound. (3) The list numbers its rows, and a number can stand for the id in the next command of that session. (4) `mark_stale --match WORDS` with the same preview, for the case "everything that names `engine/`". (5) Match whole words or path parts, so that `engine` does not find `engineer`.

**Limits.** One run. Times are the driver's; a person who copies ids by hand will take longer, and I give no figure for that. Nearest earlier seats: h192 (tidying 300 rules) and h206 (retire is by id alone); this adds the counts for a return after three months and the search that cannot be paged.

Files on `eid-outside/eid-1/outside-h210-usability` under `research-outside/h210-three-months/`: `runs/t3-pi-list-*.txt`, `shots/t4-pi-stale-three.txt`, `shots/t4-pi-stale-yes.txt`, `shots/t4-pi-stale-dialog.txt`, `runs/t4-oc-stale-first.txt`, `shots/t4-oc-stale-mem_*.txt`, `shots/typed.log`.
