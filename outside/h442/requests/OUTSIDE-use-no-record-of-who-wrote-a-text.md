OUTSIDE use: no record of the property catalogs states who wrote a text, and no catalog names a test that holds it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h442 (use, ergonomics; O5.3), the contributor's seat. Build: `origin/main` at `a90cd67be2d2ec8029f524eb1fc65c46e6cacf3f`, x86_64 Linux, 31 December 2026. The second half of O5.3 reads "a user instruction stays distinct from untrusted tool output". I looked for the place where an engineer who has to change that rule learns what it is and which check holds it, with the contributor documents alone.

### Where the rule stands in the code (found with `rg`, not through a document)

| place | what it decides |
|---|---|
| `crates/daemon/src/harness_sources.rs`, `admission_rule` (line 2586) | the class a captured text is admitted under: a tool's string `(TrustedToolResult, ToolUntrustedOutput)`, a user's message `(ExplicitUser, UserExplicit)`, a user's message whose record says nobody typed it `(UntrustedRepoText, RepoUntrustedText)` |
| the same file, `pi_not_typed` (line 462) | reads `"userTyped": false` beside a Pi row |
| `crates/daemon/src/memory_capture.rs`, `is_user_source` (line 4345) | whether a queued text is the user's: a Pi row under a reserved id, and the output of a Pi shell line, which Pi stores under the role `user`, are not |
| `crates/daemon/src/transform.rs`, `is_typed_message` (line 8649) | whether a message is served again beside a fold as what the user typed |
| `packages/pi-plugin/src/transform/pi-transform.ts`, `entryRow` | puts `userTyped: false` on a row whose stored text the plugin does not offer as typed |
| `packages/opencode-plugin/src/shared/memory-capture.ts`, `typedMark`, `markOpenCodeUntypedParts` | the `eidnara-typed` record on an OpenCode text part |

### What the documents hold of it

```
name                        under docs/properties   in every other document (docs/*.md, README.md, AGENTS.md, REVIEW.md)
admission_rule              0                       0
ToolUntrustedOutput         0                       0
tool_untrusted_output       0                       0
RepoUntrustedText           0                       0
UntrustedRepoText           0                       0
TrustedToolResult           1                       0
is_user_source              0                       0
is_typed_message            0                       0
typedMark                   0                       0
entryRow                    0                       0
markOpenCodeUntypedParts    0                       0
piUserOffer                 0                       0
userTyped                   6                       23 (all in docs/host-wire-protocol.md)
eidnara-typed               1                       9  (all in docs/host-wire-protocol.md)
```
(`rg -o -- <name> docs/properties | wc -l` and the same over `docs/*.md README.md AGENTS.md REVIEW.md`.)

- No record under `docs/properties/` (`rg -n '^### ' docs/properties -g catalog.md` lists the records) has the admission rule, the Pi row's mark or the OpenCode part's mark as its guarantee. The six mentions of `userTyped` stand in `summary-supersession/existing-checks.md` and one evidence file, where the mark is a detail of another property (which words a summary's claim may quote). The records that name `ExplicitUser` are those of `contradiction-report`, about the class of a person who files a dispute through `kernel.commit`, a different road.
- The one document that states the rule is `docs/host-wire-protocol.md`. Its sentence on the Pi row, "the text of a row with `\"userTyped\": false` is admitted as untrusted repository text, with or without a `typedLine`", stands in line 4310, one table cell that is 7,839 characters and some 26 sentences long, the longest line of the document (19 of its lines are over 3,000 characters). The class names that the code and the store use (`tool_untrusted_output`, `repo_untrusted_text`, `user_explicit`, `trusted_tool_result`) stand in no document outside `docs/properties/`.
- The scoped guide of the package that holds OpenCode's side, `packages/opencode-plugin/AGENTS.md`, is 51 words about the TUI's compiled files. `packages/pi-plugin` and `crates/daemon` (`lib.rs` 64,240 lines, `transform.rs` 38,694, `memory_capture.rs` 26,313) have no scoped guide, and the root `AGENTS.md` names none for them.

### What holds the rule today: the tests, and no document leads to them

I planted one wrong line at a time and ran the documented checks (the plugins: the `check:repo` steps of the two packages; the daemon: its tests as CI runs them, `cargo nextest run --profile ci --locked -p daemon`, without seven binaries that run alone for minutes, 8,156 of 8,341 tests; the unchanged tree: 8,156 passed in 378.4 s). Each defect is a patch file under `outside/h442/defects/` on the branch `eid-outside/eid-1/outside-h442-ergonomics`.

| defect | refused by | first failing line, word for word | failing tests whose name stands under `docs/` |
|---|---|---|---|
| d09: `admission_rule` admits a tool's string as `(ExplicitUser, UserExplicit)` | 3 of 8,156 tests, 407.5 s behind a build of 180.8 s | `crates/daemon/tests/harness_sources.rs:2113` `mixed_sessions_create_pending_only_for_message_text`: "assertion `left == right` failed: SourceUnit { class: \"raw_tool_spans\", ... left: (ExplicitUser, UserExplicit) right: (TrustedToolResult, ToolUntrustedOutput)" | 1 of 3, as a witness of another property (`cited-capture-anchors`, the identity of a message's descriptor) |
| d10: the arm for a message nobody typed is gone, so its text is admitted as the user's | 26 of 8,156 tests, 399.9 s behind a build of 189.1 s | 23 tests of `memory_reviewer_switch_tests` (`a_commands_body_neither_replaces_a_statement_nor_reads_as_the_users`, `a_templates_body_neither_replaces_a_statement_nor_reads_as_the_users`, ...), `source_capture_tests::a_pi_rows_record_decides_a_new_units_class_and_not_the_rest_of_the_response`, and two of `harness_sources` | 1 of 26 (the same one) |
| d08b: a Pi row whose record offers nothing goes out without `userTyped: false` | 7 of 1,830 tests of Pi's plugin, 95.3 s | `index-session-release.test.ts:8377`: `expect(atEntry.row?.userTyped).toBe(false)` "Received: undefined" | 0 of 7 |
| d11: OpenCode's plugin offers a message a part of which is marked not typed | 9 of 7,808 tests of OpenCode's plugin, 248.1 s | `memory-capture.test.ts:1685`, "offers nothing for a message a part of which is marked not typed, ahead of a command line" | 0 of 9 |
| d13: OpenCode's plugin leaves the parts of a message nobody typed unmarked | 5 of 7,808, 259.4 s | `memory-capture.test.ts:1706`: `"eidnara-typed": false` expected, `"/release v2"` received | 0 of 5 |

