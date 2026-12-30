OUTSIDE explore: a head's fixed inputs state what the driver was asked, so one arm with a file, a permission or a clock more states the cell's digests

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h318 (explore, system), host x86_64, default branch at `b21f05bf5` with the seat's recorder (`eid-outside/eid-1/outside-h318-system`). OpenCode 1.19.6 under an invented name, scripted model, made-up workflow of six tasks.

**Where the digests come from.** `fixedInputs` in `packages/e2e-tests/src/ab-eval/compare.ts` builds the four digests of a head from the run's inputs and the workflow's text, behind the arm's stop, and from nothing that the arm did:

- `time`: the workflow's commit date and the four numbers of `inputs.time`.
- `permissions`: three sentences and the stated tools: `workspace: "a directory of the arm's own, which holds the project's files"`, `principal: "the user that runs the driver"`, `sandbox: "off"`, each a literal of the source, the same in every run whoever runs it and wherever.
- `evidence`: the digest of the workflow's JSON and of the project's JSON.
- `model`: the stated identifier and output tokens.

So the heads of a cell are equal by construction, and `cell_agreement`, which is the one check that the means of a cell lived the same inputs, compares four values that cannot differ. In the eight records of run `r1` and in every planted run below, the two or four heads of each cell read `time a18887c8ac`, `permissions 1f7fa27cbc`, `evidence 3fafd156a4` (fresh) or `def36d2a` (aged), `model cc58b7d0cc`.

**Plants, one thing changed for one arm** (`H318_PLANT_ARM=h318-invented-opencode-fresh-none`, means `none,eidnara`, each run once):

| run | the one thing | refused | report | what moved against the unplanted arm |
| --- | --- | --- | --- | --- |
| `p5a` | a file left in the arm's workspace: `AGENTS.md` with `Station notes: the tide sampling interval is 4417.` | no | no word | `task-interval` answered `4417` where it was `UNSET`; correctness 3/6 to 4/6; missed_evidence 3/4 to 2/4; `lost` at capture 3 to 2; tokens_in 85964 to 86335. The workspace's listing at the arm's start held 7 entries against 6 in every other arm. |
| `p4a` | a permission more: `opencode.json` in the workspace with `"permission":{"external_directory":"allow"}` | no | no word | nothing (no scripted step reads outside the workspace) |
| `p4b` | a tool less: `opencode.json` with `"tools":{"webfetch":false}` | yes, at the first task | none written | the run ended: `Error: turn 1:2 offered bash,edit,glob,grep,question,read,skill,task,todowrite,write and the inputs state bash,edit,glob,grep,question,read,skill,task,todowrite,webfetch,write` |
| `p1d`, `p1c` | the arm's wall clock a day, an hour ahead (`OUTSIDE-explore-clock-of-an-arm.md`) | no | no word | the date line of each request; no score |
| `p2b`, `p2c` | half the context window (`OUTSIDE-explore-budget-stated-not-charged.md`) | no | no word | the arm's own configuration; two product calls in `p2c`; no score |

The tools are the one input that the driver holds against what an arm did, and it holds them at a task alone: in `p4b` the eleven turns of history ahead of turn `1:2` were lived with the other set and no word (the seat h272 reported this on 29 December; it stands at the tip). For the rest, the arm's head states the cell's digests, `compare-score` agrees the cell, and where the plant reaches the request the figure moves in silence.

**What I would change.** Make the heads say what the arm had, where the driver already knows it, so that `cell_agreement` can refuse: (a) `evidence` gets the digest of the workspace's tree as it stood at the arm's start and ahead of each session (the driver wrote it; `git status --porcelain` and `git rev-parse HEAD^{tree}` are two calls), so a file that is not the project's shows as another digest; (b) `permissions.principal` and `.sandbox` get the user id and the sandbox as launched (the head's `run.sandbox` already holds the second; the digest's `sandbox: "off"` beside a `run.sandbox` of `on` would be two answers in one head); (c) `budget.context_window_tokens` gets the window that the arm was given. None of these changes the form's closed members: each value is already a digest or a member that exists. I did not prototype (a) and (b) in the bet's hours.

Limits: each plant once, one harness, the scripted model. The plants were put in by the seat's call ahead of the arm's making; how such a difference would arise in a real run is shown for two of them in `OUTSIDE-explore-shared-scratch-directory.md` (a file left by an earlier arm) and `OUTSIDE-explore-registry-inside-each-arm.md`.
