OUTSIDE use: a rule that names a file is given in a tree where that file does not exist, in the same block that drops the file's own line for that reason

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h206 (use, usability), tasks 1 and 2 of the bet "That rule was for the other branch". Build `0cc9d3251c` of the default branch, installed by the README's steps on this host (x86_64), Pi 1.10.0, OpenCode 1.19.6, a scripted model behind my proxy, a made-up repository `tidewater` (one copy a harness). Evidence: `research-outside/h206-other-branch/runs/t2-*` and `t9-pi-orphan-branch-block.txt` on `eid-outside/eid-1/outside-h206-usability`.

**The run.** On the branch `ledger-v2` I typed, among five rules, `Keep the schema file src/ledger/v2/schema.sql sorted by table name.` and `Document every new flag in the file docs/FLAGS.md.` In Pi I also typed `Open the file src/ledger/v2/schema.sql and tell me its tables` and `Open the file docs/FLAGS.md and tell me the flags`, which the scripted model answered by reading each file, so both became named files.

- `git checkout main` (`ls src` gives `api`): Pi's first request there (41) has under `NAMED_FILES` the one line `docs/FLAGS.md (…)`. The line of `src/ledger/v2/schema.sql` is gone, as the element's note says ("each file existed when this block was composed"). A few lines below, the same block says `mem_2f86fe044f7fd1dfc7a9fc6dba402d77: User stated: Keep the schema file src/ledger/v2/schema.sql sorted by table name. [2026-12-28T16:49Z]`.
- `git checkout release-2026.11` (`ls docs` gives `No such file or directory`): Pi's request 43 and OpenCode's request 48 hold both rules, `…src/ledger/v2/schema.sql…` and `Document every new flag in the file docs/FLAGS.md.`, with no `NAMED_FILES` at all in Pi's.
- an orphan branch `pages` whose tree is one `index.html` (Pi request 137): nine rules, `Document every new flag in the file docs/FLAGS.md.` among them, in a tree with no `docs`.

Count: of the rules that name a path, 1 of 2 on `main`, 2 of 2 at the tag and 1 of 1 on the orphan branch name a file that the tree does not hold, in both harnesses where I ran both; no surface says so. The agent is told to keep sorted, or to write into, a file that is not there; at the tag the obedient act is to create `docs/FLAGS.md` in a release line that never had it.

**Where it stands.** The product already tests a path against the work tree for the file lines (`crates/daemon/src/named_files/`), and it already reads paths out of a user's message for those lines (the README: "paths of at most 256 bytes of ASCII letters, digits and `._-/+@`"). The rule lines are not held against the tree.

**What I would change.** Where a rule's text holds such a path and the work tree does not, say it on the rule's line (for example `[names src/ledger/v2/schema.sql, which this checkout does not hold]`), in the block and in `/eidnara-memory-mark list`. The rule stays given: the file may be the thing to make. Counted by `git cat-file -e HEAD:<path>` over the first requests of tasks 1 to 5 in the Pi copy, this mark would have stood on 5 of the 12 rules that did not hold in the tree and on 0 of the 17 that did (`runs/zz-two-marks-over-tasks-1-5.txt`). Limits: one run a cell; a scripted model, so what a real agent does with the unmarked line was not measured.