So the statement was held in each of these five cases: a wrong line was refused, and the refusal's words name the classes or the mark. What is missing is the way there. Of the 50 tests that refused these five defects, the names of 2 stand anywhere under `docs/` (one test, twice), and as witnesses of a property about something else. An engineer who changes `admission_rule` learns from no document that three tests of 8,156 hold the line between a tool's output and the user's words, nor which of the package's 156 test binaries to run first (`crates/daemon/tests/harness_sources.rs`, and the unit tests `source_capture_tests` and `memory_reviewer_switch_tests`) in the place of the six and a half minutes of the whole package behind a build of three.

### Sentences of the documents that this contradicts

- `README.md`, "Repository layout": "`docs/properties/` | property catalogs with their evidence". For this half of O5.3 the catalogs hold no property and no evidence.
- `docs/properties/README.md`: "Catalogs state what a subsystem must always hold". The subsystem `daemon` has seven areas there (`decisions`, `facade`, `handlers`, `history_summarizer`, `interpretation-layer`, `rendering`, `transform`), and the 1,193 record headings of all the catalogs together hold none that states what capture must always hold about who wrote a text.

### What I would change

- Add one record for the admission rule to an existing part (`cited-capture-anchors` already cites `harness_sources.rs`, or `daemon/interpretation-layer`): the guarantee in one sentence (a tool's string is never admitted as `(ExplicitUser, UserExplicit)`; a user's message whose record says nobody typed it is admitted as untrusted repository text), `Check: always`, and as existing checks the tests of the table above in the `file#name` form. One more for the plugins' marks, naming the Pi group "Pi user rows carry the plugin's record that it does not offer them as the user's" and the OpenCode tests of `memory-capture.test.ts`.
- Break the cell of `docs/host-wire-protocol.md` line 4310 into a list under the table, one rule a line, so that the sentence on `userTyped` can be found and cited. The file's digest is pinned (`wire_digest`), so this is a change of the wire document with its peers and no silent edit.

### Limits

One host, one commit, each defect once. The seven binaries left out of the daemon's run (`search_projection_soak`, `portable_build`, `lifecycle_status_query`, `lifecycle_cli`, `portable_gateway_full_volume_log`, `finish_behind_a_refused_log_write`, `host_power_cut_states`, and the `at_the_daemons_bound_` tests of `portable_gateway`) were not run for a defect; a full run of the unchanged tree had 8,006 tests passed and none failed when I stopped it after 17.7 minutes with 239 not yet run. "No record" is a search for the names above and a reading of the record titles, not a reading of every record's text: a record that states the rule in other words and names none of these functions would have escaped me. Three more defects of this half on the daemon's side (`is_typed_message`, `is_user_source`) were still running when this was filed; their rows are in `OUTSIDE-use-table-2.md`.

### Added 15:24 UTC: the three defects of this half that were still running

| defect | refused by | first failing line, word for word | failing tests whose name stands under `docs/` |
|---|---|---|---|
| d12: `is_typed_message` (`transform.rs`) takes text nobody typed as typed, so it is served again beside a fold as the user's message | 2 of 8,156 tests, 397.3 s behind a build of 209.3 s | `transform::latest_words::only_what_a_person_wrote_is_carried`, `latest_words.rs:439`: "assertion `left == right` failed: Nothing 2 {\"id\":\"x\",\"message\":{\"content\":[{\"text\":\"Peel each plum by hand.\",\"type\":\"text\"}],\"role\":\"user\",...},\"userTyped\":false} left: Some(2) right: None" | 0 of 2 |
| d14: `is_user_source` (`memory_capture.rs`) no longer tells the output of a Pi shell line, which Pi stores under the role `user`, from the user's message | 3 of 8,156, 403.5 s behind 201.0 s | `memory_capture::tests::a_pi_bash_execution_is_not_the_users_statement`, `memory_capture.rs:12202` | 0 of 3 |
| d15: `is_user_source` no longer leaves out a row under Pi's reserved id (an extension's message, a summary) | 2 of 8,156, 410.6 s behind 173.1 s | `memory_capture::tests::a_pi_row_with_a_reserved_id_is_not_the_users_statement`, `memory_capture.rs:12084` | 0 of 2 |

With these the half has eight planted defects (d08b, d09, d10, d11, d12, d13, d14, d15), each refused, by 57 tests together, of which the names of 2 stand under `docs/` (one test, twice). `outside/h442/proposed-record.md` on the seat's branch is one record for the daemon's admission rule in the schema of `METHOD.md`, as it could stand; each of its nine `file#name` citations names a definition by the reader of `scripts/check-doc-anchors.ts`. It is in no catalog.
