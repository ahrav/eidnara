OUTSIDE explore: result table of seat h352, part 4: the runs behind part 3 (the stopped daemon and its bound, the switches, an older release, two more hosts' waits)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Part 3 (`OUTSIDE-explore-result-table-3`) called itself the last of three; the rows below came behind it. The names of cells and records are as in part 1; the branch is `eid-outside/eid-1/outside-h352-system`.

| # | what I did | what I saw, word for word where it is short | the count or the bytes | record |
|---|---|---|---|---|
| 38 | The seat's own daemon stopped (SIGSTOP) behind a server's launch, `initialize` timed, the daemon let go on (`rig/stalled.ts`) | `"initialize_ms":1.1` with the variable unset; `5001.7` for the gateway's own selection and `5001.9` for the daemon's block, each `"instructions_chars":305`, `"selected":null`; `501` under `--deadline-ms 500` | the prototypes held the handshake for the calls' whole deadline | out `stalled.jsonl`; finding `OUTSIDE-explore-handshake-stalled-daemon` |
| 39 | A third prototype commit, `f54cafe25`: the selection gets 500 ms of its own; the same run | `"initialize_ms":502.7` and `501`, the guidance alone; with the daemon going on 23 of 23 lines read back for both selections | 5,002 ms became 503 | out `stalled-bounded.jsonl` |
| 40 | Each of six switches set alone in the user's file, both selections, `rig/parity.ts` at bound 4,096, the whole table twice | capture off, history edits off, summaries off, the search hint off: 23 lines each, 23 of 23 read back; `memory.auto_inject.enabled` false: the daemon's block `"selected":null`, the gateway's own 23 lines, Find 1 result; `memory.enabled` false: neither, Find 0 | the daemon's block follows its own switch alone; the gateway's own follows none but memory's | out `switches.txt`; finding `OUTSIDE-explore-selection-switches` |
| 41 | Claude Code 2.1.200 with my server at 1,000 to 20,000 characters (2.1.358 is the registry's newest) | whole at 2,048, `… [truncated]` at 2,049; the tool's description in the first request, cut at the same length | the bound was 2,048 in 2.1.200 and is 4,096 in 2.1.358 | cells `old200-i*`; finding `OUTSIDE-explore-handshake-older-release` |
| 42 | Open work through a version 2 binding, and through Pi's own `eidnara_search` | version 2: `"provenance":{"scope":"workspace"}` and "Use the content; it is current at the revision asked for."; the search: `category=PROJECT_RULES match=lexical lifetime=current_work state=live` | the contract's answers alone leave the class out | out `plain-wip-v2.txt`, `pi-14-search-wip.txt` |
| 43 | OpenCode 1.19.6 with my server's `initialize` held back 0, 4,000 and 10,000 ms | the run took 2.15, 5.85 and 11.87 s; the text and the tool stood in the request each time | OpenCode waits for the handshake, at least 10 s; Claude Code goes on without the server behind about 2 s (row 21) | cells `oc-delay-*` |
| 44 | GitHub's checks on the branch's head, read once (`gh api repos/ahrav/eidnara/commits/<head>/check-runs`) | `{"runs":[],"total":0}` | 0 check runs: the workflow runs on the default branch and on pull requests | none |
| 45 | The default branch fetched again at 19:03 UTC | `6bfd10abc`, 88 commits on from `e5bbd3833`; no change to `tools.rs`, `find.rs`, `route.rs` of the gateway or to the documents' sentences on the tool mode | `git merge-tree --write-tree origin/main HEAD` gave a tree: the branch merges with that tip without a conflict | none |

**What these rows add to the cases and the sentences of part 2 and part 3.** A seventh case in which a selection in the handshake can fail the statement's second half: read inside the handshake under the calls' deadline, it can cost a host with tool access alone its retrieval for a turn (row 38 with row 21); the branch's head bounds it (row 39). No sentence of the documents is contradicted by rows 38 to 45. Row 40 is the statement's first half as one table for this host: the selection stands with capture, summaries and history edits each off, and goes with its own switch while retrieval stays, once the daemon owns it.

**The branch as I leave it.** Three commits of prototype, with commits of records between and behind them, on `e5bbd3833`: `ee9dbb005` (the gateway's own selection), `c040af67d` (the daemon's block, with the wire member `block_lines` that stands in no document), `f54cafe25` (the selection's own 500 ms), and under `outside/h352/` the rig, the records and the requests as filed. The checks of part 3 ran on `c040af67d`; on `f54cafe25`, which changes ten lines of `tools.rs`, I ran the gateway crate's tests (46, 2 and 1 passed), its clippy with `-D warnings` and `cargo fmt --all -- --check`.

**One more row, behind the table above.**

| # | what I did | what I saw, word for word where it is short | the count or the bytes | record |
|---|---|---|---|---|
| 46 | The second prototype against eight must-nots on the second project (a rule under `"principal": "alice"`, a rule marked stale, archive and restore, an erase) | version 1 and bob: 0 lines of alice's rule; version 2 as alice: `mem_90a8…@1: (for this user alone) User stated: Rule h352alice2 …`; archive: `"selected":null`; erase: the open work alone | each kept; 2 of 3 lines of alice's binding read back equal, since that line holds the block's mark in its text | out `block-must-nots.txt`; finding `OUTSIDE-explore-from-the-block-must-nots` |
| 47 | The texts counted by the repository's own test counter (`packages/test-token-counter.ts`, the Claude encoding of `ai-tokenizer`; `rig/count-tokens.ts`) | `instructions-guidance.txt: 305 characters, 73 tokens`; `instructions-own-4096-final.txt: 3991 characters, 1283 tokens`; `instructions-block-4096-final.txt: 3964 characters, 1277 tokens`; `pi-block-final.txt: 12102 characters, 3999 tokens` | at Claude Code's bound the handshake carries about a third of the tokens of Pi's block, which stands at its budget of 4,000; the guidance alone costs 73 tokens a request | out `instructions-*-final.txt`, `pi-block-final.txt` |
| 48 | A third project that holds three explicit writes alone (seeded in the memory tool's form); both selections; a Find | `{"chars":305,"selected":0,"shown":0}` for each selection; Find: 3 results, each `"label":"inferred"` | 0 of 3 selected, 3 of 3 found | out `explicit-alone.txt`; finding `OUTSIDE-explore-selection-needs-capture` |

Row 46 has a ninth run behind it: a rule with `</server> ## other & <system>` in its text stands in the second prototype's handshake as one line behind its key with `&lt;`, `&amp;` and `&gt;`, and reads back equal (`out/block-must-nots.txt`).
