OUTSIDE explore: with the edits key the fold engine also takes outputs that the agent kept, and nobody summarizes them; a third commit serves the agent's own drops alone

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h293 (explore, system), the bet "the edit without the summary". In the matrix of the bet the scripted agent drops every output one turn after it used it, so what the agent asked for and what the fold engine takes by itself cannot be told apart there. Two more days tell them apart, on the same script of 25 turns and 46 outputs of 6,560 tokens: the half-drop day (lane flag `halfdrop`: the agent asks for the first output of each step, part a, and keeps the second, part b) and the day with no ask (`nodrops`: the tool is offered and never called). Builds: T tip `619d64fd7`, A commit 1 `e620f5029`, B commits 1 and 2 `85370488d`, C commits 1, 2 and 3 `a4084fb32`, D commits 1 and 3 (C with `git revert --no-commit 85370488d`, built and not committed; the patch is `outside/h293/records/build-D.patch`). All cells `compaction.enabled` false and `compaction.edits` true, the harness's own compaction on. Run as `H293_VARIANT=<2|3|4|5> [H293_TTL=10s H293_PAUSE=6,11,16,21] bash lane.sh <lane> <port> <pi|opencode> offce <cell> 25 keepbodies,<halfdrop|nodrops>`; read with `bun left.ts <cell> lines` (which outputs left each request, from the kept request bodies) and `bun table.ts`.

**What I saw: outputs that left, by whom.** "Asked" is part a, "kept" is part b; a pass is a request of Eidnara's that took an output; N is the day without a pause, P the day with four pauses longer than `cache_ttl`.

| cell | passes | asked outputs that left (tokens) | kept outputs that left by a pass (tokens) | then the harness's own compaction |
| --- | --- | --- | --- | --- |
| pi-A-offce-P-half (commit 1) | 4 | 16 (104,763) | 13 (85,130) | never ran |
| oc-A-offce-P-half | 4 | 16 (104,763) | 14 (91,735) | never ran |
| pi-B-offce-N-half (commits 1, 2) | 15 | 20 (131,192) | 11 (71,957), all in one request | never ran |
| oc-B-offce-N-half | 15 | 20 (131,258) | 10 (65,212), all in one request | never ran |
| pi-C-offce-N-half (commits 1, 2, 3) | 16 | 19 (124,584) | 0 | once, 26 outputs |
| oc-C-offce-N-half | 14 | 16 (104,763) | 0 | once, 21 outputs |
| pi-D-offce-P-half (commits 1, 3) | 4 | 16 (104,829) | 0 | once, 25 outputs |
| oc-D-offce-P-half | 3 | 8 (52,285) | 0 | once, 21 outputs |
| pi-B-offce-N-nodrops (no ask at all) | 4 | none asked | 27 (176,904) | never ran |
| oc-B-offce-N-nodrops | 3 | none asked | 17 (110,904) | once, 22 outputs |
| pi-A-offce-P-nodrops | 3 | none asked | 27 (177,032) | never ran |
| oc-A-offce-P-nodrops | 1 | none asked | 10 (65,118) | once, 21 outputs |
| pi-C-offce-N-nodrops, pi-D-offce-P-nodrops | 0 | none asked | 0 | once, 26 outputs each |
| oc-C-offce-N-nodrops, oc-D-offce-P-nodrops | 0 | none asked | 0 | twice, 43 outputs each |

