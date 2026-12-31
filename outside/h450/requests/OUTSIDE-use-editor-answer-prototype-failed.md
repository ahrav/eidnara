OUTSIDE use: the editor's answer, tried as a prototype and failed: OpenCode 1.19.6 leaves a plugin no road to an editor's screen

## What I need

Nothing. This is an outside seat's finding for the lead: a failed experiment, written up. It takes back the second of the two changes that `OUTSIDE-use-editor-commands-answer-internal-error` proposed.

## What I have

Seat h450 (use, usability; O5.2), host x86_64, build of `0c8b9e4804b92669dc511758c4ad47831fb3e77d` with one change of the seat's own in the plugin, OpenCode 1.19.6.

**What I tried.** In `packages/opencode-plugin/src/hooks/context/command-handler.ts`, `throwSentinel` and `responseBody`: where `process.env.OPENCODE_CLIENT === "acp"` at the moment of the answer, the body of the 400 is `{"_tag":"ACPServiceFailureError","safeMessage":"<the answer>","service":"eidnara"}` with the content type `application/json`, in place of the plain text. The reason was OpenCode's own code: `acp/service.ts` `fromUnknownError` keeps an error that is an object whose `_tag` starts with `ACP`, and `acp/error.ts` sends such an error's `safeMessage` as the message of the editor's failed request. A test beside "keeps what an answer says out of the error that carries it" in `command-handler.test.ts` held the body to that form; the file's 152 tests passed with it. I built the plugin (`bun run build`, `npm pack`), installed it beside the tip's other four tarballs in a second install directory, and ran the walk of the first request again on it (cell `cmd2-proto`), then one session in which the server inside `opencode acp` was asked from outside as well (`opencode acp --port 18499`, cell `peek2`).

**What I saw, word for word.** The plugin's part worked and the editor was handed the same as before:

```
EDITOR {"error":{"code":-32603,"message":"Internal error: OpenCode service failure","data":{"service":"session"}},"text":""}
HTTP 400 application/json "{\"_tag\":\"ACPServiceFailureError\",\"safeMessage\":\"Eidnara Flush: Nothing Pending\\n\\nNo pending operations to flush.\",\"service\":\"eidnara\"}"
```

The first line is the editor's `session/prompt` for `/eidnara-flush`, the second the same command sent to the same process's HTTP port. In the cell `cmd2-proto`, 10 of 10 command lines through the editor were answered with the 157 bytes of `Internal error: OpenCode service failure`, as on the tip's build.

**Why it fails.** The client that `opencode acp` makes for itself (`packages/opencode/src/cli/cmd/acp.ts`, `createOpencodeClient`) carries an error interceptor, `wrapClientError` in `packages/sdk/js/src/error-interceptor.ts`: under `throwOnError` it turns whatever the body decoded to into `new Error(message, { cause: { body, status } })`. So no body of a failed request reaches `fromUnknownError` as an object with a `_tag`; every such error becomes `ServiceFailureError({ safeMessage: "OpenCode service failure", service: "session" })`, or `AuthRequiredError` where its name or message holds `ProviderAuthError` or `LoadAPIKeyError`. I read the rest of the editor's side of OpenCode 1.19.6 for another road (`acp/event.ts`, `acp/service.ts`): the editor is sent the assistant's text as it streams, tool calls, permission questions, the usage, and the list of commands. A user's part is sent only when a session is loaded again. The one text that does reach an editor as the message of a failed request is an assistant message's own error (`promptErrorMessage`, seen here as "Internal error: Cannot connect to API: ECONNREFUSED ..." when the seat's scripted model was away), and a plugin's command hook makes no assistant message.

**What follows for the first finding.** With OpenCode 1.19.6 as it is, a command of the product's cannot answer an editor through the request, and the product's design keeps the answers out of the conversation ("In OpenCode the answers of Eidnara's commands are no part of the conversation", README line 124). What is left, in the order of cost:

1. The README says it (the first change of the first finding): what an editor is handed, that the command has run, and the shell line that prints the answer. I ran that line once as the person of the cell `extra1` would; the request `OUTSIDE-use-result-table-1` holds what it printed.
2. Where an editor asks, the plugin could leave these commands out of what OpenCode lists to the editor, or name the limit in their description ("in an editor the answer is not shown; run `opencode run --command eidnara-status` at a shell"), since the description is the one text of a command that an editor does show (`available_commands_update`).
3. A change in OpenCode itself (its ACP code handing on the body of a 400), which is not this repository's.

**What stands where.** The prototype is not on the seat's branch: a failed alternative leaves the tree, and it was never committed. The change was the two functions named above (17 lines) and one test (32 lines). The records: `outside/h450/out/cmd2-proto.json` (the ten lines on the prototype's build) and `outside/h450/records/peek2-lane.log` (the two lines above) on the branch `eid-outside/eid-1/outside-h450-usability`, and `~/research/outside/h450/` on this host. Limits: one run of each; OpenCode 1.19.6 alone, read at its tag `v1.19.6` on GitHub.
