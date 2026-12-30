OUTSIDE use: the wire document on when a pass edits history: one sentence that three runs contradict (the first fold comes at 0.5 percent of the window), and nine facts a consumer had to take from outside the document

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h365 (use, ergonomics; O5.3). Build: `origin/main` at `f3f162da0e5cff24c507b4abe6bf6440f40de00e`, the daemon as the example `direct_host_fixture`, x86_64 Linux. A consumer of `transform` written from Sections 7.10.3 to 7.10.5 of `docs/host-wire-protocol.md` (`packages/e2e-tests/outside-h365/` on `eid-outside/eid-1/outside-h365-ergonomics`). The engineer who changes a consumer has to know when the daemon will edit the history that his harness sends: that is what "an applied edit" of O5.3 rests on.

**1. The sentence that the runs contradict.** Section 7.10.4 (line 4275): "The rendered boundary moves only on a pass that renders, a `HARD` or a `SOFT` that extends coverage, and the scheduler defers both while context pressure is low, so a turn of many small messages can publish history segments that stay above the rendered coverage." The next sentence names one exception: a window that "has reached the window cap (800 blocks or 32 MiB of CK block bytes)" runs `HARD` "whatever the context pressure".

Three cases with short messages (`message N body`, some 7 KiB for 400 of them), windows of 396 to 456 messages (below the cap of 800), and a count of tokens that is as low as a consumer can tell it:

| case | pass | window (messages) | `usage` told | `action` | `materialize_reason` | summarizer `fired` | answer `boundary` |
|---|---|---|---|---|---|---|---|
| s10 | 1 | 450 | none | HARD | first_render | true | null |
| s10 | 2 | 452 | none | HARD | coverage_fold | false | {"mid":"m250","sequence":1} |
| s10 | 3 | 205 | none | SOFT+ | - | false | {"mid":"m250","sequence":1} |
| s10b | 1 | 450 | 1,000 of 200,000 | HARD | first_render | true | null |
| s10b | 2 | 452 | 1,000 of 200,000 | HARD | coverage_fold | false | {"mid":"m250","sequence":1} |
| s10d | 1 | 396 | 1,000 of 200,000 | HARD | first_render | false | null |
| s10d | 2 | 398 | 1,000 of 200,000 | SOFT+ | - | false | null |
| s10d | 3 | 400 | 1,000 of 200,000 | SOFT+ | - | true | null |
| s10d | 4 | 402 | 1,000 of 200,000 | HARD | coverage_fold | false | {"mid":"m200","sequence":1} |
| s10d | 5 | 205 | 1,000 of 200,000 | SOFT+ | - | false | {"mid":"m200","sequence":1} |

In each case the pass behind the summarizer's first run rendered at once: `HARD`, `coverage_fold`, and `transform.boundary` listed `m250/1` (s10, s10b) or `m200/1` (s10d) behind it, with 0.5 percent of the window told, or nothing told, and the window at 402 to 452 of 800 blocks. Messages 1 to 200 of a session that fills half a percent of its model's window left the request for a summary. The firing itself is as the document says (7.10.4, the cold import of "a first pass whose window reaches half the window cap ... whatever the context pressure": the span before the newest 200 messages, in s10d at the pass whose window reached 400). The rendering is what the sentence above rules out. The cause stands in the code: `first_fold_due = loaded.core.boundary_id.is_empty() && store.has_history_segments(&req.session_id)` (`crates/daemon/src/transform.rs:5311`) is one of five terms of `hard_fold_requested` (`activation_gates`, line 8115: `first_fold_due || idle_ttl_fired || coverage_fold_due || external_revision_changed || project_memory_epoch_hard_due`), the daemon's "must-not-wait set". The document's sentence names one of them (the cap, a part of `coverage_fold_due`). The README is nearer to the build than the wire document here: "A first summary can start well before a session has filled what it may fill: Eidnara summarizes earlier turns once enough of them stand ahead of the newest ones." The later folds of the same sessions were deferred as the sentence says (s10 passes 3 and 4, s10d passes 5 and 6: `SOFT+`, the boundary unmoved).

**2. What the document does not say of the ordinary fold.** The member by which a consumer tells the pressure is specified to the byte (`usage`, with its fall-backs to `geometry` and to 200,000), and the count at which a pass then fires or folds is not in the document: `effective_execute_threshold` is one of two "numbers" in the request's table, the words "85 percent" do not occur, and the one threshold that the section states is "the emergency threshold of 95 percent". I took 60,200 of 70,000 from a test of the repository (`packages/e2e-tests/tests/summary-behind-a-lost-answer.test.ts`: "A run begins from 85 percent of the window on"). With that count told the same at every pass, each pass fired the summarizer and each next pass folded (case c01: five passes, four folds), also where no message had come (case c11: two passes with no new message, two more folds).

**3. The facts taken from outside the document** to write and watch the consumer, in the order in which I met them:

