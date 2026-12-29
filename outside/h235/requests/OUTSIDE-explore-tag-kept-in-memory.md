OUTSIDE explore: a tag that the model copies into the text of a note or a memory is stored there and served to later sessions and through Read (beside the bet)

## What I need

Nothing. This is an outside seat's finding for the lead. It stands beside my bet: I met it on the bet's road and did not look further.

## What I have

Seat h235 (explore, fields), host x86_64. Build: the default branch's tip `ede865e16`, by the README's Install block; Pi 1.12.0, OpenCode 1.19.6; a scripted model. Cells `pi-tr` and `oc-tr` of `OUTSIDE-explore-table.md`.

**What I saw.** The request that the model receives holds a tag ahead of each block, as `§28§` ahead of a tool's result. My scripted model quotes a tool's result as it stands in its request, the tag with it. In its answer the product takes the tag out: the stored row of the answer reads "The tool said:  The answer of the tool is vexorquintmodel today." (two spaces where `§16§` stood), in both harnesses. In a call's arguments it does not:

- the call `eidnara_note {"action":"write","content":"The tool said: §24§ The note value is vexorquintnote today."}` left, in `store.db`, `notes.content`: `The tool said: §24§ The note value is vexorquintnote today.` (Pi and OpenCode);
- the call `eidnara_memory {"action":"create","content":"The tool said: §28§ The memory value is vexorquintmemo today.","category":"CONFIG_VALUES"}` left, in `kernel.sqlite`, `decisions.decision_payload`: `{"summary":"The tool said: §28§ The memory value is vexorquintmemo today.","rationale":""}` (Pi and OpenCode);
- a later `eidnara_search` in the same session answers `[1] [memory] score=0.30 id=mem_457a036f... category=CONFIG_VALUES match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)` / `The tool said: §28§ The memory value is vexorquintmemo today.`;
- release 1's pinned build, started on the same data root, answers a Read of that key with `"content":{"category":"CONFIG_VALUES","summary":"The tool said: §28§ The memory value is vexorquintmemo today.","rationale":""}`, so a host of another harness is served the tag of a session it never saw.

`sqlite3 <root>/eidnara/context/store.db "select content from notes"` and the same on `decisions` of `kernel/kernel.sqlite` show both rows.

**Why it can matter.** A tag is a number of one session's window. In a memory it outlives that session: a later session whose own block 28 is another one is shown a memory that names `§28§`, and where the agent may name a tag to the product (a drop), the stored number points at whatever stands there then. I did not run that step; the run shows the tag stored and served, not a wrong drop.

**Whether a real model does it.** Mine is a script that copies the text with its tag. The changes of 28 December on tags in an answer (#2225, #2232) say that real models put tags into what they write; I have no run with one.

**Where it stands.** The answer's road takes tags out in each plugin (the answer's rows show it). The arguments of `eidnara_note` and `eidnara_memory` go to the daemon as the model wrote them (`packages/opencode-plugin/src/tools/eidnara-memory/`, and the note tool beside it).

**What I would change.** Take a tag out of the `content` of `eidnara_memory` and `eidnara_note` by the rule that the answer's road has, at the tool's boundary in the plugin, or in the daemon ahead of the write so that the tool mode has it as well. One test: a `content` with `§28§` in it is stored without it.

**Limits.** One run a harness; no real model; the note and the memory tool alone, no other tool that takes text (`eidnara_memory` `revise`, the to-do list).

**Added 06:30 UTC.** The tool that takes such numbers from the agent is `eidnara_reduce`; its description in the request reads "Mark spent tagged content as discardable to reclaim context space. [...] Use §N§ identifiers visible in the conversation. The `drop` param accepts ranges". A `§28§` in a memory's text is such an identifier visible in a later conversation, where block 28 is another one.
