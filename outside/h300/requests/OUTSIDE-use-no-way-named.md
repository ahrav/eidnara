OUTSIDE use: three answers that leave a person with no way named: a contradicted rule, a disputed rule, and `eidnara review list` behind "start the daemon first"

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h300 (use, usability), bet "do what it says". Build: `origin/main` at `a611e993f0d3`, installed by the README's Install block on this x86_64 host, Pi 1.10.0, a scripted Bedrock peer. One run of each line.

**1. `contradict` names no way back though one exists.** `explicit_reject` and `quarantine` answer with "To take it back, run: /eidnara-memory-mark mark_stale <id> Once that is applied, state the rule again." `contradict`, which hides a rule from the same lists and searches, answers:

```
## Eidnara Memory: Applied
contradict: evidence shows that it is wrong. No list and no search shows it.
Disposition active -> contradicted, by contradict on mem_1aa2f3d98ca490d0f9a6d79352cf6631
Receipt #15.
```

The way exists: `/eidnara-memory-mark mark_stale mem_1aa2f3d98ca490d0f9a6d79352cf6631` answered "Applied … mark_stale: no list showed this memory, and the mark brings it back to the list, but not into the block. … Disposition contradicted -> stale … To have it back, state the rule again." A person finds it only in a line of the usage ("For a memory that no list shows, mark_stale and mark_disputed need a valid approval. …"), and by then no list shows the id, so the answer above is the last place that has it. Where: `takeBack` in `packages/opencode-plugin/src/shared/memory-mark-command.ts` near line 622 returns nothing for `contradicted`.

**2. A disputed rule is listed without the word and without a way.** After `mark_disputed … --path README.md@<oid>` ("Applied … It leaves the block and stays listed, and a search can still find it."), the list shows "- mem_97e6… not in block: User stated: We deploy from the release branch only." and its legend explains "block" and, where there is one, "stale" ("you marked it so. To have it back, state the rule again."). "disputed" stands nowhere on the page; `show` alone says "It cannot enter the block: the daemon holds it as disputed." Neither says how the rule comes back. Stating it again does it: I typed the sentence once more and the list then showed "- mem_17e066fbb3928f43b9e8b19ada559869 block: User stated: We deploy from the release branch only." above the disputed twin, which stays "not in block".

**3. `eidnara review list` sends to a start that leads to a refusal with three causes and no act.**

```
$ eidnara review list
Review list failed: the daemon connection file is absent; start the daemon first.
$ eidnara daemon start      (running)
$ eidnara review list
Review access is disabled: no review store is installed, or this bound root has no active MODULE memories authority, including no authority-route binding, or memory is off for this project. The daemon does not identify which cause applies.
```

On a default install the cause is none of the three as a person would read them: with `"memory_reviewer": { "enabled": true }` in the user's file the same command answers a page ("No completed outcomes on this page. …") and `eidnara review status` says "Activation (disclosure admission, not application): open". The refusal does not name that key.

**What I would change.** The sentences that would have been true: (1) under an applied `contradict` the same four lines as under `explicit_reject`; (2) a legend line "\"disputed\": you or the agent marked it so with evidence. …" with the way back that holds; (3) "Review access is off: memory_reviewer.enabled is not true in <your file>, …" first among the causes, since the CLI can read that file.

Records: `~/research/outside/out/c11-01-marks.txt`, `c3-02-told.txt`, `c3-07-otherkey.txt`, `c3-10-disputed-again.txt`, `c8-00-cli-daemon.txt`.
