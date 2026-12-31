OUTSIDE use: in an editor every one of Eidnara's commands answers "Internal error: OpenCode service failure", also where the command acted

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h450 (use, usability; O5.2), host x86_64 by `uname -m`, build of the default branch's tip `0c8b9e4804b92669dc511758c4ad47831fb3e77d` installed by the README's Install block, OpenCode 1.19.6 from the npm registry, behind a scripted model. The person works in an editor, that is through `opencode acp`; a client of the seat's own speaks the protocol as an editor does (`initialize`, `session/new`, `session/set_model`, `session/prompt`).

**What I did.** The README's steps (`eidnara setup --harness opencode` at a terminal, a summarizer model named). One session through `opencode acp` in which two rules were typed and stored. Then ten command lines, each sent as an editor sends a command: a `session/prompt` whose one text block opens with a slash. The agent lists the commands to the editor at the session's start (`available_commands_update` names `eidnara-aug`, `eidnara-flush`, `eidnara-memory-mark`, `eidnara-recomp`, `eidnara-status`, `eidnara-wrapup`), so an editor offers them. Then the same ten lines through `opencode serve` (`POST /session/<id>/command`), the door that the README's sentence on "every other client" was written for.

**What I saw, word for word.** Through the editor, for each of the ten lines the answer to `session/prompt` was

```
{"jsonrpc":"2.0","id":5,"error":{"code":-32603,"message":"Internal error: OpenCode service failure","data":{"service":"session"}}}
```

with 0 `agent_message_chunk` updates, 0 other updates and 0 further notifications: 0 bytes of the command's answer reached the client, 10 of 10. Through `opencode serve` the same lines were answered with the text:

| line | editor (`opencode acp`): bytes of the answer | `opencode serve`: bytes of the answer, and its head |
|---|---|---|
| `/eidnara-status` | 0 | 2,462, "Eidnara Status / ### Module Cache / - Usage: 0 / 150,000 tokens" |
| `/eidnara-memory-mark list` | 0 | 1,307, "Eidnara Memory / 2 memories of .../repo, page 1 of 1." |
| `/eidnara-memory-mark provenance <id>` (a wrong act) | 0 | 2,756, "Eidnara Memory: Invalid Arguments / Unknown event "provenance". Usage: ..." |
| `/eidnara-memory-mark mark_stale <id>` | 0 | 638, "Eidnara Memory: Confirmation Needed / Nothing was written. To apply it, run: ... --yes" |
| `/eidnara-memory-mark mark_stale <id> --yes` | 0 | 591, "Eidnara Memory: Applied / mark_stale: it no longer holds. ..." |
| `/eidnara-flush` | 0 | 63, "Eidnara Flush: Nothing Pending" |
| `/eidnara-wrapup` | 0 | 114, "Eidnara Wrapup: Nothing To Compact" |
| `/eidnara-recomp` | 0 | 153, "Eidnara Recomp: Off / /eidnara-recomp is off for now. ..." |
| `/eidnara-memory-mark nosuchact` | 0 | 2,728, "Eidnara Memory: Invalid Arguments / Usage: ..." |
| `/eidnara-aug Which branch do we deploy from?` | 0 | 200, "/eidnara-aug: Off / ContextResearcher is off, since `context_researcher.disable` is true ..." |

**The command acts all the same.** The editor's `/eidnara-memory-mark mark_stale mem_26c5bd9e45d5ca403f305c23ae753205 --yes` was answered with the internal error above. The list read through `opencode serve` directly behind the editor's session says:

```
- mem_26c5bd9e45d5ca403f305c23ae753205
  stale, not in block: User stated: Always name temporary files with the prefix zq17.
```

So the mark was written, and the person was told that the request failed. The line without `--yes` gets the same error, so the person in an editor never reads that a confirmation is asked for, nor which line confirms.

**In the hour's cells** (`acp-all`, the editor's door with setup's own file): `/eidnara-status` four times and `/eidnara-memory-mark list` twice, 6 of 6 answered with the same 157 bytes of error, against 2,294 to 2,577 bytes of status and 1,389 to 1,391 bytes of list in the cell `serve-all`. The plugin's log holds one line a command ("command eidnara-status handled via command.execute.before") and not the answer.

**The README's sentences that the run contradicts.**

