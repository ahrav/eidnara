OUTSIDE use: a data root that holds the same workspace id and names takes the file under no id, and where the first clash is not the first line it leaves a half that is served as complete (stopped at line 6, 4 of 13 stored)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h482 (use, usability), host x86_64 by `uname -m`, for the source's statement O2.6 ("transferred"). Build: a release build of the default branch at ef6c644f2207c1f47c990dabc331faa7bccb80ea by the README's Install block (`eidnara-host --version`: `sha256: dc1dfb517e6dd80a1dfdfe94220d0af7ef8ff4fc4042d8d52c89d1ad586f99a5`), data roots of the seat's own, memories by the README's seeding statement, the README and `docs/portable-contract.md` alone. Records: W1 = `walk.log`, W2 = `walk2.log`, RP = `replay-r1.log` under `~/research/outside/h482/out/`.

### The look-alike neighbour

The giving root's workspace `alpha` holds 13 memories under the names m01 to m10, p01 to p03 and w01 (14 records, 15 revisions in its file). Each receiving root holds, before anything arrives, another organization's own workspace of the same id `alpha`, written under the same names with other words. A seeded memory's key is a function of the workspace's id and the write's name and of no data root, so the two workspaces hold the same keys: `put a alpha m01` and `put b alpha m01` both printed `mem_0df6ea463a300fbe25c0745d4631d911` (`world-w1.log`).

How a person gets there: the contract's Deployment section gives each organization a data root of its own, so a hand-over between two organizations is one between two roots whose hosts may name their workspaces and their writes alike (`main`, `default`, the README's `ws-1` and `first`); and a workspace that was handed to a root once before, or copied there, is such a neighbour too. Whether a harness's own captured memories can clash so I did not run: their keys come from the session and the capture job (`crates/daemon/src/memory_capture.rs`), not from a name.

### What I typed and saw

| Receiving root | Its own `alpha` holds| Receiving root | Its own `alpha` holds | The section's import | What it printed (standard output empty, exit 1) | Record |
| --- | --- | --- | --- | --- |
| b | m01 to m08, p01 | under a free id, `alpha-from-a` | `import stopped at line 2: this data root already holds that memory's id, in another workspace or in a record that is hidden here; 0 lines are stored` | W1-R007 |
| c | m01 to m08, p01 | under `alpha`, the id that the memory has on the giving root | `import refused: the workspace holds a memory of the file with another text; nothing was written` | W1-R008 |
| e | m05, m08, p01 | under a free id, `alpha-from-a` | `import stopped at line 6: this data root already holds that memory's id, in another workspace or in a record that is hidden here; 4 lines are stored` | W2-R005 |
| e | | the same command again | the same line, `4 lines are stored` | W2-R007 |
| l (second pass) | m05, m08, p01 | under a free id, then again, then under `alpha` | `stopped at line 6 ... 4 lines are stored` twice, then `import refused: the workspace holds a memory of the file with another text; nothing was written` | RP-R032 to R036 |

Behind the stop at line 6, `workspace show --workspace alpha-from-a` printed `{"memories":4,"kept_for_one_person":0,"state":"open"}`, and a gateway bound to `alpha-from-a` answered a Find with 4 results and `[{"source":"memory","outcome":"complete","freshness":"current"}]` (on root l as on root e; `l-half-find.txt`): 4 of the workspace's 13 memories, served with the word `complete`, and nothing on that surface says that 9 are missing. The seat h466 found this half from the store's side (`OUTSIDE-explore-transfer-target-served-while-written`); this finding is what the person at the terminal has in hand then:

- The same command stops at the same line (W2-R007, RP-R034). No option skips a line.
- The half cannot be taken back to begin anew: behind `workspace delete-memory --workspace alpha-from-a` (`done`) the import stops at line 2 with 0 lines stored, under the same id and under a second free one (W2-R040 to R044), as the finding `OUTSIDE-use-a-hand-over-gets-one-try-under-a-data-root` gives it.
- The one way on that the section offers for a stop is written for another one: "Where the line says that the daemon refused a memory, restore the workspace in the old place, mark that memory as stale or erase it there, and archive the workspace and export it again to a new file, which leaves the memory out." Taken for this stop, it costs one memory of the giving root, erased for good, and six lines (restore, erase, archive, export, carry, import) for each clash, and the stop names one clash at a time: by the count of equal keys three rounds on root e and nine on root b, which I did not walk.

The README's own example makes two such roots. Its seeding statement, typed as printed (`"workspace":"ws-1"`, `"name":"first"`), printed `mem_0f636002085af83afb14462a82143fda` on root a and on root d. The file of root a's `ws-1` (2 records), read in on root d under a free id, stopped at line 2 with 0 lines stored (W1-R035). Read in under `ws-1` itself, where both roots hold the README's words, it answered `{"records":2,"revisions":2,"carried_for_one_person":0,"left_behind":0,"state":"done"}` with exit 0 and joined root a's second memory into root d's own `ws-1`, which then showed 2 memories (W1-R036, R037); the line counts 2 records and does not say that one of them stood there before.

### For O2.6

The neighbour was not touched: on roots b, c, e and l its `workspace show`, its rows and its gateway's Find and Reads were equal before and behind every line above (`looks-w1.log` L00 to L01, `c-alpha-before.txt` and `c-alpha-after.txt` equal, `looks-w2.log` M00b to M03). "Transferred" is not met: a workspace's memory cannot be handed to a data root on which another workspace of the same id wrote under one of the same names, under any id, and where the first clash lies behind the file's first record the receiving root is left with a part that reads as whole.

### What the documents say

The section has no sentence for this stop. The nearest, "where a memory that stood here ahead of the import is hidden since, as by a mark, it stops at that memory", is of a memory that the import itself stored earlier. The contract's Deployment section says "The operator names the workspace or the existing project that takes the memory under the receiving data root, and it can have another id"; the runs on roots b, e and d contradict it for a root that holds the same id and names. Neither document says that a key is made of the workspace's id and the name, which is what a person would need to foresee the clash.

### Where in the code it stands

`crates/portable-gateway/src/import.rs`, `send_on`: the read ahead of the first write (`page_of`, `compared`) sees the receiving workspace alone; an id held by another workspace of the data root is learned from the refusal of that line's commit (`HELD`), behind the lines that went before it. `crates/portable-gateway/src/seed.rs`, `commit_of`: the key from the workspace and the name.

### What I would change

1. Stop ahead of the first line. Ahead of its first write the import asks the daemon which of the file's ids are taken under the data root (one read; the answer needs no more than the first taken line's number), so that this stop always reads `0 lines are stored` and no half stands.
2. In the stop's words: that the same command will stop at the same line, and which case it is (see the one-try finding).
3. In the README's section: one sentence that a memory keeps its key, that a key is taken once under a data root, and that a data root on which the same workspace id wrote under the same name cannot take the file; and for the half, how to see it (`workspace show` against the export's `records` less its `retired`) and that Find reads `complete` over it.
