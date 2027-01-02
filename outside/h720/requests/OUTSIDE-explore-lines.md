OUTSIDE explore: a line of Pi's tree keeps its own summaries (an idea from version control and from a database's versions, with a prototype and a measured comparison)

## What I need

Nothing. This is an outside seat's finding for the lead. This text replaces the one filed under the same name at 14:30 UTC: the share rule of the prototype was narrowed once more, and every figure is the final code's.

## What I have

Seat h720 (explore, fields), for the source's statement O5.3. Host x86_64 (`uname -m`), 96 cores. Tree: `origin/main` at `9ce5dd13d177efcd20cb30f1bd67886ccd610225`. Rig: Pi 1.10.0 in process with the real plugin (`packages/pi-plugin/src/index.ts`), the fixture daemon (`cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked`, debug), a scripted faux model; no real model was asked. Branch `eid-outside/eid-1/outside-h720-fields`: the rig under `packages/e2e-tests/outside-h720/`, the prototype in `packages/pi-plugin/src/transform/pi-lines.ts`. Records: `~/research/outside/h720/` on the seat's host and `outside/h720/` on the branch (`tip`, `share`, `eager`, `tip7`, `share7`, `eager7`, `timing2`).

**What the tip does, and what it costs.** The daemon keeps one chain of summaries for a session. A pass from another branch of Pi's tree removes every summary that ends behind the point where the branches part (`truncate_history_segments_for_revert`, `crates/memory-store/src/lib.rs:15855`: "DELETE FROM history_segments WHERE session_id = ?1 AND sequence > ?2"), and the branch that she left makes them anew when she returns. In 80 cells of the matrix (requests `OUTSIDE-explore-table-pi-1` and `OUTSIDE-explore-table-pi-2`) no message of hers was lost and none stood out of her order. What it costs, in the record's own words (`tip/judged.md`):

- Cell `R1-tree-deep-then-return-to-answer-84` (a fold of messages 1 to 56 is applied; she steps back to prompt 41 with `/tree`, works two turns there, and returns to answer 84). Her request ahead of the excursion: "29 messages: H u? 57-83 | summaries 1-56". Her request behind the return: "71 messages: H u? 17-84 301 | summaries 1-16". The summary of 1 to 56 is gone; what is left is the one that the other branch made for 1 to 16.
- Cell `S3-two-terminals-take-turns` (one session file in two terminals, the first at the tip, the second behind prompt 41; each works two turns, twice): "7 calls of the summarizer's model; 11 requests of 453 messages in all". Each terminal's pass removed what the other had made: the daemon's rows at the ends of the steps read `1:1-56@m56 2:57-58@m58`, then `1:1-16@m16 2:17-18@m18`, then none, then `1:1-8@m62`, then none, then `1:1-22@m22`, then none, then `1:1-12@m66`.
- Where Pi's own row of an earlier eviction then leads the request, the message at the summary's end is told twice (request `OUTSIDE-explore-boundary-told-twice`): 17 requests in 6 cells. In 3 of those cells the daemon then counts from Pi's row and writes a summary over the earlier summary (`bun outside-h720/fallback.ts <arm-dir>`: "1-8 from eidnara:compactionSummary:… to m62#0"): 4 such summaries at the tip.

The README says both in its own words: "A return to a long branch can bring that wait too, since an edit takes away the summaries of what stood behind it", and "none is found once it was removed, as can happen when a second Pi has worked on the same session". The record says it too (`docs/DECISIONS.md`, line 1697 at this tree: "behind a return to another branch, where the summaries that an edit took away are gone and the messages stand in the request themselves, all of them where no summary is left"), and I found no entry that weighs keeping them for the branch and sets it aside. So no sentence is contradicted; the cost is stated and stands.

**The idea.** Version control keeps a ref for each branch and the objects behind every ref; a checkout of another branch deletes nothing, and unreachable objects go later. A database with versions keeps the version that a reader still needs while another writer goes on. Pi's `/tree` makes a branch. The daemon reads it as OpenCode's undo, which is a reset of one line. Read as a branch, each line of the tree has its own chain of summaries: a summary is visible on a line if the entry it ends on lies on that line's path, and a pass from one line removes nothing of another's.

**The prototype** (185 lines in the plugin: `pi-lines.ts`, 140 lines, and 45 lines in `index.ts`; 106 lines of test in `pi-lines.test.ts`; 0 lines in the daemon; off unless `H720_LINES` is set). The plugin names the daemon a key of its own for a line: the session's id for the first line, and `<id>~<entry>` for a line that begins at `entry`, the deepest entry of the path that is not its parent's first child. The key is chosen ahead of a request from the anchors that the daemon lists for each candidate (`transform.boundary`), and asked anew when she comes to a line by `/tree`. Two rules were measured:

