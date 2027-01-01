OUTSIDE explore: result table, part 2 of 2: what was tried row by row, what failed or was corrected, what was not done, the decisions, the branch, the avenues

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h570 (explore, fields), for the source's statement O3.4; x86_64; default branch at `604c2afce4`; branch `eid-outside/eid-1/outside-h570-fields`. Part 1 is `OUTSIDE-explore-result-table`. Behind it a fourth finding was filed, `OUTSIDE-explore-lag-is-a-number`, with six states more (row 16 below); with them the tip's gateway gave the index a freshness word in 191,502 Finds and it was `stale` in 191,502, and the prototype with the remote's position stated read `stale` in 57,450 of 57,450 Finds of indexes that were not level and `current` in 34,470 of 34,470 of level ones (`bun audit.ts` over all 67 run files, `logs/audit.log`).

**What was tried, row by row.** Each with what I did and what I saw; the files are under `~/research/outside/` and `outside/h570/` on the branch.

| # | what I did | what I saw |
| --- | --- | --- |
| 1 | `cargo build --release -p daemon --bin eidnara-host --locked` at `604c2afce4`; `bun run payload:release` with the eight inputs from the release `eidnara-2026.12.29` | `Finished … in 1m 52s`; `sha256sum -c`: the tarball `OK`, 8 of 8 inputs `OK`; payload-manifest digest `22be8112…d8d0`; `start` answered `"state":"running"` |
| 2 | 162 memories by the seeding mode into two workspaces (`seed.ts`) | `seeded 162 memories into ws-h570 in 1856 ms`; `… ws-h570-del in 1921 ms` |
| 3 | whole hand-ins with the mark last (`handin.ts`): a week before, a day before (three principals), the level one (two) | 699, 1,120, 1,162 writes, all `written`; a `refer`'s median 4.15 to 4.40 ms, 95th 10 to 17 ms |
| 4 | the daemon stopped, the data root copied (`cp -a`, 725 MB), the daemon started | `"state":"stopped"`, then `"state":"running"` |
| 5 | the day-old index brought level by the host's list (`--from-ledger`) | `42 records the index lacked, 50 whose title or state had changed, 1069 left as they stood; 93 writes … in 0.87 s` |
| 6 | the same batch under another principal, the gateway's process ended by `kill -9` behind 46 writes | `the gateway's process was ended behind 46 writes of the batch; no mark was handed in` |
| 7 | every question at limits 10 and 32 against six states at once, three principals at a time: the tip's gateway (`plain`, `stated`, `probe`), the prototype's with its variable (`stated`), its build without (`plain`, `stated`), and the two runs with the host's own last position stated | part 1's rows 1 to 4; `level-tip against level-plain: 7660 Finds in both, 7660 with equal results and reports`, the same for the day-old index |
| 8 | the cut batch taken up again from the store's mark (`--from-mark`) | `from the store's mark, which stands at 2186 (read in 6.24 ms) … 93 writes and 1 Finds in 0.53 s … outcomes {"written":93}`; then `current` and the level index's records in 3,830 of 3,830 |
| 9 | `stop`; the data root set aside and the copy of a day before put back; `start`; the questions under the principal whose list says level, and under the one whose index came after the copy | part 1's rows 5 and 6 |
| 10 | behind the restore: the contract's road, then the mark's road | `0 writes` and 419 answers still short; then `from the store's mark, which stands at 2186 … 93 writes … in 0.93 s` and 3,830 of 3,830; for the index never held `no mark … 1162 writes … in 6.24 s` and 3,830 of 3,830 |
| 11 | `workspace delete-memory --workspace ws-h570-del --operator op-h570` (twice), `workspace show` | `{"joined":[],"state":"done"}` twice; `{"memories":0,"kept_for_one_person":0,"state":"open"}`; part 1's row 7 |
| 12 | behind the delete: the contract's road, then the mark's road | `0 writes`, 3,054 answers still short; then `2323 writes and 1 Finds in 9.25 s … outcomes {"missing":1161,"written":1162}`, `current` in 3,830 of 3,830 and no answer short of a record |
| 13 | the times on a quiet host: the tip and the prototype on identical lines in the order tip, prototype, prototype, tip, three rounds of 3,830 Finds; the plain Find, the probe and the `retire` at order 0 once a round (`series-time.sh`, `times.md`) | medians: tip 11.43, 10.93, 10.90, 10.96, 11.22, 11.38 ms; prototype 11.33, 11.33, 11.08, 11.02, 11.32, 11.24 ms; the probe 4.64, 4.66, 4.69 ms; the `retire` 3.18, 3.16, 3.20 ms |
| 14 | the Find behind each kind of read, 479 questions a run, twice (`logs/after.log`) | a Find alone 10.79, 11.37 ms; behind the probe 11.49, 11.37; behind the `retire` at order 0 19.33, 19.25 |
| 15 | word-for-word cases (`cases/*.txt`): an older copy's mark; the `retire` at order 0 on a key that stands and on one never handed in; a mark with no field; the archive | `changed` with revision 2302; `changed`, `missing`; no result for its own word, `current` at 77 and `stale` at 78 on the prototype; under the archive `denied`, no result, `denied` |
| 16 | the race, three runs (`race.ts`); the mark's own write, two runs of 100 (`markcost.ts`); a scan bound of 170; the archive and the restore; six indexes 1 to 96 hours behind (`phase-c.sh`, `phase-d.sh`) | 0 of 495 `current` answers without the level index's records in 1,560 Finds; 12.55 and 14.90 ms against 4.62 and 4.52 for a new key; `partial`, `scan_bound` beside `current` in 234 of 3,830; part 1's row 8; the fourth finding's table |
| 17 | with no gateway: what a level index of titles and states can give of the remote's matches (`cover.ts`); the remote's steps by kind (`feed.ts`) | 127,197 of 432,803 (29.4%), 1,896 of 1,915 questions; in the last day 116 steps of title or state and 279 of content alone |
| 18 | the repository's checks on the prototype | at `d0238b6a77`: `cargo fmt --all --check` exit 0; `cargo test --locked -p portable-gateway`: 47, 2 and 1 passed. At `407f26c247`: clippy `-D warnings` on `portable-gateway` (all targets, all features) exit 0; `cargo nextest run --profile ci --all-features --locked -p daemon --test portable_gateway`: `483 tests run: 483 passed (100 slow), 0 skipped`, and with the variable set for the whole run `483 passed (1 slow), 0 skipped`; `cargo test --locked -p daemon --test portable_build every_case`: `2 passed; 75 filtered out`; `scripts/forbid-comment-markers.sh` and `scripts/forbid-tool-literals.sh` exit 0 |

