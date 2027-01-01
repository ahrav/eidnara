OUTSIDE use: a tool-only harness that corrects or retires a captured rule is refused in one sentence that names no cause and no way on, and Pi's memory tool archives the same record

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h507 (use, usability; statement O5.1), build of the default branch at `c3e239dc3e`, installed by the README's Install block (the eight locked inputs from the release `eidnara-2026.12.29`, no `inputs:fetch`), daemon started with `eidnara daemon start`, x86_64 Linux, 1 January 2027, cells run 05:21 to 05:24 UTC. Records: `~/research/outside/records/a07-protected.txt` and `a08-protected-capture-form.txt` (on the branch `eid-outside/eid-1/outside-h507-usability` under `outside/h507/records/` at the seat's end).

**What a person meets.** One project, one daemon. A rule stands in the project's memory in the form that capture writes from a typed sentence (lineage `memory_capture`, source kind `assistant`, capture's record as the rationale). In a harness with tool access alone the person says "that rule is out of date, correct it". The model finds the rule, reads it, and sends `memory_write`:

```
launch: eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"me","host_session":"tools-1","sources":["memory"],"operations":["find","read","write"],"directory":"/data/tsw/tmp/h507.J4b8k6/proj","existing_project":true}'
tool read KC 1      -> {"content":{"category":"PROJECT_RULES","rationale":" […] From now on always run the formatter before a push.","summary":"Always run the formatter before a push."},"outcome":"content","provenance":{"label":"inferred","lineage":"memory_capture","scope":"workspace","source_kind":"assistant"},"revision":1}
tool correct KC r1  -> {"refusal":"record_protected","request_id":"call-3"}   second block: "Not retryable: this change is not allowed for the requested pair."
tool retire KC r1   -> {"refusal":"record_protected","request_id":"call-4"}   second block: "Not retryable: this change is not allowed for the requested pair."
```

Count behind: 2 memories, as before; nothing was written, which is what the contract's section on a `write` of `memory` states ("It also protects each record of scope `workspace` whose lineage is not `eidnara_memory`"). The fault is what the person is left with: 11 words that say neither why (the record is not one that the memory tool or a `write` wrote) nor where the change can be made. The tool's description adds only "for `record_protected`, nothing was written either: do not resend". The README's section "The gateway's tool mode" names `record_protected` in that description alone and says nowhere which records `memory_write` may not change; its sentence "This line lets the model record, correct and retire memories without asking, those that the memory tools of Pi and OpenCode wrote among them" does not say that the others are refused.

**The same record, the same minute, in Pi** (the plugin's own `eidnara_memory` body over the installed daemon, the driver in the model's place):

```
pi revise  -> MemoryInputError: memory capture recorded mem_2334c38649600f21458b5d7f303a5cc9 from what was said in a session, and this tool does not rewrite its text or its record; nothing was written. To correct it, create a memory of your own, unless one with those words stands already; where this session's route names the user, set forProject to true for it, or it is kept for this user alone. The daemon admits an archive of mem_2334c38649600f21458b5d7f303a5cc9, and, in a session that names no person or where the memory is kept for the session's own person, a revise that states its category alone, unless the memory rests on the user's statement, or the session names a person and the memory is kept for the whole project.
pi archive -> {"action":"archive","outcome":"applied","commitSeq":39,...}      count behind: 1
```

So on one record the two harnesses part twice. (1) Pi's refusal names the cause and the way on (its message above has 119 words); the tool mode's names neither. (2) The retirement that Pi's agent makes with its memory tool (`archive`, applied) is refused to the agent of the tool-only harness (`retire`, `record_protected`). For the statement "explicit authorized memory writes and corrections work across harnesses": a correction and a retirement of such a rule do not work from the tool-only harness, and the person there is not told that they work in Pi or OpenCode, nor that a `put` of a record of their own is open.

A second record, laid with source kind `user` and the same lineage but without capture's record as its rationale, shows the same from the tool side (`record_protected` for `correct` and `retire`, twice under one `write_id` as well), while Pi's memory tool revised it (`"outcome":"applied"`) and the revision kept `"source_kind":"user","lineage":"memory_capture"` on the agent's text (`a07-protected.txt`, cells A1 to A3). That record is one the seeding mode made and no capture writes in that form, so I file it as a row and not as a finding.

**Limit.** Both records were laid with the seeding mode (`eidnara-host gateway --seed`, test support, behind its marker file), in capture's form as `kernel-memory-search.ts` knows it (`CAPTURE_SOURCE_ID = "memory_capture"`, `CAPTURE_SOURCE_KIND = "assistant"`): this run had no summarizer model, so no capture wrote them, and no record "approved as the user's own statement" was in the run. One run each; the plugin's calls were made by the seat's driver (after seat h383's `tool.ts`), not by a model in a Pi session.

