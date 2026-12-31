OUTSIDE use: Gemini CLI adds an argument of its own to each tool, and the tool mode refuses every call that carries it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h425 (use, usability; O5.2, "a harness with tool access alone still gets retrieval"). Host x86_64. Build: the default branch at `0826bd0a30d993465cb880482994c2e49a7394cc`, installed by the README's Install block. Harness: Gemini CLI 0.74.1 (`@google/gemini-cli`, the registry's newest today), which the README does not name, behind a scripted model of the seat's own that answers as Google's Gemini API and writes each request to a file. The README's launch that maps the checkout `alpha`, registered with `gemini mcp add --scope user …`; two seeded records hold the made-up word `zorvex`.

**What I saw.** Gemini CLI hands its model the two tools with a property that the server's listing does not have. From the first request of a headless run (`digest/gemini-10-allowed-mcp-server-names.digest.json`), the declaration of `mcp_eidnara_memory_find`, its description left out here:

```
"parametersJsonSchema":{"type":"object","properties":{"limit":{…},"query":{…},"sources":{…},
  "wait_for_previous":{"type":"boolean","description":"Set to true to wait for all previously requested tools in this turn to complete before starting. Set to false (or omit) to run in parallel. Use true when this tool depends on the output of previous tools."}},
 "required":["query","sources","limit"],"additionalProperties":false}
```

and its system prompt tells the model (the harness's bundle, `chunk-*.js`): "If a tool depends on the output or side-effects of a previous tool in the same turn …, you MUST set the `wait_for_previous` parameter to `true` on the dependent tool to ensure sequential execution." The harness does not take the member out again for a server's tool. With the scripted model setting it on the Read, which depends on the Find's answer:

```
$ GEMINI_CLI_TRUST_WORKSPACE=true gemini --allowed-mcp-server-names eidnara -p "Before you change the deploy script, look up what the project memory holds. ASK:zorvex WAITPREV"
Error executing tool mcp_eidnara_memory_read: Error: MCP tool 'memory_read' reported an error.
```

and the model's next request holds, as that call's result:

```
"error":"MCP tool 'memory_read' reported tool error for function call: {\"name\":\"memory_read\",\"args\":{\"source\":\"memory\",\"key\":\"mem_77d17876d27d72dc4e07425424a97d4a\",\"revision\":1,\"wait_for_previous\":true}} with response: [{\"functionResponse\":{\"name\":\"memory_read\",\"response\":{\"content\":[{\"type\":\"text\",\"text\":\"{\\\"request_id\\\":\\\"call-2\\\",\\\"refusal\\\":\\\"malformed_request\\\"}\"},{\"type\":\"text\",\"text\":\"The call holds an argument that `memory_read` does not take; it takes `source`, `key` and `revision` alone. Fix the call; the same call is refused again.\"}],\"structuredContent\":{\"refusal\":\"malformed_request\",\"request_id\":\"call-2\"},\"isError\":true}}}]"
```

The same call without the member answered the record (706 bytes). Asked directly (`rig/call.ts`), the server refuses a Find with `"wait_for_previous":true` and one with `"wait_for_previous":false` alike: 2 of 2, `malformed_request`, `isError`, "The call holds an argument that `memory_find` does not take; it takes `query`, `sources` and `limit` alone. Fix the call; the same call is refused again." So in this harness a model that does what its own system prompt says it MUST do is refused by Eidnara's tool, 1 of 1 calls here, and is told to drop a member that its harness told it to set. The listing's own advice asks for the case in which a model would set it: "search once for what you are about to change and once for the act", two calls of one turn.

The member is new in the harness: the bundles of Gemini CLI 0.10.0 and 0.20.0 hold the string `wait_for_previous` in 0 files, 0.74.1 in 4; Qwen Code 0.35.1, built from the same source, in 0.

**The README sentence.** "The gateway's tool mode", "What a call returns": "A call with an argument that the tool does not define, or with a value out of its bound, answers the refusal `malformed_request` with `isError` set to `true` and reaches no daemon." The run agrees with it. No sentence says that a harness may add such an argument by itself, and the person has no setting of Gemini's or of the launch's that stops it.

**Where it stands.** `crates/portable-gateway/src/tools.rs`: `Call::line` writes the caller's `arguments` as they stand into the contract's Find or Read line, so a member that the contract does not define is refused by the contract's decoder, and `refused_step` writes the sentence. Both tools define three arguments and all three are required, so no call's meaning can hang on a fourth.

**What I would change.** One of two, the lead's to choose. (a) The tool mode, not the contract, leaves out of the line the members that a harness is known to add to every tool's arguments, by name (`wait_for_previous` today), and says in the result's second block that it did so; D100 already keeps such a list for revisions ("A second revision is added when a harness is seen that needs it"). (b) A README sentence under "What a call returns": "Gemini CLI 0.74.1 adds an argument `wait_for_previous` to each tool and tells its model to set it on a call that depends on an earlier one; such a call is refused, and the model has to send it again without the argument." With (b) alone each such call costs the model a refused call and a second one.

**Limits.** The model is a script: it set the member because a marker in the prompt told it to. How often a real Gemini model sets it on these two tools I did not measure; the harness's prompt says when it must. One release that has the member (0.74.1), one run a cell. Records: branch `eid-outside/eid-1/outside-h425-usability` (a cell's screen under `outside/h425/out/`, what its request log shows under `outside/h425/digest/` by the same name), `outside/h425/out/gemini-13-wait-for-previous*`, `gemini-10-*-peer.jsonl`, `call-blocks.txt`; rig `outside/h425/rig/peer.ts` (the marker `WAITPREV`), `call.ts`.
