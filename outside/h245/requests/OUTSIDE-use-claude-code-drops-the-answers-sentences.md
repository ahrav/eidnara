OUTSIDE use: Claude Code hands its model the structured answer alone; the server's sentence on what to do next and the label's line reached the model 0 times in 38 answers

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h245 (use, usability), host x86_64, the default branch at `012d425fa` installed by the README's Install block, Claude Code 2.1.358 registered by the README's tool mode section word for word, behind a scripted model that writes down every request it is sent.

**What the server sends.** A plain client of the protocol on the same launch (`rig/plain.sh`, the README's second launch) gets, for a Find that meets a rule the person had marked stale in Pi, three text blocks beside `structuredContent`:

```text
1  {"request_id":"call-1","results":[{"source":"memory","key":"mem_fa9370a678c697ebcb64856ae715679f","revision":1,"label":"outdated"}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}
2  The source's results are those the coverage rule under what Find promises names; where every requested source reports `complete`, fewer results in the whole answer than the limit means no other record of the source matched, and zero results in the whole answer means no match there; each holds of the state the provider searched, with the expiry rule read at the instant the provider's budget starts: a matching record that expired between that instant and the answer may be a result, and one that expired at or before it is no match.
3  outdated: The store holds the record as stale: what it says may have held once and may hold no longer. Use it as history, and look for the current fact before relying on it.
```

and for the Read of that record: the answer, then `Use the content as the label's line below says; it is the record at the revision asked for.`, then the same `outdated: …` line.

**What Claude Code's model is sent.** The same two calls through `claude -p … --allowedTools "mcp__eidnara__memory_find,mcp__eidnara__memory_read"` (runs `cc-06-find2`, `cc-06-read`, 08:06 UTC). The `tool_result` in the model's next request, whole:

```text
{"request_id":"call-1","results":[{"key":"mem_fa9370a678c697ebcb64856ae715679f","label":"outdated","revision":1,"source":"memory"}],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
```

```text
{"content":{"category":"PROJECT_RULES","rationale":"Always run the quillfish linter before a commit.","summary":"User stated: Always run the quillfish linter before a commit."},"outcome":"content","provenance":{"label":"outdated","lineage":"memory_capture","scope":"workspace","source_kind":"assistant"},"request_id":"call-1","revision":1}
```

That is `structuredContent` as one string, its members in alphabetical order, and no text block. The one exception I met is the refusal with `isError` (`cc-17-malformed`, a `limit` of 99): there the model got the two text blocks joined, `{"request_id":"call-1","refusal":"malformed_request"}` and `Fix the request; the same line is refused again.`

**The counts.** Across the walk's 50 runs of Claude Code the model was sent 38 answers of the two tools that were no error (29 of Find, 9 of Read). Of them, 0 held a sentence of the second text block and 0 held a label's line; 15 carried a label word (`outdated` or `inferred`) and none its line. The answer `unavailable` behind a daemon restart (`cc-14-open-restart`: `{"request_id":"call-2","results":[],"sources":[{"outcome":"unavailable","source":"memory"}]}`) came without its sentence as well. The plain client got 2 blocks on an unlabeled answer and 3 on a labeled one, each time.

**What that leaves the model with.** The word `outdated` is in the JSON, and once the model has loaded the tool's description (which Claude Code defers, see `OUTSIDE-use-claude-code-names-the-tools-only`) the description explains the three label words. What never arrives is the per-answer instruction: for a stale rule "look for the current fact before relying on it", for an agent's note "show the caution with it, and check what it says before an act rests on it". In the Read above the label stands as one member of four inside `provenance`, behind the rule's text and its words "User stated:".

**Against the native house and against an earlier finding.** In Pi the same stale rule comes back from `eidnara_search` as `trust=[labeled] (kept for search; no line of its own in <project-memory>)`, the same mark as on a note the agent wrote itself (runs `pi-06-mark`, `pi-11-agent-write`); h229 filed that at `0ecf6da83` and wrote that the harness with tool access alone "is told more", because its plain client got the `outdated:` line. At `012d425fa` that still holds for a plain client. In the harness that the README names, the model gets the one word and not the line: more than Pi's agent, less than h229's record says.

**What the README says.** L1134 (the item "What a call returns"): "A second text block says in one fixed sentence what to do next, and where the answer carries a label, a further block says what the label asks; a client decides which blocks its model is given." The Claude Code paragraph (L1175-1191) does not say which blocks Claude Code gives. Its last sentences speak of the label "behind its text … in `provenance`, so read the whole answer before you rely on the record", for a result saved to a file.

**Where it stands.** The blocks: `crates/portable-gateway/src/tools.rs`, where the result gets `content` (the answer's text, the next step, the labels' lines) and `structuredContent` (the answer), about L395-418. What Claude Code does with them is Claude Code's.

**What I would change.** (1) In the README's Claude Code paragraph, say what was seen on 2.1.358: on an answer that is no error the model gets `structuredContent` alone, so the sentence on what to do next and the label's line do not reach it, and what a label asks reaches it through the tool's description only. (2) Decide whether the two sentences are worth keeping for clients that drop them: if the label's line matters for a stale rule, the place that every client hands on is the description (it has the three words already) or the standing instruction the person gives the agent; the answer itself is the contract's and stays as it is. (3) In `docs/DECISIONS.md` D100, record which of the three blocks the one named harness uses.

**Limits.** Headless runs of one release of Claude Code on one host; a scripted model, so nothing here says how a real model reads the JSON. Whether an interactive session, another output format or a later release hands on the text blocks is not established. Records: `peer-a/logs/cc-*.jsonl` (each request whole), `out/plain-labeled-v1.txt`, `out/plain-handshake.out`, on the branch `eid-outside/eid-1/outside-h245-usability` under `outside/h245/`.

**A second walk.** On a fresh data root and a fresh project (08:57 to 09:00 UTC, 26 runs of Claude Code named `w2cc-…`) the model was sent 20 more answers of the two tools that were no error: 0 held a sentence of the second or third text block. Both walks together: 0 of 58.
