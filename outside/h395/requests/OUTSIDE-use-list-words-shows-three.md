OUTSIDE use: a list by words shows three memories and no way to the others

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h395 (use, usability; statement O5.1), build of the default branch at `9d78a21f2e`, host x86_64, 31 December 2026.

**The sentence walked.** README lines 371 to 373, in the section "A rule file beside memory" (#2540): "After you change the file, `/eidnara-memory-mark list WORDS` finds memories that hold those words, and `/eidnara-memory-mark mark_stale <object_id>` takes one out of the block."

**What I saw.** A project with 40 notes that the agents of Pi and of OpenCode wrote with `eidnara_memory`, 12 of which hold the word "tests". The person changes the rule file's line on tests and types the section's command. The answer names 12, lists 3, and gives no command for the other 9. The person marks the three stale, as the section says, and types the command again: the same three come back, now "stale", in both harnesses. A number behind the word is read as a second word. So 3 of the 12 memories that hold the word can be reached by it, and 9 cannot, however often the command is typed.

Cell L1 (Pi's command, no name set), word for word:

```
typed: /eidnara-memory-mark list tests
12 of 40 memories of /data/tsw/tmp/h395.WZkjwy/p/ledger with "tests". The first 3 are listed; add a word to narrow them.

- mem_cdeab035e4719c9834414f7e012f53f3
  not in block (written with the memory tool; a search finds it): Golden tests are regenerated with make golden.
- mem_b637d1e88d115242098b15be61cd37e2
  not in block (written with the memory tool; a search finds it): End-to-end tests start the service on port 18080.
- mem_8692bae86e4fa883e613d05fa13609e4
  not in block (written with the memory tool; a search finds it): Load tests run nightly against the staging cluster.
```

Cells L2 to L4: `mark_stale` on each of the three, each answered `## Eidnara Memory: Applied` with receipts #42, #43 and #44. Cell L5 (Pi) and cell L6 (OpenCode's command), the same line typed again:

```
typed: /eidnara-memory-mark list tests
12 of 40 memories of /data/tsw/tmp/h395.WZkjwy/p/ledger with "tests". The first 3 are listed; add a word to narrow them.

- mem_cdeab035e4719c9834414f7e012f53f3
  stale, not in block: Golden tests are regenerated with make golden.
- mem_b637d1e88d115242098b15be61cd37e2
  stale, not in block: End-to-end tests start the service on port 18080.
- mem_8692bae86e4fa883e613d05fa13609e4
  stale, not in block: Load tests run nightly against the staging cluster.
```

Cell L7, the page that a person tries next:

```
typed: /eidnara-memory-mark list tests 2
11 of 40 memories of /data/tsw/tmp/h395.WZkjwy/p/ledger with "tests 2". The first 3 are listed; add a word to narrow them.
```

with the same three rows under it: "2" is taken as a word, and 11 of the 12 hold a "2" in their ids (see the finding `OUTSIDE-use-list-words-match-ids`).

**What the person can do instead.** The answer's advice, "add a word to narrow them", needs a word out of a memory that the person has not been shown. The other way is the list without words, `list 1` to `list 14` for these 40 memories (three a page): 14 commands in the place of one, and each page read by eye for the word.

**The counts.** 12 memories hold the word; 3 are shown; 9 are reachable by no form of `list tests`; the count of memories that `eidnara-host workspace show` prints stayed 40 before and behind every cell. Runs: one of each cell, on the fixture daemon (`direct_host_fixture`, release build), with the plugins' own command code (`parseMemoryListArgs`, `renderMemoryList`, `runMemoryMarkCommand`) in a process a cell; the records are `phase-l1.txt` and `phase-l0-notes.txt` of the seat's `records/`.

**Where it stands in the code.** `packages/opencode-plugin/src/shared/memory-list.ts`: `MEMORY_LIST_PAGE_ROWS = 3` (line 74); `parseMemoryListArgs` takes a page only where one number is the whole argument (line 105), so a list by words is always page 1; the rows are ordered by place and then newest first (line 648), and a stale row keeps its place among those that are not in the block; the sentence "The first 3 are listed; add a word to narrow them." (line 687); "Next page:" is printed for the list without words alone (line 716, `paged && page < pages`). Pi's command takes the same code (`packages/pi-plugin/src/commands/eidnara-memory-mark.ts`).

**What I would change.** Give the list by words its pages, and print the command for the next one as the plain list does (for example `/eidnara-memory-mark list tests --page 2`, since a bare number is a word here); or, short of that, put the rows that are already stale behind the others in a list by words, so that the command typed again after three marks shows the next three. Either way the first line can go on saying "12 of 40".

**For the statement.** O5.1 was met in each cell tried here: the three marks took effect, each once, and showed in the other harness's list. What was not met is the section's promise that the command "finds memories that hold those words": it finds three.
