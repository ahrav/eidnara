OUTSIDE explore: result table, part 1 of 2: the census of bounds by what each is counted under

## What I need

Nothing. This is an outside seat's result table for the lead, filed ahead of the result note. Part 2 holds the runs, the documents, the limits and what remains as ideas.

## What I have

Seat h413 (explore, system; statement O2.3), host x86_64, default branch at `408858314f`, branch `eid-outside/eid-1/outside-h413-system`. The whole table with file and line stands on the branch as `outside/h413-bounds/census.tsv` (30 rows, nine fields); this is its short form. "Run" names a test of the branch that printed the answer on this host; "tree" a test of the default branch; "read" the source alone.

**Group A: a session id stands in the bound's key or in its entries.**

| | bound | counted under | at the bound, and the words | documented | evidence |
| --- | --- | --- | --- | --- | --- |
| A1 | page collector: 1 series a session | the bare session id, any route bound under it; staged with no lineage question | a route of another root or person parks a first page; the owner's unpaged pass is refused 600 s behind each foreign page (`authority_transform_page_in_progress`), its series ended (`authority_transform_page_attempt_mismatch`) | the rule for routes of the session (`host-wire-protocol.md:4265`, `4305`); no word for a route that section 7.2 refuses | run, in process and over the wire (602 s on a process's clock); prototype `039e72244e` |
| A2 | seed collector: 1 pending seed a session | the bare session id; the lineage rule is asked ahead of the decode (`lib.rs:12814`) | a foreign batch is refused (`session_unresolved`), the owner's seed stands | no | run |
| A3 | session lane: 1 pass at work, 1 waiting | the bare session id; joined behind the lineage question (`lib.rs:11234`, `11250`) | a third pass is declined (`session_busy`); a refused route never joins | `host-wire-protocol.md:4204` | read; run for the refusal ahead of the lane |
| A4 | record of deleted sessions: 4 projects an id, no person | the bare session id; the project without the principal | a typed rule of a session made anew is stored in no row and answered `{"state":"accepted","jobs":[]}`: for another person at the same project behind 1 delete, for every project behind deletes in 5 | for projects (`host-wire-protocol.md:1332`) and for the same person's open Pi (`README.md:1623`); not for another principal | run, with the control of 4 projects |
| A5 | record of deleted sessions: 4,096 ids | the data root, oldest first | the oldest deleted id is let go, and a late request of it is taken again | `README.md:1624` | read |
| A6 | capture's session rule | session id with project and principal | a capture of the id under another project or principal is refused (`project_mismatch`) | `host-wire-protocol.md:1335` | read; h361 ran it |
| A7 | ready snapshots: 64 MiB, least recently used | the data root; an entry a session id | an evicted session is refused its wrapup until its next pass ("wrapup unavailable until a full session transform has been observed") | no | read |
| A8 | wrapups at once: 8 | the data root | a ninth is refused ("too many concurrent wrapups") | no | read; tree |
| A9 | boundary token cache: 16 MiB | the data root; entries by session id | eviction, a recount | no | read |
| A10 | previous outputs: 512 MiB; native ones 64 MiB an entry inside 256 MiB | the data root; one a session id | eviction, a larger next answer | no | read |
| A11 | capture memo: 256 sessions | project without the principal, and session id | an evicted digest is offered again, the store answers a replay | no | read |
| A12 | memos of failed commands and of named files: 256 sessions each | the bare session id | the least recently used session's memo goes | no | read; what a second holder inherits was not followed |

**Group B: counted once for the data root, with no name in it.**

