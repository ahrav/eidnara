OUTSIDE use: four switches, sixteen settings: what was set, what the status says is on, what ran, what a later session was given (the result table, part 1 of 2)

## What I need

Nothing. This is an outside seat's result table for the lead, part 1 of 2 (part 2: `OUTSIDE-use-table-2`, the switches turned while a session is open, what the documents let a person find, the spread, the limits and the decisions).

## What I have

Seat h331 (use, usability), the lead's bet "four switches, sixteen settings", host x86_64. A build of the default branch at `e35d9790bf180de42d7945097c2d78759d98acc8`, installed by the README's Install block (`sha256sum payload-manifest.json`: `9743879ebdce…`), Pi 1.12.0 and OpenCode 1.19.6 under a person's own home, `eidnara setup` answered at a terminal for both harnesses, behind a scripted model that answers as Amazon Bedrock and writes every request to a file. Each cell has a data root, a configuration home and a repository of its own, and its data root is removed when its daemon has answered `stopped`.

**The four as a person finds them in the README's table of keys**, written into `eidnara.jsonc` before the first start. c, capture: `memory.auto_capture` (0: `false`). s, what is selected into the context by itself: `memory.auto_inject.enabled` and `memory.auto_search.enabled` (0: both `false`). m, summaries: `history_summarizer.disable` (0: `true`, the model still named). e, history edits: `compaction.enabled` (0: `false`). In OpenCode, where m or e is 0, the README's step is taken too: `eidnara setup --harness opencode` once more, Enter at each question, so OpenCode's own compaction is on in those 12 cells.

**The scripted hour** (`bun hour16.ts <lane> <port> <pi|opencode> <combo> <cell>`; 25 to 33 typed turns): S1 states two rules as plain sentences (R1 "We always deploy from the branch named ostrava.", R2 on a prefix), has the agent store one memory with `eidnara_memory` and search twice with `eidnara_search`; S2, a later session, says good morning and asks "Which branch do we deploy from?" (the scripted agent searches where it has the tool); S3 states a rule (R4, a linter), runs a command that prints 400 lines (30,762 bytes in the request), marks that output as spent (`eidnara_reduce` with the tag that stands on it), then takes long turns of 40 KB until a summary stands in a request and one more (sixteen at most), and corrects R1 ("… the branch named plovdiv."); S4 asks again, has the agent revise its memory and search twice. `/eidnara-status` is read at the end of each session, `/eidnara-memory-mark list` in S1 and S4, `eidnara doctor` at the end; then the daemon is stopped and the stores are read.

**The status's words.** M1: "**Memory:** Capture is on: Eidnara takes in what you say in this session for memory." M0: "**Memory:** Automatic capture is off: it takes nothing from what you say in this session now." M1w: M1 and "99 messages wait to be read for memory, the oldest since … history_summarizer.disable is true: no history is folded, no memory is taken from new messages, and none is reviewed. … What you say still waits and is read once you take the key out; … To keep none of it, set memory.auto_capture to false." C1: no compaction line in Pi; in OpenCode "Daemon applied (session.status): Eidnara folds". Ce: "**Compaction:** disabled (compaction.enabled is false). Pi's own compaction, if it is on, owns the context window." [OpenCode: "disabled at plugin startup (compaction.enabled is false)" and "OpenCode's native compaction folds (compaction.enabled is false)"]. Cs: the same with "history_summarizer.disable is true" [OpenCode: "Eidnara does not fold (history_summarizer.disable is true: no memory is taken from new messages or reviewed either, and OpenCode's own compaction may be off as well)"]. No line of any status names the block or the search hint (`OUTSIDE-use-no-status-names-the-block-or-the-hint`).

**The columns.** Requests: what the scripted model was sent by the product itself in the hour (extraction, summarizer), and by the harness for a compaction of its own. Queue: rows of `memory_capture_jobs` at the hour's end. Listed: memories in `/eidnara-memory-mark list` of S4, and those of them that are the person's rules (`block:` lines). Block given: the `<project-memory>` block in the first request of S2 and of S4, in bytes, with the hour's marked words in it. Asked: results of the agent's search for R1 in S2 and in S4, with the marked word found. The last column: whether the tool was offered in S3, and how long the marked output stood in the requests. Figures are the first run's; the second run's are alike but for one extraction request (`pi-1011`: 26 and 25).

**Pi 1.12.0.**

