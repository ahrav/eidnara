# Result table of seat h354 (use, ergonomics; statement O5.1)

What makes two sends of an explicit write one write, road by road, with one thing changed at a time. Host x86_64
(`uname -m`), default branch at `e5bbd3833`, one release build (`cargo build --release -p daemon --bin eidnara-host
--locked` and the example `direct_host_fixture` with the feature `direct-host-fixture`), the fixture daemon on a data
root of the seat's own, Bun 1.3.14, Node 24.24.0, Pi 1.10.0. Run on 30 December 2026 between 17:55 and 19:20 UTC, each
cell once unless a count is given. "Count" is `memories` of `eidnara-host workspace show --workspace w --directory
<project>` behind the cell. The tool rows drive the plugins' own tool body and mark command over the plugins' transport
(`rig/tool.ts`, after the rigs of seats h249 and h313), one process a call; the rows marked "real Pi" drive Pi itself.
Records: `records/`, one file a road. The contract's `write` is not served at the tip (row G1), so no sentence of "A
write sent again" could be run.

## 1. `eidnara_memory` create (`records/tool-create-1.txt`, `records/restart-2.txt`)

Base: Pi, no name set, project `alpha`, session `sess-1`, tool-call id `call-1`, category `PROJECT_RULES`, content
"Deploys go out on Tuesdays only."