**What failed or was corrected.**

- The bet named the cut hand-in among the three states that the contract's road leaves short. It is not one: the host's list is behind the store there, and the contract's replay mends it. The third state is the index that a restored store never held.
- The mark's first key held a slash; the page's matching takes one word, so the first mark (of the week-old index) was retired and handed in again under a one-word key. The retired key stands retired in the store since.
- The mark's word holds `level` and `mark`, and the question `level` found it: 2 or 3 of 3,830 Finds a run at the tip. I kept the word, since it shows what a host's mark with a field meets, and took the mark out of every comparison, with its count in a column of its own; the level answers that the states are held against are the prototype's, where the mark is no result.
- My first comparison took a key at another revision for another record: the index brought level by a batch then differed from the whole hand-in in 23 Finds, by the revision of records whose title and state had not changed. The contract asks for no new `refer` there, so the comparison goes by key and counts those by themselves.
- Clippy with `-D warnings` refused a clone in the prototype's test; the second commit `407f26c247` changes that line of the test and nothing else, so every run stands on the gateway built at `d0238b6a77`.
- The first start of the unit tests and a first chain of the checks were lost (a background list that ended at its first command; a chain I ended myself to mend the test); each was run again and its log kept.
- In the quiet series the plain Find looked 40% slower than the same Find with a candidate. The cause was the `retire` at order 0 that the driver sent ahead of it; rows 13 and 14 hold them apart, and that cost is in the second finding.
- Part 1's sums are of the runs that stood when it was filed (55 run files); the sums above are of all 67.

**What was not done.** No typed member and no place of its own for the mark: the prototype carries the position in a candidate and keeps the mark as a reference. No report that names the store's position. No case file and no run of the scripted provider with the prototype's rule; no test through the scripted daemon. Nothing under a lost daemon, under version 1, or with memory off. No two hosts that hand in at once beyond the one refused mark. No second corpus and no person's questions. No harness and no model. The words for the contract that the second and fourth findings ask for are not on the branch.

**Decisions, each with its reason.**

