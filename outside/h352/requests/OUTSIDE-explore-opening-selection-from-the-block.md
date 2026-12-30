OUTSIDE explore: a second prototype hands the daemon's own block to the handshake: the same 82 lines as Pi's block, open work under its own line, the user's switch on the block obeyed, at 180 ms against 123

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h352 (explore, system), for the source's statement O5.2; the third point of `OUTSIDE-explore-opening-selection` (one owner for the selection) built and measured, with one correction of what I wrote there. Host x86_64, default branch at `e5bbd3833`. The second prototype is the commit behind the first on `eid-outside/eid-1/outside-h352-system` (named in the result note); it opens no pull request. Its daemon ran on the same data root as the tip's had, started by hand with its own payload, as the README gives for a later build.

**What it is.** The daemon already fits the block of a new session of a project outside a session's pass, for `kernel.read`'s `block_room` (`canonical_memory::without_room`), and answers there the memories that find no room. The prototype lets the same read answer the lines that do find room: `canonical_memory::with_room` beside `without_room`, both over one new function `block_of_a_new_session`, and a member `block_lines` of `kernel.read` that stands with the first plain page of `auto_inject` at the tip and answers each line's object id, section, mark and text and no row. That member is in no document: it is a change of the wire's shape made for a measurement, and a change that lands would carry it through `docs/host-wire-protocol.md` and its peers. The gateway asks for it where `EIDNARA_TOOLS_OPENING_FROM=block` is set, takes the lines that stand for a memory, gives each its key and revision by a chain lookup (at most 64 ids a lookup), and puts work that the user left open behind every rule under a line of its own.

**What the runs show** (the store of about 1,000 rules of the first project, and a second project of two rules and one sentence of open work; `rig/parity.ts`, `rig/plain.sh` with `FROM=block`).

| # | question | run | what I saw |
|---|---|---|---|
| 1 | Is the selection the one Pi's session is given? | the ids and texts of the handshake at bound 100,000 against the block of a new Pi session taken just ahead of the daemon's swap (`out/pi-block-final.txt`, `out/instructions-b-100000.txt`) | 82 lines in each, 82 ids in both, 0 in one alone, the same text under each id. The order differs: Pi's block prints its lines by id, the handshake keeps the order in which the block takes them |
| 2 | Does a Read answer each line? | `FROM=block bun rig/parity.ts eidnara-host.b '[1]' me 100000` | `"lines":82,"read_content":82,"equal_text":82,"with_label":0`; at bound 4,096: 23 of 23 |
| 3 | Is open work told apart from a rule? | the second project, bound 4,096 | the two rules, then `Each line from here on is work the user left open in earlier sessions, which no later statement of the user ended. It sets no standing rule and may be finished already: check the repository before resuming it.`, then the sentence of open work; 3 of 3 read back |
| 4 | Does open work give way first where room is short? | the first project, bound 100,000, the word `h352wip` | 0 lines of it, as in Pi's block; Find still names it |
| 5 | Does the user's switch on the block hold? | `"auto_inject": { "enabled": false }` in `memory` of the user's file, then taken out | the daemon's block: `"opening":{"chars":305,"selected":null,"shown":0}`, the guidance alone, and Find for a word of a rule still 1 result. The first prototype's own selection under the same file: `"selected":64,"shown":23`, 23 rules |
| 6 | What do the clients get? | Claude Code 2.1.358 at bound 4,096; OpenCode 1.19.6 at bound 100,000 | 23 rules in 3,964 characters, no cut by the client; 82 rules in 12,748 characters with its indent |

Row 5 is an eleventh thing that a selection must not do, and the first prototype does it: it gives context selection to a person who turned context selection off, since the gateway reads the surface and not the switch. With the daemon as the one owner the switch holds, and retrieval stays on beside it, which is the statement's "each offered on their own" in one run.

**The cost, and a correction.** `rig/handshake-time.ts`, 40 servers an arm, the arms in turn, each twice, medians of `initialize` in milliseconds with the 10th and 90th of 100, the second prototype's daemon:

| rules served to the binding | variable unset | the gateway's own selection | the same again | the daemon's block | the same again |
|---|---|---|---|---|---|
| 3 (the second project) | 0.11 | 2.24 (1.97 to 2.78) | 2.08 (1.89 to 2.38) | 7.50 (7.28 to 8.44) | 7.91 (6.87 to 8.25) |
| about 1,003 (the first project) | 0.12 and 0.13 | 123.33 (109.02 to 127.21) | 122.92 (104.97 to 127.05) | 179.43 (147.94 to 186.28) | 180.98 (142.54 to 187.07) |

The same build against itself stands within 8 percent at 3 rules and within 1 percent at 1,003. So the daemon's own composition is the dearer of the two, by about 5 ms at 3 rules and 57 ms at 1,003, and it grows with the project's rules as the gateway's own read does. I wrote in `OUTSIDE-explore-opening-selection` that a route over the block's lines "keeps the handshake's time flat as the store grows". That sentence is wrong for the composition as it stands: reused whole, it costs 180 ms at 1,003 rules. One owner buys the same selection, the open work's line and the user's switch; a flat time would need a bound inside the composition, which neither prototype has. The daemon gives that fit two seconds of its own (`FIT_TIME` in `kernel_routes/read.rs`), which is the whole of Claude Code's wait for a handshake (`OUTSIDE-explore-handshake-wait`).

**What the second prototype leaves open.** Lines of the block that stand for no memory (named files, changed documents) are left out. A record kept for one person carries the block's own mark inside its text, so the text of such a line is not the Read's summary (by the comment on `CanonicalMemory::content`, and by no run: the one such rule of my store found no room in the block). An id that a lookup leaves unresolved is dropped, where a Find asks again. Two budgets apply, the block's in tokens from the daemon's configuration and the handshake's in characters. The selection is still read once, so what `OUTSIDE-explore-opening-selection-must-nots` and `OUTSIDE-explore-handshake-resumed-session` say of a corrected or erased rule holds here too.

**What I would change.** If `select` is built for the tool mode, build it on the daemon's composition and not on a read of the surface in the gateway: rows 1, 3, 4 and 5 are each a rule that the gateway would otherwise state a second time, and row 5 is one that it gets wrong today. Bound the composition's time for this caller well under two seconds, and answer the guidance alone behind that bound.

**Limits.** One store of short made-up rules of one category and one sentence of open work; no contest between statements, no named files, no numbered block; a scripted extractor chose each class; one host; scripted models. The checks I ran on the tree are in the result table.