1. Lines 128 to 132 (section "What it does"): "Every other client of OpenCode gets the answer as the text of a failed request, also when the command succeeded: the web app shows it as its error message ... and `opencode run` prints it behind `Error:`". An editor is a client of OpenCode and gets a failed request with none of the text.
2. Line 848: "`/eidnara-status` names that number and its days for a week, in every client." In an editor it names nothing.
3. Line 2102 ("An editor's message that opens with a slash becomes one command line, with what you attach in it") holds as far as it goes; no sentence says what the editor is then handed.

For the statement O5.2 this is the one surface inside the editor by which a person sees which of the four capabilities run (the status) and by which she corrects what capture stored (the list, the marks): at this door she has neither, and no notice either (the terminal's toasts have no client here; in the cell `serve-all` the first start's toast was "Eidnara memory: This request went out without the project's memory: Eidnara's daemon is not up yet.", and the editor's session of the same moment was told nothing).

**Where it stands.** `packages/opencode-plugin/src/hooks/context/command-handler.ts`, `throwSentinel` and `responseBody`: the answer is the body of a response with status 400 and a text content type; its comment says "the web app, an editor and `opencode run` show it as what became of the command". OpenCode 1.19.6 does not do so for an editor: `packages/opencode/src/acp/service.ts` (tag `v1.19.6`) calls `input.sdk.session.command(..., { throwOnError: true })` inside `request(..., "session")`, whose `fromUnknownError` turns every error that is no object with a `_tag` that starts with `ACP` into `ServiceFailureError({ safeMessage: "OpenCode service failure", service })`, and `acp/error.ts` `toRequestError` sends that as `RequestError.internalError({ service }, safeMessage)`. The plugin already knows this door: `servesEditor()` in `packages/opencode-plugin/src/hooks/context/hook.ts` (line 468) reads `OPENCODE_CLIENT === "acp"`, and the command handler is given it (line 1995), for the attachment alone.

**What I would change.** One of two, the first at once:

1. The README's lines 128 to 132 and 848 say what an editor is handed (the error's words above), that the command has run all the same, and the way to read its answer: `opencode run --command eidnara-status` and `opencode run --command eidnara-memory-mark -- list` at a shell in the project's directory, which the answers themselves already name for the confirmation.
2. Where `servesEditor()` holds, the body of the 400 is an object that OpenCode's own ACP code lets through: `fromUnknownError` keeps an error whose `_tag` starts with `ACP`, and the SDK's client parses a JSON error body, so a body `{"_tag":"ACPServiceFailureError","safeMessage":"<the answer>","service":"eidnara"}` would reach the editor as the message of the failed request, as the web app shows it. I try this as a prototype on the seat's branch and say in a second request what the client was then handed.

**Where the records stand.** `outside/h450/out/cmd1.json` on the branch `eid-outside/eid-1/outside-h450-usability` (every line by door, with what the client was handed), `outside/h450/rig/cmd.ts` and `acp.ts` (the walk and the client); the hour's cells in `outside/h450/out/acp-all.json` and `serve-all.json`. Limits: one run of the ten lines, six more in the hour's cell; one build, OpenCode 1.19.6 alone; the client is the seat's own and no editor's screen was seen, so what an editor draws from the error (a banner, a line in the thread) is not in the record, only the bytes it is handed.

**Added at 16:30 UTC: the one command that sends a prompt.** Cell `aug2`: setup's question "Enable context_researcher?" answered yes and a model named, then `/eidnara-aug Which branch do we deploy from?` through the editor. The researcher was called (1 request), the agent's turn followed and its text reached the editor as it streamed (613 bytes, 1 tool call), and then the `session/prompt` was answered with `{"code":-32603,"message":"Internal error: Internal service failure","data":{}}`. So this command does its work in an editor and still ends as a failed request, under other words than the ten above. Through `opencode serve` the same line was answered with 0 bytes and status 204, and the same turn followed. The next message in the editor's session was answered as usual. Record: `outside/h450/out/aug2.json`.

**Added at 16:52 UTC: the project's decision that this touches.** `docs/DECISIONS.md`, D41 ("Eidnara's commands in OpenCode answer in the response to their request, as a failed request"): its choice is "status 400 with the answer as plain text, for a success and a refusal alike, whichever client asked", and its reason says "a client other than the terminal shows the text of a failed command and nothing of an empty success". The run shows a client of OpenCode 1.19.6 for which that sentence does not hold: an editor is shown the text of neither. D41's cost names `opencode run` ("prints the answer behind `Error:` ... and exits with 1 also after a success") and no editor. D134 leans on the status for the clients that get no toast ("The status of every client names it for seven days"; "In a web page, the desktop or an editor no toast comes, so the log of the plugin alone had it"): in an editor that status is not readable.
