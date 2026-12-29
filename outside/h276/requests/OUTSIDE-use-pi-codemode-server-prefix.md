OUTSIDE use: in Pi the README's own entry for a tool server (`mcp__github__*`) keeps the server's results where the server has Pi's default exposure

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h276 (use, usability). Build origin/main d8ffb485e installed by the README's Install block, host x86_64, Pi 1.10.0, a scripted model, a stdio tool server `crm` (tools `customer_lookup`, `issue_token`) added the way Pi's own document says (`~/.pi/agent/mcp.json`, no `exposure`).

**What the README says.** Configuration, line 1560: list a tool "by the name your harness reports or by a prefix that ends in `*` (`github_*` in OpenCode, `mcp__github__*` in Pi; a tool that a Pi script calls runs as `codemode`)".

**What Pi does by default.** `pi mcp list` for a server added with no `exposure`: `crm: connected, 2 tools (codemode, global)`. Pi's `docs/mcp.md`: "`codemode` (default): Callable from codemode scripts, but not declared to the model." So with a server as most people add it, the model never calls `mcp__crm__issue_token` itself. It calls `codemode` with a script, and the result that reaches Eidnara bears the name `codemode`. The person who followed the README's example and wrote `mcp__crm__*` has listed a name that no result of that server carries.

**The run (p16).** User file: `"retention": { "transient_tools": ["mcp__crm__*"] }`. The server has the default exposure, and `customer_lookup` alone is `direct`, so that one session shows both roads. The session is long enough for a fold (4 history segments).

What the summarizer was sent (one request of three, from the peer's record `rig/peer.jsonl`, caller `history_summarizer`):

```
[4-6] A: «s1»TC: mcp__crm__customer_lookup / «s2»TC: mcp__crm__customer_lookup; completed; bytes=63 / «s3»The tool ran. I have noted its result.
[7] U: «s4»Get a token by a script. CALL codemode {"code": "const r = await tools.mcp__crm__issue_token({id: 'b61pqz'}); return r.content[0].text;"}
[8-10] A: «s5»TC: codemode / «s6»TC: codemode; completed; bytes=83; output="Script completed Wall time 0.1 seconds Output: access token issued: TOKQzqp16bQEND" / «s7»The tool ran. I have noted its result.
```

What stands under the data root afterwards (`bun rig/rows.ts $XDG_DATA_HOME/eidnara TEXT`):

| Text | Road | Rows | Requests to the summarizer |
|---|---|---|---|
| `zqp16a` (customer record, `mcp__crm__customer_lookup` called by the model) | listed by the prefix | 0 | 0 |
| `zqp16b` (the token, `mcp__crm__issue_token` called from a `codemode` script) | the same server, the same prefix | 4: `history_segments.content`, `.p1`, `.p2`, `cache_state.core_state` in `context/store.db` | 3 |

So the token of a listed server went to the summarizing model and stands in the summary. Nothing said so: `/eidnara-status` and `eidnara doctor` name no list (see the finding on names that match nothing).

**What does work.** With `codemode` in the list as well (`["mcp__crm__*", "codemode"]`, run p20, also across a fold) the summarizer gets `TC: codemode; completed; bytes=83` and no file holds the token. The price is that the output of every script is transient then, whatever it called.

**A limit of what I saw.** In a short session with no fold the second text part of a `codemode` result did not reach `tags.source_bytes` with or without a list (the row held "Script completed\nWall time 0.1 seconds\nOutput:\n" alone, runs p15 to p15d), so the text shows only once a fold has run. I did not find out why the row stops at the first part.

**Where it stands.** The daemon matches "the name on the result itself" (`crates/daemon/src/transient.rs`, `TransientTools::marks`; `docs/host-wire-protocol.md` line 3161). Pi's `codemode` result carries the names of the tools the script called: the `toolResult` message of run p15 held `"details":{"calls":[{"name":"mcp__crm__customer_lookup",…}]}` and `"nestedCalls":{"calls":[{"name":"mcp__crm__customer_lookup",…}],"complete":true}`. No code of the plugin or the daemon reads `nestedCalls` (`grep -rn nestedCalls packages crates` over the `.ts`, `.tsx` and `.rs` files outside `node_modules`: 0 lines).

**What I would change.** In the Pi plugin, a `codemode` result whose `nestedCalls` names a tool that the list matches goes to the daemon as a transient result (or the plugin hands the nested names along and the daemon matches them too): then `mcp__crm__*` means in Pi what it says. Until then the README's example should be the working one: "in Pi a tool server's tools run inside `codemode` unless the server has `\"exposure\": \"direct\"`; list `codemode` too, which makes every script's output transient", and `pi mcp list` shows which of the two holds.
