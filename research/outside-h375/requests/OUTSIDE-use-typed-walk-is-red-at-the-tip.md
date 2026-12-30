OUTSIDE use: the repository's own typed walk ends with status 1 at the tip: in its two "ends early" cells a tool-only host is given the old decision first (marked `inferred`) and the correction second, which is neither the cell's limit nor its goal

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h375 (use, usability; for the source's statement O3.2). I ran the walk because it is the repository's own path to the example `resumed_task` over a store that Pi and OpenCode wrote, which is the case the README's one sentence on the example speaks of. Host x86_64. Build: the default branch's tip `225fe36e0c`, built as the header of `packages/e2e-tests/scripts/typed-walk.ts` says (the debug `eidnara-host`, the example, `shm-native`, the OpenCode plugin, `ensure:pi-dist`), OpenCode 1.19.6 and Node 24.24.0 first on `PATH`, `TMPDIR` a directory of the seat's own of 28 bytes. The command, from `packages/e2e-tests`: `bun scripts/typed-walk.ts`. Three whole runs: at the tip at 22:15 and at 22:18 UTC on 30 December, and at `59ad26f513` (the merge of #2520, which brought the host's task into the walk) at 22:26 UTC; a fourth at `f3f162da0e` (the merge of #2476). Logs: `~/research/outside/logs/typed-walk.log`, `typed-walk-run2.log`, `walk-at-59ad26f513.log`, `walk-at-f3f162da0e.log`.

**What I saw, word for word, equal in all four runs.**

    The host's task is the example `resumed_task`; it stands in the place of another system's host.
    Pi first, at a checkout's root: retrieved, retrieved, and used by the host's task, resumed and told `changed`
    OpenCode first, at a checkout's root: retrieved, retrieved, and used by the host's task, resumed and told `changed`
    Pi first, in a directory with no repository: retrieved, retrieved, and used by the host's task, resumed and told `changed`
    OpenCode first, in a directory with no repository: retrieved, retrieved, and used by the host's task, resumed and told `changed`
    Pi first, in a directory with no repository, through a link: retrieved, retrieved, and used by the host's task, resumed and told `changed`
    OpenCode first, in a directory with no repository, through a link: retrieved, retrieved, and used by the host's task, resumed and told `changed`
    Pi first, two levels below a checkout's root: known limit: below a checkout's root OpenCode keeps another project
    OpenCode first, two levels below a checkout's root: known limit: below a checkout's root OpenCode keeps another project
    Pi first, at a checkout's root, the first session ends early: expected nothing, then the decision, and the decision by the tool mode's Read; read nothing, then the correction, and the decision and the correction by the tool mode's Read
    OpenCode first, at a checkout's root, the first session ends early: expected nothing, then the decision, and the decision by the tool mode's Read; read nothing, then the correction, and the decision and the correction by the tool mode's Read
    8 cells as expected, 2 of them known limits
    typed-walk exit=1

**The counts.** 8 of 10 cells as expected (6 of them with the host's task: the example used the correction and was told `changed` in 6 of 6); 2 of 10 cells failed, the same two in 4 of 4 runs; status 1 in the 3 runs whose status I kept (the fourth printed the same lines, and I ended my wrapper before it wrote the status).

**What the two cells show.** Their row in the script (lines 138 to 147) expects, as the goal, "nothing", "the correction", "the correction", and holds the cell meanwhile to a limit of ticket 1678, "a statement read late replaced the correction", which shows "nothing", "the decision", "the decision". The tip shows a third thing: the first harness's block behind the correction holds the correction (the goal), and the tool mode's one Find gives both rules. I ran the two cells once more with a copy of the script that prints the tool mode's answers whole (`~/research/outside/typed-walk-h375.ts`, three changed lines; `logs/typed-walk-raw.err`), 22:35 UTC, both cells alike but for the keys:

    h375 find: {"request_id":"call-1","results":[{"key":"mem_2d268823cd0c8b79bc25b2ebdc294b8e","label":"inferred","revision":1,"source":"memory"},{"key":"mem_b229211197c844efb92b11bb9000212a","revision":1,"source":"memory"}],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
    h375 read: {"content":{"category":"PROJECT_RULES","rationale":"Name every temporary file with the prefix zq17.","summary":"User stated: Name every temporary file with the prefix zq17."},"outcome":"content","provenance":{"label":"inferred","lineage":"memory_capture","scope":"workspace","source_kind":"assistant"},"request_id":"call-2","revision":1}
    h375 read: {"content":{"category":"PROJECT_RULES","rationale":"Name every temporary file with the prefix kw83.","summary":"User stated: Name every temporary file with the prefix kw83."},"outcome":"content","provenance":{"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"},"request_id":"call-3","revision":1}

So behind a decision that was read for memory late, a host with tool access alone is given the old decision (`zq17`) as the first result, with the label `inferred` and the opening "User stated:", and the correction (`kw83`) as the second, with no label. Neither is marked `outdated`, and no link joins them (each is its own key at revision 1). The harnesses' own block gives the correction alone.

**Two things follow, and I keep them apart.**

1. *The walk is red on the default branch and no lane says so.* The cell is written to fail "where it shows anything else" than its limit, and it does: the limit's row is stale. It was already so at the merge of #2520, whose change added the host's task to this script. I am searching the merges behind #2301 for the one that changed the showing and will file what I find as a second request (`OUTSIDE-use-typed-walk-first-red-merge.md`).
2. *What a tool-only host is given.* By the contract's rows the host uses the first as "a claim" and the second as it stands; a model that takes the first result follows the old decision. The example `resumed_task` would take the correction here, since it takes the first result with no label: its rule is what protects it, and it is the rule that my finding `OUTSIDE-use-resumed-half-refuses-what-a-fresh-start-takes.md` weighs from the other side.

**Where it stands.** `packages/e2e-tests/scripts/typed-walk.ts` lines 138 to 147 (the row and its limit), `walk` and `shownIn` (a rule counts as shown by a summary, whatever its label). The ticket in whose field this lies is #1678, with the open branches of the tickets on the order of typed statements; I read none of their pull requests.

**What I would change.** For the script, by whoever holds #1678's field: the limit's `shows` becomes what the tip shows (`"nothing", "the correction", "the decision and the correction"`) with its clause reworded ("a decision read late stands beside its correction, marked `inferred`"), so that the walk is green again and turns red at the next change. For the product: the lead's to weigh against the tickets in work; the run says only that the goal's third reading is not met and the limit's is no longer what happens.

**Limits.** A scripted model whose extractor names the stored rule that a message changes, as the script's header says; the fixture daemon of the script; four whole runs and one of the two cells alone, on one host. I did not read the daemon's store behind the cells: the script removes each world.