**Where it stands.** `crates/portable-gateway/src/tools.rs`, `write_step`: `"record_protected" => "Not retryable: this change is not allowed for the requested pair."`; the description of `memory_write` in the same file (line 847); README, "The gateway's tool mode", the bullets "What a call of `memory_write` leaves" and "In Claude Code". The plugin's words stand in `packages/opencode-plugin/src/tools/eidnara-memory/execute.ts` (`refuseCapturedRewrite`, and the refusal for a memory that "rests on the user's own statement").

**What I would change.** (1) The second block at `record_protected` says the cause in the contract's own terms and the ways on, for example: "Nothing was written. `memory_write` changes only a record that it or the memory tool of Pi or OpenCode wrote for the whole workspace; this one was recorded another way (as a capture of what the user said is) or is kept for one person. To state the correction, `put` a record of your own, unless one with those words stands already; to change or end this record, the user does it in Pi or OpenCode (a typed sentence, `/eidnara-memory-mark mark_stale <id>`, or the agent's `eidnara_memory` archive where it is admitted). Do not resend." (2) The README's bullet "What a call of `memory_write` leaves" says which records a `correct` and a `retire` are refused for. (3) A ruling for the lead, since it is a rule two tickets share: whether a `retire` through the contract should be admitted where the plugin's `archive` of the same record is (the plugin's text says "The daemon admits an archive of" it), or the plugin's `archive` refused where the `retire` is.

**Added 05:38 UTC: the same with a rule that a real Pi session typed and capture stored (no seeding).** The limit above is lifted for the tool side. A test of the seat, `packages/e2e-tests/tests/tool-mode-correction-of-a-typed-rule-pi.test.ts` (on the seat's branch), types "Name every temporary file with the prefix zq17." in a real Pi 1.10.0 session over the repository's fixture daemon with the scripted provider (`startBedrockProduct`, `piTalk`, `state` of `src/standing-rules.ts`), waits until memory holds it as the user's own statement (`visible`), and then starts the real tool mode (`target/release/eidnara-host gateway --tools`, the README's second launch on Pi's project) and asks Find, Read, a `correct`, a `retire` and a Read. Three runs at `c3e239dc3e`, each `3 pass, 1 fail` (records `e2e-typed-rule-tip-run1.txt` to `-run3.txt`; a fresh key each run):

```
h507 read:      {"content":{"category":"PROJECT_RULES","rationale":"Name every temporary file with the prefix zq17.","summary":"User stated: Name every temporary file with the prefix zq17."},"outcome":"content","provenance":{"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"},"revision":1}
h507 corrected: {"refusal":"record_protected","request_id":"call-2"}  texts: ["Not retryable: this change is not allowed for the requested pair."]
h507 retired:   {"refusal":"record_protected","request_id":"call-3"}  texts: ["Not retryable: this change is not allowed for the requested pair."]
h507 pis:       "Error: This memory rests on the user's own statement or on an approval, and this tool does not change or archive it; nothing was written. Tell the user the two ways, in a session opened at the root of this project: state the new rule in a message as a plain sentence, which normally replaces it while memory capture is on, or run /eidnara-memory-mark mark_stale mem_d3e1f80616f15a70d71a8522aa5068ef to take it out. The typed rule is normally enough; if the old rule still shows afterwards, take it out with that mark, and do not mark the new one. If memory was switched off for this session since this call read the memory, that is the cause instead."
(pass) is found and read by the tool-only harness as the user's rule
(pass) is refused a correction and a retirement there, and stands as it was
(fail) is told there where the rule can be corrected      Expected substring or pattern: /Pi|OpenCode/   Received: "Not retryable: this change is not allowed for the requested pair."
(pass) is told so by Pi's own memory tool, which names the user's statement and the ways on
```

So for the person's own typed rule the two harnesses agree in the effect (neither agent rewrites it, 0 written) and part in the words: Pi's agent is told the cause and two ways for the user (115 words), the tool-only harness's agent 11 words with neither. The test's third case is the failing test of this finding. Limit of the test: the daemon is the fixture daemon and the provider is the repository's scripted peer; the tool mode and Pi are the real programs.

**Added 05:48 UTC: the second half with a real capture as well.** A second test of the seat (kept with the rig as `outside/h507/rig/h507-kept-for-search-retire.test.ts`, run from `packages/e2e-tests/tests/`, not a test of the tree) types in a real Pi session the sentence of the repository's own `ASKED` rule, which capture keeps for the search alone (`"visibility":"labeled"`; the tool mode serves it with the label `inferred`). One run, on the prototype's build (the refusal's word is the same at the tip; its text is the prototype's), record `e2e-kept-for-search-prototype-build-run2.txt`:

```
tool retire (write_id h507-retire-2)        -> {"refusal":"record_protected","request_id":"call-2"}
tool retire again, same write_id            -> {"refusal":"record_protected","request_id":"call-3"}
tool read                                   -> "outcome":"content"  (the record stands)
Pi's memory tool, archive, a session that names no person      -> {"action":"archive","outcome":"applied","commitSeq":3,...}
Pi's memory tool, the same call id again                       -> "outcome":"already applied"
tool read                                   -> {"outcome":"missing","request_id":"call-1"}
tool find                                   -> "results":[]
```

So the retirement of a captured sentence that is no statement of the user's own is open to Pi's agent and closed to the agent of a tool-only harness, on one project and one daemon. The cause as I read it: the contract's Bind requires a `principal` (the README's launch writes `"principal":"me"`), and the daemon protects a shared record of another lineage than the memory tool's "from every route that names a principal" (the comment of `a_shared_record_of_another_lineage_is_protected` in `crates/daemon/tests/portable_gateway/write_effects.rs`), while a Pi or OpenCode session of a person who set no `principal`, the default, opens a route that names none. A person who names herself in Pi is refused there too, by the plugin's own sentence ("or the session names a person and the memory is kept for the whole project"). For the user's own statement both harnesses refuse: in a run with an English sentence that capture stored as `visible`, Pi's `archive` answered "Error: This memory rests on the user's own statement or on an approval, and this tool does not change or archive it; nothing was written. Tell the user the two ways, ..." (`e2e-kept-for-search-prototype-build-run1.txt`).

