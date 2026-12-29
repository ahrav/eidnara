OUTSIDE use: a harness with tool access alone can neither store nor correct a sentence, and the one road the documents name is test support

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h229 (use, usability), the default branch at `0ecf6da830e4`, built and installed by the README's Install block, host x86_64. The cell is "tool mode × memory writes" of `OUTSIDE-use-matrix-4`; the table's word for it is right ("the agent writes and marks no memory", README L256), and this finding is the lead's fourth: what that leaves a person with.

**What I did.** As a person whose harness has tools alone, I started `eidnara-host gateway --tools '<bind>'` with the README's second launch (`{"request_id":"launch","versions":[1],"workspace":"ws-1","principal":"me","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"<repository>","existing_project":true}`), once under a plain client of the Model Context Protocol on standard input and output (a Bun script, no model) and once under OpenCode 1.19.6 with no Eidnara plugin, where the launch stood as a local MCP server in OpenCode's own configuration, behind my scripted model.

**What each surface said, word for word.**

- `tools/list`: `memory_find {"readOnlyHint":true}`, `memory_read {"readOnlyHint":true}`. Two tools.
- `tools/call` of `memory_write`, of `memory_put`, of `eidnara_memory` and of `memory_correct`: each `{"code":-32602,"message":"Unknown tool"}`.
- `memory_find` with a member `write` beside its three: `{"refusal":"malformed_request","request_id":"call-1"}`, `isError` true, and `Fix the request; the same line is refused again.`
- In OpenCode without the plugin, typed: "Please remember that the canary port is 6161." The request that the scripted model was sent held the tools `bash, edit, eidnara_memory_find, eidnara_memory_read, glob, grep, question, read, skill, task, todowrite, webfetch, write`: nothing to store with. A sentence typed in passing ("By the way, we deploy from the canary branch only.") brought 0 extraction requests in 20 s, and a later `eidnara_memory_find {"query":"canary",…}` answered `"results":[]`.

**The one road a document names.** The tool mode's section says: "Explicit memory waits for the contract's writes" and "in this release only the seeding mode adds a memory to it" (README L1160, L1168). The seeding mode's command stands in another section, the pinned build's (L910-915), which opens: "The seeding mode is test support and is to be removed." I walked it on the installed product:

```text
$ eidnara-host gateway --seed '{"workspace":"ws-1","directory":"<repository>","existing_project":true,"write":{"put":{"name":"h229-first","memory":{"category":"CONFIG_VALUES","summary":"The tool-only harness stores that the review port is 5151.","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}'
eidnara-host gateway: seeding rejected (seeding_marker_absent); nothing was written
eidnara-host gateway: the marker file /…/d/pi-ship/eidnara/portable-seeding.marker is absent or is not a regular file      (exit 1)
$ touch /…/d/pi-ship/eidnara/portable-seeding.marker     # the path is the refusal's; the README gives it for "$contract/data" alone
$ (the same statement)
{"object_id":"mem_fc28675ec4f341f137b6a77ad58ee39e","revision":1}                                                             (exit 0)
$ … "write":{"correct":{"predecessor":{"object_id":"mem_fc28…","revision":1},"memory":{… "summary":"… the review port is 5252." …}}}
{"object_id":"mem_f129d537ab907f78a1cb39d66b3978fc","revision":2}
```

Behind the `put`, `memory_find {"query":"review port",…}` gave `{"key":"mem_fc28…","label":"inferred","revision":1,"source":"memory"}` and `memory_read` the sentence with 5151; behind the `correct`, the same key at revision 2 and the sentence with 5252, each with `inferred: No verification or approval stands behind the record in the store now. Use it as a claim: show the caution with it, and check what it says before an act rests on it.` So a person can store and correct for a tool-only harness today, by a command that is called test support, behind a marker file, typed as one JSON statement that carries `source_kind` and `lineage` by hand, outside the harness; and what it stores is served as a claim.

**The counts.** Tools listed: 2, both read-only. Ways to store or correct through the harness: 0 of 5 tried (four tool names and one extra member). Ways outside the harness that a document names: 1 (the seeding mode), in a section for the pinned build; steps in it that I took from a refusal's text and not from a document: 1 (the marker's path under an installed product's data root).

**Where it stands.** `README.md` L245-256 (the table and the sentence under it), L1096-1176 (the tool mode; "What this release gives", L1160), L910-990 (the seeding mode). In the code: the tool mode's listing in `crates/portable-gateway` (two tools; D100 of `docs/DECISIONS.md` says the mode is "written by hand"), and the contract's `write`, which is a ticket in work (#2096) and no target of mine.

**What I would change, in the documents alone.** (1) In the row of the table, or in the sentence under it, say what a person can do about it today: "to add or correct a memory for such a harness, use Pi or OpenCode on the same project, or the seeding mode (test support), until the contract's `write` is served". (2) In the tool mode's section, where it says "only the seeding mode adds a memory to it", link the seeding mode's paragraph and give the marker's path for an installed product (`$XDG_DATA_HOME/eidnara/portable-seeding.marker`). (3) When #2096 lands, this cell of the table changes, and the generated table should take it from the harness's file and not from this sentence.

**Limits.** Claude Code was not run; the two clients above stood in for it. Version 1 of the contract, as the README's launches have it. One run of each.
