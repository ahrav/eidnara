OUTSIDE use: twelve of fifteen `bad_request` answers of `transform` name no member, two name Rust types the document does not hold, and four malformed marks draw `ok` with no word

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h365 (use, ergonomics; O5.3). Build: `origin/main` at `f3f162da0e5cff24c507b4abe6bf6440f40de00e`, the daemon as the example `direct_host_fixture`, x86_64 Linux. In the seat of an engineer who writes or changes a consumer with `docs/host-wire-protocol.md` alone, I took the one valid body that Section 7.10.3's table gives (three rows, profile `pi`) and spoiled one member at a time: 39 probes, one session each, each answer read word for word (case `errors`, `packages/e2e-tests/outside-h365/run.ts` on `eid-outside/eid-1/outside-h365-ergonomics`).

**Count.** 29 probes drew an error, 10 an answer. By code: `bad_request` 15, `invalid_params` 8, `unknown_serializer_profile` 2, and one each of `transform_base_revision_missing`, `session_mismatch`, `transform_failed`, `unrecognized_request_shape`. Each code is the one that Section 7.10.4's table gives for its cause, where the table names the cause: no run contradicts the table.

**The two voices.** The eight `invalid_params` and the hand-written refusals say what is wrong and where, for example:

```
transform requests must name their input snapshot with base_revision
transform requires boundary: null or {mid, sequence}
pi native message 0 has role "system", outside the roles a Pi context event carries
pi native message 0 (user) must carry a host entry id
message id "m1" appears twice in the window
serializer_profile pi carries its window in native_messages, not messages
the window does not start at the declared boundary "m32"
```

The fifteen `bad_request` are the text of the decoder's own error (`crates/daemon/src/lib.rs:10868`: `serde_json::from_value(request)`, then `message: e.to_string()`), and a value read from a tree carries no place:

| probe | the member spoiled | the message, word for word | names the member |
|---|---|---|---|
| e03 | `base_revision: ""` | revision is empty | no |
| e04 | `base_revision` of 129 bytes | revision is 129 bytes; limit 128 | no |
| e05 | `base_revision: 7` | invalid type: integer `7`, expected a string | no |
| e07 | `boundary: 5` | invalid type: integer `5`, expected struct BoundaryAnchor | no |
| e08 | `boundary.sequence: 1.5` | invalid type: floating point `1.5`, expected i64 | no |
| e09 | `boundary` without `mid` | missing field `mid` | the inner one |
| e13 | `render_config` absent | missing field `render_config` | yes |
| e14 | `render_config: 3` | invalid type: integer `3`, expected a string | no |
| e15 | `session_id` absent | missing field `session_id` | yes |
| e18 | `native_messages: "rows"` | invalid type: string "rows", expected a sequence | no |
| e26 | `memory_enabled: "no"` | invalid type: string "no", expected a boolean | no |
| e27 | `suffix_follows: "yes"` | invalid type: string "yes", expected a boolean | no |
| e28 | `usage: "much"` | invalid type: string "much", expected struct ModuleUsage | no |
| e29 | `previous_output_revision: 12` | invalid type: integer `12`, expected a string | no |
| e30 | `previous_output_revision` of 129 bytes | revision is 129 bytes; limit 128 | no |

12 of 15 name no member of the request. e04 and e30 are one text for two members, and so are e05, e14 and e29 (but for the digit), and e26 and e27 (but for the word). `BoundaryAnchor` and `ModuleUsage` are names of Rust types; `grep -c 'BoundaryAnchor\|ModuleUsage' docs/host-wire-protocol.md` prints 0. The table of Section 7.10.3 has 59 members, 5 of them required, so "expected a string" sends the engineer through the table member by member. The document says of the code only "a body that does not decode as a transform request" and "A body that fails decoding receives `bad_request` whatever else it carries", which is true of each of the fifteen.

**Four malformed marks that draw `ok`.** Section 7.10.3 gives a consumer three members to say what the user typed (`userTyped`, `typedLine`, `typedAt`), with "`false` is the member's only value". A row that breaks the rule "contributes no source and is counted as an adapter refusal". The answers to the pass:

```
e34  userTyped true on a user row            -> status ok, action HARD, committed true
e35  userTyped false on an assistant row     -> status ok, action HARD, committed true
e36  typedLine without userTyped             -> status ok, action HARD, committed true
e37  typedAt a string                        -> status ok, action HARD, committed true
```

With source capture on (case `marks`: eighteen rows in one pass, among them `"userTyped": true`, `"userTyped": "false"`, a `typedLine` with no `userTyped`, and a row without `type`), the pass answered `ok`, the four rows left no source (no descriptor of m5, m7, m13 or m17 among the thirteen that the fixture lists), and the one trace is a number: `adapter_refused` went from 0 to 4. Section 7.6 says of that block "Every field is content-free: a count", and its counters "start at zero when the daemon starts". So a consumer that sends `"userTyped": true` for each typed row, which the member's name invites, loses each of the user's typed messages as a source, is answered `ok` at every pass, and can learn of it only from a count without a session, a row or a reason, in `host.status`. An unknown member is ignored by the document's own rule ("Unknown fields are ignored and never read"), so a misspelled `previous_output_revision` (probe e32 sent `applied_output_revision`) draws `ok` as well.

**Other answers beside the document.** `native_messages` absent answers `ok` ("empty when absent", e17). A field named `v` is ignored (e31), as 7.10.3 says, while `transform.boundary` of the same family refuses it, as 7.10.2 says (`invalid_params`: transform.boundary does not accept "v"). A window that ends on a tool result without its call answers `transform_failed`, "wire: tool_result call-1 at m2#0 has no adjacent tool_call" (e33, and case s02 behind two folds, twice, with the stored segments unchanged); the tool pairing rule of 7.10.3 says "the daemon refuses a window holding a result with no such call" and does not say by which code, and the table's own words for this code are "the pass itself failed", "decided after the pass runs", which read as a fault of the daemon and not of the window.

**To run it again.**

```
git fetch origin eid-outside/eid-1/outside-h365-ergonomics && git checkout FETCH_HEAD
export PATH=/opt/node/line-24/bin:$PATH
bun install --frozen-lockfile
cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked
bun run --cwd packages/shm-native build:native && bun run build
cd packages/e2e-tests && H365_SCRATCH=$(mktemp -d "$TMPDIR/h365.XXXXXX") bun outside-h365/run.ts errors marks
jq -r '.notes[] | fromjson | "\(.probe) | \(.name) | \(.error.code // .answer.status) | \(.error.message // "")"' "$H365_SCRATCH"/out/cases/errors.json
jq -r '.notes[]' "$H365_SCRATCH"/out/cases/marks.json | grep -o '"adapter_refused":[0-9]*'
```

The seat's own records: `outside/h365/out/cases/errors.json` and `marks.json` on the branch.

**Limits.** The profile `pi` alone, the fixture daemon, three runs with the same 39 answers. The probes are those a first consumer makes; the paging members, the lineage members and the prompt-surface members were not spoiled. Whether the shipped plugins can send any of these is not the question here: they are written beside the daemon, and the seat is that of the next engineer who is not.

**What I would change.** (a) Name the member in a decode refusal: the handler already parses the body into a tree before the typed decode, so a walk of the request's top-level members against their expected kinds ahead of `from_value`, as is done for `boundary` ("transform requires boundary: null or {mid, sequence}"), gives "base_revision: expected a string of 1 to 128 bytes, got a number" with no new dependency; `serde_path_to_error` would give the same for one. (b) Say `boundary` and `usage` where the decoder says `struct BoundaryAnchor` and `struct ModuleUsage`. (c) For the marks, either answer the pass with a member that counts the rows refused in this window (the adapter already counts them for `adapter_refused`), or refuse a `userTyped` that is not `false` as `invalid_params`, as a row of the role `system` is refused: a mark that decides whether text is the user's own should not fail silently toward "no source". (d) One line in Section 7.10.4's table for the tool pairing rule's code.
