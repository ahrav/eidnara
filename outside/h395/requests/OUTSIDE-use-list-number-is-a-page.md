OUTSIDE use: a number typed behind list is read as a page, with no word that it was

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h395 (use, usability; statement O5.1), build of the default branch at `9d78a21f2e`, host x86_64, 31 December 2026.

**The sentence walked.** README lines 371 to 373, section "A rule file beside memory" (#2540): "After you change the file, `/eidnara-memory-mark list WORDS` finds memories that hold those words". The lines of a rule file that change most often hold a number: a port, a version, a width, a limit. The seat's rule file holds "The service listens on port 8080." and "Target Node 24.", and a note of the agent's holds each sentence.

**What I saw.** The person changes the port in the file and types the number that the old line held. The command reads the lone number as a page of the plain list, shows the last page there is, and says nothing of either: not that `8080` was taken for a page, not that the project has 14 pages and not 8080. The memory that holds "8080" is not on the page shown.

Cell L9 (Pi's command, a project of 40 notes), word for word:

```
typed: /eidnara-memory-mark list 8080
40 memories of /data/tsw/tmp/h395.WZkjwy/p/ledger, page 14 of 14.

- mem_cb12b1983c09671b7c82083b24b62549
  not in block (written with the memory tool; a search finds it): Run the unit tests before each commit.
```

Cell L10 (OpenCode's command): `list 24` gives the same page 14 of 14 with the same one row; "Target Node 24." is not on it. Cell L20: `list 15`, one past the last page, gives page 14 of 14 as well. Cell E5, in a project of 6 memories: `list 8080` gives "6 memories of ..., page 2 of 2." with three rows, none of which holds 8080; the note "The service listens on port 8080." stands on page 1.

With a second word the number is a word: cell L11, `list node 24`, answers "1 of 40 memories ... with "node 24"." and lists "Target Node 24."; cell E6, `list port 8080`, lists the port's note. So the way on exists, and no answer names it.

**The counts.** 4 cells of 4 in which a lone number was typed for a word showed a page that does not hold the number (L9, L10, L20, E5); 0 of the 6 rows shown in them hold the number typed; 2 cells of 2 with a second word found the memory (L11, E6). Runs: one of each cell; records `phase-l2.txt` and `phase-e2.txt`.

**What the documents say.** README line 72: "A page number or words to look for may follow `list`." The usage line reads `list [<page>|<words>]`. Neither says what a number alone is where the person means a word, and the new section names `list WORDS` alone. The plugin already has a form for an id that `list` would read as a page (`--id=`, `packages/opencode-plugin/src/shared/memory-mark-command.ts`, the comment above `markedId`), so the collision is known for ids and not for words.

**Where it stands in the code.** `packages/opencode-plugin/src/shared/memory-list.ts`, `parseMemoryListArgs`, line 105: `if (rest.length === 1 && /^\d+$/.test(page)) return { page: Number(page), words: [] };`. The page is then clamped to the last one (line 652, `Math.min(Math.max(1, request.page), pages)`), and the first line says "page 14 of 14" with no word on the number asked for.

**What I would change.** Where the number asked for is past the last page, say so and look for it as a word in the same answer (a memory that holds "8080" is what the person wants far more often than page 8080 of 14); and where a lone number is taken as a page, end the answer with the line that looks for it as a word, such as "To look for 24 as a word, add another word of the rule: /eidnara-memory-mark list node 24". A sentence in README line 72 and in the new section would say the same.

**For the statement.** No write is involved, so O5.1 is not touched; the path of the section stops here for every rule whose changed word is a number.