| | bound | at the bound, and the words | documented | evidence |
| --- | --- | --- | --- | --- |
| B1 | 64 page series at once | the first page of each further session is refused under the byte bound's words (`authority_transform_page_buffer_overflow: transform page staging exceeded the handler-wide byte cap`); a series stands 600 s | no | run: 64 pages of 26,166 bytes in all |
| B2 | 128 MiB of staged pages; one series may take all | a page that does not fit is refused, same words | no | run: 261 pages of 512,401 bytes |
| B3 | 64 MiB of completed page answers, oldest first | a retry behind an evicted answer starts anew | no | read |
| B4 | 32 MiB of staged seeds | a batch is refused (`state_sync_seed_buffer_overflow`) and the session's pending seed released | no | read |
| B5 | 16 passes at once: 4 at work, 12 waiting | the seventeenth is refused (`queue_full: transform admission capacity is exhausted`) | `host-wire-protocol.md:4204`, no number | run, places taken by their permits |
| B6 | capture queue: 1,024 a reader inside 8,192 | eight full readers refuse a ninth and every other project (`{"accepted":[],"state":"queue_full"}`, one word for both bounds); the refused reader's status reads `pending: 0` | `host-wire-protocol.md:1339`, with who fills it for whom | run: 8,192 rows |
| B7 | capture hold: 64 fragments and 1 MiB a route inside 32 MiB | a pass shows nothing and what is offered waits | no | read |
| B8 | 16 capture workers | a further batch waits | no | read |
| B9 | 256 sessions counted as asking | a further session's source can be counted as unasked | no | read |
| B10 | reviewer jobs: 64 a project inside 256; selections 1 inside 32; metadata 64 MiB inside 256 MiB | four full projects refuse a fifth, with a sentence for each bound ("the project already has 64 pending jobs", "the host already has 256 pending jobs") | `memory-reviewer-operations.md:216`, with who fills it for whom | read |
| B11 | reviewer holds: 64 a project inside 256; 64 MiB inside 256 MiB | a further hold is refused, a sentence for each bound | `memory-reviewer-operations.md:163` | read |
| B12 | 4 artifact uploads in flight, across every route; an idle one stands 600 s | a fifth route's begin is refused (`unavailable`, `queue_full`) | no | tree (`tests/kernel_routes.rs:4243`), routes of one session |
| B13 | sixteen connections | a seventeenth client is told `{"type":"full"}` | `README.md:419` | read |
| B14 | 1,024 live routes | a route's open is refused | no | read |
| B15 | 1,024 requests admitted and not settled; 256 handler tasks; 32 handshakes | `queue_full` ahead of admission | `host-wire-protocol.md:456` | read |
| B16 | embedding queries: 1 at work, 4 waiting | a sixth at once is refused (`queue_full`, `retry_after_ms: 50`) | `host-wire-protocol.md:435` | read |
| B17 | reader of named files and changed documents: 1 at work, 4 waiting | a pass that finds the queue full asks nothing; its lists are left out | no | read |
| B18 | the daemon's own declaration of what it retains: 37 terms in one sum (`lib.rs:2929` to `2967`) | bytes for each class, and no key | in the source | read; 13 terms stand behind rows above, 24 were not read |

**What the table shows.**

1. Of the 30 bounds, 12 carry a session id. In 7 the id, alone or with a project, is what the bound is counted under (A1 to A4, A6, A11, A12); the other 5 are counts and budgets of the data root whose entries are filed by session id (A5, A7 to A10). For A2 and A3 the lineage rule stands ahead, and the second tenant is refused with nothing changed; A6 refuses by design and is documented. Two take something from a tenant who used nothing, by the name alone: A1 and A4. A11 costs a replay; A12 was not followed.
2. 18 have no name in them. 12 refuse with words (B1, B2, B4, B5, B6, B10 to B16), 4 delay or leave something out with no word (B3, B7, B8, B17), 1 miscounts a notice (B9), and B18 is the tree's own table of them. A seat's run stands behind 4 (B1, B2, B5, B6) and a test of the tree behind 1 (B12).
3. The share inside a total, which my bet expected two or three times, stands eight times for a tenant, each written by hand with names of its own: capture (1,024 in 8,192), the capture hold (1 MiB a route in 32 MiB), reviewer jobs (64 in 256), frozen selections (1 in 32), reviewer metadata (64 MiB in 256 MiB), reviewer holds (64 in 256), held bytes (64 MiB in 256 MiB), native outputs (64 MiB an entry in 256 MiB). There the total is 4, 8 or 32 shares, so as many full tenants refuse the next one. Five totals have a share for a session or a route alone, which one tenant multiplies by opening more of them: page series (1 a session id in 64), staged pages (none in 128 MiB), staged seeds (1 seed a session id in 32 MiB), passes at once (2 a session id in 16), uploads (1 a route in 4).
4. Two bounds say which of their two levels refused (the reviewer's jobs and holds); capture says `queue_full` for both, and the page collector says the byte bound's words for its count.
5. Each count that tenants share is also a meter: a tenant reads how much the others hold by where its own refusal begins. With a share it reads only the top of the range (capture: whether the others hold more than 7,168); with a share for a session alone it reads the whole count (page series: 0 to 64). No run of mine measured this; it follows from the answers above.