**Added 06:31 UTC: the same in a real Claude Code 2.1.358, where the model is given less still.** The README's own lines for Claude Code, walked with the harness installed from npm and a scripted model of the seat behind `ANTHROPIC_BASE_URL` (no provider, no key of any account; record `cc01-claude-code.txt`, the model's side in `records/claude-peer/cc-protected.jsonl`): `claude mcp add eidnara --scope local ...` and `claude mcp get eidnara` as printed ("Status: ✔ Connected"), then `claude -p "<prompt>" --allowedTools "mcp__eidnara__memory_find,mcp__eidnara__memory_read,mcp__eidnara__memory_write"` on a project that holds a rule in capture's form. The `tool_result` that Claude Code sent its model for the `correct` and for the `retire`, whole:

```
{"refusal":"record_protected","request_id":"call-1"}
{"refusal":"record_protected","request_id":"call-2"}
```

Claude Code 2.1.358 gives its model the contract's answer alone (the `structuredContent`, as one JSON text), for every one of the 10 calls of the three tools that reached the server in the seat's six runs; an eleventh call was refused by Claude Code itself, where the command line did not name the tool. The second block, and the block of a label, do not reach the model. (Corrected 07:08 UTC: I first wrote "14 calls" here; the records hold 10 answered calls and 1 refused by the harness.) (A real OpenCode 1.19.6 gives its model both, table row 53.) So in the harness that the README names, the 11 words of the block are not told either, and all that the model has is the clause of the tool's description, "for `record_protected`, nothing was written either: do not resend." The description has 2,042 characters, and the repository's test holds each description below the 2,048 "behind which a harness cut one" (`crates/daemon/tests/portable_gateway/tools.rs:117`), so it has room for 5 more.

That narrows what I would change: the seat's prototype puts the cause and the ways on into the second block, which reaches the model of a client that passes every block and not that of Claude Code 2.1.358. For Claude Code the words have to stand in the description (by 90 or so characters taken out elsewhere), in the answer itself (the contract's answers are open: a member beside `refusal`), or at least in the README for the person who is shown `record_protected` by the agent, which the prototype's README sentences do.

**Added 07:20 UTC: whose sighting the Claude Code part is.** That Claude Code 2.1.358 hands its model the structured answer alone was found by seat h245 on 29 December for Find and Read ("the server's sentence on what to do next and the label's line reached the model 0 times in 38 answers", request `OUTSIDE-use-claude-code-drops-the-answers-sentences` on `eid-outside/eid-1/outside-h245-usability`), which I had not read when I wrote the addition above. My runs are a second sighting at the tip, and the first with `memory_write`: 0 of 10 answers, the two `record_protected` among them. The finding is h245's; what is new here is only what it means for a refused `write`.
