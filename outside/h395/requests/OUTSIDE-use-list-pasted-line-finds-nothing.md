OUTSIDE use: a line of the rule file pasted behind list finds nothing where it carries its dash or quotes, and the answer names other causes

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h395 (use, usability; statement O5.1), build of the default branch at `9d78a21f2e`, host x86_64, 31 December 2026. A small one, beside `OUTSIDE-use-list-words-shows-three`, `-list-number-is-a-page` and `-list-words-match-ids`.

**The sentence walked.** README lines 371 to 373, section "A rule file beside memory": "After you change the file, `/eidnara-memory-mark list WORDS` finds memories that hold those words". The words at hand are the line of the file, and a rule file is Markdown: its rules stand behind a dash.

**What I saw.** Every run of characters between spaces is one word, and each must stand in the memory's text or id as it was typed. So the dash of a list item and a pair of quotes are words that no memory holds, and the line as copied finds nothing. The answer then says that a rejected or a corrected memory can be missing, which is not what happened.

Cell L16 (Pi's command; the note "Run the unit tests before each commit." is stored, and the rule file's line is `- Run the unit tests before each commit.`):

```
typed: /eidnara-memory-mark list - Run the unit tests before each commit.
No memory of /data/tsw/tmp/h395.WZkjwy/p/ledger has "- run the unit tests before each commit.". A rejected memory is not listed, and one that a correction replaced can be missing as well.
```

Cell L15, quotes as a person puts them round a phrase:

```
typed: /eidnara-memory-mark list "unit tests"
No memory of /data/tsw/tmp/h395.WZkjwy/p/ledger has ""unit tests"". A rejected memory is not listed, and one that a correction replaced can be missing as well.
```

The same in a second project: cell F0 (the dash) and cell E4 (`list "linter"`). Without the dash and the quotes each line finds its memory (cells E3 and L18), and a line whose marks the memory holds as well is found as typed: cell L17, ``list Use `make lint` before pushing.``, 1 of 40.

**The counts.** 4 cells of 4 with a dash or quotes found nothing, each over a memory that holds every other word typed; 3 cells of 3 without them found it. Records `phase-l2.txt`, `phase-f1.txt`, `phase-e2.txt`.

**Where it stands in the code.** `packages/opencode-plugin/src/shared/memory-list.ts`: `parseMemoryListArgs` splits at white space and keeps every piece (lines 101 to 106); `holdsWords` asks `text.includes(word)` of each (line 205); `noMemoryText` (line 516) has the one sentence for every empty answer.

**What I would change.** Drop a word that holds no letter and no digit (a dash, an asterisk, a number's dot), and take quotes off the ends of a word, before the words are looked for; or say in the empty answer which words were looked for one by one, so that the dash shows: `No memory has all of: "-", "run", "the", ...`.

**For the statement.** No write is involved; O5.1 is not touched.
