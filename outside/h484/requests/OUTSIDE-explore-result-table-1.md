OUTSIDE explore: result table, part 1 of 2 (the tip, and the prototype against its daemons)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h484 (explore, fields; for the source's statement O5.2: "automatic capture, context selection, summarization and history edits are each offered on their own where the host supports them, and a harness with tool access alone still gets retrieval and explicit memory"). Host x86_64. Default branch at `103c6626f2e0e63975a1869dab754cbf62fb9932`. Branch `eid-outside/eid-1/outside-h484-fields`, head of the product's files `ab88775bdc`. Every build is a debug build of `eidnara-host` on a development payload, as the repository's `portable_build` tests start one: no Install block, no input fetched, no model. Records under `outside/h484/` on the branch; `out/<cell>.txt` is a transcript of every line. Part 2 holds the harnesses, the must-nots and the checks.

**A. The default branch's tip** (build `bd9d4df2…`, `out/tip.txt`, 10,578 bytes).

| # | what I did | what I saw, word for word | count |
| --- | --- | --- | --- |
| A1 | `initialize` at the tool mode, launch of version 2 with `write` | `"capabilities":{"tools":{}}` | 1 of the protocol's 3 request classes served |
| A2 | `prompts/list`, `prompts/get`, `resources/list`, `resources/read` | `{"code":-32601,"message":"Method not found"}` | 4 of 4 |
| A3 | `tools/call` of `remember` and of `memory_write` | `{"code":-32602,"message":"Unknown tool"}` | 2 of 2 |
| A4 | the contract's `put` through a gateway of version 2, then Find and Read from a second server | `"outcome":"written"`; `"provenance":{"source_kind":"assistant","lineage":"eidnara_memory","label":"inferred","scope":"workspace","author":"me"}` | 1 record; its admission row `model_inference` / `assistant_inference` / `candidate` / `explicit_labeled` / `deny` |
| A5 | roads by which a harness with tool access alone stores a statement as the person's own | none at the tip, none behind #2080 (its `memory_write` carries A4's `put`), none in M7 ("nothing brings it forward") | 0, 0, 0 |

**B. The gateway's half alone on the tip's daemon** (commit `ff38475468`, build `81e54d72…`, `out/p1-on-tip-daemon.txt`, `out/p1-squat.txt`).

| # | what I did | what I saw | count |
| --- | --- | --- | --- |
| B1 | `initialize`, `prompts/list` | `"capabilities":{"prompts":{},"tools":{}}`; one prompt, `remember` | |
| B2 | `prompts/get` of `remember` with a statement | a message of role `user` that opens with the statement and names `mem_de6e6bdc97d74cd098a27cbb3659c0cd` at revision 1 | 1 record |
| B3 | Find and Read from a second server | `"provenance":{"author":"me","label":"inferred","lineage":"user_prompt","scope":"workspace","source_kind":"user"}` | admission row `model_inference` / `user_inferred` / `candidate` / `explicit_labeled` / `deny` |
| B4 | a contract `correct` and `retire` of that pair | `record_protected` | 2 of 2 |
| B5 | a launch of version 1; a launch without `write` | `"capabilities":{"tools":{}}`, both methods `Method not found` | 2 of 2 as the tip |
| B6 | a contract `put` under the prompt's own `write_id`, ahead of the hand-in | two keys; the person's `user` / `user_prompt`, the model's `assistant` / `eidnara_memory` | `same_key: false` |

**C. With the daemon's half** (commits `39966e15a8` to `0ff280c698`, builds `1309129d…` to `51b8fb57…`, second data root).

| # | what I did | what I saw | count |
| --- | --- | --- | --- |
| C1 | the hand-in of B2, Read from a second server (`out/p4-proto.txt`) | `"summary":"User stated: Always run the unit tests before a commit (alderwick)."`, `"provenance":{"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"}`, no label | |
| C2 | the store's rows for it (`out/p2-admission-rows.txt`) | statement record `explicit_user` / `user_explicit` / `accepted_adr` / `approved` / `automatic` / `admit`; memory `approve` / `approved` / `automatic` / `admit`, approval = the statement record | 36 such pairs on that root over the seat's runs |
| C3 | the first pass of the next session of the harness `pi`, on the fixture daemon (`out/next-session-block.txt`) | `<USER_DIRECTIVES>` / `mem_12bdec2fa11eda956a9c8d82f67df235: User stated: Always run the unit tests before a commit.` / `</USER_DIRECTIVES>` and the block's note | 452 bytes; the contract's `put` of `CONSTRAINTS` in 0 bytes of the pass |
| C4 | `prompts/get` of `mark_stale` with the pair (`out/p4-mark.txt`) | "I marked the memory […] as stale […]"; Find: `"label":"outdated"`; row `mark_stale` / `stale` / `explicit_labeled` / `deny` | daemon lines changed for it: 0 |
| C5 | the first pass of a later session behind the mark (`out/later-session-pass.json`) | no `<project-memory>` | 0 occurrences |
| C6 | the mark on a record the agent wrote | `inferred` to `outdated` | 1 of 1 |
| C7 | a mark of a key that is not there; of another revision; with a revision in words | `-32005`; `-32004`; `Invalid params` | 3 of 3 |

