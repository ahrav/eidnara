OUTSIDE use: the memory tool promises that an Error names what to do next, and four of its Errors name nothing

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h300 (use, usability), bet "do what it says". Build: `origin/main` at `a611e993f0d3`, installed by the README's Install block on this x86_64 host, Pi 1.10.0 and OpenCode 1.19.6, a scripted Bedrock peer that calls the tool with the arguments of a typed line. One call each.

**The promise**, in the description of `eidnara_memory` that every session's agent is given: "A result starting with \"Error:\" names the memory state and what to do next."

**Four Errors that name no next step**, each with what the product knows at that moment and says elsewhere:

1. Revise or archive by the id of an earlier version (the agent had revised the memory once and still holds the first id):

```
eidnara_memory {"action":"revise","objectId":"mem_c8f2d094dd170fecd7e7d9132874effc", …}
Error: memory not found or not visible from this project: mem_c8f2d094dd170fecd7e7d9132874effc
```

The same tool's `get` on the same id, one call later: `"notes":["mem_c8f2d094dd170fecd7e7d9132874effc is an earlier version of mem_44b1eaa7b03c86e829e46f6b5059eb60; this answer is for the newest."]`, and the user's mark on it prints "To mark the newest version, run: …". The agent that did what the Error allows (the same call again) got the same Error; `merge` with that id answered the same.

2. Any action in a session whose directory is the home directory (Pi and OpenCode): "Error: Could not resolve project identity for memory action." The notice of the same session knows the cause and the cure: "… set \"allow_home_project\": true in …/eidnara.jsonc, then restart Pi."

3. `eidnara_note` update with neither field: "Error: Provide 'content' and/or 'surface_condition' to update." I provided `surface_condition`: "Error: Conditional-note evaluation is unavailable for this Rust-authority project; the note was not updated." The tool's own description says that no evaluator ships with the plugin, so the second of the two things the Error names is refused in every project of a default install; the second Error names no step either.

4. The user's mark in an OpenCode session below the checkout's root, with the id that the tool's own refusal had just given ("… /eidnara-memory-mark mark_stale mem_6e2e8c082148f0da5a0d1e4cb51232ab takes it out …"): "Preview Refused. The named object does not exist, is not live, or is not scoped to this project. (invalid:not_found)". The status of the same session knows: "Start OpenCode at …/repo to list and change its memories."

For comparison, 4 other Errors of the same tool did name the step and it cured when taken: the user-statement refusal (the two ways), "create anti-memory requires category REJECTED_APPROACH, antiMemory payload, and no content", "revise cannot convert a positive memory into a REJECTED_APPROACH memory; archive it and create the anti-memory instead", and the memory-off text.

**Where.** `packages/opencode-plugin/src/tools/eidnara-memory/execute.ts` (the not-found text; `get` builds the earlier-version note near line 785), `tools.ts` line 170 (project identity), `crates/daemon/src/lib.rs` near line 15243 (the note update), `renderToolStateText` for `invalid:not_found`.

**What I would change.** The sentences that would have been true: (1) "mem_c8f2… is an earlier version of mem_44b1…: send the call again with that id." (2) "This session has no project: its directory is the home directory. Tell the user to set \"allow_home_project\": true in <file> and restart." (3) "Provide 'content' to update." (4) "… is not a memory of <this session's project>. Where the agent's tool gave you the id, start OpenCode at <checkout root> and run the mark there."

Records: `~/research/outside/out/c5-03-revise.txt`, `c3-05-tools2.txt`, `c3-04-tools.txt`, `c8-04-home.txt`, `c12-09-oc-home.txt`, `c10-01-subdir.txt`.
