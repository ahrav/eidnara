OUTSIDE use: Codex CLI hands its model the structured answer alone, so none of the tool mode's sentences reach it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h425 (use, usability; O5.2, "a harness with tool access alone still gets retrieval"). Host x86_64 by `uname -m`. Build: the default branch at `0826bd0a30d993465cb880482994c2e49a7394cc`, installed by the README's Install block (payload manifest sha256 `85f805a7…315c8fb`), Node.js 24.24.0, Bun 1.3.14. Harness: Codex CLI 0.180.0 (`@openai/codex`, from the registry today), a harness that the README does not name, with a home of its own, behind a scripted model of the seat's own that answers as OpenAI's Responses API and writes every request to a file. One data root, one daemon (`eidnara daemon start`), two checkouts `alpha` and `beta`, three records put by the README's seeding statement (two in alpha that hold the made-up word `zorvex`, one in beta that holds `quilmar`).

**What I did.** The README's launch that reads a project's memory, registered as the section "In Claude Code" gives it, in Codex's form:

```
$ codex mcp add eidnara --env XDG_DATA_HOME="<data root>" -- "<eidnara-host>" gateway --tools '{"request_id":"launch","versions":[1],"workspace":"ws-alpha","principal":"me","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"<S>/w/alpha","existing_project":true}'
Added global MCP server 'eidnara'.
$ cd <S>/w/alpha && codex exec "Before you change the deploy script, look up what the project memory holds. ASK:zorvex"
mcp: eidnara/memory_find started
mcp: eidnara/memory_find (completed)
mcp: eidnara/memory_read started
mcp: eidnara/memory_read (completed)
```

Retrieval holds: the scripted model was offered the two tools (namespace `mcp__eidnara`, tools `memory_find` with its 1,787 bytes of description and `memory_read` with its 1,598, uncut), called Find and then Read with the first pointer, and both answered. Codex ran both calls in a headless run with no permission set, on the listing's `readOnlyHint`.

**What I saw.** The server's answer to the Find holds three text blocks and `structuredContent` (the same launch asked by a client of the seat's own, `rig/probe.ts`):

```
block 0, 304 bytes: {"request_id":"call-1","results":[{"source":"memory","key":"mem_77d1…","revision":1,"label":"inferred"},{…}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}
block 1, 212 bytes: Read each result you use with `memory_read`, its `source`, `key` and `revision` unchanged. Fewer results than `limit` means that no other unexpired record of the bound workspace that this server can read matched.
block 2, 175 bytes: inferred: No verification or approval stands behind the record in the store now. Use it as a claim: show the caution with it, and check what it says before an act rests on it.
structuredContent, 304 bytes: the same object as block 0
```

What Codex put into its model's next request for that call (the scripted model's request log, `digest/codex-4.digest.json`, the `function_call_output`):

```
"output":"Wall time: 0.0034 seconds\nOutput:\n{\"request_id\":\"call-1\",\"results\":[{\"key\":\"mem_77d1…\",\"label\":\"inferred\",\"revision\":1,\"source\":\"memory\"},{…}],\"sources\":[{\"freshness\":\"current\",\"outcome\":\"complete\",\"source\":\"memory\"}]}"
```

That is `structuredContent` and nothing else. Counted over four kinds of answer:

| call | text the server sent beside the JSON | of it in the model's request under Codex 0.180.0 |
|---|---|---|
| Find with two results | 212 + 175 = 387 bytes (what to do next; what `inferred` asks) | 0 bytes |
| Read of the first | 57 + 175 = 232 bytes ("Use the content; it is current at the revision asked for."; the label's line) | 0 bytes |
| Find with `limit` 99, refused | 87 bytes: "The argument `limit` is out of its range. Fix the call; the same call is refused again." | 0 bytes; the model has `{"refusal":"malformed_request","request_id":"call-1"}` and Codex prints `mcp: eidnara/memory_find (failed)` |
| Find that matches nothing (`quilmar` asked of alpha's launch) | 278 bytes: "Nothing matched in the memory that this binding may read: … This server reads the one workspace that its launch named." | 0 bytes; the model has `{"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}` |

The label's word `inferred` still reaches the model inside the JSON, and the listing's description says what the word means. What is lost is each sentence that the section says a call returns: at a refusal the argument at fault (the model learns `malformed_request` and not that `limit` was the fault), and at an empty Find the one sentence that tells a model in the wrong project why it found nothing (see the finding `OUTSIDE-use-one-registration-every-project`).

**The README sentence.** "The gateway's tool mode", "What a call returns": "A second text block says what to do next: … for a refused call it names the rule that was broken and, where it is known and one of the tool's own, the argument at fault, and where the answer carries a label, a further block says what the label asks; a client decides which blocks its model is given." The last clause covers the run; no sentence says that a client which is given `structuredContent` may hand its model that member alone, and that this server always sends it. Gemini CLI 0.74.1 on the same launch hands its model all three blocks (885 bytes for the Find, each block inside `<untrusted_context>` tags) and no `structuredContent`.

**A run of the change.** `rig/strip-structured.ts` stands between Codex and the same launch and takes `structuredContent` out of each result, changing nothing else. Then Codex's request holds every block (`digest/codex-14-text-only-*.digest.json`): the Find 304 + 212 + 175, the Read 286 + 57 + 175, the refused Find `{"request_id":"call-1","refusal":"malformed_request"}` and "The argument `limit` is out of its range. Fix the call; the same call is refused again.", the empty Find its 278 bytes. 4 of 4 kinds whole, against 0 of 4.

**Where it stands.** `crates/portable-gateway/src/tools.rs`, `fn result`: `result["structuredContent"] = answer;` is set for every call, beside `content` whose first block is the same JSON. The listing declares no `outputSchema`, so nothing of the protocol asks for the member.

**What I would change.** One of these, the lead's to choose: (a) leave `structuredContent` out of the tool mode's results (block 0 already is the contract's answer whole, and a client that parses takes it from there), or (b) a word at the launch, as `--deadline-ms` is one, that leaves it out for a harness that drops the text beside it, with a README sentence that names Codex CLI as one; or (c) the README sentence alone: "Codex CLI 0.180.0 hands its model `structuredContent` alone: the sentences of the further blocks do not reach it." With (c) alone the two losses of the table's last rows stay.

**Limits.** One release of Codex (0.180.0), headless (`codex exec`), one scripted model: the runs show what the harness hands a model, not what a real model does with or without the sentences. Each cell was run once; the request log is exact, so no spread applies. Records: the branch `eid-outside/eid-1/outside-h425-usability`, `outside/h425/out/codex-4-*`, `codex-6-*`, `codex-7-*`, `codex-14-*`, `call-blocks.txt`, `probe-2025-11-25.txt`; rig `outside/h425/rig/peer.ts`, `probe.ts`, `call.ts`, `strip-structured.ts`.
