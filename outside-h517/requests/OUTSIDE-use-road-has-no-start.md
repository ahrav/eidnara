OUTSIDE use: the road to "are the seven exercised?" has no start in the documents: no document names the seven conditions, and the README names the comparison of record by no command

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h517 (use, usability; O6.4). The default branch at `04aa09b269c69e9422a0215b43b8c2c1ea6d8fc6` (read again at `b239f6c825`: the files named below are unchanged but for two lines of the README on the isolation set). I sat in the seat of a person who holds the published documents and wants to know whether crossed identities, access revoked during retrieval, stale updates, crashes, cancellation, replay and a disabled Eidnara are each exercised, and where to see it. The first stop of the road is its start.

**What I typed and what I saw.**

1. `git grep -l -i 'crossed.identit'` over the whole tree: two files, `crates/eval-core/fault-cases.tsv` and `scripts/fault-cases.test.ts`. No Markdown file holds the words. The list of the seven (eight, with `adapters-and-old-stores`) stands in one place a person can read: the array `CASES` of the holder's test and the first field of the data file's rows.
2. `git grep -n -i 'fault registry\|fault cases\|fault-cases' -- '*.md'` outside `docs/properties`: four lines. `docs/evaluator.md:5015` ("`fault-cases.tsv`, a copy of the fault registry; the last two may be absent"), `docs/evaluator.md:5037` ("prints … the fault registry's rows"), `packages/e2e-tests/README.md:606` and `:640`, and the stored sample page. None says what the registry is for, which conditions it holds, or that a person can run its rows. The one text that does is the comment at the head of the data file, 22 lines, which the page of a run does not carry.
3. `grep -c 'eval:compare' README.md`: 0. The README's section "What the measurements say" sends a person who wants to compare to another program: "run the comparison that `packages/e2e-tests/README.md` describes under "Eidnara on/off evaluation": `bun run --cwd packages/e2e-tests eval:ab --help`". That program has no isolation cases, no registry and no arm with Eidnara off. The comparison that has them, `eval:compare`, stands 100 lines further down the package's README under "A comparison of record", and the root README leads to it by no sentence.
4. `docs/evaluator.md`, searched for the word "fault" (`grep -n -i -E "\bfaults?\b"`): 79 lines, of which 76 stand ahead of the section "Comparison of memory means" (line 4676) and belong to another evaluator ("## Fault episodes, cuts, effects, and liveness", line 2648; "## Fault shell", line 3178). A person who searches the document for the statement's word lands there first. Two of the registry's 45 rows (`budget`) are tests of that evaluator; the document says so in no place.
5. The newest release's own page of checks (`the-checks-of-this-release.md` of `eidnara-2026.12.29`, 77 lines, read by `gh release download`): no line holds "fault", "isolation", "comparison" or one of the seven words. `docs/ROADMAP.md:433` says of the first comparison of record "its report follows"; the tree holds no such report.

**What it costs.** From the README, the seat reached the comparison's command by a search for a word that the README does not hold (`compare`), and the list of the seven by opening a data file that no document names as the place to look. h483 met the second half from the other side ("no document gives a row's command", `OUTSIDE-use-row-commands`); this is the half before it: that there is a list at all, and which program prints it.

**Against O6.4.** The statement asks that the seven are each exercised. A reader outside the tree cannot check that from the documents, because the documents do not say what "exercised" rests on. The page of a run is then the first place where the reader meets the seven, with no head (findings `OUTSIDE-use-page-names-seven-run-holds-nothing` and `-whole-trial-seven-by-its-own-records`).

**What I would change.** (1) In `docs/evaluator.md`, under "Comparison of memory means", a section "The fault cases" of about fifteen lines: the eight words with a sentence each, what the five words of `runs` mean (the data file's own head, moved into the document), which of them a run of the comparison starts itself, and the command that holds the file against the tree (`bun test scripts/fault-cases.test.ts`). (2) In the root README's "What the measurements say", one sentence that names `eval:compare` and "A comparison of record" beside `eval:ab`, and says which of the two has the isolation cases and the fault cases. (3) In `packages/e2e-tests/README.md`, "A comparison of record", a list "What you need", as "Eidnara on/off evaluation" has one: today the needs stand in `--help` (five of them) and in the refusals of the first runs (the table of the road, `OUTSIDE-use-road-table`, names each).

**Records.** The greps above are the record; `~/research/outside/road/` holds the command's `--help` and `--plan`.