1. The transport and the binding of a route (the repository's host client; given up in the bet).
2. The members of an `AgentMessage`. Section 7.10.3 names the type and the seven roles and gives no member (`content`, `timestamp`, a `toolCall` block, `toolCallId`, the `command` and `output` of a bash execution). Taken from `packages/e2e-tests/src/pi-runner/rust-fixture.ts`.
3. The count of tokens at which an ordinary pass edits (point 2).
4. How to see the stored segments: `session.status` with `include_history_segments_after_seq: -1`. `grep -c include_history_segments_after_seq docs/host-wire-protocol.md` prints 0; the document speaks once of "the page of history segments of `session.status`" (line 4626) and never of the member that asks for it.
5. `transform_pass_id`, the one member that `transform.ack` asks for: 0 occurrences in the document; learned from the daemon's refusal.
6. That the members of a "context" of Section 7.8 stand beside `action` and not under a member of their own: "`retrieval.prepare` adds `action` ..." can be read both ways; the refusal settled it (`invalid retrieval.prepare: missing field `context_revision``).
7. What `committed` means (no definition; see the finding `OUTSIDE-use-no-confirmation`).
8. The members of "an OpenCode message" for the profile `opencode-aisdk` (`info`, `parts`, a part's `synthetic`): the document names the message and gives its `info.id` and `info.time.created` in passing.
9. The digest of a page. The paging rule of 7.10.3 says "each carrying the digest of its own content in `transform_page_digest`" and not which digest of which bytes. A reader's guess (SHA-256 of the page's array as JSON text) drew, for a first and for a final page, `authority_transform_page_digest_mismatch`: transform page content digest did not match the supplied digest (case `codes`); that code does not occur in the document (`grep -c digest_mismatch docs/host-wire-protocol.md` prints 0). The daemon takes SHA-256 over a canonical text of an object that holds the page's array under its member's name (`transform_page_content_digest`, `crates/daemon/src/lib.rs:18791`). So a consumer whose window does not fit one request cannot be written from the document.

**4. What held.** The required members of 7.10.3's table were enough for a first `ok` answer at the first try. In the runs these sentences held as written: the window rules for a declared and a `null` boundary; "the first message MUST be that mid" (`invalid_params`: the window does not start at the declared boundary "m32"); the recipe ("keep copies `count` whole values starting at `start`", "Omission deletes"), with which 93 outputs were built and none lost or doubled a message; "The consumer declares it on its next pass"; "A consumer that sent `null` and did not get this answer ... sends `null` again" (c03); the stale slice for an older listed boundary (c08); `boundary_unknown` "with no recipe ... and no `boundary` member" and the rediscovery through `transform.boundary` (c09); "a request that the daemon answered with an error goes out once more without a boundary", which also carried the consumer through a step back of the user ahead of its boundary (c12: `HARD`, `reconcile`, the later segments removed, the answer's boundary `m32/1`); `session_busy` for the third and fourth of four passes at once (s03, in each of three runs two `ok` and two `session_busy`); the cold import at half the cap; a window of 1,000 messages with no `suffix_follows` served and folded at the cap (s21); every row of the error table that was reached (39 probes).

**5. The size of what has to be read.** Sections 7.10.3 to 7.10.5 are lines 4202 to 4346 of the document: 145 lines and 60,018 bytes. The cell of `native_messages` in the request's table is one line of 7,839 characters and some 25 sentences; three lines of the three sections are longer than 3,000 characters. The rule that a consumer needs first (what to send, what comes back, what to do with it) is some ten sentences among them.

**To run it again.**

```
git fetch origin eid-outside/eid-1/outside-h365-ergonomics && git checkout FETCH_HEAD
export PATH=/opt/node/line-24/bin:$PATH
bun install --frozen-lockfile
cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked
bun run --cwd packages/shm-native build:native && bun run build
cd packages/e2e-tests && H365_SCRATCH=$(mktemp -d "$TMPDIR/h365.XXXXXX") bun outside-h365/run.ts s10 s10b s10d
jq -c '.exchanges[] | {n, rows: .window.rows, usage: .sent.usage, act: .answer.action, mr: .answer.materialize_reason, bnd: .answer.boundary}' "$H365_SCRATCH"/out/cases/s10d.json
```

The seat's own records: `outside/h365/out/cases/s10.json`, `s10b.json`, `s10c.json` (300 messages: no run, no fold), `s10d.json` on the branch.

**Limits.** The fixture daemon and its scripted summarizer; the profile `pi`; three runs of each case with the same actions and boundaries. A "block" was one short text message here; in a session with tool calls 400 blocks come sooner than 400 messages, which was not counted. What the shipped plugins tell the daemon as `usage` in a real session was not measured.

**What I would change.** (a) In 7.10.4, name the passes that do not wait in one list, as `activation_gates` holds them, the first fold of a session first, in the place of "the scheduler defers both while context pressure is low". (b) One sentence in 7.10.3 beside `usage` that says at which share of the soft limit an ordinary pass fires and folds, and what `effective_execute_threshold` does to it. (c) Name `include_history_segments_after_seq` where `session.status` is specified, and the members of the two native messages that the daemon reads, or point to the place that holds them; say how `transform_page_digest` is made, and name `authority_transform_page_digest_mismatch` in the table. (d) Put the ten sentences a consumer needs first ahead of the table, and break the `native_messages` cell into a subsection of its own.
