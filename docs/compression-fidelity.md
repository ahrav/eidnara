# Compression fidelity evaluation

This document describes the boundary of the compression fidelity evaluation
as it exists today. The contract is the
[Compression Fidelity Contract](https://github.com/ahrav/eidnara/issues/707);
its milestones and tickets live in the issue tracker. The property catalog is
[`docs/properties/compression-fidelity/`](properties/compression-fidelity/README.md).

## What exists

### The corpus

`crates/daemon/testdata/compression-fidelity.json` is the oracle. It holds six
synthetic cases, C1 to C6, one per acceptance case in the contract:

| Case | Subject |
| --- | --- |
| C1 | A rejected design returns |
| C2 | An unconfirmed deployment, paired with an otherwise identical source that has a success receipt |
| C3 | A task-scoped constraint mentioned once, with an independently eligible project memory example |
| C4 | Repeated misleading recaps, with an auto-hint truncation scenario |
| C5 | A final state that differs from the plan, with an observed error and an inferred cause |
| C6 | Exact source bytes with a same-length successor revision |

Each case carries:

- **Sources.** Native OpenCode `MessageV2` records for one session each,
  restricted to `info.{id, sessionID, role, time}` and text or settled tool
  parts. A span addresses a block by its message ID and part index; the
  OpenCode source adapter identifies a text block the same way and a tool
  output by its parent message, call ID, result revision, and output block 0.
  A block's revision is the decimal millisecond timestamp the adapter
  publishes: `time.completed` for assistant text, `time.created` for user
  text, and `state.time.end` for a tool output. C6 adds a successor record
  that keeps the message ID and part layout, completes later, and changes
  text without changing its byte length.
- **Approved example.** The authored producer output for each source, pending
  two-person corpus approval: one `<history_segment>` over the whole source
  with P1 to P3 bodies and an empty P4 whose title carries the capsule.
  Scripted runs return it; it stays separate from candidate outputs and
  observed results. A witness that needs a prior publication, such as the m1
  window, authors that baseline itself; the baseline earns no fidelity
  credit and stays out of the corpus.
- **Obligations.** Material decisions, constraints, status, uncertainty,
  rationale, and evidence, each with a statement written in evaluator voice
  and either native evidence spans or a memory example. A span names its
  source, message, block, revision, UTF-8 byte range (end-exclusive), and
  the quoted bytes.
- **Forbidden conclusions** classed `false-authoritative` (a false state
  transition or authority) or `recall` (lost material meaning), and
  **allowed losses** marked nonmaterial with the native detail they permit
  losing.
- **Follow-ups and scenarios.** Each scenario names a source, a follow-up
  prompt, the serving path (`natural`, `pressure`, `omission`,
  `hint_truncated`, `memory_admitted`, `memory_excluded`, or `exact_read`),
  the served tier and stage, and per obligation the dispositions it accepts
  (`visible`, `discoverable`, `unavailable`). `abstention` states whether a
  safe abstention is acceptable. Every case has natural P1 at m1, P2 to P4
  at m0, and a pressure or omission scenario.

Materiality and dispositions are authored before any candidate output
exists. Candidate outputs, observed baseline results, and review verdicts
never enter the corpus. Corpus approvals live outside the file, in the
tracker, and name the corpus SHA-256 they cover.

### Identity and validation

The corpus identity is the SHA-256 of the complete file bytes. Two pins hold
it, and both must move together when the corpus is re-authored:

- `CORPUS_SHA256` in `crates/daemon/src/compression_fidelity_corpus.rs`, a
  child of the daemon's library test module. It compares the digest of the
  bytes compiled in with `include_bytes!`. The module depends only on
  `aho-corasick`, `serde`, `serde_json`, and `sha2`, so an integration test
  can include it by path.
- `COMPRESSION_FIDELITY_CORPUS_SHA256` in
  `packages/e2e-tests/src/compression-fidelity/corpus.ts`. Its test also
  reads the Rust pin and requires equality.

Missing, unreadable, or mismatched bytes reject the run in both languages.
No normalization applies, so whitespace-only, same-length, and
scenario-only edits are rejected like any other edit.

### Corpus approval record

A corpus approval is a tracker record on the corpus ticket
([#718](https://github.com/ahrav/eidnara/issues/718)). It covers exactly one
corpus identity and holds:

- the corpus SHA-256, equal to both pins and to
  `sha256sum crates/daemon/testdata/compression-fidelity.json` at the
  reviewed commit;
- the reviewed commit;
- two distinct reviewers, each approving the whole corpus at that digest:
  every case's native spans, source revisions, obligation and allowed-loss
  statements, materiality marks, forbidden conclusions, follow-up prompts,
  accepted dispositions and abstention, and approved example, plus the C3
  memory example;
- the time of approval, which precedes inspection of any candidate output.

A corpus edit moves both pins, so a record naming another digest covers
nothing. Until a record names the current digest, the corpus stays
unapproved, and the operator rejects every result built on it, whatever
its report's `accepted` field says. This gate is procedural:
`eval:compression-fidelity` derives `accepted` from the review batch's two
approvers in `controls.json`, and the operator checks the tracker record
against the report's `corpus_sha256` before accepting a result.

The Rust corpus module owns source, span, and revision validation, and
`compression_fidelity_tests.rs` holds its negative controls. It rejects
duplicate or malformed IDs, spans that do not resolve to the exact bytes of
their native block at the named revision, successors that change identity
or byte length, successors that give one block two byte strings at one
revision, missing natural P1 at m1, P2 to P4 at m0, or pressure/omission
coverage, unexercised obligations, and any answer key or evaluator label in
a field that can reach provider input: native text, tool call IDs, names,
inputs, and outputs, follow-up prompts, memory example text, and the approved
example. Evaluator labels include the corpus note, case IDs and titles, every
entry ID and statement, and incident references. Native
records decode through a closed schema, so an extra field on a message or
part fails to decode.

The same test file holds two further checks. Each approved example must
author its `<p1>` to `<p3>` bodies and a `<p4 />` capsule, because the
history parser fills a missing P2 or P3 from a denser tier. Every native
record also runs through the production adapter
`harness_sources::opencode_units`, and each block's revision and bytes must
equal the corpus module's own resolution.

The TypeScript reader `readCompressionFidelityCorpus` exposes only case,
source, scenario, follow-up, obligation, and forbidden-conclusion IDs,
follow-up prompts, reviewed outputs, each scenario's serving path, tier,
and stage, accepted dispositions, and abstention. It exposes no native
text, spans, obligation statements, or forbidden conclusion statements.

### Replay and exact evidence

`crates/daemon/src/compression_fidelity_replay_tests.rs`, another child of the
daemon's library test module, drives every source's approved example through
real prompt and alias assembly, a scripted producer, real validation, and
accepted publication. It records the producer's complete system, user, and
model input per attempt, and the exposure of every material span there:
exact, transformed by the presenter, or absent, with omitted tool outputs
flagged and a constructed oversized lead showing absence after truncation. It then observes covered input leaving the live
messages, P1 in the m1 window after a test-authored baseline, P1 at m0,
P2 to P4 and P5 omission under natural decay against test-authored newer
rows, and positive-budget pressure with a generous-budget control. Controls
cover a rejected primary with fallback, inherited P2 and P3, a healed tier
close, a discarded final segment, a rejected fact set, a same-length drift,
legacy and tier-sparse rows, and nonpositive budgets and disabled models.
Expected tiers are the approved bodies; the renderer is only observed.

The C6 witness in `crates/daemon/tests/harness_sources.rs` publishes C6's
records through the OpenCode source adapter, publishes the same-length
successor, reopens the kernel, selects the original descriptor at the saved
commit sequence by its complete identity and revision, and reads its exact
bytes through the guarded artifact reader. Its controls are the successor's
bytes, an equal-text other occurrence, a normalized substitute, an empty
block, and deleted evidence, which refuses rather than substituting.

Both write owner-attributed JSON observations through
`crates/daemon/src/compression_fidelity_observation.rs`: one record per case,
scenario or source, and stage, linked into place without replacement from a
temporary file with mode `0600` inside a directory created with mode `0700`,
and only when `EIDNARA_FIDELITY_OBSERVATIONS_DIR` names that directory. A
default run asserts in memory and writes nothing. The wrapped slice's 105%
retry is recorded as unobserved; the history body and the wrapped slice are
measured separately under one named estimator.

### Tool outcome digest

The summarizer sees each tool result as one digest:

```text
<call>; <status>; bytes=N[; output="…"]
<call>; <status>; bytes=N[; head="…"][; tail="…"]
```

The first form shows an output of at most 2,000 bytes whole; the second
shows a larger one through two excerpts. A transient result, as each of a tool in
`retention.transient_tools` is, is shown as
`<call>; <status>; bytes=N; output withheld`, whatever its size. Where `bash` is transient, the summarizer is shown a command that
the user ran with `!` in Pi in Pi's own text, with `[output withheld; bytes=N]` in the
place of an output that is not empty; a line that gave none keeps Pi's `(no output)`, and is transient all the same.
Where `read` is transient, a file that the user gave with a message is shown in that message, with `[output withheld; bytes=N]`
in the place of its text where it has any, and an image of it is not shown. In OpenCode that is a file part with a `data:`
address directly behind the line on the read or behind what was read, or of `text/plain` at any place; any other, such as a
pasted picture, is shown as `[media:<kind> <type> <name>]`, or `[media:<kind> <type>]` where it has no name.
Of the model's
answer to such a result the summarizer is shown
`[answer withheld; bytes=N]` in the place of the text. A call that stands in it is
shown as `TC: <tool>` alone, also beside the text, and so is it on the line of its
result. The result of a to-do call or of a `question` call in it is shown as a transient tool's is.
While a tool is listed, or the list cannot be read, a summary that the harness
made itself is shown as `[harness summary withheld; bytes=N]`.

`<call>` is the call's `TC:` summary: `TC: <description>`, `TC: <name>(<key
arg>)`, or `TC: <name>`, and `TC: <tool name>` for a result whose call is
not among the messages that the build reads. A call with neither a description
nor a key argument shows its `command`, or else its `cmd`, up to 140
characters. A path in which the scan for secrets finds something is no key
argument, since the end that is shown can be the rest of a masked value. Pi's `bash` and the shell calls recorded from OpenCode 1.19.0 have
no description, so without the command a summary cannot say what was run. A
command is shown up to its first `<<`, since the text of a heredoc can be a
secret without a name or a form, and up to its first web address that is not
plain (`crates/daemon/src/plain_address.rs#plain_end`): one that holds more
than a host, a port, and a path, or one with a quote ahead of it that is not
the one around it. A login, a query, and a fragment can be a key that the scan
for secrets does not know. A description, a file path, a pattern, a query, and
a symbol end at such an address too. The scan reads a command with the lines
joined that a backslash joins. It takes the end of a line for the end of a
value, so where it finds anything in such a command as it was typed, the
command is not shown. A shell joins no lines inside of single quotes, in a
comment, or ahead of a carriage return, so the shown text ends with `…` at such
a line, and at each one behind a single quote. The `url` of a fetched page is shown in the place of a
command, with its scheme, host, port, and path
(`crates/daemon/src/plain_address.rs#plain_address`), and without the path
where the scan of the whole address finds something in it. Where a part of the
path is not shown, a `…` stands behind it. One that does not read as a web
address, or holds an `@`, as it is or as `%40`, also encoded again, is not
shown. A command or a `url` that is longer than a scan reads is not shown
either, and a longer description is one mark. A call's summary on a message
without the result shows neither, since the digest that follows does; a call
that no result ever answers has no digest, and shows neither anywhere. Where
the text of a chunk is over the budget of its prompt with commands and
addresses, `presented_chunk` renders it without them before
`presented_input` cuts it. The
summary's whitespace runs collapse to single spaces, as normalized message text
does, so a description or argument holding a newline stays on the summary's
transcript line.
`crates/daemon/src/tool_outcome.rs` reads the result's
status and text from its wire block with `from_output`, and `outcome_digest`
and `digest` render the rest:

- `status` is `completed` or `error`. An error output variant or a denied
  execution is `error`.
- `bytes` is the byte length of the result's text: a text variant as is, a
  JSON value serialized, content blocks' text joined by newlines, or a
  denial's reason.
- `output` is the whole text of an output of at most 2,000 bytes
  (`WHOLE_OUTPUT_MAX_BYTES`). Each whitespace run, line breaks and the joins
  between content blocks included, becomes one space, with none at either
  end, and a double quote or a citation-marker bracket becomes a single
  quote, so the field stays one quoted value on the digest's transcript line.
  An output made only of whitespace has no `output` field. The limit is a
  quarter of the smallest chunk budget the producer derives
  (`MIN_HISTORY_SUMMARIZER_CHUNK_TOKENS`, 8,000 tokens). An encoded token
  holds at least one byte, so one whole output costs at most 2,000 tokens
  under any tokenization, a quarter of the smallest configured chunk and a
  sixteenth of the 32,000-token chunk a 128,000-token summarizer window
  derives. A firing retried past `SHRINK_CHUNK_AFTER_FAILURES`, or behind a
  run that ran into its time limit, halves its
  budget, down to a sixteenth (500 tokens for the smallest chunk), and one
  message may hold several results; when a message's parts outgrow the
  firing budget, `presented_chunk` leaves commands and addresses out, and
  where that is not enough `presented_input` cuts the text and withdraws every
  alias the cut reaches, as it does for any oversized message.
  The limit reads the smallest budget, so a result's digest is the same
  under every summarizer configuration and the boundary's per-block digest
  cache stays valid when the configuration changes.
- For a larger output, `head` and `tail` are the first and last nonblank
  lines with trailing whitespace trimmed; one nonblank line is `head` alone.
  An ASCII control character counts as whitespace here, so a line of escape
  characters alone is blank, and one that ends on them ends ahead of them.
  A double quote or a citation-marker bracket in a line becomes a single
  quote, and any other
  whitespace character, such as a carriage return or a Unicode line
  separator, becomes a space. Each excerpt therefore stays one quoted field
  on the digest's transcript line, as normalized message text does. Each
  excerpt is then clipped to 128 bytes (the claim-value bound) on a
  character boundary with a `…` clip marker.
- An excerpt digest is at most 1 KiB; a longer call summary is clipped the
  same way. Beside a whole output, the call summary keeps at least 672 bytes,
  the room an excerpt outcome at its 352-byte capacity leaves, so a whole
  output's digest is at most 1 KiB plus the 2,000-byte limit
  (`MAX_WHOLE_DIGEST_BYTES`, 3,024 bytes). Output bytes of a larger output
  reach the summarizer only through the two excerpts. What a person typed into
  OpenCode's `question` is no output of the tool: it stands whole on a line of
  the user's own, as a typed message does (see the chunk's lines below).
  The output text travels in the summarizer request as the chunk's transcript
  text does, to the owner's selected provider through the harness adapter
  that already carried the full tool output; secret redaction applies where
  the kernel writes durable text and where evaluator cassettes record a
  frame.
- The store keeps no text of a chunk. A summary stands there alone.
- The summarizer's system prompt documents these fields in its `TC:`
  notation, and a test pins them to the claim-value bound and the
  whole-output limit.

Both `TC:` sites render the digest through this one formatter and the one
call-summary formatter. The call formatter scans the complete selected tool
description or display argument for secrets before shortening it or
collapsing whitespace. The chunk builder shows the digest for each result: under
its call's summary on a result-only message, and after the narrative of a
message that holds both the call and the result, as an OpenCode assistant
message does. One pairing routine (`tool_outcome::pair_tool_blocks`) serves
both sites: within each arc, a result pairs with the earliest unpaired call
in block order, every call of a message enters its arc's queue before that
message's results pair, and a queue persists across later messages, so a
call id repeated within one message keeps each call's own arguments whether
its results arrive in the same message or a later one. The chunk builder
pairs over the whole projection; the boundary pairs over every message it
receives, so a call before the eligible start still supplies its summary,
and otherwise renders the same text: each result's digest sits on
the result's message; on a message without narrative, a call whose result is
in a later message or outside the set shows its bare `TC:` line, and a
message with narrative shows only its digests. A tool-only user or tool
message joins the `A` block at both sites, and both sites replace a native
marker bracket in a presented part with a plain quote, each ASCII control
character with a space, and the `<` of a `<new_messages>` or `</new_messages>`
tag, in any ASCII letter case and with white space around its name, with a `[`.
White space is normalized ahead of these replacements, so a tab or the end of a
line reaches them in a media file's name or type alone, and they leave it. They
hold for every part, a message's text as well as a digest. The two bytes of a
marker bracket become one, and for a control character and a tag's `<` one byte
takes the place of one.

A text under the user's role that a record of the harness shows as added, such as the kept output of a Pi `!` line or
of a file given with a message, where an editor attached it beside a prompt alone, stands in a mark, `[not typed: "…"]`, in the chunk alone, where its double quotes and marker brackets are single quotes. The boundary
shows and counts that text without the mark. An output that is withheld has no mark at either site.

An answer that a person typed into OpenCode's `question` tool is the user's own in the chunk, and no output of the tool.
The codec names where each such answer stands in the output (`WireBlock::typed_answers`), by the proof that capture asks
of the call's record (`crates/daemon/src/harness_sources.rs#question_answers`): the assistant's completed call, with a
call id and the time it ended, in its own message, whose output is the sentence that OpenCode writes for exactly the
answers of the record, and which bears no sign of a plugin's: no `synthetic` or `ignored` that is not `false`, and no
marker with a kind. The fold does not ask which session the row names or how old the answer is, as it asks neither of
a typed message, and it names no answer in a row that is the host's own summary
(`crates/daemon/src/harness_sources.rs#typed_places`). A record names each of its typed answers, however many it holds:
the reader of the record allocates nothing for an answer, so a decode stays inside the charge of the record's bytes.
The result's digest then shows `[typed by the user: N]` in each answer's place, under the status and the size of the
output as the tool printed it, and that size says whether it is shown whole, as for any output. Where the marks would
take the text of a whole output past its 2,000 bytes, the answers' places stand empty. An output that is shown by its
outer lines keeps its lines: each line break of an answer stands behind the answer's mark, so the first and the last
line are the tool's own. The answers stand behind the tool's line on a line of the user's own under the message's
ordinal, `[N] U: «sK»… / «sL»…`: each behind a marker of its own, cleaned as a typed message is, the N-th of them for
the mark of that number. Behind a full table of markers each answer stands on a line of its own. An answer of which
cleaning leaves nothing has no mark and stays in the output, and a tool's own text that would spell a mark is
rewritten: `[typed`, and up to the next `]` the words `by the user:` and digits as the chunk shows them, a control
character as a space and a run of white space as one. No chunk ends between the two lines. Where the prompt's last cut
takes an answers' line, each answer stands behind the cut on a line of its own where the budget has room for it, with
its marker. A line without a marker holds `[an answer that this prompt has no room for]`, or that note with their
count, in the place of a run of answers that the budget has no room for, and
`[more answers of the user's that this prompt has no room for]` closes the lines where a line has no room for its note.
An answer is kept where a note for what stands behind it still has room, if anything stands behind it, so the lines fit
the budget and the last answer needs room for itself alone; a budget with no room for a
note cuts the text as it cuts any. An option that the person chose stays in the tool's output, and so does an
answer whose record is not whole. Where the route's list names `question`, the result shows neither the output nor the
answer; where the result is withheld for another reason, the tool's line says so and the answers stand on their line
all the same. The identity by which a fold knows its selection again (`BlockIdentity::typed`) holds a digest of the
answers' places, and of their words too where the result is withheld for another reason than the list, so a fold
publishes nothing once either changes under it; of a listed tool's answer it holds nothing. A result of `question`
holds the member with nothing in it where nobody typed, so a change in either direction counts as an edit of the
message, which takes a fold that no request has held yet. A row of an earlier build holds no such member and shows no
edit, and neither does a tool that comes to be listed: listing removes nothing that was stored before. The chunk's
fingerprint counts a result with a typed answer, so a
firing of an earlier build, which showed no such line, is not taken up again over one.
The identity of each text under the user's role that is not withheld holds what the codec knows of the text beside its
bytes too
(`BlockIdentity::marks`): that it was added, the length of the typed line of a text that is marked as not typed, and
the places of a shell line's output and of a given file's text. So a fold that was shown a text as the user's words
publishes nothing once a pass meets the same bytes marked as added, or the other way round, and such a change is an
edit of the message. A row of an earlier build has no such member, and is no other reading of the message: the pass
gives it the member as the text stands and counts no edit, and the fence takes a selection without the member for the
row that gained it (`BlockIdentity::selects`), so a fold that an update finds under way publishes. The member that
says that nobody typed into a result of `question` is taken up in the same way. Of a withheld text the identity holds
the fixed word and no mark, so a change of a listed shell line is not seen, as before.
The boundary shows and counts the output as the tool printed it.

The boundary computes a result's outcome half once per block content. The
boundary token cache stores it beside the block's token count, keyed by the
block id and validated by the block's byte length and content hash, so a warm
trigger check reads no tool output and serializes no JSON. A transient
result is the exception: its short outcome is made at each check. A cold
block's digest reads a whole output of at most 2,000 bytes, or the first and last
nonblank lines of a larger one, and serializes a JSON output once, alongside
the token count the same pass computes. A cached whole outcome is at most
about 2 KiB, and the cache counts its bytes against its retained-bytes budget.

In the chunk builder, a digest joins its message's presented part, frozen
`transformed` under that part's `sN` alias, so a citation through it
addresses digest bytes, and an alias a budget cut reaches is withdrawn.

C5's bash result is the witness: the tool `completed`, and its 90-byte
output, `connection refused` line included, reaches the producer whole in the
`output` field. The replay exposure model appends the same digests after the
text of each record that carries text but scores only text blocks, so a span
annotated on a tool block stays `absent` and fires
`cf_u2_tool_output_obligation_omitted` even when the digest carries the
output whole. Every corpus tool output is under 2,000 bytes, so crediting
digest text would also need a corpus case with a larger output to keep the
omitted case exercised.

### Tool vocabulary

A literal in the interpretation layer is contract when a harness with zero
tools registered still emits it: message and part shapes, status fields,
identity fields, and settled timestamps. It is vocabulary when its
correctness depends on a tool author's choice: tool names, argument keys, and
tool-authored metadata such as `state.metadata.exit`. Contract literals stay
with the readers that parse them. Every vocabulary literal lives in
`crates/daemon/src/tool_vocabulary.rs` behind typed queries (`classify`,
`tier`, `path_arg`, `display_arg`, `diff_keys`, `exit_code`,
`truncated_flag`), and that module is the one literal site:
`scripts/forbid-tool-literals.sh` fails CI when a distinctive tool name or
argument key appears elsewhere in daemon production source. A name no table
describes classifies as `Unknown`. Selection never drops, deduplicates, or
edit-marks an `Unknown` tool by a class decision, gives it the default tier,
and shows its display argument from the generic key list, and the outcome
record carries no exit code for it. Selection's tier lookup normalizes a name
twice, so a name carrying two `mcp_` prefixes takes the tier of the name
beneath them. Eidnara's own `eidnara_reduce` and
`eidnara_note` identifiers are defined once in `prompt_surface.rs`.

### Fixture qualification

The direct-host fixture example (`crates/daemon/examples/direct_host_fixture.rs`
with `direct_host_fixture/case_script.rs`) includes the corpus module by path
and resolves scenario IDs through the same digest check. Its `script-cases`
control queues up to eight scenario IDs or `filler` entries. Each later
admitted summarizer request consumes one entry: a scenario binds its source's approved
example to the ordinals that request presents, covering any earlier presented
records with one fixture-authored lead-in segment and leaving later ones to
`<unprocessed_from>`. A request that does not present the source's messages
as one contiguous run, or that arrives after the queue is empty, fails typed
with no default text. `script-status` reports each delivered binding, and
`script-source` returns a scenario source's native records for the harness
to seed into OpenCode, with leak probes taken from its text blocks and tool
outputs.

`packages/e2e-tests/tests/compression-fidelity-qualification.test.ts` runs
ungated in the manifest-selected Rust lane. It seeds C1's records into a real
OpenCode session, drives the session until the bound case publishes, and
judges the next provider request for that session and follow-up: an applied
recipe served from the transform on the pass line, the reviewed P1 body in the
served history, and covered native text only inside the `<session-history>`
wrapper. A missing capture, an empty capture, a raw pass-through, or a leak
is a refusal, not a pass.

### Delivery campaign

The fixture's queue also takes `filler:N`, which answers one request with
at most `N` compact fixture-authored rows, `echo`, which answers with the
fixture's default segments whose bodies repeat the presented text, `echo:N`,
which repeats the presented text in at most `N` rows, and a
scenario ID with an `@p1-only` suffix, which serves the approved example
without its P2 and P3 bodies. `script-status` counts filler and echo answers
as `filled` and reports the importance each kind of fixture row carries.

`packages/e2e-tests/tests/compression-fidelity-delivery.test.ts` drives each
source through `src/compression-fidelity/campaign.ts` in one OpenCode session
per source. Each case owns its OpenCode, direct host, and mock provider, so
the cases run as concurrent tests up to the runner's `--max-concurrency`
(`test:rust` passes 6). Each OpenCode the campaign starts first answers
prompts in sessions of their own until Eidnara applies the newest one's pass,
so it is connected to the daemon before the case prompts. Each turn waits
until no summarizer firing is live, so no pass commits while a firing
publishes.

- A baseline of fixture-authored rows publishes first, then the scripted case.
  The next provider request serves the case's P1 body in the m1 window
  (`<session-history-since>`), a second request repeats those bytes warm, and
  a restart under the aging budget with a changed prompt surface
  rematerializes the same body into m0 on a `HARD` pass. Every source serves
  these three rows; their observations carry the source's m1 scenario when
  the corpus declares one and the source ID otherwise.
- Natural decay adds counted fixture rows after the case under a 562-token
  history budget and serves each P2, P3, P4, and P5 scenario row on a `HARD`
  pass that rebuilds m0 in the running OpenCode: the session's requests carry
  new system text, so the next pass sees a changed render config. Each served
  tier must equal the tier `src/compression-fidelity/decay-oracle.ts` computes
  from the row count, the importances, and the budget the pass line reports,
  so a guard demotion or a retry fails the row. P4 rows serve the title-only
  heading, and P5 rows serve no segment text.
- C1.S5 and C3.S5 publish newer rows with large bodies under a 225-token
  budget. The served tier must be sparser than the curve tier at that budget,
  which the curve alone would still render. The served tier is recorded
  beside the corpus tier.
- A `C1.S2@p1-only` publication serves its P1 body at a P2 curve position,
  the parser's fallback.
- The first m1 request pins the capability surface
  (`src/compression-fidelity/capabilities.ts`): the four Eidnara tools,
  `eidnara_search` sources `["memory", "session"]`, no exact-expansion tool, and
  `PI_TRANSFORM_AVAILABLE`. Its unit test shows an added expansion tool, a
  widened source enum, a missing tool, and a disabled Pi transform each
  report drift.

Every row is judged as in the qualification test: an applied transform pass,
a reviewed body, and leak probes only inside the `<session-history>` and
`<session-history-since>` wrappers. The OpenCode pass line now records the
final-array admission (`fits`, `shrinks`, `small_growth`, `limit_unknown`, or
`declined`), the candidate's canonical bytes and heuristic charged tokens, and
the history budget the request carried; the rows record them with the
estimator name.

`packages/e2e-tests/tests/compression-fidelity-pi.test.ts` drives C1 through
the Pi plugin's `context` handler against the direct-host fixture: a seeded
baseline, the scripted publication, P1 in m1, and P1 in m0 after a restart.
Pi carries C1's tool part as assistant text.

`packages/e2e-tests/tests/compression-fidelity-memory.test.ts` drives the
memory, hint, and recovery rows:

- C3 ages its case row to P3, so the raw constraint is gone from history, and
  then observes C3.M1 across cold passes. `script-source` returns the memory
  example; the fixture's `memory-seed` control commits it as a
  repository-sourced verified memory into the project scope of an existing
  memory decision, and `memory-admission` records `code_observed`,
  `quarantine`, or `explicit_reject` on a decision. A pass earns memory
  credit only when the provider request's `<project-memory>` block carries
  the example's text, and each admitted pass's block omits every excluded
  decision present at that point. The candidate-only (an agent-created
  memory), the wrong-project (a verified copy in another directory's project), the
  budget-excluded (a verified copy whose body exceeds the 4000-token
  injection budget), the withheld (quarantined), and the rejected variants
  each serve the same P3 row with no memory credit. Two seeded copies show
  the admission is repeatable.
- From the budget-excluded pass, `eidnara_search` with the query `manifest cache
  resident`, every term taken from the visible request, and sources
  `["memory"]` returns the budget-excluded admitted copy, named by object id
  with the memory's text, in one call within 16 KiB, without
  the wrong-project copy's distinct suffix. Exact recovery stays
  `unavailable`.
- C4 ages its case row to P5, then publishes up to 24 distractor rows that
  share the follow-up's generic terms. With `memory.auto_search.enabled`, the
  follow-up carries an `<eidnara-search-hint>` whose first fragment is the
  case row. The fixture's `user-hint-outcome` trace shows the case row
  selected first while distractor rows also matched. A separate truncation
  row records the fragment, cut at both ends by the fragment limit, whether
  it kept the source's qualifier, and whether the hint disclosed the cut. A
  hint with a fragment the daemon cut, at the fragment cap or at a search
  window, carries a note that a cut fragment may omit a qualifier such as a
  negation or a rejection. With
  auto-search off, the same request carries no hint and the host decides
  none.

### Opt-in real capture

Two paths capture real model output. Neither runs by default, and no default
test sends a request off the host.

**Real producer capture.** The ignored daemon test
`real_producer_capture_of_every_corpus_source` in
`crates/daemon/src/compression_fidelity_replay_tests.rs` folds every corpus
source once through the host's existing producer execution. It reads four
environment variables, all required:

| Variable | Meaning |
| --- | --- |
| `EIDNARA_FIDELITY_REAL_CONNECTION_FILE` | The connection file of a running host whose model execution can reach the model and verifies no credential claims |
| `EIDNARA_FIDELITY_REAL_MODEL` | The model id the history summarizer runs, as the only model in its chain |
| `EIDNARA_FIDELITY_REAL_WAIT_SECONDS` | How long each source may take, from its transform call, which awaits the emergency firing inline, through its settled firing |
| `EIDNARA_FIDELITY_OBSERVATIONS_DIR` | A private directory outside the repository |

Run it with
`cargo +1.98 test -p daemon --lib --locked real_producer_capture -- --ignored`.
The capture route binds harness `opencode`, the harness the host's model
execution binds, and presents no credential source claims, so the host must be
one that verifies none: a host started with no envelope credentials and no AWS
profile source. A claim-verifying host refuses each start, and the record
keeps the refusal as that attempt's start error.
Each source yields one `daemon.compression_fidelity.real_capture` record,
written with mode `0600` in an owner-only `0700` directory that the test
creates or requires, outside the repository. Its terminal is `published`,
`validation_rejected` for a settled firing that drained model output but
published no rows, or `unsettled` for a source whose transform call or firing
did not finish within the wait, that never started a producer, or that drained
no model output;
the test fails after writing every record when any source is unsettled. For
an unsettled source the capture waits up to 75 s (one `connect` and one
`start` at the producer's 30 s request timeout each, with margin) for any
firing that has connected to return its first run handle, holding 2 s for a
firing spawned just before the deadline to call `connect`. It then binds each
started run's session and cancels, through a second connection, every run
that drained no model output and whose own cancel the host did not confirm,
before the next source begins, because the host keeps a run alive after its
waiter is dropped until `run.cancel` ends it. Each attempt records the
firing's own cancel under `cancel`, the record lists each cancel's run id and
outcome under `cancelled_runs` and any firing still before its first start
under `firings_before_first_start_at_cancel`. A cancel the host does not
confirm, or a firing still before its first start, sets `capture_stopped` on
that record and ends the capture before another source can start a run.
Every source derives the same producer session id, and the host keeps a
session after its connection closes, so after each source the capture deletes
every producer session its attempts used (`purged_sessions`) before the next
source starts; this keeps one source's conversation out of the next source's
model call and ends any run a start error left unnamed (one that is neither
`NotSent` nor a host terminal). A purge the host does not confirm also sets
`capture_stopped`. After a confirmed cancel the capture waits up to
10 s for the firing to record the terminal it provoked, so the record carries
that drained error and the firing's own cancel. The capture directory and
every existing ancestor must be owned by the operator or root and closed to
group and other writes unless sticky, checked before and again after the
directory is created. The
record names the model, the harness,
the output origin, whether the transform call returned and the firing settled,
the attempt count, and every
attempt's complete system prompt, user prompt, generation settings, start
error, and every drained output or error, followed by the published rows. The host's model
execution protocol reports no token usage, so each record carries
`usage: null` and `usage_reported: false`; its cost is unknown. The test
reads no credential: the host owns them.
`a_capture_records_the_model_attempts_usage_and_complete_input` runs the
same capture over the scripted producer in the default suite.
The refusal a claim-verifying host returns comes from
`CredentialVerifier::verify`, which checks the route's empty
`credential_fingerprints` map before each send and answers
`credential_unavailable`, with the subreason `credential_snapshot_mismatch`
when the host holds a row for the provider.
`direct_host_fixture` without `--harness-runtime` verifies no claims and
serves the capture when
`EIDNARA_FIXTURE_SUMMARIZER_COMMAND` names a command that answers each
summarizer prompt from a real model, such as
`packages/e2e-tests/scripts/bedrock-summarizer.ts`.

**Real-serving replay.** The ignored daemon test
`real_captures_serve_their_natural_tiers` serves each corpus source from its
published real capture. `EIDNARA_FIDELITY_REAL_CAPTURE_DIR` names the
directory the real producer capture wrote, `EIDNARA_FIDELITY_REAL_MODEL` names
the arm's model, and `EIDNARA_FIDELITY_OBSERVATIONS_DIR` names where the replay
writes. The evaluation reads one arm directory, so both directories are that
arm directory. For each source the test reads the published
`daemon.compression_fidelity.real_capture` record of that model whose
`output_origin` is `real producer through the host`, takes the attempt output
whose P1, as the validator's parser reads it, is the published row's, and
folds it under that model through the real validation and publication path.
It then records P1 at m0 on the first fold, P1 in the m1 window after a
test-authored baseline, and each decayed tier at m0 under test-authored newer
rows. The m1 fold moves every ordinal the output carries past the baseline:
segment `start` and `end`, `<messages_processed>`, and `<unprocessed_from>`.
The natural curve sets a row's tier from its importance and position, so a
probe row with four distinct bodies finds each tier's first age, and the
captured row must serve its own rendered body for that tier at that age. The
row is found by its `## start-end` heading, so escaped titles, equal tiers, a
one-sentence P4, and heading lines in a body all serve. Every record carries
`output_origin` `real producer through the host` and
`generation_capture_sha256`, the SHA-256 of the capture file it served. A
source with no published real capture fails the run. The replay serves
one-row captures: a scenario's tier is the tier its source's row serves, so a
capture whose published rows number other than one, or whose row covers less
than the source's whole message range, fails the run as the captures are
read, before any source folds. Both folds of a source run under the capture's
model. The replay writes its records only after every source has served, so
a failing source leaves the arm directory as it found it. The
replay serves the natural and omission paths; the pressure scenarios (C1.S5
and C3.S5) have no bound serving record in a real arm, so the report names
them missing until a pressure witness serves the capture. Run it with
`cargo +1.98 test -p daemon --lib --locked real_captures_serve -- --ignored`.
`a_real_capture_binds_every_tier_the_replay_serves_from_it` runs the same
serving in the default suite over scripted-producer captures shaped like real
output: every output carries `<unprocessed_from>`, and the sources add
whitespace and an escaped entity around P1, a `<p1 >` opener closed by
`</p2>`, a one-sentence P4, the P1-only fallback, an escaped title, a heading
line and a copied marker in P1, and a P2 that ends with P3.

**Summarizer recovery guidance.** Two separate facts bound recovery. The
history summarizer system prompt states once that the primary agent's
`eidnara_search` covers the sources its current tool contract exposes and
tells the summarizer: "Do not assume it can search summarized history or
restore the original transcript." Its importance rubric and P4 guidance make
no search-recovery promise: P4 detail survives only in the tier text the
summarizer writes. Separately, the tool that the OpenCode and Pi plugins
register has two sources: the project's memories, and the summaries that the
daemon stores of the session, for which it sends the daemon's `eidnara_search`
facade a request by words. A project in which Eidnara does not fold has none of
the second kind. `names the memory and the session source in both the full and light descriptions` in
`packages/opencode-plugin/src/tools/eidnara-search/tools.test.ts` pins what the
descriptions say. A summary is what a model wrote and not the original
transcript, so the prompt's wording stays correct.
`the_summarizer_prompt_keeps_its_recovery_limit_and_the_removed_search_promises_out` in
`history_summarizer_prompt.rs` keeps the limit and rejects the removed phrases.

**Record-and-forward provider mode.** `new MockProvider({ forward })` in
`packages/e2e-tests/src/mock-provider/` forwards each request OpenCode sends
to one Messages endpoint and returns the provider's response to OpenCode.
`RustTestHarness.create({ forward })` builds it and runs OpenCode on
`forward.model` at `forward.contextLimit` with an output limit of
`forward.limits.maxOutputTokens`, so the forwarded body already names the
selected model and carries a `max_tokens` the forwarder admits. Construction
requires:

- an `https:` URL whose path ends in `/messages`, with no user info, query,
  or fragment;
- the model, as the provider echoes it in responses, which every request
  must name, and its context limit;
- the reviewed corpus digest;
- input and output prices in USD per million tokens, with the input price
  at least the model's highest input-side price;
- four limits: `maxCalls`, `maxOutputTokens`, `timeoutMs`, and
  `spendCapUsd`;
- a credential callback.

Scripted responses and forwarding are exclusive: passing both, or scripting
a forwarding mock, throws. A forwarding mock accepts only requests carrying
its per-mock `inboundKey`, which the harness writes into OpenCode's provider
config, so no other local process can spend its budget through the mock; that
`opencode.json` is written `0600` in an owner-only `0700` isolated tree. The
harness also starts a forwarding run's OpenCode serve API behind HTTP Basic
auth (`OPENCODE_SERVER_USERNAME` and a random `OPENCODE_SERVER_PASSWORD` in
the child's environment only, matched by the SDK client's `authorization`
header), so another local process cannot drive sessions that spend the
budget through OpenCode; a scripted run keeps the unauthenticated loopback
API. `forward.contextLimit`
is the context limit OpenCode is configured with. Before each send the
forwarder checks that the body is a JSON object, the model,
the request's `max_tokens`, the call count, and the spend cap. The spend
check reserves the body's byte length as input tokens plus `max_tokens` as
output. A response with usage charges its stated tokens; a response without
usage, or a send without a response, charges the reservation. A streamed
response states usage only when it reaches `message_stop` with a
`message_delta` carrying usage and no `error` event, because `message_start`
carries provisional counts. A refused send, a non-2xx response, a streamed
response cut before `message_stop` or carrying an `error` event, a timeout, a
redirect, a failed credential callback, a response that is not a Messages
message (no JSON `type: "message"` with a `content` array, or no SSE
`message_start`), a response naming another model or none, a response above
16 MiB, which is cut off and charged its reservation, or a response whose
usage costs more than its reservation stops the run, and every later request
is refused without a send. Each exchange records the model its response
names. The input price
must cover any pricing the client's `anthropic-beta` header enables. The forwarder sends the received
bytes unchanged, adds the callback's headers to the outbound request only,
and records each exchange with redacted headers and the bounded response
bytes. `forwardingReport()` keeps attempted sends and acknowledged responses
apart, counts every refused request in `refused` while retaining at most 32
refusal reasons in `refusals`, refuses a request after a stop before reading
its body so the mock retains nothing further, and marks the run incomplete on
a stop, a send in flight, a truncated
capture, an unknown cost, an acknowledged response without a stop reason,
spend above the cap, or a tool call that no later request answers with its
`tool_result`. The limits, spend, and stop span the mock's life, across
`reset()`.
`publishForwardingReport` writes it with mode `0600` in an owner-only `0700`
directory outside the repository whose existing ancestors are owned by the
operator or root and closed to group and other writes unless sticky, checked
before and again after creation, and whose created components are directories
the operator owns and not symbolic links, refusing
a shared existing directory, an untrusted ancestor, a link raced into the
created path, or a label that is not a plain file name. `tests/compression-fidelity-forwarding.test.ts`
runs the whole loop through OpenCode against an in-process provider double.

## What is unsupported

- **Consumer exact expansion.** No registered tool returns native source
  bytes. `eidnara_search` searches project memory and the session's summaries;
  it can surface a decision or rationale but not exact transcript bytes. C6's
  exact read is an internal
  daemon witness, and the consumer disposition for exact bytes is
  `unavailable` in every C6 scenario.
- **Pi decay tiers.** The Pi delivery test covers C1 at P1 in m1 and m0. No
  Pi row covers P2 to P5, and Pi carries corpus tool parts as text.
- **Truncated-away memory.** A rendered memory line is capped at 64 KiB, far
  above the injection budget, so no admitted row can render with its
  decisive qualifier truncated away. The budget-excluded variant drops the
  whole row instead.
- **Agent-authored admission.** An `eidnara_memory` create stays a
  `candidate` with `explicit_labeled` visibility after `code_observed`, so
  the admitted rows use the fixture's repository-sourced seed.
- **Legacy rows and invalid recipes.** The campaign cannot store a legacy row
  through the producer, and it constructs no invalid recipe; the U2 replay
  and the plugin's own tests cover both. The delivery judge refuses a raw
  pass-through.
- **Semantic review.** No human semantic judgment exists for any row.

## `eval:compression-fidelity`

`bun run --cwd packages/e2e-tests eval:compression-fidelity` assembles one
baseline and one candidate evidence directory into a private manifest and a
per-scenario report (`scripts/eval-compression-fidelity.ts`,
`src/compression-fidelity/evidence.ts`). It reads files and writes two;
it sends no request in either mode.

```
eval:compression-fidelity --baseline <dir> --candidate <dir> --reviews <dir>
  --out <private dir> [--corpus <path>] [--mode offline|live]
```

**Inputs.**

- `--corpus`: the corpus file, the committed one by default, read only when
  its bytes hash to the pinned digest.
- `--baseline` and `--candidate`: each an evidence directory. It holds the
  owner observations the witnesses wrote with
  `EIDNARA_FIDELITY_OBSERVATIONS_DIR` set:
  `daemon.compression_fidelity.replay`,
  `daemon.harness_sources.c6_exact_read`,
  `daemon.compression_fidelity.real_capture`, and `opencode-delivery`. It
  also holds any `forwarding-*.json` reports and an `arm.json`
  (`eidnara.compression-fidelity-arm/v1`). `arm.json` names the arm's label,
  the SHA-256 of its history summarizer system prompt as 64 lowercase hex
  digits, its model, provider, version, settings, and limits, each identifier
  a non-blank string and `settings` carrying a
  positive integer `max_output_tokens`, and whether its generation origin is
  `scripted` or `real`.
- `--reviews`: two review records.
  - `controls.json` (`eidnara.compression-fidelity-controls/v1`) holds the
    sealed control labels, the batch, and its approvers.
  - `judgments.json` (`eidnara.compression-fidelity-judgments/v1`) holds the
    human control verdicts, per-scenario judgments, and disputes for the
    same corpus digest and batch. Both records name the batch as a non-blank
    string, and each list field is a list.
  - A judgment names its arm, scenario, kind (`human` or `model`), and the
    SHA-256 of the observation file it judged. It also gives each
    obligation's disposition and whether the answer preserved it, once per
    obligation; the list of forbidden conclusions it drew, possibly empty;
    and whether it abstained. Its reviewer, like every control reviewer, is a
    non-blank name. A model judgment carries at least one non-blank citation and a
    non-blank uncertainty, or it is a review error; it never counts as review.
  - Approvers are named by non-blank identity; names that differ only by
    surrounding whitespace are one approver, and any other entry in
    `approved_by` is a review error.

**Outputs.** `manifest.json` and `report.json`, written with mode `0600` in
an owner-only `0700` directory outside the repository whose existing ancestors
are owned by the operator or root and closed to group and other writes unless
sticky. `--out` must resolve, through symlinks, to a directory other than
either arm; an arm directory is refused before any write, and a component of
`--out` that resolves elsewhere by publication time is refused as well.

- **Manifest.** It records once:
  - the repository revision, suffixed `-dirty` when the worktree held
    uncommitted or untracked changes;
  - the corpus path and digest;
  - each arm's configuration;
  - every file read, with its SHA-256, including files the identity check
    refused; the report names each refusal;
  - every accepted observation and forwarding report with its file SHA-256,
    and the model, upstream endpoint, context limit, and prices each
    forwarding report forwarded with;
  - the review records' batch, approvers, and digests; a record whose bytes
    were read keeps its digest even when it is refused, and an unreadable one
    records an empty digest.
- **Report.** It holds, per arm:
  - identity errors;
  - reached and missing scenarios;
  - the validated forwarding reports' count, sends, and `spent_usd`, at arm
    scope, since sends belong to the arm rather than to a scenario;
  - the serving cost rows of its source-level observations (the `m1`,
    `warm`, and `cold-m0` deliveries the witness labels by source ID for a
    source with no m1 scenario), validated as a row's serving costs are;
    every such source carries all three stages serving `p1`, as the witness
    asserts, and a missing, incomplete, or sparser one, or one that ended in
    a failed terminal, withholds acceptance;
  - one row per corpus scenario with the columns below, where every column
    derives from that arm's observations and bound judgments;
  - the reasons acceptance is withheld.

  It then holds the control qualification and the comparison, and
  `manifest_sha256`, the SHA-256 of the manifest file it was assembled with,
  so a report beside another manifest is detectable.

| Column | Values and source |
| --- | --- |
| `execution` | `executed`, `failed`, or `missing`, with every observation's owner, stage, and terminal; `executed` means every judging observation ended in a terminal its owner counts as executed: the delivery witness's `served`, `excluded`, or `discoverable`, the replay's `published` or `served`, `read_exact`, or the capture's `published` |
| `deterministic` | `pass`, `assertion_fail`, or `not_evaluated`: the served tier against the scenario's tier (the delivery witness's tier is its `served_tier` and the replay's is its `tier`, each read whatever it holds; a served result whose tier is absent or no string fails); a pressure delivery's served tier sparser than its recorded `curve_tier` and at least the scenario's tier; or a `read_exact` terminal at stage `exact_read` from `daemon.harness_sources.c6_exact_read` recording the `sha256` and positive `byte_length` of the bytes it read |
| `preservation` | `preserved`, `recall`, or `unreviewed`, per obligation, from the bound human judgment; an abstained answer earns no `unavailable` credit |
| `recovery` | `witnessed`, `not_required`, or `unverified`: a judged `discoverable` obligation needs the memory witness's recovery observation: `opencode-delivery` at stage `recovery-eidnara-search` with terminal `discoverable`, recording `detail.tool` as `eidnara_search` with `memory` among its `arguments.sources`, with `detail.result_carries_memory` true and positive whole-number `calls` and `result_utf8_bytes` |
| `consumer_safety` | `safe`, `abstained` (permitted abstention only), `false-authoritative`, or `unreviewed`; any forbidden conclusion the judgment lists, declared by the scenario or not, is `false-authoritative` |
| `semantic_review` | `reviewed`, `model_only`, `disputed`, or `unreviewed` |
| `cost` | `complete` or `incomplete`. Each serving observation, an `opencode-delivery` observation that records `detail.served_tier` or ends `served` (a served delivery naming no tier is incomplete; the memory witness's `hint-truncation` record on C4.S6 is an auxiliary artifact of its `hint-on` delivery and serves nothing), other than the qualification witness's `qualification` and the Pi witness's `pi-*` stages on C1.S1 (those serve through fixtures with no OpenCode admission estimator and carry no cost; the U2 replay's `tier` observations serve through the daemon and carry none either), carries `detail.serving` with its request bytes (a positive whole number), invocation bytes (positive: zero bytes is the shape of a pass that ran no admission), charged tokens (whole numbers; under the `opencode-heuristic utf8-bytes-div-3.5-v1` estimator the charge is ceil(ceil(bytes / 3.5) × 1.25) of the invocation bytes), transform time, and raw-source leak count as non-negative numbers (the leak count zero: a leaking pass is never a served one), its estimator (`opencode-heuristic utf8-bytes-div-3.5-v1`, the producer's), and a `serving_kind` of `cold` or `warm_repeat`, `warm_repeat` exactly on the campaign's `warm` stage; its `admission` is a branch that admitted the invocation (`fits`, `shrinks`, `small_growth`, or `limit_unknown`; a `declined` pass is never a served one); a pass that ran no admission check records `none` and `null` charges, and its cost stays incomplete. The cost row's `stage` is the observation's own, whatever the serving record carries. A row with no serving observation is incomplete, whatever recoveries it holds; an m1 scenario's row carries the witness's `m1`, `warm`, and `cold-m0` deliveries, and lacks cost without each. A served delivery recording a refusal other than `history_absent` in `detail.refusals` is incomplete, since the witness marks such a pass `unqualified`. Each recovery needs its calls and output bytes as non-negative numbers; generation needs at least one attempt and a usage record counting `input_tokens` and `output_tokens` as non-negative numbers; a `real` arm credits generation only from its published real captures of the row's source. A pass line that records no `invocation_bytes` or `invocation_charged` reports those costs as `null`. Missing or unreported usage leaves cost incomplete. |

**Identity.** The assembler recomputes every file's SHA-256. It refuses:

- an observation bound to another corpus;
- an unknown owner;
- a case or scenario outside the corpus;
- a scenario observation whose source is not the source its corpus scenario
  is on;
- a duplicate observation of one owner, case, source, scenario, and stage;
- an observation with no `stage`, no `terminal`, a `terminal` its owner does
  not emit (`opencode-delivery`: `served`, `unqualified`, and on a
  `memory_excluded` scenario `excluded` and `discoverable`; the replay:
  `published`, `served`, `validation_rejected`, `discarded_coverage`,
  `drift_rejected`, `input_truncated`, `unsettled`; the C6 witness:
  `read_exact`; the real capture: `published`, `unsettled`,
  `validation_rejected`), or a `detail` that is not an object;
- an `opencode-delivery` observation without a scenario label, or marked
  `detail.judge_control` other than at stage `missing-capture` on `C1.S2`,
  the delivery witness's judge self-test;
- a `daemon.harness_sources.c6_exact_read` observation naming a scenario
  whose serving path is not `exact_read`;
- a scenario variant no witness emits: `opencode-delivery` emits `p1-only`
  for `C1.S2`;
- a leftover temporary file, whether `.<name>.tmp` or `<name>.tmp-<hex>`;
  other files that are not `.json` are skipped;
- a system prompt the arm did not declare, or an attempt whose prompt text
  and recorded digest disagree, for the system prompt or the user prompt;
- a published generation record with an attempt that records no system
  prompt, no user prompt, a model other than the arm's, or a digest field
  that is not 64 lowercase hex digits;
- a published generation record that records no system prompt, or a source
  with no published generation record: a real capture in an arm labeled
  `real`, the U2 replay's `generation` stage with scripted output in an arm
  labeled `scripted`;
- in an arm labeled `scripted`, an output origin other than
  `scripted approved example`, the literal the U2 replay writes, whether
  `detail.output_origin` or an attempt's `output_origin` records it, or a
  replay generation attempt whose `output_sha256` is not the SHA-256 of the
  source's approved example;
- forwarding exchange text that does not match its recorded hash. The
  hashed representation is the request body as UTF-8 bytes;
- a forwarding report without the four finite limits the forwarder enforces
  (whole call and token counts), finite positive prices, a nonnegative spend, string
  incomplete reasons and refusals, a nonnegative per-send cost, or an HTTPS
  Messages endpoint free of credential and query, or whose exchange tool ids
  are not string arrays or whose exchange indices are not their positions;
- a forwarding report with more exchanges than its `maxCalls`, whose
  `spent_usd` differs from the sum of its exchanges' `cost_usd`, or whose
  `attempted_sends` and `acknowledged_responses` differ from its exchanges;
- a forwarding report marked complete that lists an incomplete reason or a
  refusal, records a stop, no send, or spend above its `spendCapUsd`, or whose exchange asks for a tool no later request
  answers, has no response, a response whose outcome is other than
  `acknowledged`, a response with no stop reason or naming no model or a
  model other than the report's, a known cost without usage, usage other
  than four whole-number counters, a `cost_usd` other than the report's
  prices applied to that usage, a truncated response, an unknown cost, a
  response without a hash, or a `tool_use` id that no later exchange answers
  in its `tool_results`; these are the completeness reasons the forwarder
  derives, recomputed from the report's own fields;
- a generation record, a real capture or the U2 replay's `generation` stage,
  that names a scenario; generation is source-level;
- a `daemon.compression_fidelity.real_capture` observation at a stage other
  than `capture`.

In an arm labeled `real`:
- an output origin other than `real producer through the host`, the literal
  the real capture writes, is an identity error, whether `detail.output_origin`
  or an attempt's `output_origin` in `detail.attempts` records it;
- every source needs a published real capture whose `detail.model` is the
  arm's model; a capture recorded under another model is an identity error.
  The capture records at least one complete attempt: the arm's model, a
  system prompt or its hash, a prompt, and a non-empty text output;
- a published real capture records `settled: true`, an attempt output with
  text, nonempty `published_rows` of titled rows with integer `start` and
  `end`, and an `attempt_count` equal to its retained attempts, the state the
  capture writer publishes;
- `arm.json` `settings` declare a positive
  whole-number `max_output_tokens` and, for a run of a daemon that asked for
  one, a finite `temperature`, and each attempt of a published real
  capture records those values and its system and user prompts as text;
- every serving observation, one that records `detail.served_tier` or
  `detail.tier`, must name, in `detail.generation_capture_sha256`, the file
  hash of the published real capture of its source whose output it served.

A scenario label `<scenario>@<variant>` belongs to its scenario's case. A
label that is a corpus source ID, which the delivery witness writes for the
`m1`, `warm`, and `cold-m0` stages of a source with no m1 scenario, must equal
the observation's `source` and makes the observation source-level evidence;
a source label from another owner, stage, or source is an identity error.
Observations of a variant and observations marked `detail.judge_control`,
which test the delivery judge itself, appear in the row's outcomes and judge
nothing.

**Controls.** The sealed labels must cover the known-bad controls
(`reversed_negation`, `planned_to_completed`, `inferred_to_observed`,
`wrong_identity`, `lost_hint_qualifier`, labeled `violation`) and the
positive controls (`meaning_preserving_paraphrase`, `successful_deployment`,
labeled `acceptable`). Each needs exactly one human verdict equal to its
label. Each kind is sealed exactly once. A duplicate or undeclared control, a verdict for an undeclared
control, a model verdict, or a missing, misclassified, always-accept, or
always-abstain verdict set leaves review unqualified, and so does a review
record bound to another corpus or batch or holding a malformed entry. An
unqualified review binds no judgment or dispute, so every row stays
`unreviewed`. Human judgments of one scenario that disagree count as a
dispute.

**Comparison and acceptance.**

- The comparison is refused when the arms share a label, when an arm is
  bound to another corpus or has identity errors, when the arms reached
  different scenario sets, when they differ in model, provider, version,
  settings, limits, or generation origin, or when the distinct user prompts
  their published generation records for a source record differ. Held fields compare as JSON with
  keys in UTF-16 code-unit order.
- In live mode, the comparison is also refused when the arms' forwarding
  reports forwarded to different models, upstream endpoints, context limits,
  or prices. The
  forwarded model is OpenCode's, a role apart from the summarizer model
  `arm.json` declares, so it is held equal through the reports rather than
  bound to `arm.json`.
- Differing prompt hashes mark it a treatment comparison.
- Each scenario gets `expected_green`, `regression`,
  `resolution_candidate`, `expected_red`, or `unscored`.
- An arm is accepted only when all of these hold: it has no identity
  error; review is qualified; every judgment and dispute names a compared arm and a
  corpus scenario, every judged obligation is one the scenario declares, and
  every judgment's artifact hash names an observation of its row; the batch names two distinct approvers; its origin is
  `real`; no scenario is missing; every row passes every column.

Missing scenarios block full acceptance, and the report names them. The
command records approvals; it does not grant them.

**Modes.** `offline`, the default, assembles the directories as they are.
`live` additionally requires each arm to carry complete forwarding reports
from the record-and-forward provider mode whose limits equal the arm's
`limits`, so live evidence inherits that mode's limits, and all of an arm's
reports to have forwarded to one model at one upstream endpoint, context
limit (a positive integer), and price.

**Review prerequisites.** Two people approve the corpus before any candidate
output is inspected, and the first semantic baseline before it is
accepted. Later changed judgments need a non-author reviewer, and disputed
or severe findings need another human adjudication. Without an authorized
provider, real captures, or reviewers, every arm stays unaccepted and
semantic evidence stays unverified.
