OUTSIDE use: A word that two packages use for two things: Pi's search returns both as "in this package" with the other package's first, and OpenCode's search in a package finds neither, though the session's own block holds one

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h214 (use, usability), bet "My repository is a monorepo". Build: default branch at `d46840105`, made and packed by the README's Install steps, Pi 1.10.0 and OpenCode 1.19.6, x86_64 Linux; a scripted model behind the seat's proxy, which calls `eidnara_search` where I type "Search your memory for: WORD"; made-up text. One run, each cell once. The install is the standard one: the tool says "the fused search route is unavailable (no_manifest); results come from the legacy snapshot scan".

**Task 9.** In the repository `~/work/orchard` two packages use one word for two things. Typed, one sentence a message:

- Pi, in `packages/billing`: "A ledger in this package is the append-only table of money movements."
- Pi, in `packages/web-ui`: "A ledger in this package is the sidebar that lists the pages a visitor opened."
- OpenCode, in `packages/billing`: "A docket in this package is the queue of invoices that wait for a tax check."
- OpenCode, in `packages/web-ui`: "A docket in this package is the drawer that shows a visitor's saved filters."

**Pi, a session in `packages/web-ui`, "Search your memory for: ledger"** (`~/research/outside/runs/t9-pi-webui-search-ledger.txt`, the tool's result as the harness sent it back, seq 98):

```
Found 2 results for "ledger":

[1] [memory] score=1.00 id=mem_e3da6e659356ccb873745185d80641d2 category=PROJECT_RULES match=lexical
User stated: A ledger in this package is the append-only table of money movements.
{"anchor":"anchored","citation":"source_capture_off","message":"822e0581","model":"amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0","quote":"A ledger in this package is the append-only table of money movements.","session":"01a2beb0-da9b-71b1-9b67-2587d9145551","source":"memory_capture","speaker":"user"}

[2] [memory] score=1.00 id=mem_dd09b6f326d4da3dc5ec3ac71ad49a1c category=PROJECT_RULES match=lexical
User stated: A ledger in this package is the sidebar that lists the pages a visitor opened.
{... "session":"01a2beb0-3b38-717c-830c-f99c25bd3950","source":"memory_capture","speaker":"user"}
```

The session works in `web-ui`, and the first result is the other package's meaning; both score 1.00; both say "this package"; the line under each names a session id and a message id and no directory. The same two in the same order came back in a Pi session in `packages/billing` (`runs/t9-pi-billing-search-ledger.txt`, seq 101): the order does not follow the place. The session's `<project-memory>` block holds both lines too (finding `OUTSIDE-use-pi-gives-every-packages-rules-to-every-package`). Count: 2 of 2 searches return two definitions of "a ledger in this package" with nothing to tell them apart; in 1 of 2 the other package's stands first.

**OpenCode, a session in `packages/web-ui`, "Search your memory for: docket"** (`runs/t9-oc-webui-search-docket.txt`, seq 107). The block of that same request holds "mem_8a7cf9dfd1005f5ae7be2b8d55eeb97e: User stated: A docket in this package is the drawer that shows a visitor's saved filters." The tool answered:

```
Memory search and the memory tool go by the memories of /data/tsw/tmp/h214.paKp8r/h/work/orchard; this session's block, capture and list go by /data/tsw/tmp/h214.paKp8r/h/work/orchard/packages/web-ui.
An id that the agent's memory search or memory tool gives cannot be marked by /eidnara-memory-mark in this session. Start OpenCode at /data/tsw/tmp/h214.paKp8r/h/work/orchard to list and change its memories.

Memory: the fused search route is unavailable (no_manifest); results come from the legacy snapshot scan.

No results found for "docket" in the memories of /data/tsw/tmp/h214.paKp8r/h/work/orchard.
```

Then "Search your memory for: ledger" in that OpenCode session (`runs/t9-oc-webui-search-ledger.txt`, seq 110): "Found 2 results", the two Pi-typed sentences above, neither of which is in that session's block. So in OpenCode in a package:

- the agent's search cannot find a statement that the session itself was given at its start (0 of 2 "docket" statements found from `packages/web-ui`; a session at the root would find none either, since neither is stored for the root);
- what it does find are statements of another memory, phrased "in this package", which `/eidnara-memory-mark` in that session can neither list nor mark, as the tool's second line says;
- the README has the sentence ("a session started below a checkout's root searches another project than its block and capture use") in the Search paragraph of "What it does", and the tool says so in each answer. What neither says is the consequence: `eidnara_search` "finds it before that" and "returns the entries left out" (README lines 21 and 26) do not hold for a session below the root, and a block notice that sends the agent to `eidnara_search` for entries left out sends it to another memory.

**Task 9 by harness.** Pi: 1 typed line, both meanings, no way to tell which is this package's. OpenCode in a package: 1 typed line, no result for the word the package itself defined; no way by search. OpenCode, the person's own road: `/eidnara-memory-mark list docket` in `packages/web-ui` finds the package's one; nothing finds both.

**Where in the code.** `packages/opencode-plugin/src/shared/memory-project.ts`, `memoryRoots` (line 55): `session` is the directory, for block, capture and list, and `checkout` the worktree root, for the tools (`packages/opencode-plugin/src/tools/eidnara-search/execute.ts`); the search hit's JSON (`anchor`, `citation`, `message`, `session`, `source`, `speaker`) has no field for the directory the statement was typed in, and the ranking has nothing to prefer the session's place by.

**What I would change.** Keep the directory of the session with a captured statement and print it in the hit ("stated in packages/billing"); among equal scores put first the hits stated at or above the session's directory. For OpenCode: have the tools search the block's project as well as the root's (two reads, each result named by its memory), or bind block and capture to the root as Pi does; one of the two, so that a search can find what the block holds.
