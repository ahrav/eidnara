OUTSIDE use: the hand-over's table, part 4 of 4 (the second pass, the cases in which O2.6 was not met, what touched a neighbour, and the documents' sentences against the runs)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h370 (use, usability), host x86_64; parts 1 to 3 hold the records (`OUTSIDE-use-hand-over-table-1.md` to `-3.md`).

### The second pass

Every line of a finding of the default branch's build was typed a second time from its start on fresh data roots (`a2`, `b2`, `c2`, the same build; `rig/replay.sh`, `out/replay.log`, 23 records). Each gave the same words and the same exit status as in the walk, with these differences: the erase that makes the world's erased memory answered `{"cause":"claim_artifacts","joined":[],"state":"pending"}` and exit 1 at its one run there (`done` in the walk), and the export behind it counted `"erased":1` all the same; the file of `alpha` is 6,128 bytes there and 6,134 in the walk, since one seeded text is 6 bytes shorter. The same counts: 15 records, 18 revisions, 1 retired, 2 kept for one person, 1 erased; the two exports of one workspace byte-equal; `beta.mem` and `p-alpha.mem` byte-equal; the mistyped id archived and written as an empty file of 136 bytes with exit 0; 14, 14 and 19 statements for the three put-backs with `14 / 0`, `14 / 2`, `14 / 2` and 13/13/13, 11/11/11, 11/12/12 results; 135 of 135 Reads of the file's keys `missing` (three put-backs, three readers, 15 keys); the delete `done` at its first run, the next write refused with `admission_policy` until the restore; three refusals with `directory_unresolved` and three answers behind `mkdir`; 8,193 memories refused, 8,192 written as 2,585,496 bytes. The lines against the head of ticket #2304's branch and the sessions of the harness walk ran once.

### The cases in which the statement was not met

"The memory of a workspace can be created, archived, transferred and deleted without touching another workspace" (O2.6). Created, archived, restored and deleted: met in every run (below). Transferred, by one workspace's own path:

1. A workspace of more than 8,192 revisions cannot be written to a file at all (X01; `OUTSIDE-use-over-8192-revisions-the-hand-over-stops`).
2. On the default branch nothing reads the file into a data root; the one documented way in gives every memory a new key (30 of 30 and 135 of 135 Reads `missing`; `OUTSIDE-use-the-section-ends-at-the-file`). At the head of ticket #2304's branch the keys and revisions arrive (22 `content`, 4 `changed`, 4 `missing` of 30, each as it should).
3. A memory kept for one person arrives, by the documents of the default branch, as everybody's (2 of 2, F03) or as nobody's (2 of 2, F04), with every answer reading success (`OUTSIDE-use-a-persons-memories-carry-a-digest-and-no-name`).
4. The rules of a project that a harness works in arrive in no session's block (0 of 3 rules, 0 of 681 bytes), and stated again each stands twice (`OUTSIDE-use-a-harness-projects-rules-arrive-in-no-block`).
5. A project whose folder is gone cannot be archived, written or looked at until a folder is made at its old path, and the section's command as written is not found in the installed product's shell; the way on for both stands under "Erasing one memory" alone (X11, X12, G09; `OUTSIDE-use-a-project-whose-folder-is-gone-cannot-be-handed-over`, corrected at 21:12 UTC).
6. A mistyped id reads as a hand-over made (an archive, a file, exit 0) where none was (X03 to X05; `OUTSIDE-use-export-advice-archives-a-mistyped-id`).
7. On the root that receives, at the head of ticket #2304's branch, a file read in under an id that another organization uses joins the two memories with no word (R05: 4 to 10; `OUTSIDE-use-the-file-names-no-workspace`). This is the one run in which another workspace was touched, and it is by the person's choice of an id that the file does not name.

### What touched a neighbour on one data root: nothing