**D. The statement kept for the person** (commits `66eb2876ad`, `a61ef03f87`, build `8f3d5a7a…`, third data root, empty at its start).

| # | what I did | what I saw | count |
| --- | --- | --- | --- |
| D1 | the hand-in by a launch of the principal `me`, Read (`out/p5-proto.txt`) | `"provenance":{"applies_to":"me","author":"me","lineage":"memory_capture","scope":"principal","source_kind":"assistant"}`, no label | |
| D2 | Find by launches of `me`, of `you`, of version 1 (`out/p5-mustnots.txt`) | 1; 0; 0 | |
| D3 | the same words as `me` and as `you` (`out/p5-extra.txt`) | two keys; `me` finds its own alone | 2 records, 1 found |
| D4 | the store's rows and payload (`out/p5-cc-admission-rows.txt`) | scope `project:7dc46bea…:principal:3b7367e4…`; `"author":"me","applies_to":"me"`; `"recorded_by":"user_prompt"` | |
| D5 | first passes on the fixture daemon, by person (the seat's test) | the principal's own session holds the statement; a session of nobody and of `p-2` hold it in no byte | 1, 0, 0 |
| D6 | a hand-in with a made-up value of an access key id's shape (`out/p5-secret.txt`) | the message reads `… the key id <AWS_ACCESS_KEY_ID_REDACTED> …` and "The store took a value out of what I typed, as it does with a secret: the record holds the words above." | the value in the answer: 0 times (1 at the fourth commit) |
| D7 | `workspace erase-record` of the statement without and with `--principal me`, then the words again (`out/p5-erase.txt`, sixth commit) | status 1, "a memory kept for one principal is reached only with --principal <name>"; `{"joined":[],"state":"done"}`; `-32003` | marker in the root's files: 0 |
| D8 | `workspace show` | `{"memories":18,"kept_for_one_person":14,"state":"open"}` | |

**E. The same words again** (commit `ab88775bdc`, build `8f7f8ea9…`).

| # | what I did | what I saw | count |
| --- | --- | --- | --- |
| E1 | at the sixth commit: state, mark, state the same words (`out/p5-restart.txt`) | "recorded […] under the key `mem_99fd9b840ae38917c9386288f0827426`", and a Find: `"label":"outdated"` | the fault: told recorded, 0 live records |
| E2 | at the head: state, mark, state, state, mark, state, erase, state (`out/p7-restate.txt`) | keys `mem_fce62b3d…`, `mem_6139fe8f…` (twice), `mem_d5a71c94…`, `mem_eb4c62c2…`; at the end one with no label, two `outdated`, the erased one in no result | 4 records for 5 hand-ins; 1 live at each end of a step |
| E3 | at the sixth commit: the same hand-in and the same mark, each sent again behind a restart of the daemon (`out/p5-restart.txt`) | equal answers, byte for byte | 2 of 2 |
| E4 | the same words handed in ten times with a mark behind each of the first nine (`out/p7-cap.txt`) | nine keys, then `{"code":-32007,"message":"Not recorded: these words were handed in and taken back too often; word the statement anew"}` | 9 records, 1 refusal |
| E5 | archive, export, import into a second root (`out/p7-move.txt`) | export `"records":2 … "kept_for_one_person":1 … "stale":1`; import without `--principal`: `"carried_for_one_person":0,"left_behind":1`; with it: `"carried_for_one_person":1,"left_behind":0`; the statement there reads `"label":"inferred"` | the approval is not carried: 1 of 1 |

**Lines.** The prototype at the head against the default branch: 5 production files, +624 −9 (534 neither comment nor blank): gateway `tools.rs` +367 −8, `write.rs` +100 −1, `lib.rs` +5; daemon `memory_capture.rs` +107, `kernel_routes/commit.rs` +45. The first commit alone: +237 −9.

**What a pass leaves unestablished.** No model ran, so nothing is known of what a real model does with the prompt's message. No Pi and no OpenCode with the plugin ran: the block is the fixture daemon's first pass for the harness `pi`. One run a cell but where a row names two. No time is given.
