OUTSIDE use: a word typed behind list is looked for in ids as well, so the count and the rows shown hold memories without the word

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h395 (use, usability; statement O5.1), build of the default branch at `9d78a21f2e`, host x86_64, 31 December 2026.

**The sentence walked.** README lines 371 to 373, section "A rule file beside memory" (#2540): "`/eidnara-memory-mark list WORDS` finds memories that hold those words". The list's own footer says "Find one by words of its text or by its id".

**What I saw.** A word is looked for as a run of letters anywhere in the line `<id> <id as the list prints it> <id as a search shows it> <text>`. An id is `mem_` and 32 hexadecimal characters, so a short word made of the letters a to f and of digits is found in many ids: `db`, `ad`, `add`, `bad`, `fee`, `ace`, `e2e`, a version, a port. The answer counts those memories as holding the word and lists them among the three rows that a list by words shows (see `OUTSIDE-use-list-words-shows-three`), so a memory that does hold the word can stand behind three that do not.

Cell L14 (OpenCode's command, a project of 40 notes), word for word:

```
typed: /eidnara-memory-mark list ad
6 of 40 memories of /data/tsw/tmp/h395.WZkjwy/p/ledger with "ad". The first 3 are listed; add a word to narrow them.

- mem_fc45f0adedef50f745dddd3492606bba
  not in block (written with the memory tool; a search finds it): Error messages name the account and never the balance.
- mem_0f2c24eb89f256233811fbbb02d8ada3
  not in block (written with the memory tool; a search finds it): Secrets come from the vault and never from files.
- mem_44537de51b3061e59d2e5a6fada83fd0
  not in block (written with the memory tool; a search finds it): The cache is invalidated on every ledger write.
```

None of the three texts holds "ad"; each id does (`...f0adedef...`, `...d8ada3`, `...6fada83...`). The three notes whose text holds it ("Load tests run nightly...", "Add a changelog entry...", "Feature flags are read once at start.") are not shown.

Cell L12 (Pi's command):

```
typed: /eidnara-memory-mark list db
9 of 40 memories of /data/tsw/tmp/h395.WZkjwy/p/ledger with "db". The first 3 are listed; add a word to narrow them.

- mem_27b4bed8ea42bb12e83db3eb48c2beef
  not in block (written with the memory tool; a search finds it): The sandbox environment resets every Sunday.
- mem_c012599cdce6dbf08c2586fdae3a82fa
  not in block (written with the memory tool; a search finds it): Decimal arithmetic uses the money package.
- mem_cf365e840550e834312f4e90c8525469
  not in block (written with the memory tool; a search finds it): The db schema is owned by the ledger team.
```

"Every db change ships with a rollback script." is not among the three.

**The counts**, from the ids that the forty writes printed and the forty texts (`bun rig/idmatch.ts`, record `phase-l3-idmatch.txt`):

| Word | Memories whose text holds it | Memories that hold it in the id alone | The answer's count |
| --- | --- | --- | --- |
| `db` | 3 ("sandbox" among them) | 6 | 9 of 40 |
| `ad` | 3 | 3 | 6 of 40 |
| `24` | 1 | 7 | (a lone number is a page: `OUTSIDE-use-list-number-is-a-page`) |
| `2` | 3 | 32 | `list tests 2` says 11 of 40 where 0 of the 12 texts with "tests" hold a "2" |
| `tests` | 12 | 0 | 12 of 40 |
| `port` | 3 | 0 | (not typed) |

A run of two hexadecimal characters stands in about 1 id of 9 (31 places of 256 values); in this store `db` stood in 6 of 37 other ids and `24` in 7 of 39. In a project of 300 memories that is about 34 memories listed under a word that they do not hold, ahead of or between the ones that do, with three rows shown.

**Where it stands in the code.** `packages/opencode-plugin/src/shared/memory-list.ts`, `holdsWords`, lines 201 to 206: the text that every word is looked for in is `${id} ${markableId(id)} ${contestMemoryId(id)} ${listedText(row)}`, lowercased, and the test is `text.includes(word)`.

**What I would change.** Look for a word in the ids only where the word has the form of an id or of a part that a person would copy (it begins with `mem_`, or it is, say, eight or more hexadecimal characters); every other word is looked for in the text. The footer's sentence then holds as it reads, and "N of M with" counts memories that hold the word.

**For the statement.** No write is involved; O5.1 is not touched. The section's command names memories as holding words that they do not hold: 3 of 3 rows in cell L14, 1 of 3 in cell L12.