- Rows. 34 records of the walk on the roots `a` and `b`: every row of every workspace other than the act's own was equal before and behind in 33 of 34; in the other, K01, the one neighbour that differs is `beta` by the 200 memories that it wrote itself (200 of 200 stored while 60 exports ran). 9 records of the harness walk on the roots `e` and `f`: equal in 9 of 9. 8 records at the head of ticket #2304's branch on root `d`: equal in 6, and in R05 and R06 as part 3 says.
- Files. 69 files written by 78 exports typed in the walk and the harness walk (7 single files, 60 of K01, 2 of the harness walk; 9 exports refused): 0 hold a made-up word of a workspace other than the one that the line resolved to (the 60 files of K01 were read for the words of `beta`, which was writing, and are byte-equal). The workspace `beta`, which holds the same sentence as `alpha` under the same name, is still served it behind alpha's delete.
- What the next session is given. The neighbour `$W/beta` of root `e`: the same 753 bytes at three probes around the archive, the export, the delete and the restore of `$W/alpha`. The neighbour `$W2/delta` of root `f`: the same 658 bytes around the put-back.
- Acts by kind, each with the neighbours equal: a first write under an id (the worlds, E05, F03 to F05, G04), 7 archives on a root that holds neighbours (H03, H05, H10, X04, X12, G02, G07), 4 restores (H09, E04, G06, G08), 2 deletes (E01, G05, each `done` at its first run), 1 erase (W00). The archive and the erase of X01 and X02 ran on root `c`, which holds one workspace.

### The documents' sentences against the runs

The bet expected at least two sentences of the section that a run contradicts. It found none: 0 of the 13 sentences below that a run reached were contradicted. Two cannot be followed with the documents in hand (the check of a guessed name, the put-back's author), and one was not reached (the file system without hard links).

| sentence (README, "Handing one workspace's memory to another data root", unless named) | run | what the run says |
|---|---|---|
| "archive the workspace and write it to a file" | H02 to H04 | holds: refused while open, written once archived |
| "give the archive and the export `--directory` with the project's root, which then names the project in the id's place" | H05, H06, X06, G02, G03 | holds; with another workspace's id beside the directory the line still says "this workspace's memories" (X06) |
| "This build writes the file; the command that reads one into another data root is not in it yet" | F01 | holds: usage, exit 2 |
| "Name a place on a file system that has hard links, which FAT and exFAT have not" | | not reached: no such file system on this host without a mount; `--to /dev/stdout` is refused with `file_not_written` (X08) |
| "The file holds each memory that it carries under its key with every revision, the retired ones and the earlier texts among them" | H04, G03 | holds: 18 revisions of 15 records, the retired one and three earlier texts; 4 revisions of 3 rules |
| "It holds no memory of another workspace" | every file | holds: 0 words of another workspace in 69 files |
| "and nothing that was typed and is no memory" | G03 | holds: 0 of 2 typed sentences that are no rule |
| "it names no person ... carries a digest of that name, by which someone who guesses the name can confirm it" | H04 | holds as to the file; cannot be followed: no document but the wire document's Section 7.2 says how a guess is confirmed |
| "The command leaves out, and counts in its line, each memory that a read hides, that is marked as stale ..., whose text was erased" | H04, G03, G07 | holds: `erased` 1, `stale` 1, `hidden` 2; disputed, merged, an earlier version's, the review's and a failed command's were not made |
| "Keep the file as you keep the data root" | every file | holds: mode 0600 |
| "An erase or a delete does not reach this file" | E01 | holds: 18 of 18 words in the file behind the delete |
| the put-back, under "Deleting one project's memory": "send each memory's text in a seeding `put` under a new `name`, with the `author` and the `own` that it had" | F03 to F05, G04 | cannot be followed from the file: it gives a digest for the author; followed with the names, the keys are new and a rule stands in no block |
| `docs/portable-contract.md`, Deployment: "A transfer is the host's change of who reaches the id, or a whole data root moved ... In both, keys and revisions are unchanged" | F03 to F05 | not contradicted (it says "both"); it does not know the README's third way, by which on this build no key is unchanged |
| the archive's paragraph: "While it is archived a seeding statement, also one sent again, is refused with `admission_policy`" | E03 | holds, also behind the delete that ended the hand-over, where the word names no archive |

### The bet's three expectations

One (the path stops at the file; at least three places where it stops, misleads or wastes a step): met, seven findings. Two (0 words of a neighbour in the file, every neighbour's rows equal): met on one data root, as above. Three (at least two sentences that a run contradicts): not met, 0 of 13.