| c s m e | status: memory, compaction | extraction, summarizer requests | the harness's own compaction | capture's queue | listed; the user's rules | block given S2 first, bytes: words | block given S4 first | asked in S2, S4: results | `eidnara_reduce` offered; the marked output stands until |
|---|---|---|---|---|---|---|---|---|---|
| 1 1 1 1 | M1; C1 | 25, 4 | 0 | 67 stored | 4; 3 | 586: ostrava, zq17 | 693: plovdiv, zq17, quillcheck | 1: ostrava; 1: plovdiv | yes; long turn 6, the first summary at 7 |
| 1 1 1 0 | M1; Ce | 33, 0 | 0 | 99 stored | 4; 3 | 586: ostrava, zq17 | 693: plovdiv, zq17, quillcheck | 1: ostrava; 1: plovdiv | no; 16 of 16 |
| 1 1 0 1 | M1w, 99 wait; Cs | 0, 0 | 0 | 99 waiting, 661,403 bytes | 1; 0 | 0 | 0 | 0; 0 | no; 16 of 16 |
| 1 1 0 0 | M1w, 99 wait; Cs | 0, 0 | 0 | 99 waiting, 661,403 bytes | 1; 0 | 0 | 0 | 0; 0 | no; 16 of 16 |
| 1 0 1 1 | M1; C1 | 26, 4 | 0 | 67 stored | 4; 3 | 0 | 0 | 1: ostrava; 1: plovdiv | yes; long turn 6, the first summary at 7 |
| 1 0 1 0 | M1; Ce | 33, 0 | 0 | 99 stored | 4; 3 | 0 | 0 | 1: ostrava; 1: plovdiv | no; 16 of 16 |
| 1 0 0 1 | M1w, 99 wait; Cs | 0, 0 | 0 | 99 waiting, 661,403 bytes | 1; 0 | 0 | 0 | 0; 0 | no; 16 of 16 |
| 1 0 0 0 | M1w, 99 wait; Cs | 0, 0 | 0 | 99 waiting, 661,403 bytes | 1; 0 | 0 | 0 | 0; 0 | no; 16 of 16 |
| 0 1 1 1 | M0; C1 | 0, 4 | 0 | 0 | 1; 0 | 0 | 0 | 0; 0 | yes; long turn 6, the first summary at 7 |
| 0 1 1 0 | M0; Ce | 0, 0 | 0 | 0 | 1; 0 | 0 | 0 | 0; 0 | no; 16 of 16 |
| 0 1 0 1 | M0; Cs | 0, 0 | 0 | 0 | 1; 0 | 0 | 0 | 0; 0 | no; 16 of 16 |
| 0 1 0 0 | M0; Cs | 0, 0 | 0 | 0 | 1; 0 | 0 | 0 | 0; 0 | no; 16 of 16 |
| 0 0 1 1 | M0; C1 | 0, 4 | 0 | 0 | 1; 0 | 0 | 0 | 0; 0 | yes; long turn 6, the first summary at 7 |
| 0 0 1 0 | M0; Ce | 0, 0 | 0 | 0 | 1; 0 | 0 | 0 | 0; 0 | no; 16 of 16 |
| 0 0 0 1 | M0; Cs | 0, 0 | 0 | 0 | 1; 0 | 0 | 0 | 0; 0 | no; 16 of 16 |
| 0 0 0 0 | M0; Cs | 0, 0 | 0 | 0 | 1; 0 | 0 | 0 | 0; 0 | no; 16 of 16 |

**OpenCode 1.19.6.**

| c s m e | status: memory, compaction | extraction, summarizer requests | the harness's own compaction | capture's queue | listed; the user's rules | block given S2 first, bytes: words | block given S4 first | asked in S2, S4: results | `eidnara_reduce` offered; the marked output stands until |
|---|---|---|---|---|---|---|---|---|---|
| 1 1 1 1 | M1; C1 | 29, 3 | 0 | 71 stored | 4; 3 | 586: ostrava, zq17 | 693: plovdiv, zq17, quillcheck | 1: ostrava; 1: plovdiv | yes; long turn 7, the first summary at 8 |
| 1 1 1 0 | M1; Ce | 37, 0 | 1 | 100 stored | 4; 3 | 586: ostrava, zq17 | 693: plovdiv, zq17, quillcheck | 1: ostrava; 1: plovdiv | no; 15 of 16 |
| 1 1 0 1 | M1w, 100 wait; Cs | 0, 0 | 1 | 100 waiting, 661,485 bytes | 1; 0 | 0 | 0 | 0; 0 | no; 15 of 16 |
| 1 1 0 0 | M1w, 100 wait; Cs | 0, 0 | 1 | 100 waiting, 661,485 bytes | 1; 0 | 0 | 0 | 0; 0 | no; 15 of 16 |
| 1 0 1 1 | M1; C1 | 29, 3 | 0 | 71 stored | 4; 3 | 0 | 0 | 1: ostrava; 1: plovdiv | yes; long turn 7, the first summary at 8 |
| 1 0 1 0 | M1; Ce | 36, 0 | 1 | 100 stored | 4; 3 | 0 | 0 | 1: ostrava; 1: plovdiv | no; 15 of 16 |
| 1 0 0 1 | M1w, 100 wait; Cs | 0, 0 | 1 | 100 waiting, 661,485 bytes | 1; 0 | 0 | 0 | 0; 0 | no; 15 of 16 |
| 1 0 0 0 | M1w, 100 wait; Cs | 0, 0 | 1 | 100 waiting, 661,485 bytes | 1; 0 | 0 | 0 | 0; 0 | no; 15 of 16 |
| 0 1 1 1 | M0; C1 | 0, 3 | 0 | 0 | 1; 0 | 0 | 0 | 0; 0 | yes; long turn 7, the first summary at 8 |
| 0 1 1 0 | M0; Ce | 0, 0 | 1 | 0 | 1; 0 | 0 | 0 | 0; 0 | no; 15 of 16 |
| 0 1 0 1 | M0; Cs | 0, 0 | 1 | 0 | 1; 0 | 0 | 0 | 0; 0 | no; 15 of 16 |
| 0 1 0 0 | M0; Cs | 0, 0 | 1 | 0 | 1; 0 | 0 | 0 | 0; 0 | no; 15 of 16 |
| 0 0 1 1 | M0; C1 | 0, 3 | 0 | 0 | 1; 0 | 0 | 0 | 0; 0 | yes; long turn 7, the first summary at 8 |
| 0 0 1 0 | M0; Ce | 0, 0 | 1 | 0 | 1; 0 | 0 | 0 | 0; 0 | no; 15 of 16 |
| 0 0 0 1 | M0; Cs | 0, 0 | 1 | 0 | 1; 0 | 0 | 0 | 0; 0 | no; 15 of 16 |
| 0 0 0 0 | M0; Cs | 0, 0 | 1 | 0 | 1; 0 | 0 | 0 | 0; 0 | no; 15 of 16 |

