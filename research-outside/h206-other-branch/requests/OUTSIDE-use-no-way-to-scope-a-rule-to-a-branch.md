OUTSIDE use: the documents give no way to say that a rule holds for one branch; the three things a person can try each cost something that nothing names

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h206 (use, usability), tasks 6 and 8 of the bet "That rule was for the other branch". Build `0cc9d3251c` of the default branch, installed by the README's steps on this host (x86_64), Pi 1.10.0, OpenCode 1.19.6, a scripted model behind my proxy, a made-up repository `tidewater` (one copy a harness). Evidence: `research-outside/h206-other-branch/runs/t6-*` and `t8-*` on `eid-outside/eid-1/outside-h206-usability`.

**The documents.** I looked for a scope narrower than the project in the README, `packages/cli/README.md`, the usage of `/eidnara-memory-mark` and the configuration table. There is none: a rule has a project (a folder), a lifetime that a model sorts ("remarks about one piece of work"), and five marks (`mark_stale`, `mark_disputed`, `explicit_reject`, `contradict`, `quarantine`), each for the whole project. Count of documented ways to say "this rule holds on the branch `ledger-v2` alone": 0. A person will then try one of three things.

**Try 1: put the branch into the words.** Typed on `quibble-lint`: `On the branch ledger-v2 alone, name every migration file with the prefix zq17.` and, in Pi, `This holds for the branch ledger-v2 alone: Round every currency amount to two decimal places.` Both are stored whole and marked `block` (`runs/t8-pi-list.txt`). On `main` the next session's request holds them (Pi request 113, OpenCode request 119):

```
mem_aa39c18e2d26ee92a360276b1575c68a: User stated: On the branch ledger-v2 alone, name every migration file with the prefix zq17. [2026-12-28T17:09Z]
mem_fdd0441917f653e3d55bd2df0d2e2408: User stated: This holds for the branch ledger-v2 alone: Round every currency amount to two decimal places. [2026-12-28T17:09Z]
```

This is the best of the three: the scope travels in the sentence. Its cost: the rule takes room in every branch's block, and neither harness's request says which branch is checked out (`runs/t8-what-the-request-says-of-the-branch.txt`: no line of Pi's request names a branch; OpenCode's says `Is directory a git repo: yes`), so whether the rule applies now is left to the model's own `git branch`. A person who wrote "On this branch" (as I did in rule 4 of the first task) gets a sentence that is wrong on every other branch.

**Try 2: a worktree or a clone for the branch.** Memory is kept by path, so a second worktree is the one arrangement in which a branch's rule stays with its branch. `git worktree add ../tidewater-pi-wt main` and `git clone`, a new session in each: the request holds no `<project-memory>` at all (Pi requests 83 and 87, OpenCode 92 and 97), so the three rules that hold on every branch (`Write each commit message in the present tense.`, `Print every timestamp in UTC.`, `Document every new flag in the file docs/FLAGS.md.`) did not come: 3 of 3 missing in each of the four cells. A general rule typed in the worktree (`Close every database cursor in a finally block.`) is not in the first checkout's next request (Pi 89, OpenCode 100): 1 of 1 missing. The product does say that the two are apart (OpenCode's list in the worktree: "This is a linked worktree or a submodule of another checkout. To Eidnara it is a project of its own: nothing stated in that checkout is given or listed here."; the README's "Moved and copied checkouts"). What nothing says is the bargain: with one folder every rule is on every branch, with one folder a branch no rule is shared, and no command copies one across.

**Try 3: the project's file on the branch.** A project's `.eidnara/eidnara.jsonc` is a file of the work tree, so a branch can carry its own. On a branch `release-fix` I committed `{ "memory": { "enabled": false } }`. A new session there has no block (Pi request 121, OpenCode request 140), the footer of Pi says `Memory is off (memory.enabled = false in the project's file …/tidewater-pi/.eidnara/eidnara.jsonc)`, and `/eidnara-memory-mark list` says `## Eidnara Memory: Unavailable` with the same reason. It is all or nothing: the general rules are gone on that branch too, and nothing typed there is kept. And it holds only for sessions started behind the checkout (my finding on the project's file under an open session).

**Counts for the table.** Try 1: 2 of 2 branch-scoped rules given on `main`, where they do not apply, in words that say so. Try 2: 0 wrongly given, 3 of 3 general rules missing. Try 3: 0 wrongly given, all general rules missing, capture off.

**What I would change.** (1) Say the bargain in the README's "Scope and lifetime", with try 1 as the advice: name the branch in the rule. (2) Give the model the fact it needs for try 1: the block's closing line can name the branch that is checked out. (3) If a narrower scope is wanted, the store already has the piece: each rule has an anchor at the commit where it was stated; one more mark, say `/eidnara-memory-mark this_line_of_work <id>`, could mean "give this rule only where HEAD contains that commit", which follows a merge by itself and does not see a revert. Limits: one run a cell; a scripted model, so try 1's real worth (does a model check the branch) was not measured.
