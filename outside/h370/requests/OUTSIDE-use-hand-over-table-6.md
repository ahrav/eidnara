OUTSIDE use: the hand-over's table, part 6 of 6 (the cases in which O2.6 was not met, what touched a neighbour, and the documents' sentences against the runs)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h370 (use, usability), host x86_64; parts 1 to 5 hold the records (`OUTSIDE-use-hand-over-table-1.md` to `-5.md`).

### The cases in which the statement was not met

"The memory of a workspace can be created, archived, transferred and deleted without touching another workspace" (O2.6). Created, archived, restored and deleted: met in every run (below). Transferred, by one workspace's own path:

1. A workspace of more than 8,192 revisions cannot be written to a file at all (X01; `OUTSIDE-use-over-8192-revisions-the-hand-over-stops`).
2. On the default branch nothing reads the file into a data root; the one documented way in gives every memory a new key (30 of 30 and 135 of 135 Reads `missing`; `OUTSIDE-use-the-section-ends-at-the-file`). At the head of ticket #2304's branch the keys and revisions arrive (22 `content`, 4 `changed`, 4 `missing` of 30, each as it should).
3. A memory kept for one person arrives, by the documents of the default branch, as everybody's (2 of 2, F03) or as nobody's (2 of 2, F04), with every answer reading success (`OUTSIDE-use-a-persons-memories-carry-a-digest-and-no-name`).
4. The rules of a project that a harness works in arrive in no session's block (0 of 3 rules, 0 of 681 bytes), and stated again each stands twice, so that a mark on one leaves its twin in force; the same by a run with the import at the head of ticket #2304's branch (`OUTSIDE-use-a-harness-projects-rules-arrive-in-no-block`).
5. A project whose folder is gone cannot be archived, written or looked at until a folder is made at its old path, and the section's command as written is not found in the installed product's shell; the way on for both stands under "Erasing one memory" alone (X11, X12, G09; `OUTSIDE-use-a-project-whose-folder-is-gone-cannot-be-handed-over`, corrected at 21:12 UTC).
6. A mistyped id reads as a hand-over made (an archive, a file, exit 0) where none was (X03 to X05; `OUTSIDE-use-export-advice-archives-a-mistyped-id`).
7. On the root that receives, at the head of ticket #2304's branch, a file read in under an id that another organization uses joins the two memories with no word (R05: 4 to 10; `OUTSIDE-use-the-file-names-no-workspace`). Another workspace is touched there by the person's choice of an id that the file does not name.
8. At the same head, a file read in under another id takes names from the receiving root's own workspace of the old id: 12 of 16 of its later writes are refused with `already_exists` (R13, R14; controls R12 and root `b`). And where that workspace was first to hold a memory under one of the file's names, the file can be read in under no id (R09, R11). A key is the workspace's id and the name, whatever the data root (`OUTSIDE-use-2304-head-an-import-takes-names-from-the-neighbour`).

### What touched a neighbour: nothing on the default branch's build; the two cases 7 and 8 at the head of ticket #2304's branch

- Rows. 34 records of the walk on the roots `a` and `b`: every row of every workspace other than the act's own was equal before and behind in 33 of 34; in the other, K01, the one neighbour that differs is `beta` by the 200 memories that it wrote itself (200 of 200 stored while 60 exports ran). 11 records of the harness walk on the roots `e` and `f`: equal in 11 of 11. 13 records with a comparison at the head of ticket #2304's branch on root `d` (R01 to R13): equal in 10, and in R05, R06 and R12 as part 4 says. The refusals of R13 and R14 change no row: what the neighbour lost there is what it can write, which a comparison of rows does not see.
- Files. 70 files written by 79 exports typed in the walk and the harness walk (7 single files, 60 of K01, 3 of the harness walk; 9 exports refused): 0 hold a made-up word of a workspace other than the one that the line resolved to (the 60 files of K01 were read for the words of `beta`, which was writing, and are byte-equal). The workspace `beta`, which holds the same sentence as `alpha` under the same name, is still served it behind alpha's delete.
- What the next session is given. The neighbour `$W/beta` of root `e`: the same 753 bytes at three probes around the archive, the export, the delete and the restore of `$W/alpha`. The neighbour `$W2/delta` of root `f`: the same 658 bytes around the put-back.
- Acts by kind, each with the neighbours equal: a first write under an id (the worlds, E05, F03 to F05, G04), 8 archives on a root that holds neighbours (H03, H05, H10, X04, X12, G02, G07, G10), 5 restores (H09, E04, G06, G08, G11), 3 deletes (E01, G05, G11, each `done` at its first run), 1 erase (W00). The archive and the erase of X01 and X02 ran on root `c`, which holds one workspace.

