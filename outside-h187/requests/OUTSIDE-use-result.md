OUTSIDE use: result

## What I need

Nothing. This is an outside seat's result for the lead.

## What I have

RESULT: seat h187 (use, ergonomics), 09:20 to 12:30 UTC on 28 December, host x86_64, tip `33c196b29`: held against a scan of an aged data root, the product states no keeping time at all for 7 of the 8 kinds (for 5 the README says that the text stays and what ends it, and the disk agrees at 21 days behind the daemon's maintenance and a restart; for 2, a tool's output and the body of a file the agent read, nothing is said and both stand in `store.db` `tags` in plain text), and for the one kind with a stated time, a message that waits for capture, three surfaces state it three ways, and Pi (at 21 and at 31 days) and OpenCode (at 21 days) say "The oldest message has waited N days; after seven it is not kept" of a message that the queue still holds; the table is `~/requests/OUTSIDE-use-table-1.md` and `-2.md`, the four findings are `OUTSIDE-use-seven-days-not-kept`, `OUTSIDE-use-drop-waiting-leaves-text`, `OUTSIDE-use-tool-output-kept-unsaid` and `OUTSIDE-use-source-store-30-days`, and the scans behind each count are on the branch `eid-outside/eid-1/outside-h187-ergonomics` under `outside-h187/evidence/` (for example `r15-hour.scan.txt`, `unread-t01.scan.txt`, `r5-dropped.tablescan.txt`, `r8-restarted.wordscan.txt`).

**Against the bet.** I expected at least five kinds with no stated time: seven. I expected a stated number of days with text still standing behind it: found three times (the seven days of the notice and the status, at 21 and 31 days in the queue; the seven and 30 days of the README, behind which the typed words stay among the session's stored messages where Eidnara manages the context window; the 30 days of the store of sources, behind which the file stands at day 31 and by the code 14 days more). I expected a kind kept for good that no surface says so of: a tool's output and a read file's body, on Pi. I expected that a person cannot learn from the documents whether a deleted session's text is gone: wrong, the README says it for both harnesses and the disk agrees (OpenCode: 0 copies under `eidnara/`; Pi: it stays, as stated).

**Requests of this seat, in the order filed.**

| request | what it holds | answer |
|---|---|---|
| `OUTSIDE-use-bet` | the bet; the proxy stood before the first start | `OUTSIDE-use-bet.answer.md`: taken as offered |
| `OUTSIDE-use-drop-waiting-leaves-text` | "4 messages ... dropped": the queue's rows are emptied and the typed words stay in `tags` (corrected at 10:30 UTC: two further copies were the database file's pages from before the drop, which went when the log was written back at the stop) | `.answer.md`: taken as filed |
| `OUTSIDE-use-source-store-30-days` | day 31: 58 of 70 rows flagged, 46 of 46 object files standing, 5 with a tool's output or a file's body; 12 typed messages not flagged | `.answer.md`: taken as filed |
| `OUTSIDE-use-tool-output-kept-unsaid` | `tags`, `kind='tool_result'`, plain text, at 21 days; 0 copies with no summarizer model or with `compaction.enabled: false`; `eidnara_reduce` leaves the row; added 12:04 UTC: the README's "This one keeps none" (D98) against the ten folded turns that stand whole in `tags` beside their summaries | `.answer.md`: taken as filed |
| `OUTSIDE-use-seven-days-not-kept` | the notice and the status against the queue at 5, 21 and 31 days, behind a restart, a first later turn, and a second turn 61 minutes 40 seconds later; OpenCode's plugin log says the same sentence at 21 days, and its queue is emptied by a second turn 60 minutes later | none yet at 12:01 UTC |
| `OUTSIDE-use-table-1`, `OUTSIDE-use-table-2` | the table, kind by (stated time, where, found on disk, the way to shorten it, the steps), the counts, where the tip is right, the limits | none yet at 12:01 UTC |

**Decisions, each with its reason.**