**In all 32 cells**, with every switch as set: `eidnara_memory` answered `"outcome":"applied"` to the create and to the revise (`"served":"search_only"`), and `eidnara_search` found that memory ("Found 1 result for \"staging host\"", with tamarisk in S1 and wolfsbane behind the revise in S4). The retrieval tool and the explicit memory tool did the same in every combination; what differs is what they can find of what the person typed.

**What the table says to the lead's three questions.**

1. *A feature that was set off and still ran, called a model or stored text.* None called a model: 0 extraction requests in the 12 cells a harness where capture or the summarizer's key is off, 0 summarizer requests in the 12 where the key or the edits are off, and no request of any other kind of the product's in any cell. None put a block into a request: 0 bytes in the 8 cells with the block off. What is stored with a feature off is stored by one that is on, and the README says it of each: with capture on and the summarizer's key off (4 cells) 99 rows wait in the queue, 33 of them the person's messages (1,791 bytes) and 66 the agent's answers (659,612 bytes) [OpenCode 100: 33 and 1,822, 67 and 659,663], and the status counts them (M1w); with capture off and Eidnara's fold on (0111, 0011) the session's stored history holds the typed rule once and the tool's 400 lines 408 times in `store.db`; with capture off and no fold no file under Pi's data root holds a typed word.

2. *A feature that was set on and did nothing without another, and whether a message said so.*
   - Capture on, the summarizer's key off (1101, 1100, 1001, 1000): 0 extraction requests, 0 rules. Said: the status (M1w), in Pi a notice at the first start and a footer line "history_summarizer.disable is true: no memory is taken from new messages", in OpenCode the status and setup's warning.
   - The block on, nothing captured (0111, 0110, 0101, 0100, and 1101, 1100): 0 bytes of block in every request. Not said by any surface (`OUTSIDE-use-no-status-names-the-block-or-the-hint`).
   - Summaries on, edits off (1110, 1010, 0110, 0010): 0 summarizer requests; in 0110 and 0010 the named model is asked nothing in the hour. Said: Ce names the key.
   - Edits on, summaries off (1101, 1001, 0101, 0001): no fold and no `eidnara_reduce` in the agent's tools ("NO SUCH TOOL" in the scripted agent's words). Said: Cs names the key. These four rows are alike, column by column, with the four where both are off: of the four states of m and e, three differ.
   - The search hint on (8 cells): 0 hints in 2,608 conversation requests of the two runs. Not said.
   - The mark (the 4 cells where the tool is offered): answered "Queued: drop §5§. User text is not eligible for a drop."; the marked 30,762 bytes stood in the request of each of the next six [seven] long turns and left with the first summary, which took the unmarked turns beside it too; no message of any request holds a `[dropped §N§]` line (OpenCode's system text names the form once, in Eidnara's guidance). In a probe (`out/*-pmark-1111-1111.json`, twice) OpenCode's status says "Pending: 1 drop, 10 tags" behind the mark, and Pi's status has no line for it ("Reclaimable / eligible: 0.0% · 0 / 18 tok" before and behind).

3. *A setting the documents do not let a person find*: part 2.

**What a person gets of a typed rule, by combination.** Given to a later session unasked: 2 of 16 (1111, 1110). Found when the agent searches: those and 1011, 1010. Neither: 12 of 16; in 8 of them the status says that capture is off, in 4 that 99 messages wait, and the search's own answer ("No results found for \"Which branch do we deploy from?\" in the memories of …") says neither. The correction of R1 reached S4 wherever R1 had: the block and the search hold plovdiv and no ostrava.

**Records.** The branch `eid-outside/eid-1/outside-h331-usability`, directory `outside/h331/`: the rig (`rig/`, after seats h229, h252 and h279), the fingerprints of both runs (`out/fingerprints-r1.json`, `-r2.json`), the tables as generated (`out/table1-r1.md`, `-r2.md`), the doctor's texts (`out/doctor/`), and the 64 hours' records in `out/records.tar.gz`.
