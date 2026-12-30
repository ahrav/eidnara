OUTSIDE use: the table of the bet, part 1: the consumer written from the wire document, sixteen cases of applying and declaring, and the three asks for a confirmation

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h365 (use, ergonomics; O5.3), 19:48 to about 21:30 UTC on 30 December 2026, host x86_64 Linux (96 cores), Bun 1.3.14, Node.js 24.24.0, Rust as `rust-toolchain.toml` pins it. Build: `origin/main` at `f3f162da0e5cff24c507b4abe6bf6440f40de00e`; `cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked`, `bun run --cwd packages/shm-native build:native`, `bun run build`. Branch with the consumer, the cases and the records: `eid-outside/eid-1/outside-h365-ergonomics`.

**The walk.** I sat in the seat of an engineer who must write or change a consumer of `transform` and has `docs/host-wire-protocol.md` alone. I read Sections 7.8 and 7.10.1 to 7.10.5 (lines 1060 to 1108 and 4186 to 4346) and wrote `packages/e2e-tests/outside-h365/consumer.ts` (some 290 lines) from them: the window by the window rules, the body by the request's table, the recipe by its paragraph, the boundary and the applied output's revision promoted as the response's table says. The transport, the route and the fixture daemon are the repository's (`HermeticHostStack`). The first body I sent drew `status: ok`. Then 27 cases (`run.ts`), each a daemon of its own with one session, each run three times; 26 of the 27 records have the same actions, boundaries, recipes, stored segments and error texts in all three runs, and the 27th (four passes at once) differs by which two of the four were busy. Behind each pass, and ahead of the consumer's next request, the rig asked `transform.boundary` (the rendered boundary and those below) and `session.status` (the stored segments). A session is 201 messages of some 2.4 KiB that grows by two a turn; the consumer tells 60,200 of 70,000 tokens, so the fixture's summarizer fires at each pass.

**Reading the columns.** "advances" is how often the newest anchor of `transform.boundary` changed in the case; "ahead" is how many of them stood there before the consumer had sent anything behind the answer that made them (a declared boundary, a named output, or any request at all); "applied" is how many answers the consumer published. `m32/1` is the pair `{"mid":"m32","sequence":1}`.

### A. Applying and declaring (Sections 7.10.3 to 7.10.5)

| case | what the consumer did | the document's sentence | what the daemon answered | passes / applied | advances / ahead | the sentence |
|---|---|---|---|---|---|---|
| c01 | applied each answer, declared its boundary, named its revision | 7.10.5: "The consumer declares it on its next pass" | 5 `ok`, all `committed: true`; boundaries null, m32/1, m64/2, m96/3, m128/4 | 5 / 5 | 4 / 4 | held |
| c02 | published no answer, declared nothing, named nothing; `boundary: null` each turn | 7.10.5: "A consumer that sent `null` and did not get this answer ... sends `null` again, and the daemon looks at each message from the first one on" | 6 `ok`, all `committed: true`; boundaries null, m32/1 ... m160/5; each recipe `insert(2), keep(input, k, n)` over the whole array | 6 / 0 | 5 / 5 | held; O5.3 not met in 5 of 5 |
| c03 | lost the answer of turn 2, then went on by the document | the same; 7.10.4: "That begins with the response that rendered it, also where the response was lost on its way" | turn 2 `HARD`, m32/1, `committed: true`; turn 3 on `null`: `SOFT`, m64/2, recipe `keep(input,64,141)` | 6 / 5 | 5 / 5 | held; O5.3 not met at turn 2 |
| c04 | declared each answer's boundary while its harness sent the raw array | 7.10.5 as c01; the document has no sentence that ties a declared boundary to an applied output | the five answers of c01, action for action and recipe for recipe | 5 / 1 | 4 / 4 | nothing to hold; O5.3 not met in 4 of 4 |
| c05 | named a revision the daemon never issued (`h365-never-issued-0001`) | 7.10.3: "the revision of the consumer's retained, applied output, when it offers one" | `ok`, `SOFT`, m64/2, the recipe of c01's third pass; no echo, no word | 4 / 4 | 3 / 3 | silent on a false name |
| c06 | named an older output of its own as the applied one | the same | `ok`, `SOFT`, m96/3, `keep(input,33,111)`; no echo | 4 / 4 | 3 / 3 | silent |
| c07 | never named an applied output | 7.10.3: `previous_output_revision` "optional" | the five answers of c01 | 5 / 5 | 4 / 4 | held |
| c08 | declared the oldest listed boundary (m32/1) with the newest at m96/3 | 7.10.4: "The rendered segment stands: the daemon slices the window at its end message and serves the rest (a stale slice)" | `ok`, `SOFT`, m128/4, `keep(input,97,81)` in the consumer's own coordinates | 6 / 6 | 5 / 5 | held |
| c09 | declared `m64/99`, rediscovered, sent again; then declared `m41/1` | 7.10.4: `boundary_unknown` "with no recipe (`operations` absent) and no `boundary` member"; "rediscovers through `transform.boundary`" | `{"status":"boundary_unknown","action":"BOUNDARY_UNKNOWN","committed":false,...,"row_version":0,"version":0}`; behind the rediscovery `ok`, m96/3; segments unchanged by the two refusals | 6 / 4 | 3 / 3 | held |
| c10 | sent the whole array under a declared boundary | 7.10.3: "the first message MUST be that mid"; 7.10.5: "goes out once more without a boundary" | `invalid_params`: the window does not start at the declared boundary "m32"; then on `null`: `ok`, m64/2 | 4 / 3 | 2 / 2 | held |
| c11 | sent one body twice (one `base_revision`), then two passes with no new message | 7.10.3: `base_revision`, "naming this attempt's input snapshot" | first send `HARD` m32/1; the same body again: `SOFT`, m64/2, another `output_revision`; then m96/3, m128/4 | 4 / 4 (+1 raw send) | 4 / 4 | the name binds nothing: one snapshot, two outputs |
| c12 | the user stepped back to message 40 and typed anew; the array no longer holds the boundary's message | 7.10.5: "goes out once more without a boundary"; 7.10.4: "a revert through the newest one that stands ... removes every later segment" | `invalid_params` (as c10), then `ok`, `HARD`, `materialize_reason: reconcile`, m32/1, `keep(input,32,9)`; stored segments 3 before, 2 behind | 6 / 5 | 4 / 4 (one of them the step back from m64/2 to m32/1) | held |
| s01 | behind one fold, told 5,000 of 200,000 tokens; named the applied output, a false one, none | 7.10.5: `previous_output_revision` "present exactly when the recipe keeps from the consumer's previous output" | 9 `ok`; no recipe kept from `previous` and no answer carried the member, also for an unchanged window with the true name (`insert(2), keep(input,1,87)` twice) | 9 / 9 | 3 / 3 | not contradicted, and never seen at work |
| s02 | behind two folds, a window that ends on a tool result without its call | 7.10.3: "the daemon refuses a window holding a result with no such call" | `transform_failed`: wire: tool_result call-gone at m206#0 has no adjacent tool_call, twice (declared and `null`); segments unchanged | 6 / 4 | 3 / 3 | held; the code is not named |
| s03 | four passes of one session at once | 7.10.1: "A lane holds at most one active pass and one waiting pass"; `session_busy` "carrying no recipe ... and `committed: false`" | two `ok` and two `{"status":"session_busy","action":"SESSION_BUSY","committed":false}` in each of three runs | 2 / 2 (+4 raw sends) | 2 / 2 | held |
| s21 | 1,000 short messages in one window, no `suffix_follows`, no usage told | 7.10.3: the window cap of 800 blocks; 7.10.4: a window at the cap "runs `HARD`, whatever the context pressure" | `ok` both times; the second `HARD`, `coverage_fold`, m600/1 | 2 / 2 | 1 / 1 | held |

