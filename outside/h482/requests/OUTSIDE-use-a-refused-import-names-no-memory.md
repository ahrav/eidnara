OUTSIDE use: where both data roots corrected one memory, a later file is refused whole and the refusal names no memory (1 of 20 lines clashes; found only by an export and a comparison of the person's own)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h482 (use, usability), host x86_64 by `uname -m`, for the source's statement O2.6 ("transferred"). Build: a release build of the default branch at ef6c644f2207c1f47c990dabc331faa7bccb80ea by the README's Install block (`eidnara-host --version`: `sha256: dc1dfb517e6dd80a1dfdfe94220d0af7ef8ff4fc4042d8d52c89d1ad586f99a5`), data roots of the seat's own, memories by the README's seeding statement, the README and `docs/portable-contract.md` alone. Records: W2 = `walk2.log`, W4 = `walk4.log` under `~/research/outside/h482/out/`; the files under `~/research/outside/h482/files/`.

### The case

A person hands a workspace to a second machine and keeps working on the first for a while before its end: the giving root is restored, worked on, archived and exported again, and each later file is read in on the receiving root. The section allows it ("The same command sent again stores nothing twice"), and it works where the giving root alone changed:

- The second file of root f (one new memory, one correction, one retirement, one new memory kept for `ana`; 16 records, 18 revisions) on root h: `{"records":16,"revisions":18,"carried_for_one_person":4,"left_behind":0,"state":"done"}`, and root h then serves the corrected text, no longer finds the retired memory, and shows 14 and 4 as root f does (W2-R010 to R015).
- Where the receiving root alone corrected a carried memory, the next file is taken as well and the receiving root keeps its own correction (roots d and i, W4-R001 to R008).

Then both roots corrected the same memory, each in its own words (m04: root h "tests run with the flag --frozen", root f "tests run with the flag --offline"), and root f added one new memory. The third file (17 records, 20 revisions, 22 lines) on root h:

```
$ eidnara-host workspace import --workspace alpha --operator op-h482 --from $S/carry2-h/alpha-3.mem --principal ana=anna --principal ben=benny
stdout: (empty)
stderr: eidnara-host workspace: import refused: the workspace holds a memory of the file with another text; nothing was written; data root: $S/h
exit: 1
```

(W2-R019). Nothing of the file arrives, the new memory included. That the import does not choose between two texts is sound. What stops the person is the line: it names no line of the file and no key, where the import's other stop does ("import stopped at line 6"). Of the file's 20 revisions one clashes, and nothing that the product prints says which.

### What it took to go on

1. To find the memory: archive the receiving workspace, which takes it out of use for its people, export it, restore it (W2-R045 to R047), and compare the two files by key and revision with a tool of one's own. That gave one line: `mem_4a2eefcd74a3624e59fa628919d9e43c`, "zqTa04c tests run with the flag --offline" against "zqTh04c tests run with the flag --frozen". The id is that of the correction, which is equal on both roots because a correction's id comes from the memory that it corrects and not from its words.
2. To get the rest of the file in, by the section's advice for another stop ("restore the workspace in the old place, mark that memory as stale or erase it there, and archive the workspace and export it again to a new file, which leaves the memory out"): on root f `restore`, `erase-record --key` of the memory, `archive`, `export` to a fourth file (`"left_out":{...,"erased":1,...}`), and the import of that file on root h: `{"records":16,"revisions":18,"carried_for_one_person":4,"left_behind":0,"state":"done"}`; root h kept its own correction and gained the new memory (W2-R048 to R054).

So the way on was eight lines and a comparison that no documented line makes, and it cost the giving root that memory for good. The section has no sentence for this refusal: its advice names "the daemon refused a memory" and a memory "hidden since, as by a mark", and its words "A correction does not help, since the file holds every revision" are about another case.

### For O2.6

No neighbour was touched (`looks-w2h.log`, N00 to N05: `workspace show`, rows and answers of the neighbours of roots f and h equal but for the slip's own target). "Transferred" is met here only for a workspace that stops being worked on at the giving root from the first export on; the documents do not say so, and the refusal that a person meets otherwise does not let them find the cause.

### Where in the code it stands

`crates/portable-gateway/src/import.rs`, `compared`: the loop holds each line's `number` and returns `Err(ANOTHER_TEXT)`, `Err(ANOTHER_PERSON)` or `Err(ANOTHER_HISTORY)` without it; `because` then writes "import refused: {reason}; nothing was written".

### What I would change

1. The refusal names the file's line, as the stop does: "import refused at line 9: the workspace holds a memory of the file with another text; nothing was written". The line's number is no text of a memory. I prototyped this on the seat's branch (see the request `OUTSIDE-use-prototype-the-refusal-names-its-line`, if it stands by the seat's end).
2. The README's section says what a later file needs: that a memory which both data roots changed stops the whole file, and what to do then (erase or mark it under one of the two roots and export again).