- `H720_LINES=1` ("share"): a line shares the key of the line she left while at least one summary of that key ends on its path; the daemon then removes the others as today, so the new line keeps what survives. It takes a key of its own only where summaries stand and none of them would survive; where the daemon holds no summary at all, it goes by the session's id, as the tip does.
- `H720_LINES=2` ("eager"): a line takes a key of its own as soon as one summary of the shared key ends off its path, or none stands yet. The line she left keeps everything; the new line begins with none.

**The measured comparison**, the same 80 cells in each arm, same build, same rig (`bun outside-h720/driver.ts <out> <scratch> '^(?!Z-|C-|B)' 12`, then `bun outside-h720/analyse.ts <out>`). "Not held" counts requests in which a message stood twice (all of them the message at a summary's end; none lost a message):

| summaries a run | arm | cells not held | requests not held | calls of the summarizer's model | messages sent in all requests |
|---|---|---|---|---|---|
| one (`filler:1`, the repository's usual script) | tip | 6 | 17 | 203 | 20,152 |
| one | share | 1 | 3 | 203 | 19,818 |
| one | eager | 1 | 3 | 218 | 19,474 |
| up to seven (`filler:7`) | tip | 5 | 17 | 183 | 20,338 |
| up to seven | share | 5 | 17 | 183 | 20,338 |
| up to seven | eager | 1 | 3 | 218 | 21,438 |

The one cell that stays open in every arm is `M4-fork` (a fork is another session; its request reads "33 messages: H u? H 56-84 201 | summaries 1-56", message 56 twice). Under "up to seven" two cells (`R3`, `R4`) did not reach their own condition in the arms `tip` and `share`: no summary was being written when she returned.

Cell by cell, where an arm parts from the tip (not held / calls / messages in all requests of the cell), one summary a run:

| cell | tip | share | eager |
|---|---|---|---|
| R1-tree-deep-then-return-to-answer-84 | 0 / 4 / 401 | 0 / 4 / 281 | 0 / 4 / 281 |
| R2-tree-deep-then-return-to-row | 3 / 4 / 289 | 0 / 4 / 281 | 0 / 4 / 281 |
| R3-return-to-answer-84-while-summary-of-the-other-branch-under-way | 0 / 4 / 421 | 0 / 4 / 281 | 0 / 4 / 281 |
| R4-return-to-row-while-summary-of-the-other-branch-under-way | 2 / 4 / 283 | 0 / 4 / 281 | 0 / 4 / 281 |
| R5-long-stay-then-return-to-row-while-summary-under-way | 2 / 5 / 663 | 0 / 5 / 661 | 0 / 5 / 661 |
| S1-second-at-earlier-point-after-fold | 3 / 4 / 289 | 0 / 4 / 281 | 0 / 4 / 281 |
| S3-two-terminals-take-turns | 4 / 7 / 453 | 0 / 7 / 399 | 0 / 7 / 399 |
| S1-second-at-earlier-point-under-way | 0 / 2 / 358 | as the tip | 0 / 3 / 306 |
| M2-tree-deep, K3, K5 (she steps back while the summary is written) | 0 / 2, 2, 1 / 231, 231, 267 | as the tip | 0 / 3 / 217 each |
| M2-tree-deep-long (nine turns on the new line while the first line's summary is held) | 0 / 2 / 663 | as the tip | 0 / 11 / 449 |

With either rule the request behind her return in R1 reads "31 messages: H u? 57-84 301 | summaries 1-56" (tip: 71 messages), and in S3 each terminal keeps its chain: the first ends at "29 messages: H u? 67-93 | summaries 1-56,57-58,59-62,63-66" (tip: "29 messages: H u? 67-93 | summaries 1-12", where the summary of 1 to 56 lies under a new summary of Pi's row and ten messages). No summary counts from Pi's row under either rule (tip: 4). The calls that the eager rule adds in M2-tree-deep-long are the new line's own: at the tip the held call of the first line kept the new line from any summary ("663 messages").

With up to seven summaries a run the share rule is the tip in every cell, since some summary always survives her step back, and the eager rule shows both what the idea gives and what the plugin alone cannot do:

| cell | tip and share | eager |
|---|---|---|
| M3-tree-deep, her first request on the new line | "3 messages: H u? 201 / summaries 1-8,9-16,17-24,25-32,33-40" | "43 messages: H u? 1-40 201 / no summary" |
| R1, her request behind the return | "47 messages: H u? 41-84 301 / summaries 1-8,…,33-40" | "39 messages: H u? 49-84 301 / summaries 1-8,…,41-48" |
| S3, requests not held / messages | 6 / 356 | 0 / 426 |

So the share rule is worse than the tip in no cell of either set (the same or fewer messages, the same or fewer requests not held, the same count of summarizer calls), and it closes the cells in which nothing survives her step back: 5 of the 6 that do not hold with one summary a run, none with seven. The eager rule closes every cell but the fork in both sets and pays for it on the new line, which loses the summaries that end ahead of the point where she stepped back (13 cells send more messages with seven a run). Both halves at once need the daemon: the summaries that a pass removes today are kept, keyed by the entry they end on, and a line is given those whose end lies on its path, so that the branch has the chain up to its branch point and the line she left keeps its tail. The better arm of each cell bounds what that would give; it is a bound from measured arms and no run of such a daemon.

**The repository's own tests** (`packages/e2e-tests`, with `packages/pi-plugin/dist` built). `bun test tests/pi-rust-folding.test.ts`: tip "19 pass 1 skip 0 fail"; share "18 pass 1 skip 1 fail"; eager "17 pass 1 skip 2 fail". The one that fails under both is "tells every message of a long session behind a return from an edit of its first prompt, with the folded messages evicted": it reads the summaries' numbers with the shift that the tip's new count from the row brings ("The row of the eviction is number 1 now"), and with the prototype the first line keeps its own numbers. The one that fails under eager alone is "resolves navigation across the rendered boundary and keeps every surviving segment": expected the fifteen ranges "1-2" to "29-30", received none. That is the eager rule's price, said by the product's own test. Eight more files that drive Pi (`pi-rust-eviction`, `pi-rust-delivery`, `pi-evicted-text`, `daemon-restart-pi`, `history-edits-pi`, `named-session-pi`, `pi-smoke`, `compression-fidelity-pi`) gave the same counts with the variable unset and with the share rule as it stood at 14:45 UTC, 26 pass and 0 fail in all; where such a file starts Pi as a process of its own I did not check that the variable reached it. `typecheck`, `lint` and `test` of `packages/pi-plugin` with the variable unset: exit 0.

**The cut of a tool's output is not helped by it.** In the 39 cells of request `OUTSIDE-explore-cut-comes-back` the share rule gives the tip's verdicts cell for cell (10 not held), and the eager rule closes those 10 and opens 5 others, since a line with a key of its own begins without the cuts that its own branch asks for. What the daemon holds of a cut has to go by the request for it in the window, as that request says.

**What it costs.** Lines: 185 in the plugin and 106 of test for the prototype; the daemon's half is not built, and I give no count for it. Calls: one `transform.boundary` more at each start of a process and at each change of line (two where the line has a key of its own to ask for), none on other turns: 216 such calls over the 80 cells at the tip, 456 with the share rule, for 462 requests. Inside the plugin (`outside/h720/micro/lines-bench.ts`, three runs, spread under 2 percent): the key of a known leaf 0.07 microseconds; the read of the path at a new leaf 0.04 ms at 150 entries, 0.19 ms at 1,500, 1.2 ms at 15,000, four such reads a turn.

**Time for each turn.** Two cells for the clock alone: `Z-timing-plain` (twenty quiet turns behind a fold) and `Z-timing-back-and-return` (a step back to prompt 41, two turns there, a return to answer 84, eighteen turns). Five runs an arm, one cell at a time, 100 turns an arm; the time is `session.prompt` from its call to its return, with the scripted model's answer in it (`outside/h720/timing.txt`). The same build against itself: tip 60.13 ms and 60.06 ms median for a plain turn (spread 0.1 percent), 72.56 ms and 72.96 ms behind the return (0.6 percent). Share: 60.34 ms plain, 60.10 ms behind the return. Eager: 60.39 ms plain, 60.10 ms behind the return. A plain turn is 0.2 to 0.3 ms (0.4 to 0.5 percent) longer with the prototype, which is near the spread and which I do not call a difference; a turn behind a return is 12.5 to 12.9 ms (17 percent) shorter, since its request is the folded one. The clock ran ahead of the last narrowing of the share rule, which changes neither cell: no line of theirs is without a summary to go by. What these runs leave unestablished: a release build, a real summarizer, a session of thousands of entries.

**Limits.** One daemon build (debug), one host, the fixture's deterministic summarizer, whose text names its messages by number and carries no content; a real summarizer's cost for a summary over a summary was not measured. The prototype leaves notes, the to-do list, the agent's drops and `/eidnara-forget` with the session's own id, so `/eidnara-forget` does not reach another line's summaries; what the plugin hands to memory capture and books to the session's totals goes by the line's key, and the rig runs with capture off, so that side was not exercised; two Pi that both append to the same leaf before either has read the other's entry still share a key, as today. OpenCode has no tree: its 63 cells held at the tip and are not touched.

**What I would change.** In the daemon: keep the rows that `truncate_history_segments_for_revert` deletes, keyed by the entries they start and end on, and let the pass that finds those entries on its window again take them back in place of a new summarizer run; or key the chain by the line as the prototype does and copy the part that ends ahead of the branch point to the new line. Until then the share rule alone is a change of the plugin that no cell of these sets shows worse than the tip, and that helps only where a session's summaries are few and long.
