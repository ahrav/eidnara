OUTSIDE use: the section's import line, typed as it is given, drops for good who wrote each memory, and its answer counts nothing of it (author kept on 0 of 1 record; 1 of 1 where the first import names the person; 0 of 1 for a writer whom no line counts)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h482 (use, usability), host x86_64 by `uname -m`, for the source's statement O2.6 ("transferred"). Build: a release build of the default branch at ef6c644f2207c1f47c990dabc331faa7bccb80ea by the README's Install block (`eidnara-host --version`: `sha256: dc1dfb517e6dd80a1dfdfe94220d0af7ef8ff4fc4042d8d52c89d1ad586f99a5`), data roots of the seat's own, memories by the README's seeding statement, the README and `docs/portable-contract.md` alone. Records: W1 = `walk.log`, W2 = `walk2.log`, RP = `replay-r1.log` under `~/research/outside/h482/out/`.

### What the section gives the person to type

"Under the other data root, store the file: `eidnara-host workspace import --workspace <id> --operator <id> --from <file>`." The line has no `--principal`. The option comes two sentences later, for "a memory kept for one person", and one sentence further: "A memory of the workspace keeps its author only where the import that stores it names that person."

### What I typed and saw

The giving root's workspace `alpha` holds, among 13 memories, three that are kept for one person (two of `ana`, one of `ben`) and one that the whole workspace reads and that `ana` wrote (the seeding statement's `"author":"ana","own":false`, name w01). Its file carries that record with `"author":"principal:a1530a7e..."`.

1. The line as the section gives it, on root d (W1-R010), exit 0:
   ```
   {"records":11,"revisions":12,"carried_for_one_person":0,"left_behind":3,"state":"done"}
   eidnara-host workspace: each live memory that this import stored stands here as a seeded statement does: a read labels it as inferred; data root: $S/d
   eidnara-host workspace: left behind are records kept for a person whom no --principal named; data root: $S/d
   ```
   The answer speaks of the three records kept for one person. Of the record that `ana` wrote for all it says nothing: it is among the 11, and it was stored in nobody's name.
2. The person reads `"left_behind":3` and types the import again with the people named (W1-R014, R016, R018: `--principal ana=anna`, then `--principal ben=benny`, then both): `{"records":14,"revisions":15,"carried_for_one_person":3,"left_behind":0,"state":"done"}`. Every count now matches the export's (`"records":14,"revisions":15,...,"kept_for_one_person":3`), and `workspace show` reads 13 and 3 on both roots.
3. A Read of w01 on root d under version 2, as `anna`, as `ana` and as `ben` (`author-reads.txt`): `{"source_kind":"assistant","lineage":"eidnara_memory","label":"inferred","scope":"workspace"}`, no `author`. I archived the received workspace and exported it to read it back (W1-R021, R022): the file of root d differs from the file of root a in the two persons' digests and in this record, which has lost its `author` member. Records with an author that are no own record: 1 in the giving root's file, 0 in the file that the receiving root wrote.
4. The control, on root h, where the first import names the people (W2-R008): the Read of w01 answers `..."scope":"workspace","author":"anna"}`. So the author is kept on 1 of 1 where the first import names the person and on 0 of 1 where the section's line is typed first.
5. The second pass on root k (RP-R004 to R009): the same lines, the same counts, and the same two files: "lines with an author that is no own record: in the giving root's file 1, in the file that the receiving root wrote 0".

6. The careful person loses it too (`walk5.log`, W5-R037 to R042). A workspace `auth` of root n holds one memory kept for `ana` and one that `carl` wrote for all; `carl` keeps none for himself. `workspace show` and the export print `"kept_for_one_person":1`. The first import names the one person whom those lines count, `--principal ana=anna`, and answers `{"records":3,"revisions":3,"carried_for_one_person":1,"left_behind":0,"state":"done"}` with exit 0 and no line of anything left behind. The Read of `carl`'s memory answered `"scope":"workspace","author":"carl"` on root n before its archive (read on the terminal; `replay2.log` keeps the same line for root u) and `"scope":"workspace"` with no `author` on root o (`author-reads.txt`), also behind a later import with `--principal ana=anna --principal carl=carl` (`done`). That `carl` exists is told by the file's second digest alone (`"author":"principal:56606be2..."`). A second time on roots u and v, which no line had been typed under: the same answers (`replay2.log`, R001 to R005).

No later line puts the author back. The import with the name stores nothing of a record that stands ("The same command sent again stores nothing twice"), and taking the record or the workspace away to read the file in again is closed (the finding `OUTSIDE-use-a-hand-over-gets-one-try-under-a-data-root`: on root g the import behind a `delete-memory` stopped at line 2 with 0 lines stored).

The same holds for the new name. A person who has typed `--principal ana=anna` and meant another name cannot change it: `--principal ana=anne` answered `import refused: the workspace keeps a memory of the file for another person; nothing was written` (W1-R017), as the section's sentence "A later import names each person that an earlier one named, by the same new name" says; and no line renames a person under a data root.

### What it costs

Under version 2 of the contract a record's `author` is what a host is given to tell whose statement a workspace's memory is (`docs/portable-contract.md`, Read's `provenance`: "the principal in whose name the revision was written"). Behind a hand-over typed by the section's own line every such record of the workspace reads as written by nobody, for good, and nothing that the person is shown says so: not the import's answer, not `workspace show`, not a count that differs from the export's.

### Where in the code it stands

`crates/portable-gateway/src/import.rs`: `writer` gives the route on which a line is committed (the author's where `--principal` names the person, else nobody's), and the comment in `send_on` states the case: "an earlier run that did not name this author stored the line in nobody's name". `crates/daemon/src/bin/eidnara-host.rs`: the answer's members (`carried_for_one_person`, `left_behind`) and the two lines `IMPORTED` and `LEFT_BEHIND` count own records alone.

### What I would change

1. The smallest: the import's answer counts the records that it stored without the author that the file gives them (a member such as `authors_dropped`, and one line on standard error that names `--principal`), so that the first run tells the person what a later run can no longer mend.
2. Better for a person: where the file names an author that no `--principal` names, the import stores nothing and says so, unless the person states that the authors are to be dropped. The first import decides for good, so it should not decide this by a word left out.
3. In the README's section: put `[--principal <old>=<new>]...` into the import's line itself, and say ahead of it that the people are named at the first import or not at all.
