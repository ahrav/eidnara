OUTSIDE use: an id asked from a session of another project is answered with two causes that do not hold, and the folder that holds it is not named

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h429 (use, ergonomics; the source's statement O5.5), host x86_64. Build: the default branch at `0826bd0a30d993465cb880482994c2e49a7394cc`, debug profile. Instrument `packages/e2e-tests/scripts/h429-ids.ts` on `eid-outside/eid-1/outside-h429-ergonomics`. Runs at the tip: run 3 (four cells, 10:09 to 10:20 UTC on 31 December) and run 5 (two cells, with the status read in step 8, 10:34 to 10:40); records in `~/research/outside/h429/run3/` and `run5/`; row 8 of `OUTSIDE-use-table-1.md`.

**What I saw.** The statement names a workspace with no repository, and the typed walk holds a known limit for a session below a checkout's root. In step 8 the story's person, who holds the decision's id from the first harness's list, opens a session two levels below the place (`docs/plans`) and asks the three doors that take the id. This is a session of another project in three of the four arrangements, and each time the answer is the same pair of sentences. In OpenCode below a checkout's root (cell OpenCode first, run 5), word for word:

    /eidnara-memory-mark list
    <root>/docs/plans has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
    To store a rule, state it as a plain sentence in a message of its own, ...

    /eidnara-memory-mark show mem_8b596aa1b9e20ba6c24ba47e373bb53f
    No memory of <root>/docs/plans has "mem_8b596aa1b9e20ba6c24ba47e373bb53f". A rejected memory is not listed, and one that a correction replaced can be missing as well.

    /eidnara-memory-mark mark_stale mem_8b596aa1b9e20ba6c24ba47e373bb53f
    Eidnara Memory: Preview Refused
    The named object does not exist, is not live, or is not scoped to this project. (invalid:not_found)

The rule stands, in the project of `<root>`: it was neither rejected nor replaced and missing. The answers name the session's own folder and say nothing of the folder that holds the rule. In the same session `/eidnara-status` does say it:

    ### Memory Project
    - Block, capture and list: <root>/docs/plans
    - Memory search, memory tool and the count: <root>
    An id that the agent's memory search or memory tool gives cannot be marked by /eidnara-memory-mark in this session. Start OpenCode at <root> to list and change its memories.

**The count, at the tip.** OpenCode below a checkout's root: 21 of 21 answers of the three doors (the bare list, the list, `show` and a mark under the first and the newest id; two cells of run 3, one of run 5) are the sentences above, and 0 of 21 name the checkout; the status of the same session names it, 1 of 1. Pi below a checkout's root goes by the checkout and answers for the rule, 14 of 14, and so does the tool mode bound there (Find one result, 2 of 2). In the folder with no repository every reader keeps another project two levels below: Pi 14 of 14 and OpenCode 14 of 14 with the same sentences, the tool mode's Find with no result (2 of 2) and its Read `missing` under every id and revision (24 of 24); Pi's status there reads `### Memory Project`, the subfolder's path and `- Memories: 0 (unavailable:no_required_consumer)`. That the project of a folder with no repository is that folder is the README's own sentence, so no document is contradicted; the words of the three doors are what this finding is about.

**What does name the folder.** `eidnara projects`, from a shell, on the data root of the cell with no repository (run 7, built with the prototypes below, which do not touch the command), status 0:

    <folder>  directory: here  memories stored: 1  waiting: none

No answer of the three doors, of the status below a folder with no repository, or of the README's bullets on the list names that command where a list is empty or an id is no memory's.

**Where it stands.** `noMemoryText` and the empty list's sentence (`packages/opencode-plugin/src/shared/memory-list.ts`) and the refusal's text (`kernel-client/state.ts`, line 207) are said whatever the cause. The sentence for the two roots exists: `unmarkable` in `packages/opencode-plugin/src/shared/memory-project.ts`, which `statusProjectLines` and `searchProjectLead` use; the command handler's list, `show` and mark (`src/hooks/context/command-handler.ts`, `executeMemoryList` and the mark's answer) do not call it.

**What I would change, and the prototype.** For OpenCode below a checkout's root: the three doors end with the status's sentence. Commit `a9f9f15c9f` on the branch does that (`listProjectLines` in `memory-project.ts`, 14 lines, and 13 lines added and 8 taken out in the command handler; one test in `src/hooks/context/earlier-id.test.ts` that fails without it and takes its sentence from `memory-project.test.ts`). With the plugins built from it, run 6 (cell OpenCode first at a checkout's root, 10:40 to 10:43 UTC), 7 of 7 answers of step 8 in OpenCode end with

    The list, show and a mark of this session go by <root>/docs/plans, and not by the memories of <root>.
    An id that the agent's memory search or memory tool gives cannot be marked by /eidnara-memory-mark in this session. Start OpenCode at <root> to list and change its memories.

and Pi's answers and every other step read as at the tip. For the folder with no repository I have no prototype: there the cause is not known to the plugin without a question to the daemon. The smallest words would be one clause in the two sentences, in the place of the two causes that are given whatever the case: that a memory of another folder is not shown here, and that `eidnara projects` lists the folders of the data root that have memories.

**A correction of my own.** The message of commit `a9f9f15c9f` says "28 of 28 answers of seat h429's run 3". 14 of those 28 are OpenCode's answers in the folder with no repository, which the prototype does not change; the count for a checkout is 14 of 14 in run 3 and 7 of 7 in run 5. I cannot amend a pushed commit; the records' commit says so again.

**Local checks at `a9f9f15c9f`.** `tsc --noEmit` and `biome check .` in `packages/opencode-plugin`; `bun test src/shared/memory-project.test.ts src/hooks/context/` there (2,728 tests, 0 fail): green. The whole package's tests ran green at the commit before (`OUTSIDE-use-copied-id-additions.md`), not again at this one.

**Limits.** The model is scripted and the daemon is the walk's fixture. The limit below a checkout's root is the typed walk's own (`OWN_PROJECT`), and seats h154, h169 and h214 walked which project a place gets; I read none of their records, and this finding is only about what the three doors say to a person who brings an id. One host; the tip's answers in three cells, the prototype's in one.