- The checkout moved from `ec3143933c` to the tip `604c2afce4` and the branch was cut there: the goal names the head of the base branch as the system.
- The eight locked inputs came from the release `eidnara-2026.12.29` on GitHub (the tarball against `SHA256SUMS`, 8 of 8 against the lock), not by `bun run inputs:fetch`, which a person who follows the README runs: five of them name a site outside the rule on the open web.
- The records are seat h525's corpus, read from its branch, which `earlier-bets.md` names: a remote with a state at any instant was what the bet needed, and a corpus made for the rule would show only the rule. Its records leave pull request #1448 out; I read no page and no commit of it.
- The position counts the steps that a reference can show (a record came to be, a merge), not every change of the remote: 116 against 395 in the last day, so a count of all would call a level index behind most of the time.
- The states were made by the acts that the documents name (a copy put back with the daemon stopped, `workspace delete-memory`, `workspace archive`) and by `kill -9` of a gateway process that the seat started; each once, since the answers are the same run for run (15,320 of 15,320 between two builds).
- Limits 10 and 32, since the larger limits show more of the index: on the level index a reference is among the results in 1,085 of 1,915 Finds at limit 5, in 1,371 at 10 and in 1,683 at 32 (`logs/limit5.log`). Limit 5 was run on the level index alone.
- The prototype stands in the gateway alone, behind a variable, and rides on members that exist, so that no parser, no case file and no answer without the variable changes, and one daemon serves the tip's gateway and the prototype's.
- Three principals ran at a time for the counts (the daemon takes five connections); every time that a finding cites is from a run that had the daemon to itself.
- No Python; the Node of line 24 first on the PATH; Bun 1.3.14; no review panel; no helper agent; no model: scripts of mine that call a model since 18:16 UTC on 31 December: 0 calls, 0 stops, 0 went again. No tool or provider stopped a call, and no name outside the rule on the open web was asked.

**The branch.** `eid-outside/eid-1/outside-h570-fields`, cut from `604c2afce4`, pushed, no pull request. Two commits change the product's tree, both in `crates/portable-gateway/src/find.rs` alone and for measurement, not for landing: `d0238b6a77` (the prototype and its unit test) and `407f26c247` (one line of that test). The commits behind them hold the seat's records under `outside/h570/`.

**Every behavior change.** None in a gateway whose process does not hold `EIDNARA_PROTOTYPE_LEVEL_MARK`. With it: the reference under the named key is no result of any Find; and in a Find whose candidates hold that key, the report of `host_references` reads `current` where the reference under the key stands at the candidate's revision, and the page's matching carries the key as one more word.

**What comes next, one line an avenue.**

- `docs/portable-contract.md`, "Records the host owns": three sentences for hosts (no answer says whether the store stands as the host left it; the restore and `workspace delete-memory` leave the list ahead; a reference of the host's own with its position as the revision, handed in last and read back by a Find, and the difference as the lag); true of the tip, no code.
- `Referred::coverage` and a Find's request under version 2: the stated position as a typed member and the mark in a place of its own; 34,470 of 34,470 and 57,450 of 57,450 by the prototype, no request more, +1.3% to -0.2% in time.
- The report of a `reference` source: the position that stands, in place of a word alone; the lag in the same answer (0 to 913 steps here, 0 to 1,925 answers short).
- `complete` beside a `reference` source: a word on the line for what an index of permitted fields cannot hold (29.4% of the remote's matches here), which today only the documents' sentence says.
- The write path, the region of seats h469 and h497: a `retire` that changes nothing makes the Find behind it 8 ms slower (19.3 against 11.1 ms median with about 5,200 references in the workspace); what it makes the Find read again was not traced.
- `workspace delete-memory` and a host's orders: behind it each key answers `missing` at the order the host knows (1,161 of 1,161) and no answer names the order that stands; the host takes the next.
- One mark for each part of a remote (a project, a folder), so that a step in one part leaves the others level; not built.

**Added at 17:45 UTC.** Under "What was not done" the last sentence no longer holds: the words for the contract are on the branch as commit `345fdc0a40` (`docs/portable-contract.md` alone, ten lines), with the checks that read the document run with them in the tree (the addendum of `OUTSIDE-explore-position-kept-in-the-store` names each and what it gave). It changes words and no behavior. The run at limit 5 on the level index came behind the sums above: with it the tip's gateway gave the index a freshness word in 193,417 Finds and it was `stale` in 193,417.
