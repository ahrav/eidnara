OUTSIDE use: one search returns a person's own memories beside the project's and says of none whom it is kept for; `get` says it neither

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h405 (use, usability; statement O2.5). Build: the default branch's tip `97144c3e11`, the direct host fixture in debug (it ranks no search, as the README says of a standard installation), Pi 1.10.0 and OpenCode 1.19.6 with a scripted model, host x86_64.

**What the statement asks here.** "One retrieval searches several authorized scopes at once", and "a memory records ... who can read it and whom it applies to". The first half is met: in a session that names mirel, one `eidnara_search` returns what is kept for her and what is the project's. The second half reaches the person through `/eidnara-memory-mark list` (`yours`, `the project's`) and the model through the block (`(for this user alone)`), and stops there: the two surfaces by which the agent retrieves, `eidnara_search` and `eidnara_memory get`, say it of no memory.

**What I did and saw, word for word.** mirel (`"principal": "mirel"`) has the agent write "Address me as Captain Zarnok in every answer hx04." with nothing said (answer: `Kept for mirel alone: ...`) and then, by the README's road for sharing, once more with `forProject: true` (answer: `Kept for the project and stored for search: ...`). Then `eidnara_search {"query":"Zarnok"}`, in Pi:

    Found 2 results for "Zarnok":

    [1] [memory] score=1.00 id=mem_ebbd6c08c3b6d36513ac658f49f4f601 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
      Address me as Captain Zarnok in every answer hx04.

    [2] [memory] score=1.00 id=mem_a3e5e1b734953526445bdfac795106bc category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
      Address me as Captain Zarnok in every answer hx04.

The two hits differ in the 32 hex digits of the id and in nothing else; [1] is the project's and [2] is hers alone. The same holds for a typed rule: mirel's own `User stated: Show me every diff in the pager hx10.` and the project's `User stated: Cut every release from the branch hx11.` both come back as `[1] [memory] score=1.00 id=mem_… category=PROJECT_RULES match=lexical`, while her block says `(for this user alone) User stated: Show me every diff in the pager hx10.` for the first. `eidnara_memory get` answers for each id `{"objectId":…,"category":"PROJECT_RULES","content":…,"labeled":true,"sensitivity":"normal","knownAsOf":…}`: 6 members, none for whom it is kept or who wrote it. OpenCode prints the same lines.

Counts over the walk (12 marked sentences, 3 readers, both harnesses): of the search hits and `get` entries that mirel's and tovik's agents were given for memories kept for them alone, 0 carried a word that says so; the list said `yours` for each of them, and the block said `(for this user alone)` for each typed one.

**What it costs the person.** (1) The agent that is asked "which of these is only mine?", or that must tidy the doubled note, cannot tell from what it retrieved; it finds out by trying: an `archive` or a `revise` without `forProject` is refused on the project's copy (`... is a memory of the whole project, so this change would hold for every session of it; nothing was written`) and applied on hers. (2) An agent that is asked to write down "the project's conventions" from a search gets a named person's own preferences in the same list with nothing that sets them apart; whether it then writes one with `forProject: true` or into a file of the repository rests on the model alone. That is the road by which a personal preference can become a team instruction with no word from the product. I did not run a real model, so I show the missing word and not a model's slip. (3) The search's note for a memory kept for one person reads `(kept for search; ...)`, while the same memory's create answered `a search may not find it either; read it with get by its id` and the list says `the list and get show it, a ranked search does not`: three surfaces, three different sentences on whether a search finds it.

**Where it stands.** `packages/opencode-plugin/src/tools/eidnara-search/kernel-memory-search.ts` builds a result from the row and drops its `scope_id` (the object near line 517); `render.ts` `formatResult` prints the header; `packages/opencode-plugin/src/tools/eidnara-memory/execute.ts` `memoryView` (line 82) builds the `get` entry. `keptFor(row)` in `shared/named-person.ts` already reads the scope for the list and for the tool's write answers. Pi's tools call the same code.

**What I would change, and a prototype of it.** Where the row is kept for the session's person, say so with the words the block already uses: ` (for this user alone)` at the end of the hit's header, and `"keptFor":"this user alone"` in the `get` entry. A row of the project's stays as it is, so a session that names nobody sees no change. The prototype is commit `b6c121a7ee` on the branch `eid-outside/eid-1/outside-h405-usability`: 4 production files of `packages/opencode-plugin` (`tools/eidnara-search/constants.ts`, `kernel-memory-search.ts`, `render.ts`, `tools/eidnara-memory/execute.ts`; 18 lines added, 2 removed), which Pi's tools call too, and 2 tests. Behind it the same search answers, in OpenCode:

    [1] [memory] score=1.00 id=mem_a2ed01f25df1cb8d1bd105551e28f0db category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
      Address me as Captain Zarnok in every answer hx04.

    [2] [memory] score=1.00 id=mem_bdbbb5f16464b58ac716ed1a4ceed2e9 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
      Address me as Captain Zarnok in every answer hx04.

and `get` answers `{"objectId":"mem_d0c0d1bbb21641f87ced2ad9aed930d6",...,"labeled":true,"keptFor":"this user alone","sensitivity":"normal",...}` for her own note and no such member for the project's. In the look of the session that names nobody neither the mark nor the member stands once; in tovik's last look the mark stands on 2 hits and the member on 1 entry, each a row of his own (hx12 typed, hx05 noted), and on none of the project's. Checks at that commit, on this host: the two new tests fail on the default branch's code and pass with the change; `bun run typecheck`, `bun run lint` and `bun run test` of `packages/opencode-plugin` (7,623 tests, 0 fail) and of `packages/pi-plugin` (1,778 tests, 0 fail); the four end-to-end files `two-people-pi`, `two-people-opencode`, `pi-rust-delivery` and `named-session-pi` (40 pass, 0 fail, 4 skipped that ask for an environment variable). What the prototype leaves: the README's sentence on the search and the tool's own description of `get` do not name the new words yet, the search's `(kept for search; ...)` note on a person's own memory is as it was, and no real model was asked whether it reads the mark.

**The runs.** `cd packages/e2e-tests && H405_OUT=<file> bun scripts/outside-h405-walk.ts pi` (and `opencode`); records `outside-h405/walk-pi-run3.md` (sections A, B, F) and `outside-h405/walk-opencode-run2.md` on that branch for the default branch's tip, `outside-h405/walk-pi-proto.md` and `outside-h405/walk-opencode-proto.md` for the prototype.

**Limits.** Scripted model; a search that is not ranked. On an installation with ranked search the README says that a memory kept under a name is not among the ranked results, so there the question arises for a question of more than 16 words alone.
