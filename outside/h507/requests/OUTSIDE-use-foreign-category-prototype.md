OUTSIDE use: prototype, a revise or a merge that keeps another writer's category says whose the category is and what to state (25 lines of source, one test, one README sentence)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h507 (use, usability; statement O5.1). The prototype for the finding `OUTSIDE-use-revise-of-a-tool-record-names-seven-categories`, the smaller of the two changes named there, on the branch `eid-outside/eid-1/outside-h507-usability` as commit `eb78d45258` (pushed 06:09 UTC on 1 January; no pull request), above the seat's first prototype.

**The change.** `packages/opencode-plugin/src/tools/eidnara-memory/execute.ts`: a new `refuseKeptForeignCategory`, called in the revise and the merge path ahead of the shape check. Where the call states no category and the one it would keep is none of the tool's, the refusal reads:

> mem_2d9b66a544c4e01c86fd4f859de391e7 is filed under the category FACT, which is none of this tool's: another writer stored it, as a gateway's write does. Nothing was written. To change it here, state in 'category' one of PROJECT_RULES, ARCHITECTURE, CONSTRAINTS, CONFIG_VALUES, NAMING, or FINDING with 'evidence'.

in the place of `unknown claim category: FACT (expected one of PROJECT_RULES, ARCHITECTURE, CONSTRAINTS, CONFIG_VALUES, NAMING, FINDING, REJECTED_APPROACH)`. A call that states an unknown category itself keeps that sentence. The README's sentence on this case ("What a call of `memory_write` leaves") now reads: "The plugins' `revise` of a record whose category is none of theirs wants a category of theirs stated: one of the five of a positive memory, or `FINDING` with `evidence`; its refusal names them."

**The runs.** The walk again with the change in the plugins' source, over the installed daemon (record `c07-category-prototype.txt`): the tool-only harness puts two facts under `FACT`; Pi's memory tool: a revise with no category gets the sentence above, a merge with none the same for both ids ("mem_2d9b... and mem_641f... are filed under the category FACT ... another writer stored them ..."), a revise under `FINDING` with `evidence` is `applied`, and again under the same call id `already applied`; the tool-only harness then reads `changed` to revision 2 and the record under `"category":"FINDING"`. Count 2 before and behind. The agent reaches the applied call with 1 refused call that names what works, where the tip took up to 4.

| Check | Result |
| --- | --- |
| `bun test src/tools/eidnara-memory/execute.test.ts` (the changed case takes the new sentence written out by hand, for a revise and a merge, and keeps the old sentence for a stated unknown category and `a FINDING needs 'evidence'`) | 232 pass, 0 fail |
| `bun run test` in `packages/opencode-plugin`; in `packages/pi-plugin` | 7885 pass, 0 fail; 1852 pass, 0 fail (`logs/14-opencode-plugin-tests-second-prototype.log`) |
| `bun run typecheck` in both packages, `biome check` of the directory, `scripts/forbid-comment-markers.sh`, `bun test ./scripts/check-doc-anchors.test.ts ./scripts/readme-search-claim.test.ts` | clean; clean; 0; 62 pass, 0 fail |

**Not in it, for the lead's ruling:** the other change named in the finding (a revise that states no category keeps the record's own, whatever it is), which #2680's test rules out on purpose ("Rejects a revise that keeps whatever category a record has"); and that the correction still renames the fact's kind. Not run: the end-to-end suite and GitHub's checks.