Over the sixteen cases: 55 moves of the rendered boundary (54 forward and the one step back of c12), each of them standing in `transform.boundary` before the consumer had sent a request behind the answer that made it; in c02 and c04 nine of them were never applied by anyone. Every answer that folded carried `committed: true`. In the 93 outputs that the consumer built in the seat's 27 records, every host message of the window stood in the output or under a heading of the history block, and none stood twice.

### B. The three asks for a confirmation (case `confirm`, behind one fold)

| what was sent | the document | the answer, word for word |
|---|---|---|
| `retrieval.prepare`, the context's members beside `action: "replace"`, `edit_bytes: 100` | 7.8: "the three `retrieval.*` methods"; "Until the daemon installs an approved receipt limit set ... every `retrieval.*` method answers `{"kind":"terminal","terminal":"disabled"}`" | `{"kind":"terminal","terminal":"disabled"}` |
| `retrieval.prepare`, the context under a member `context` | 7.8: "`retrieval.prepare` adds `action` ..." | `invalid_params`: invalid retrieval.prepare: missing field `context_revision` |
| `retrieval.prepare`, `action: "append"` | 7.8: "`append` is not a class and is never gated" | `{"kind":"terminal","terminal":"disabled"}` |
| `retrieval.apply` | 7.8 | `{"kind":"terminal","terminal":"disabled"}` |
| `retrieval.confirm`, `applied_identity` equal to `forwarded_identity`, `outcome: "applied_replacement"` | 7.8: "only a confirm carrying the applied identity does" | `{"kind":"terminal","terminal":"disabled"}` |
| `retrieval.prepare` without `project_root` | 7.8: "the daemon's routed request envelope (`method`, `session_id`, `project_root`)" | `invalid_params`: retrieval.prepare requires project_root |
| `transform.ack` with `output_revision` | line 2849 names the method; no body anywhere | `bad_request`: transform delivery acknowledgement requires transform_pass_id |
| `transform.ack` with the output's revision as `transform_pass_id` | 0 occurrences of `transform_pass_id` | `{"ok":true,"updated":0}` |
| `transform.nack`, the same | the same | `{"ok":true,"updated":0}` |
| `transform.confirm` | not named | `unrecognized_request_shape`: no `method` or `kind` field matched a known request; got top-level keys: [method, output_revision, project_root, session_id] |

`set_edit_receipt_limits`, the one call that would turn `disabled` into an answer, is made by tests alone. The findings `OUTSIDE-use-no-confirmation` and `OUTSIDE-use-first-fold-at-half-a-percent` hold the reading of these two tables; part 2 holds the cases of when a pass edits, the 39 error probes, the marks and the prototype.