### The documents' sentences against the runs

The bet expected at least two sentences of the section that a run contradicts. It found none: 0 of the 13 sentences below that a run reached were contradicted. Two cannot be followed with the documents in hand (the check of a guessed name, the put-back's author), and one was not reached (the file system without hard links).

| sentence (README, "Handing one workspace's memory to another data root", unless named) | run | what the run says |
|---|---|---|
| "archive the workspace and write it to a file" | H02 to H04 | holds: refused while open, written once archived |
| "give the archive and the export `--directory` with the project's root, which then names the project in the id's place" | H05, H06, X06, G02, G03 | holds; with another workspace's id beside the directory the line still says "this workspace's memories" (X06) |
| "This build writes the file; the command that reads one into another data root is not in it yet" | F01 | holds: usage, exit 2 |
| "Name a place on a file system that has hard links, which FAT and exFAT have not" | | not reached: no such file system on this host without a mount; `--to /dev/stdout` is refused with `file_not_written` (X08) |
| "The file holds each memory that it carries under its key with every revision, the retired ones and the earlier texts among them" | H04, G03 | holds: 18 revisions of 15 records, the retired one and three earlier texts; 4 revisions of 3 rules |
| "It holds no memory of another workspace" | every file | holds: 0 words of another workspace in 70 files |
| "and nothing that was typed and is no memory" | G03 | holds: 0 of 2 typed sentences that are no rule |
| "it names no person ... carries a digest of that name, by which someone who guesses the name can confirm it" | H04 | holds as to the file; cannot be followed: no document but the wire document's Section 7.2 says how a guess is confirmed |
| "The command leaves out, and counts in its line, each memory that a read hides, that is marked as stale ..., whose text was erased" | H04, G03, G07 | holds: `erased` 1, `stale` 1, `hidden` 2; disputed, merged, an earlier version's, the review's and a failed command's were not made |
| "Keep the file as you keep the data root" | every file | holds: mode 0600 |
| "An erase or a delete does not reach this file" | E01 | holds: 18 of 18 words in the file behind the delete |
| the put-back, under "Deleting one project's memory": "send each memory's text in a seeding `put` under a new `name`, with the `author` and the `own` that it had" | F03 to F05, G04 | cannot be followed from the file: it gives a digest for the author; followed with the names, the keys are new and a rule stands in no block |
| `docs/portable-contract.md`, Deployment: "A transfer is the host's change of who reaches the id, or a whole data root moved ... In both, keys and revisions are unchanged" | F03 to F05 | not contradicted (it says "both"); it does not know the README's third way, by which on this build no key is unchanged |
| the archive's paragraph: "While it is archived a seeding statement, also one sent again, is refused with `admission_policy`" | E03 | holds, also behind the delete that ended the hand-over, where the word names no archive |

### The bet's three expectations

One (the path stops at the file; at least three places where it stops, misleads or wastes a step): met, seven findings on the default branch's build and one at the head of ticket #2304's branch. Two (0 words of a neighbour in the file, every neighbour's rows equal): met on the default branch's build, as above. Three (at least two sentences that a run contradicts): not met, 0 of 13.