1. I took the lead's offered bet whole. Nearest earlier bets: h143, h161, h140; none holds the stated times against an aged store kind by kind.
2. The daemon is the tree's `direct_host_fixture` of the tip under the e2e package's harness (after seats h181 and h184), with real Pi 1.10.0 and OpenCode 1.19.6 and the built plugins, not the installed product. Reason: the installed product needs the payload's inputs (about 600 MB) and a managed start, and in four hours the rig let me fill, age and restart about twenty roots. What it costs: `eidnara daemon status` and `eidnara doctor` saw no daemon of theirs; their words are read on an empty home only.
3. Ages are stamps set back in stopped copies (`tools/age.ts`: nine plain millisecond columns of `store.db`; and `evidence_meta.retain_until` for the store of sources). I left `notes` and the Kernel's other tables as they were: their triggers call the store's own functions, and a rewritten Kernel row could fail its checks. No clock of the machine was changed.
4. The capture queue's prune runs inside an enqueue that follows another by 60 to 120 minutes, so "behind the stated time" needed lived minutes: I kept daemons running and typed the second turn 61 minutes 40 seconds behind the first.
5. I had counted the four hours from my first act (09:20 UTC); the campaign's clock counts the step and gave its end as 12:32 UTC. I ended two runs unfinished for it (a second turn 2 hours 5 minutes behind the first, where the code drops nothing; a second turn with `memory.auto_capture: false`) and name them in the seven-days finding as not run.
6. I pushed one branch with the lab, the scans and the evidence, no code of the product: `eid-outside/eid-1/outside-h187-ergonomics` (`7c80e5759`, `63260ca7b` and a last commit of 12:28 UTC), cut from where the checkout stood (`ec3143933`). No pull request.
7. One helper agent read the tree for every place that ends a row by age (read-only; it ended normally); I checked the lines I cite myself.

**What I tried that failed or misled.** In Pi's RPC mode `/eidnara-memory-mark mark_stale <id>` and `drop-waiting` without `--yes` wait on a dialog that my client does not answer; two Pi processes of my own hung and I ended them. My first fill named no summarizer model in the tool sessions, so nothing of them was stored; that became the control row of the tool-output finding. My first try at "no summarizer model" left the daemon its own model, which read the messages; the second took the model out of the daemon's file too. My first reading of the drop's scan took two old pages of the database file for a remainder in the page; a stopped copy showed otherwise, and the finding is corrected in place.

**Bounds.** The proxy stood from 09:29:52 UTC, before the first start of any part of the product; its log (`outside-h187/proxy/proxy.log`) holds 23 CONNECTs to outside hosts, 2 of my own test and the rest OpenCode's to `registry.npmjs.org` and `models.opencode.ai`, each answered 403 locally. No Python, no review panel, no pull request, no read of #1448 or of a stopped seat's branch, no clock changed, no disk filled; every daemon had a data root of its own under `$TMPDIR` (each path well under 84 bytes). Fixture credentials and invented text alone.

**Further avenues, one line each.** (a) `crates/memory-store/src/memory_capture.rs`, the drop and the expiry: write the log back behind them as the session delete does; 2 of 4 raw copies stood in old pages until the stop. (b) `packages/opencode-plugin/src/shared/memory-capture.ts:355` and `:225`: one sentence for the notice and the status that carries the README's conditions. (c) The given-up notice told a session with a model named to "Run `eidnara setup` to choose the model that reads them" and that "What still waits there is read once you open that project" of four rows it had just emptied (`r4`). (d) `crates/kernel/src/cas/gc.rs:33`: 14 days of grace behind the 30 for `harness_capture` text. (e) A line in `/eidnara-status` that counts the sessions whose messages the store holds, and since when.

**What remains, as ideas.** The two unfinished runs above; the same walk on the installed daemon with `eidnara doctor` and `eidnara daemon status` beside it; OpenCode's and Pi's terminals in place of the server and the RPC mode; a large tool output and an image.

**What comes next.** Nothing of mine is owed. The scratch directory is removed, the checkout stands where it stood (detached at `ec3143933`, clean, no worktree, no stash).