| Cell | Changed against the first send | Answer, word for word | Count |
| --- | --- | --- | --- |
| T1 | (first send) | `"outcome":"applied"`, `mem_72e4d22b...` | 1 |
| T2 | nothing (a new process) | `"outcome":"already applied"`, the same id | 1 |
| T3 | a new call id (`call-2`) | `"outcome":"applied"`, `mem_d7e38ed3...` (a second memory; ticket #2324 is open on it) | 2 |
| T4 | a new session (`sess-2`), the same call id | `"outcome":"applied"`, `mem_708acc26...` | 3 |
| T5 | the other harness (OpenCode's actor), same session and call id | `Error: The write named an id the registry already holds; retrying the same write cannot succeed.` | 3 |
| T6 | the person's name now set (`ada`) | the same sentence as T5 | 3 |
| T7 | the project named through a symbolic link | `"outcome":"already applied"` | 3 |
| T8 | one more space inside the text | `Error: The operation key was already used.` | 3 |
| T9 | a space behind the text | `"outcome":"already applied"` | 3 |
| T10 | another category | `Error: The operation key was already used.` | 3 |
| T11 | the daemon ended (SIGTERM) and started again | `"outcome":"already applied"` | no change |

## 2. `eidnara_memory` revise, the correction (`records/tool-revise-1.txt`)

Base: Pi, `sess-3`, `call-10`, target `mem_bf93dd80...`, new content "The staging database listens on port 5434.",
reason "the port moved".

| Cell | Changed | Answer | Count |
| --- | --- | --- | --- |
| V1 | (first send) | `"outcome":"applied"`, new id `mem_ad23d25b...` | 4 |
| V2 | nothing | `"outcome":"already applied"`, `mem_ad23d25b...` | 4 |
| V3 | a new call id, the id the call was first given | `memory not found or not visible from this project: mem_bf93dd80...` (ticket #2326 is open on it) | 4 |
| V4 | the other harness | `memory not found or not visible from this project: mem_bf93dd80.... A call with this tool-call id has already written mem_ad23d25b.... That write could not be matched with this request; a secret that is masked in the stored text is one cause. Read mem_ad23d25b... with eidnara_memory get before you write again.` | 4 |
| V5 | the person's name now set | as V4 | 4 |
| V6 | another text | as V4 | 4 |
| V7 | another reason alone | as V4 | 4 |
| V8 | nothing, but the memory it wrote has been archived since (A1) | `memory not found or not visible from this project: mem_bf93dd80...` | no change |

## 3. `eidnara_memory` archive, the retirement (`records/tool-archive-1.txt`, `records/restart-2.txt`)

Base: Pi, `sess-3`, `call-20`, target `mem_ad23d25b...`, reason "the staging database is gone".

| Cell | Changed | Answer | Count |
| --- | --- | --- | --- |
| A1 | (first send) | `"outcome":"applied"` | 3 |
| A2 | nothing | `"outcome":"already applied"` | 3 |
| A3 | a new call id | `memory not found or not visible from this project: mem_ad23d25b...` (ticket #2326) | 3 |
| A4 | the other harness | as A3 | 3 |
| A5 | the person's name now set | as A3 | 3 |
| A6 | another reason | `"outcome":"already applied"` | 3 |
| A7 | the daemon ended and started again | `"outcome":"already applied"` | no change |

## 4. A session whose tool calls all carry one id (`records/tool-repeat-id-1.txt`, `records/restart-2.txt`)

| Cell | Call | Answer | Count |
| --- | --- | --- | --- |
| Z1 | Pi, `sess-9`, id `0`, create A | `"outcome":"applied"`, `mem_1f3e8134...` | 4 |
| Z2 | id `0`, create B (another rule) | `Error: The operation key was already used.` | 4 |
| Z3 | id `0`, create B once more | the same | 4 |
| Z4 | id `0`, revise A | the same | 4 |
| Z5 | id `0`, archive A | the same | 4 |
| Z6 | id `call-x`, create B | `"outcome":"applied"`, `mem_810b3775...` | 5 |
| Z7 | an empty id at the tool's body, create C | `"outcome":"applied"` (the wrappers of Pi and OpenCode refuse an empty id ahead of the body: "eidnara_memory mutation requires a stable tool-call identity.") | 6 |
| Z8 | OpenCode's actor, `ses_oc9`, id `0`, create A | `"outcome":"applied"` | 7 |
| Z9 | id `0`, create B | `Error: The operation key was already used.` | 7 |
| Z10 | Z2 again behind a restart of the daemon | `Error: The operation key was already used.` | no change |

## 5. The same in real Pi and in real OpenCode

`packages/e2e-tests/tests/repeated-tool-call-id-pi.test.ts` and `repeated-tool-call-id-opencode.test.ts`: one session
of Pi 1.10.0 or of OpenCode 1.19.6, the repository's mock provider, two turns, each with one tool call that the
provider names `0`. "Tip": the plugins built from the source of `e5bbd3833`. "Prototype": the plugins built from the
branch (`e91ca4b1d` for Pi: a call whose id already has a result on the session's branch is a later execution;
`2bc88232c` for OpenCode: a call is named by its id and the message that made it). Three runs of three in each cell
that names a test. Records: `records/e2e-pi-repeat-fail-run*.txt`, `records/e2e-pi-repeat-prototype-run*.txt`,
`records/e2e-opencode-repeat-fail-run*.txt`, `records/e2e-opencode-repeat-prototype-run*.txt`,
`records/e2e-what-the-provider-is-sent.txt`, `records/e2e-note-repeat-id.txt`.

| Cell | Harness, what the turns do | Tip | Prototype |
| --- | --- | --- | --- |
| P1 | Pi, turn 1: `eidnara_memory` create A | `"outcome":"applied"` | the same |
| P2 | Pi, turn 2: `eidnara_memory` create B | `Error: The operation key was already used.`; the store holds 1 memory of 2 (`records/e2e-pi-repeat-count.txt`, a run of an earlier form of the test); test fails 3 of 3 | `"outcome":"applied"`, an id of its own; test passes 3 of 3 |
| P3 | Pi, turns 1 and 2: Pi's own `bash`, `echo one` and `echo two` | both run; the provider is sent 1 `tool_result` of 2, and the daemon's log holds `duplicate_tool_use_id ... first_id=0 ... action=drop_later`; test fails 3 of 3 | the same; test fails 3 of 3 |
| P4 | P3 with Eidnara's `enabled` set to `false` | the provider is sent both pairs | not run |
| P5 | P3 under the ids `a1` and `a2` | the provider is sent both pairs | not run |
| P6 | Pi, turns 1 and 2: `eidnara_note` write of note one and of note two; turn 3: read | `Saved session note #1.` twice; the read lists note one alone; test fails 3 of 3 | `Saved session note #1.`, `Saved session note #2.`; the read lists both; test passes 3 of 3 |
| P7 | P6 under the ids `n1` and `n2` | `Saved session note #1.`, `Saved session note #2.`; both listed | not run |
| C2 | OpenCode, turns 1 and 2: `eidnara_memory` create A, then B | `Error: The operation key was already used.`; test fails 3 of 3 | `"outcome":"applied"`; test passes 3 of 3 |
| C3 | OpenCode, turns 1 and 2: OpenCode's own `bash` | the provider is sent both pairs (`"resultsSentToProvider":2`); test passes 3 of 3 | the same |
| C6 | OpenCode, turns 1 and 2: `eidnara_note` write; turn 3: read | `Saved session note #1.` twice; the read lists note one alone; test fails 3 of 3 | `Saved session note #2.`; the read lists both; test passes 3 of 3 |

## 6. `/eidnara-memory-mark`, the person's own mark (`records/mark-1.txt`)

Base: Pi, `sess-k`, `mark_stale mem_72e4d22b... --yes`. Commit numbers are those the answers print as "Receipt #".

| Cell | Changed | Answer (first lines) | Commit written |
| --- | --- | --- | --- |
| K1 | (first send) | `Applied` ... `Disposition active -> stale` ... `Receipt #12.` | 12 |
| K2 | nothing (the same session) | `Unchanged` ... `is stale already, so mark_stale changes nothing. Nothing was written.` | none |
| K3 | another session (`sess-k2`) | `Applied` ... `Disposition stale -> stale` ... `Receipt #13.` | 13 |
| K4 | the other harness, the same session id | `Applied` ... `Disposition stale -> stale` ... `Receipt #14.` | 14 |
| K5 | the person's name now set | `Applied` ... `Disposition stale -> stale` ... `Receipt #15.` | 15 |
| K6 | `explicit_reject` of the same memory | `Applied` ... `Disposition stale -> rejected` ... `Receipt #16.` | 16 |
| K7 | K6 again, the same session | `Unchanged` ... `is rejected already` ... `Nothing was written.` | none |
| K8 | K6 from the other harness, another session | `Applied` ... `Disposition rejected -> rejected` ... `Receipt #17.` | 17 |

## 7. `eidnara-host gateway --seed`, the operator's statement (`records/seed-1.txt`, `records/restart-2.txt`)

Base: `{"workspace":"ws-a","directory":<alpha>,"existing_project":true,"write":{"put":{"name":"n1","memory":{...
"summary":"the harbor opens at six"...}}}}`. On the first data root of the seat, which held nothing else.

| Cell | Changed | Standard output or error | Status | Count |
| --- | --- | --- | --- | --- |
| S1 | (first send) | `{"object_id":"mem_bc647286...","revision":1}` | 0 | 1 |
| S2 | nothing | the same line | 0 | 1 |
| S3 | one more space inside the text | `seeding rejected (invalid: operation_key_reused); nothing was written` | 1 | 1 |
| S4 | another workspace name, the same project | the line of S1 | 0 | 1 |
| S5 | the directory through a symbolic link | the line of S1 | 0 | 1 |
| S6 | a subdirectory of the checkout | the line of S1 | 0 | 1 |
| S7 | the members in another order | the line of S1 | 0 | 1 |
| S8 | an `author` added | `{"object_id":"mem_55309de3...","revision":1}` (a second memory, as the README says of a name under an author) | 0 | 2 |
| S9 | `existing_project` false | `{"object_id":"mem_6b2e277b...","revision":1}` (the workspace's own memory) | 0 | 1 of its own |
| S10 | a new name, the same text | `{"object_id":"mem_2e2e175a...","revision":1}` | 0 | 3 |
| S12 | S1 on the second data root, then again behind a restart of the daemon | the same line both times | 0 | no change |

## 8. `eidnara-host workspace erase-record` (`records/erase-1.txt`)

| Cell | Changed | Output | Status |
| --- | --- | --- | --- |
| E1 | (first send, `--key mem_810b3775... --operator op-1`) | `{"joined":[],"state":"done"}`, and on standard error "the erase is applied; it does not reach ..." | 0 |
| E2 | nothing | the same two lines | 0 |
| E3 | another operator id | the same | 0 |
| E4 | `--principal ada` added | the same | 0 |
| E5 | the directory through the symbolic link | the same | 0 |
| E6 | another workspace name | the same | 0 |
| E7 | the create that wrote the erased memory, delivered again (`sess-9`, `call-x`) | `Error: The operation key was already used.` | - |
| E8 | the same words as a new call | `"outcome":"applied"`, a new memory | - |

The store's commit log (`records/store-commit-log.txt`) holds three erase commits, 18 to 20, for the six sends.

## 9. The contract's `write` at the gateway (`records/gateway-write-1.txt`)

| Cell | Sent | Answer |
| --- | --- | --- |
| G1 | a Bind of versions 1 and 2 whose `operations` lists `write`; then a `put` under `write_id` `wid-0001`; then the same `put` again | Bind: `"capabilities":[{"source":"memory","operations":["find","read"],...}]`; both writes: `{"request_id":"w1","outcome":"denied"}`, `{"request_id":"w2","outcome":"denied"}` |

## 10. What an operator can read of a resend

| Surface | What it holds of the sends that were absorbed or refused on the second data root (sections 1 to 4, 6 and 8) | Where |
| --- | --- | --- |
| the daemon's log | 0 lines on any write, replay or refusal: the log holds the two lines of each start. On a fresh root, one create, three replays and three refusals for a used key (cells O1 to O7) left those two lines and 1 row of the commit log | `records/operator-view-1.txt`; `records/restart-2.txt`, last lines |
| the store's commit log | no row for an absorbed or a refused send; for an applied one the actor (`agent:pi`, `agent:opencode`, `user:pi`, `user:opencode`, `operator`), the cause (the tool-call id, the mark's line) and the second | `records/store-commit-log.txt`, read with `sqlite3` from a copy of the store; no command of the product prints it |
| `/eidnara-memory-mark show <id>` | "No source is kept: the memory tool or a gateway wrote this memory." and "This answer says no time" | `records/show-list-1.txt` |
| `eidnara-host workspace show` | the count of memories | every cell above |

## 11. Across harnesses, the plain case (`records/cross-harness-1.txt`)

The tool's body and the mark command's own answer, on a fresh data root; one process a call. Here the statement was
met in every cell.

| Cell | Call | Answer | Count |
| --- | --- | --- | --- |
| X1 | Pi writes a memory (`sess-x1`, `call-a`) | `"outcome":"applied"`, `mem_d51d5690...` | 2 |
| X2 | OpenCode corrects it (`ses_x2`, `call-b`) | `"outcome":"applied"`, new id `mem_9f0c1d2e...` | 2 |
| X3 | Pi reads it under the id it wrote | the corrected text, and the note "mem_d51d5690... is an earlier version of mem_9f0c1d2e...; this answer is for the newest." | 2 |
| X6 | OpenCode's correction delivered again (`ses_x2`, `call-b`) | `"outcome":"already applied"` | 2 |
| X7 | Pi retires the newest version | `"outcome":"applied"` | 1 |
| X8 | OpenCode reads both ids | `"memories":[]`, both ids under `missingObjectIds` | 1 |
| X11 | a second memory written in Pi and corrected in OpenCode; the person marks it stale in Pi under the first id | `## Eidnara Memory: Not Applied` ... `is an earlier version of ...; this answer is for the newest.` ... `Nothing was written. To mark the newest version, run:` and the command's line, as the README's line 1300 says | 2 |

Cell X4 of the record is the same mark through the rig's first form, which printed the raw outcome
(`invalid:not_found`) and not the command's own answer; X11 replaces it.

## 12. The daemon's build profile under a repeated id (`records/e2e-pi-repeat-debug-daemon.txt`, `records/e2e-opencode-repeat-debug-daemon.txt`, `records/e2e-pi-bash-debug-daemon-log.txt`)

One run each of the two test files against a debug build of the daemon of the same commit, with the plugins of the
branch's head.

| Cell | What | Seen |
| --- | --- | --- |
| D1 | Pi, the `bash` test | passes: the provider is sent both pairs. The daemon's log holds `duplicate_tool_use_id ... action=drop_later` and then `eidnara-host handler callback panicked (details redacted)`: the debug build asserts, the pass fails, and Pi sends its own messages |
| D2 | Pi, the memory and the note test (prototype) | pass |
| D3 | OpenCode, all three tests (prototype) | pass |
| D4 | Pi, four turns of `bash` under the ids `0`, `0`, `0`, `other`, release build (`records/e2e-pi-bash-four-turns.txt`) | the request behind the fourth call holds the first turn's pair and the fourth's; the second and the third turn's pairs are absent; the log counts `duplicates=1`, then `duplicates=2` |
| D5 | Pi, one answer with two calls of `bash` named `c1|i1` and `c1|i2`, release build, three runs of three (`records/e2e-pi-shared-call-part-run*.txt`, `records/e2e-split-ids.txt`); the fourth test of the Pi file | the provider is sent the call `c1|i1` and the results `c1|i1` and `c1|i2`: the second call is left out and its result is sent without it; the log holds `duplicate_tool_use_id ... first_id=c1 ... action=drop_later`; test fails 3 of 3 |
| D6 | D5 under `c1|i1` and `c2|i2`; D5 with `enabled: false`; D5 against a debug build | both calls and both results are sent in each |

## 13. Seven test files of the tree at the branch's head (`records/e2e-existing-memory-tests-at-head.txt`, `records/e2e-existing-note-reduce-tests-at-head.txt`)

One run each with the prototype's plugins and the release fixture.

| Files | What they drive | Result |
| --- | --- | --- |
| `tests/memory-epoch-pi.test.ts`, `tests/memory-epoch-opencode.test.ts`, `tests/command-run-opencode.test.ts` | the memory tool and the mark command in real Pi and OpenCode | 7 pass, 1 skipped by its own condition, 0 fail |
| `tests/rust-eidnara-reduce-roundtrip.test.ts`, `tests/pi-smoke.test.ts`, `tests/other-root-reads-pi.test.ts`, `tests/opencode-own-compaction.test.ts` | a history edit by `eidnara_reduce`, notes, and OpenCode's own compaction | 24 pass, 3 skipped by their own condition, 0 fail |

The unit suites of the two plugin packages at `2bc88232c`: 7,409 pass with 2 skipped, and 1,739 pass.
