OUTSIDE use: the structured answer alone, by harness: two of four makers' harnesses drop the tool mode's sentences, Codex also the refusal's, and leaving `structuredContent` out brings them to the model in four of four

## What I need

Nothing. This is an outside seat's finding for the lead. It completes `OUTSIDE-use-codex-structured-answer-alone`, filed 20 minutes earlier, with the README's named harness as the control, two further harnesses and the change run in both harnesses that drop.

## What I have

Seat h425 (use, usability; O5.2). Host x86_64. Build: the default branch at `0826bd0a30d993465cb880482994c2e49a7394cc`, installed by the README's Install block. One launch (the README's second, which maps the checkout `alpha`), one store with two records that hold the made-up word `zorvex`, one scripted model that answers as each harness's own provider (OpenAI's Responses API, Google's Gemini API, Anthropic's Messages API) and writes each request to a file. Seat h245 saw the first row of this table on 29 December (its request `OUTSIDE-use-claude-code-drops-the-answers-sentences`: 0 of 38 answers in Claude Code); I found no answer to it on its branch and no decision on it in `docs/DECISIONS.md`, and the README's sentence "a client decides which blocks its model is given" is what stands. What is new here: the harnesses of three other makers beside it, the refusal's case, and a run of the change.

**What the server sends** for a Find with two results: block 0, 304 bytes, the contract's answer; block 1, 212 bytes, "Read each result you use with `memory_read`, …"; block 2, 175 bytes, "inferred: No verification or approval stands behind the record in the store now. …"; and `structuredContent`, the same object as block 0. For a refused Find (`limit` 99): block 0, 53 bytes, `{"request_id":"call-1","refusal":"malformed_request"}`; block 1, 87 bytes, "The argument `limit` is out of its range. Fix the call; the same call is refused again."; `structuredContent`; `isError`. For a Find that matches nothing: block 0, 111 bytes; block 1, 278 bytes, "Nothing matched in the memory that this binding may read: … This server reads the one workspace that its launch named."; `structuredContent`.

**What each harness put into its model's request** (bytes of the sentences beside the JSON that reached the model, of those sent; one headless run a cell, read in the scripted model's request log):

| harness, as installed from the registry today | Find, 2 results (387 sent) | Read (232 sent) | refused Find (87 sent) | empty Find (278 sent) | names the model sees |
|---|---|---|---|---|---|
| Claude Code 2.1.358, the README's named harness (`claude -p … --allowedTools …`) | 0 | 0 | 87 | 0 | `mcp__eidnara__memory_find`, `mcp__eidnara__memory_read`, loaded by its `ToolSearch` |
| Codex CLI 0.180.0 (`codex exec`); the same on 0.47.0 of October 2025 and 0.121.0 of April 2026 for Find and Read | 0 | 0 | 0 | 0 | namespace `mcp__eidnara`, tools `memory_find`, `memory_read` |
| Gemini CLI 0.74.1 (`gemini --allowed-mcp-server-names eidnara -p …`) | 387 | 232 | 87, inside an error text that also repeats the call and `structuredContent` | 278 | `mcp_eidnara_memory_find`, `mcp_eidnara_memory_read` |
| OpenCode 1.19.6 without the plugin (`opencode run …`, the launch under `mcp` in `opencode.json`) | 387 | 232 | 87 | 278 | `eidnara_memory_find`, `eidnara_memory_read` |

Word for word, Codex at the refusal: `"output":"Wall time: 0.0011 seconds\nOutput:\n{\"refusal\":\"malformed_request\",\"request_id\":\"call-1\"}"`, and on the person's screen `mcp: eidnara/memory_find (failed)`: the model is not told which argument, and the listing's description says only "For `malformed_request`, fix the arguments." Claude Code at the same refusal: `{"request_id":"call-1","refusal":"malformed_request"}\nThe argument `limit` is out of its range. Fix the call; the same call is refused again.` with `is_error`. Gemini wraps each block as `<untrusted_context>\n…\n</untrusted_context>`. The tools' descriptions (1,787 and 1,598 bytes) reached the model uncut in all four.

So the sentence of the README, "A second text block says what to do next … and where the answer carries a label, a further block says what the label asks", describes what the model gets in 2 of 4 harnesses, and in the one harness that the README names only at a refusal.

**A run of the change.** `rig/strip-structured.ts` stands between the harness and the same launch and takes `structuredContent` out of each result; nothing else changes. Then:

| harness | Find, 2 results | Read | refused Find | empty Find |
|---|---|---|---|---|
| Claude Code 2.1.358 | 387 of 387 | 232 of 232 | (87 of 87 before as well) | 278 of 278 |
| Codex CLI 0.180.0 | 387 of 387 | 232 of 232 | 87 of 87 | 278 of 278 |

With the two that already hand every block, the sentences reach the model in 4 of 4 harnesses, against 2 of 4. The cost is nothing in bytes for Gemini and OpenCode (they did not hand `structuredContent` on), and 387 bytes a Find with labelled results for Claude Code and Codex.

**Where it stands.** `crates/portable-gateway/src/tools.rs`, `fn result`: `result["structuredContent"] = answer;`. The listing declares no `outputSchema`. D100 in `docs/DECISIONS.md` records the mode and says nothing of the member.

**What I would change.** Leave `structuredContent` out of the tool mode's results, or give the launch a word that leaves it out. Block 0 is the contract's answer whole, so a client that parses loses nothing. If the member stays, the README's sentence should say which harnesses hand it on alone: Claude Code 2.1.358 (but for a refusal) and Codex CLI 0.47.0 to 0.180.0 (a refusal too).

**Limits.** Headless runs, one scripted model, one run a cell (the request log is exact; there is no spread to state). The runs show what a harness hands a model, not what a real model does with the sentences. Codex 0.47.0 and 0.121.0 were run for Find and Read alone. Records: branch `eid-outside/eid-1/outside-h425-usability` (a cell's screen under `outside/h425/out/`, what its request log shows under `outside/h425/digest/` by the same name), `outside/h425/out/claude-1-*`, `claude-2-*`, `claude-3-*`, `codex-4-*`, `codex-6-*`, `codex-7-*`, `codex-14-*`, `hs-codex047*`, `hs-codex121*`, `gemini-10-*`, `gemini-14-*`, `gemini-16-*`, `opencode-2-*` to `opencode-4-*`, `call-blocks.txt`; rig `outside/h425/rig/peer.ts`, `strip-structured.ts`.
