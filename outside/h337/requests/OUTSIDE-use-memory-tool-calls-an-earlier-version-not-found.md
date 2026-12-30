OUTSIDE use: the memory tool calls the id of an earlier version "not found", where the operator's command names the newest version

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h337 (use, ergonomics), bet "the correction that missed" (O5.1). Build: `origin/main` at d16cd9156, installed by the README's Install block on an x86_64 host, Pi 1.10.0 and OpenCode 1.19.6, a scripted agent that reads each tool's answer out word for word; records on the branch `eid-outside/eid-1/outside-h337-ergonomics` under `outside/h337/`.

**What I saw.** In the morning, in Pi, the agent wrote a memory with `eidnara_memory` and revised it once (`seeds` of `out/run-a.json`, key T39):

```
create -> {"action":"create","outcome":"applied",...,"objectId":"mem_c881cd546473193e2eb53d4c7e4e8f1a","served":"search_only",...}
revise -> {"action":"revise","outcome":"applied",...,"objectId":"mem_b5956c14bc3500b69b429e91b3fc079b",...,"objects":["mem_b5956c14bc3500b69b429e91b3fc079b","mem_c881cd546473193e2eb53d4c7e4e8f1a"]}
```

In the afternoon, in OpenCode, the person corrects it once more and gives the agent the id they kept from the morning's first answer (correction C13, the same in 4 of 4 tellings):

```
Use the memory tool to revise mem_c881cd546473193e2eb53d4c7e4e8f1a to: The CI pipeline runs on self-hosted runners labelled shop-ci-xl.
TOOL SAID: Error: memory not found or not visible from this project: mem_c881cd546473193e2eb53d4c7e4e8f1a
```

Nothing was written, which is right. But the answer says "not found" of an id that this tool handed out in the morning's session of the same project, and it names no next step: not that the id is an earlier version, not the newest version's id. The next sessions of both harnesses still find `shop-ci-large` (C13: search "-+old" in both). An agent that is told "not found" has two plausible moves, to tell the person the memory does not exist, or to `create` the corrected text as a new memory, which leaves a second row beside the newer version; the rig's agent stops at reading the answer out, so neither was played.

The operator's command meets the same case and leads on (correction C15, an earlier version's id of a rule of the user's, 4 of 4 tellings):

```
/eidnara-memory-mark mark_stale mem_a00b4d21cac7f65c43766bc240955149
Eidnara Memory: Not Applied

mem_a00b4d21cac7f65c43766bc240955149 is an earlier version of mem_b549c9dee9577fc89bec3df04f34ee3f; this answer is for the newest.
- mem_b549c9dee9577fc89bec3df04f34ee3f
  block: User stated: No: we deploy from the release branch after all.

Nothing was written. To mark the newest version, run:
/eidnara-memory-mark mark_stale mem_b549c9dee9577fc89bec3df04f34ee3f
```

The person ran the command it names and the right row went stale. The tool's own `get` also names an earlier version (`earlierVersionText` in its notes); `revise`, `archive` and `merge` do not.

A second refusal of the tool reads no better to a person (correction C26, a merge of two memories that the list shows as rows of the same kind of id):

```
telling a: Error: merge targets have different lineages (source_id/source_kind); one survivor cannot supersede them all. Merge same-lineage memories only.
telling b: Error: merge targets span categories (CONFIG_VALUES, PROJECT_RULES); one survivor cannot replace facts from different categories. Merge same-category memories only.
```

One of the two rows was a statement of the user's by then (a correction typed in Pi had taken the place of the agent's memory, C22). The list tells the two apart as `block:` and `not in block (written with the memory tool; a search finds it):`; the refusal speaks of `source_id/source_kind`, names neither row, and does not say which of the two is the user's statement or that the way to join them is to state the joined rule in a plain sentence. Nothing was written (right), and the next sessions kept both old rows.

**Where it stands.** `packages/opencode-plugin/src/tools/eidnara-memory/execute.ts:353-366` (`requireVisible`, the refusal text at `:361`, and the archive's at `:891`); the sentence and the lookup that `get`, `list`, `show` and the marks use are `earlierVersionText` and `newestVersions` in `packages/opencode-plugin/src/shared/earlier-version.ts`, which `execute.ts` already imports (`:8`) and uses for `get` alone (`:698`, `:783`). The merge refusals: `execute.ts:293` and `:313`.

**What I would change.** The smallest thing: where a `revise`, `archive` or `merge` target is not served, ask `newestVersions` for it before refusing, and where it has a newer version answer `Error: mem_c881… is an earlier version of mem_b595…; nothing was written. Send the call again with mem_b595… if that is the memory you mean.` It writes nothing, as now, and reuses the lookup that `get` has. For the merge: name the row that rests on the user's statement and the way on (`state the joined rule in a plain sentence, or merge memories that the tool wrote`).

**A prototype.** On the branch `eid-outside/eid-1/outside-h337-ergonomics`, as its own commit (a8c263094, "Prototype: a write of the memory tool under an earlier version's id names the newest version"): `execute.ts` gains one helper that reuses `readNewestVersions`, called ahead of the three refusals; 81 lines added and 7 removed with the test. `bun test src/tools/eidnara-memory/execute.test.ts`: 90 pass. With the change taken out, 3 of them fail; with a head named without the check that this project is served it, 3 others fail. The tools' tests and the earlier-id tests of both plugins pass (807 tests of the OpenCode plugin's, 230 of Pi's), and so do typecheck and lint of the OpenCode plugin. The existing test that held "it changes no memory and looks for no newest version" for the three writes is changed by it: it now holds "changes no memory and names the newest version", so this is a change of a behavior that a ticket of 28 December pinned as left alone, and the lead's to rule. Run live, with tarballs packed from that commit (telling f, `out/run-f.json`), the same correction C13 read:

```
Use the memory tool to revise mem_f6330e133ac0e7b6760a3436fe665a36 to: The CI pipeline runs on self-hosted runners labelled shop-ci-xl.
TOOL SAID: Error: mem_f6330e133ac0e7b6760a3436fe665a36 is an earlier version of mem_a66a2d4ea4e5661c26bbb1e882b73874; nothing was written. Send the call again with the newest version if that is the memory you mean.
Use the memory tool to revise mem_a66a2d4ea4e5661c26bbb1e882b73874 to: The CI pipeline runs on self-hosted runners labelled shop-ci-xl.
TOOL SAID: {"action":"revise","outcome":"applied",...,"objects":["mem_a66a2d4ea4e5661c26bbb1e882b73874","mem_bfb2e22c86fcda055ff0a2a0af54c55c"]}
```

and the right row changed alone; the next sessions of both harnesses found `shop-ci-xl` and no longer `shop-ci-large`. The prototype leaves the merge's two refusals as they are.

**Limits.** One memory and one merge, the same answers in four tellings (two readers, each twice); what a real agent does with "not found" was not played. The prototype was run live once, in one telling.