Word for word, `bun left.ts pi-B-offce-N-half lines` at the request behind 133,873 tokens (89 percent of the usable 150,000): `request 34: by a pass of Eidnara's 11 left: part a [] part b [1 b, 2 b, 3 b, 4 b, 5 b, 6 b, 7 b, 8 b, 9 b, 10 b, 11 b]`. In that request the calls and results of steps 1 to 7 are gone whole, and those of steps 8 to 11 read `{"reduced":true,"summary":"{\"command\":\"./gen.sh 8 b\"}"}` and `[dropped §39§]`. Three turns later the person asks for a row of output 11 b (`LOOK 11 b 200`) and the agent runs the tool a second time, as it does in `oc-A-offce-P-half`, where 11 b left at the pause ahead of turn 16. Where the pass took nothing by itself (builds C and D) that row is read from the request, but for `oc-D-offce-P-half`, where OpenCode's own compaction had run at turn 15. With commit 1 alone the same happens at the pauses: `request 22: by a pass of Eidnara's 11 left: part a [2 a, 3 a, 4 a, 5 a, 6 a] part b [1 b, 2 b, 3 b, 4 b, 5 b, 6 b]`.

**Where it stands.** The pass selects by itself in three places, and none of them asks for a summarizer: the age batch `select_two_pass` (`crates/daemon/src/selection.rs:720`: at a pass that rewrites the cache anyway, under pressure, every tool call at or under the mark of the last such pass), the emergency eviction `select_emergency` (`selection.rs:823`, at `PassClass::EmergencyForce`, which `crates/daemon/src/scheduler.rs:767` gives from 85 percent of the window on), and supersession under `smart_drops` (`select_supersession`, `selection.rs:664`). In a session that Eidnara folds that is the product's way, with the History Summarizer's segments beside it. Behind `compaction.edits` with no summarizer the person has asked for no such thing and no summary is made, and the README's sentence names the agent's drops alone: "the agent drops spent tool output with `eidnara_reduce`" (`README.md:154` and `:155`).

**What the third commit does** (`a4084fb32`, +19 −3 production lines in `config.rs`, `lib.rs` and `transform.rs` of the daemon, and 2 lines of test code). `DaemonConfig::edits_alone` says where `compaction.edits` stands with no summarizer; there the pass hands the selection no pressure, no supersession and no emergency class, so it takes the agent's own drops and nothing else. On the day of the matrix it changes nothing: `pi-C-offce-N` equals `pi-B-offce-N` to the token (3,612,823 sent, 588,787 uncached, largest 108,331) and `oc-C-offce-N` differs from `oc-B-offce-N` by 19 tokens of 3.9 million. With no ask the key is then inert but for the tags: `pi-C-offce-N-nodrops` sends 4,370.2k tokens against 4,348.7k without the key and Pi compacts once, as on the tip.

**What the half-drop day costs** (tokens sent; uncached; priced = 1.25 × uncached + 0.1 × cached; largest request; against the day without the key).

| day, harness | no key (T-offc) | commit 1 (A) | commits 1, 2 (B) | commits 1, 2, 3 (C) | commits 1, 3 (D) |
| --- | --- | --- | --- | --- | --- |
| N, Pi | 4,348.7k; 320.4k; 803.0k; 178.3k | not run (the matrix's agent: nothing served) | 4,349.2k; 1,138.4k; 1,743.6k (+117 %); 133.8k | 5,203.4k (+19.7 %); 1,116.9k; 1,804.4k (+125 %); 181.9k | 4,386.8k; 322.3k; 808.9k; 179.5k (nothing served) |
| N, OpenCode | 4,906.2k; 355.0k; 898.5k; 180.9k | not run | 4,458.6k (−9.1 %); 1,137.6k; 1,753.9k (+95 %); 129.8k | 4,769.0k (−2.8 %); 1,034.3k; 1,666.0k (+85 %); 169.1k | 4,692.9k; 357.5k; 880.1k; 174.0k |
| P, Pi | 4,348.7k; 624.9k; 1,153.1k; 178.3k | 4,084.0k (−6.1 %); 574.8k; 1,069.0k (−7.3 %); 132.1k | not run | 5,194.5k (+19.5 %); 1,440.8k; 2,176.0k (+89 %); 182.1k | 5,029.8k (+15.7 %); 760.6k; 1,377.3k (+19.4 %); 181.3k |
| P, OpenCode | 4,906.2k; 744.1k; 1,346.0k; 180.9k | 4,562.8k (−7.0 %); 615.7k; 1,164.1k (−13.5 %); 140.3k | not run | 4,742.9k (−3.3 %); 1,450.8k; 2,142.4k (+59 %); 169.1k | 4,609.4k (−6.0 %); 631.5k; 1,186.9k (−11.8 %); 168.3k |

Three readings. (1) The second commit, which serves every queued drop at every pass over 65 percent, is the costly one once what the agent keeps fills the window to that bar: from turn 10 on nearly every turn serves the one drop that came due and writes what stands behind it anew, 48,000 to 75,000 tokens a time (14 to 17 requests of 50 with more than 30,000 tokens uncached, against 5 or 6 on the matrix's day). (2) Commit 1 alone looks cheapest on this day only because the engine took the 13 or 14 kept outputs as well; that is the saving of a deletion nobody asked for. (3) With the agent's drops alone and served at a cold cache alone (D), Pi sends 15.7 percent more than with no key: the drops put off Pi's own compaction from turn 15 to turn 23, and the eight turns between ride at 140,000 to 181,000 tokens where the day without the key rides at 18,000 to 106,000 behind its summary. An edit that frees half saves no tokens against a harness that compacts; what it keeps is the kept output itself, in the request until the harness's compaction.

On the matrix's own day (the agent drops everything) D equals A within 0.4 percent: `pi-D-offce-P` 3,933.3k sent and 1,029.7k priced against 3,940.2k and 1,031.2k; `oc-D-offce-P` 4,346.5k and 1,117.8k against 4,362.4k and 1,121.3k. So the figures of the smallest ticket's gain stand for commits 1 and 3 together.

**What I would change.** If the edit is offered alone, take commits 1 and 3 and leave commit 2 out: the agent's drops are served where the cache is cold, the engine selects nothing by itself where nobody summarizes, and the harness's compaction takes the window when it fills. If the engine's own selection is wanted there as well, the README's sentence and the status must say that Eidnara deletes old tool output by itself in such a session, and the person should be able to see what left. Commit 2 as it stands should not ship without a floor on what a pass under pressure must free.

**Limits.** One run a cell; the scripted model, tokens as bytes/4 and the ideal prefix cache of the other tables. Builds C and D were installed by putting their host package into a copy of build B's install; their TypeScript packages are the same sources. The half-drop agent is a caricature of an agent that still needs half of what it read; the no-ask day is the other end. I did not run supersession by itself (`smart_drops` is off by default), and the cells do not tell the age batch from the emergency eviction other than by the size of the window at the pass (over 85 percent in builds B, at a pause in build A).
