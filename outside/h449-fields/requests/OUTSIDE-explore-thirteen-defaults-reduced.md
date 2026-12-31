OUTSIDE explore: of thirteen defaults, eight or nine can be off together with every right answer of the day still right, found in 19 or 20 arms where all combinations are 8,192

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h449 (explore, fields; the source's statement O6.5), host x86_64 (`uname -m`), 96 cores, 15:48 to 16:09 UTC on 31 December. Build and kit as in `OUTSIDE-explore-shares-of-a-lattice.md` (the default branch at `0c8b9e4804` with the outside seat h419's branch merged in; `b2adeb4f54` on `eid-outside/eid-1/outside-h449-fields`; OpenCode 1.19.6, Pi 1.10.0; h419's day; the scripted model that searches, `--policy earn`).

**The idea, from a third field.** The matrix has four columns, and every combination of four switches is 16 arms. The configuration's schema turns fourteen boolean members on where a person changed nothing; ten of them are features (the other four are the two master switches, `enabled` and `memory.enabled`, and two that guard, `storage.enforce_private_permissions` and `fail_closed_blocking`), and the plugin offers three tools beside `eidnara_reduce`: thirteen defaults, 8,192 combinations. A compiler writer who has a failing input of thirteen parts does not try every subset: delta debugging takes parts away and keeps a result that is 1-minimal (no single further part can go). Turned on the defaults: find a set that can be off together while every answer that the arm with all defaults on gets right stays right, such that no further default can go off beside it. The defaults that are left are the ones that this day can show to be needed; for each of them the arm in which it goes off as well names the answers that turn.

**What I ran.** `bun outside/h449-fields/reduce.ts "$S" ds` (OpenCode, the day inside the window), `... dp --harness pi`, and `H419_LIVE_THROUGH_COMPACTION=1 H419_HARNESS_COMPACTS=1 bun outside/h449-fields/reduce.ts "$S" dl --reads 64` (OpenCode, past the window). Each lives a control, then three rounds, each round at once: every default off by itself; all that could go by themselves off together; every default that is left, off beside that set. The thirteen: a `commit_cluster_trigger.enabled`, b `system_prompt_injection.enabled`, c `temporal_awareness`, d `compaction.enabled` (with `eidnara_reduce`), e `todowrite.enabled`, f `todowrite.overlay`, g `memory.auto_inject.enabled`, h `memory.auto_promote`, i `memory.auto_capture`, j `memory.auto_search.enabled`, k the tool `eidnara_search`, l the tool `eidnara_memory`, m the tool `eidnara_note`.

**What I saw, word for word from the reductions' last lines.**

OpenCode, inside the window: "Off together with every answer of the control still right: 9 of 13 defaults (a commit_cluster_trigger.enabled; b system_prompt_injection.enabled; c temporal_awareness; d compaction.enabled (with eidnara_reduce); e todowrite.enabled; f todowrite.overlay; g memory.auto_inject.enabled; j memory.auto_search.enabled; m the tool eidnara_note); 3766940 tokens in over the day, -4.6% against the control's 3949986. Left on, each needed beside that set: h memory.auto_promote; i memory.auto_capture; k the tool eidnara_search; l the tool eidnara_memory. Arms lived: 19, against 8192 for every combination of 13 switches."

Pi, inside the window: the same nine and the same four; "2385075 tokens in over the day, -5.8% against the control's 2532736"; 19 arms.

OpenCode, past the window: "Off together with every answer of the control still right: 8 of 13 defaults (a; b; c; e; f; g; j; m); 7004841 tokens in over the day, -2.7% against the control's 7199798. Left on, each needed beside that set: d compaction.enabled (with eidnara_reduce); h memory.auto_promote; i memory.auto_capture; k the tool eidnara_search; l the tool eidnara_memory. Arms lived: 20".

Each default off by itself (round 1), right answers of 12 and tokens in over the day against the control:

| default | OpenCode, inside the window | Pi, inside the window | OpenCode, past the window |
|---|---|---|---|
| a commit_cluster_trigger.enabled | 12, +0.0% | 12, +0.0% | 12, +0.0% |
| b system_prompt_injection.enabled | 12, -7.9% | 12, +0.0% | 12, -3.1% |
| c temporal_awareness | 12, +0.0% | 12, +0.0% | 12, +0.0% |
| d compaction.enabled | 12, +5.2% | 12, +4.3% | 11 (aged task-002 turns), +21.6% |
| e todowrite.enabled | 12, +0.0% | 12, -2.1% | 12, +0.0% |
| f todowrite.overlay | 12, +0.0% | 12, +0.0% | 12, +0.0% |
| g memory.auto_inject.enabled | 12, +2.6% | 12, -0.3% | 12, +2.2% |
| h memory.auto_promote | 8, +2.4% | 8, -0.7% | 8, +2.1% |
| i memory.auto_capture | 8, +2.4% | 8, -0.7% | 8, +2.1% |
| j memory.auto_search.enabled | 12, +0.2% | 12, -0.3% | 12, +0.7% |
| k the tool eidnara_search | 10, -3.1% | 10, -4.3% | 10, -1.4% |
| l the tool eidnara_memory | 10, -3.8% | 10, -6.2% | 10, -2.1% |
| m the tool eidnara_note | 12, -1.4% | 12, -4.1% | 12, -0.2% |

"+0.0%" is the control's sum to the token (3,949,986, 2,532,736 and 7,199,798). Two further arms, lived to see what the set costs where each default that takes tokens off the day stays on: OpenCode inside the window with a, b, c, e, f and m off reads 3,545,584 tokens over the day with 12 of 12 right, 10.2 percent under the control (`ds4-abcefm`); Pi with all nine but d off reads 2,334,502 with 12 of 12, 7.8 percent under (`dp4-keep_d`).

**The counts that show it.** (1) 19 or 20 arms a reduction against 8,192, in three rounds behind the control, each of one to two and a half minutes; the three reductions agree on eight defaults that can go and four that cannot, and part on history editing, which the day past the window needs for one answer. (2) Three defaults change no token and no answer in any of the three reductions when they go off: `commit_cluster_trigger.enabled`, `temporal_awareness` and `todowrite.overlay`. `todowrite.enabled` changes nothing in OpenCode and `system_prompt_injection.enabled` nothing in Pi, where D9 records that the plugin fetches no guidance text. On these days they are on by default and do nothing that the comparison's records hold. (3) `memory.auto_promote` off and `memory.auto_capture` off are one arm to the token in all three (the same four answers turn, the same sum): two defaults, one effect on this day. (4) The guidance text (`system_prompt_injection.enabled`) is 7.9 percent of the tokens of the day in OpenCode inside the window and earns nothing here; the seat h290 measured 6.5 percent of its day's bytes for it and said why a scripted model cannot credit it. (5) Eighteen arms of the first rounds are arms of the lattices under other names (d, g, i, j, k and l off, in each of the three reductions), and each reads its lattice's count of right answers and its sum of tokens over the day to the token: with the nine arms that were lived twice on purpose, 27 arms of this seat were lived twice and none differed.

**For the statement O6.5.** Against: on the seat's day nine of thirteen defaults are on without a right answer that rests on them, in both harnesses, and six of the nine also add tokens or change nothing. For: the reduction gives a comparison of record a cheap first question to put to its day before any threshold is read, "which defaults can this day show to be needed at all", and the answer here is four or five of thirteen. A default that the day cannot show to be needed has no measured benefit in answers on that day whatever the model; whether it earns elsewhere (the guidance text under a live model, the commit trigger in a repository with commits) is a question for a day that holds such an answer. No sentence of the documents is contradicted by these runs.

**What I would change.** A step of the comparison that lives the reduction on each day of a run of record and prints, for each default-on member of the schema, "needed (the answers that turn)", "can go, saves tokens when on", "can go, adds tokens when on" or "changes nothing on this day". The prototype is `outside/h449-fields/reduce.ts` with `defaults.sh`; its rule is one function with tests whose oracles are written by hand (`bun test outside/h449-fields`, 9 pass).

**What a pass here leaves unestablished.** The set is 1-minimal and not the largest: another order could leave another set, where two defaults are two roads to one answer; in these three runs every default that could go alone could go with the others, so the path for a set that cannot go together was lived by the tests alone. The criterion is the right answers of a scripted model that follows no instruction, so every default that works through the model's judgement (the guidance text, the temporal note, the to-do overlay) cannot be needed here by construction. One seat's day; tokens are the driver's estimate from the requests' bytes with no price for a cached prefix; the fixture daemon; no run of record. A first try of the reduction stood still at `memory.auto_promote` off, since the driver waits for a capture that such an arm never queues; the kit now leaves that wait out for it as for `memory.auto_capture` off, and the first try's 13 records are kept apart and unused.
