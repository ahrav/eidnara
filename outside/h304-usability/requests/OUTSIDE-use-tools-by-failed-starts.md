OUTSIDE use: the tools of each means are learned by one failed start a means, eight starts for two harnesses

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

**What I saw.** The file of fixed inputs must state, for each harness and each means, every tool that the arm offers the model (`permissions.tools`), and "An arm that offers others ends the run" (`GivenInputs` in `packages/e2e-tests/src/ab-eval/compare.ts`). No document lists these tools, `--plan` does not print them, and no file of inputs stands in the repository. The run tells them one arm at a time: it lives every arm ahead of the one that differs, ends there, and leaves a directory that the next start refuses. For OpenCode and Pi that was eight failed starts, and a fifth start for each harness made the trial.

**The runs that show it.** Clone at `bd29b007b` (the head of pull request #2366), my own workflow, the scripted model, on the seat's worker (x86_64); logs b10, b12, b13, b14 and e01 to e04:

```
eval:compare: the arm opencode-fresh-none: Error: turn 1:1 offered bash,edit,glob,grep,question,read,skill,task,todowrite,webfetch,write and the inputs state bash,read          (16 s, 33 MB left in --out)
eval:compare: the arm opencode-fresh-keyed: Error: turn 1:1 offered bash,edit,glob,grep,keyed_lookup,keyed_search,question,read,skill,task,todowrite,webfetch,write and the inputs state bash,lookup,read,search          (26 s, 71 MB)
eval:compare: the arm opencode-fresh-eidnara: Error: turn 1:1 offered bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write and the inputs state bash,eidnara_search,read          (49 s, 307 MB)
eval:compare: the arm opencode-fresh-eidnara_off: Error: turn 1:1 offered bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,glob,grep,question,read,skill,task,todowrite,webfetch,write and the inputs state bash,edit,glob,grep,question,read,skill,task,todowrite,webfetch,write          (62 s, 537 MB)
eval:compare: the arm pi-fresh-none: Error: turn 1:1 offered bash,edit,read,write and the inputs state bash,read          (8 s)
eval:compare: the arm pi-fresh-keyed: Error: turn 1:1 offered bash,edit,mcp__keyed__lookup,mcp__keyed__search,read,write and the inputs state bash,read          (9 s)
eval:compare: the arm pi-fresh-eidnara: Error: turn 1:1 offered bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,read,todowrite,write and the inputs state bash,read          (17 s)
eval:compare: the arm pi-fresh-eidnara_off: Error: turn 1:1 offered bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,read,todowrite,write and the inputs state bash,read          (23 s)
```

Each sentence tells the cure for its own arm, which is why I count none of them as a refusal without a cure. The cost is the count: 210 s of arms lived and thrown away, and a new `--out` each time (`.../trial-1 already holds entries from an earlier run; pass a fresh --out`). With a provider behind the arms each thrown arm is also paid for.

One thing a newcomer would not guess: `eidnara_off`, "Eidnara installed with its memory turned off", offers the model the same four tools of Eidnara as `eidnara` does, in both harnesses. I had stated the harness's own tools for it and lost a start to that.

**Where it stands.** The check is in the driver's turn (`turn 1:1 offered ... and the inputs state ...`, `src/ab-eval/compare.ts`); `checkHarness` there refuses ahead of the run only where the inputs state no tools at all for a means. `usage.comparePlan` (`src/ab-eval/usage.ts`) prints cells, sessions, turns and probes.

**What I would change.** One of three, the smallest first: (1) a file of inputs for the two tracked harness files beside them in `packages/e2e-tests/harnesses/`, which the README names, so that a first run copies it; (2) the tool lists of each means in the README's section, for the pinned releases; (3) the first arm of each means asks its harness for the tools ahead of any history, so that one start names every list that differs. The eight lists stand in table part 1 and in `inputs-both.json` on my branch.

**Seen again at the pull request's newer head `323874e21`** (log r07): the sentence for `opencode-fresh-none`, 16 s.
