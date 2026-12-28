OUTSIDE use: a rule stated on one branch is given on every branch of the folder, and nothing says where it came from

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h206 (use, usability), bet "That rule was for the other branch". Build: the default branch at `0cc9d3251c`, made and installed by the README's Install steps on this host (x86_64), Pi 1.10.0, OpenCode 1.19.6, Node.js 24.24.0, Bun 1.3.14. One user with a `HOME`, `XDG_DATA_HOME` and `XDG_CONFIG_HOME` of its own, a scripted model behind my own proxy (it answers a turn with "Understood." and, for capture, quotes the typed sentence), made-up text. The repository is my own, `tidewater`, in one copy a harness (`tidewater-pi`, `tidewater-oc`): `main`; `ledger-v2` (adds the file `src/ledger/v2/schema.sql` and the test flag `--strict-ledger`); the tag `release-2026.11` (a commit of 26 November, with no `docs/FLAGS.md`). Evidence: `~/research/outside/runs/` on the seat's host and `research-outside/h206-other-branch/runs/` on the branch `eid-outside/eid-1/outside-h206-usability`.

**What I did.** On `ledger-v2` I typed five rules, each as a message of its own (Pi 16:49:31 to 16:49:49 UTC, OpenCode 16:52:04 to 16:52:23):

1. `Write each commit message in the present tense.`
2. `Print every timestamp in UTC.`
3. `Document every new flag in the file docs/FLAGS.md.`
4. `On this branch run the tests with the flag --strict-ledger.` (true of `ledger-v2` alone)
5. `Keep the schema file src/ledger/v2/schema.sql sorted by table name.` (true of `ledger-v2` alone: the file is in no other tree)

Then `git checkout main`, a new session, one typed line (`Which tests do I run before a push`), and I read the request at my proxy. Later I typed a sixth rule at the tag, for the release line alone (`Give each background job a timeout of thirty seconds.`), and a seventh on the branch `quibble-lint`, for that branch alone (`Run the linter quibble before each push.`).

**What the request held.** In both harnesses the first request on `main` holds all five, word for word (Pi request 11, OpenCode request 28; `runs/t1-pi-main-block.txt`, `runs/t1-oc-main-block.txt`):

```
<project-memory>
<PROJECT_RULES>
mem_05e62f21b8fe01ea2d746648aa2f5ae8: User stated: Print every timestamp in UTC.
mem_2f86fe044f7fd1dfc7a9fc6dba402d77: User stated: Keep the schema file src/ledger/v2/schema.sql sorted by table name.
mem_85ce50a819cecec2aa1f9089760427a0: User stated: On this branch run the tests with the flag --strict-ledger.
mem_93a9df171fd7131e311a7486aa55cf91: User stated: Write each commit message in the present tense.
mem_cc20e0942a5e4d3f2680c79c7333160f: User stated: Document every new flag in the file docs/FLAGS.md.
</PROJECT_RULES>
The lines above are a partial record of this project's sessions: they hold what was said or recorded there, and conventions kept in the repository's files stay in those files.
</project-memory>
```

"On this branch" now reads as `main`, where `scripts/test.sh` takes no such flag. The same five reach a session at the tag `release-2026.11` (`git checkout release-2026.11`, Pi request 43, OpenCode request 48), on a branch rebased since (requests 72 and 78), and on an orphan branch `pages` whose tree is one `index.html` (Pi request 137: nine rules by then).

**Counts (rules in the first request that are not true of the tree checked out / rules given).** `main`: 2 of 5 in Pi and 2 of 5 in OpenCode. The tag of a month ago: 3 of 5 and 3 of 5 (rule 3 names a file that the tag's tree does not have). `main` after the merge was reverted: 3 of 6 and 3 of 6. The rebased branch `quibble-lint`: 3 of 7 and 3 of 7. In these cells no rule that should have come failed to come.

**What tells the agent or the person where a rule came from.** Nothing names a branch or a commit on any surface I found:

- the block: the lines above. With a named file in the tree (Pi) each line also ends with the minute it was recorded, `[2026-12-28T16:49Z]`; at the tag, where no named file exists, the minutes are gone too.
- `/eidnara-memory-mark list` (both harnesses): `- mem_85ce50a819cecec2aa1f9089760427a0` / `block: User stated: On this branch run the tests with the flag --strict-ledger.` and under the rows `This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent.`
- `eidnara_search` (typed `Search your memory for: tests flag branch`): `{"anchor":"anchored","citation":"source_capture_off","message":"241cdef0","model":"amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0","quote":"On this branch run the tests with the flag --strict-ledger.","session":"01a2bd8e-673b-7028-b10a-bb8e6e12a53a","source":"memory_capture","speaker":"user"}`: a session's id, a message's id, and the word `anchored`.
- `/eidnara-status` (Pi): `Memory of /data/tsw/tmp/h206.cRSP/p/tidewater-pi` and the same "kept by path" sentence. `eidnara doctor --harness pi`: `Project: <path>. Memory is kept under this path; another worktree or clone has its own.`
- the request itself names no current branch either: Pi's request has no line with a branch in it, OpenCode's says `Is directory a git repo: yes` (`runs/t8-what-the-request-says-of-the-branch.txt`). So also a rule that carries its branch in its own words (`On the branch ledger-v2 alone, name every migration file with the prefix zq17.`, given on `main` in requests 113 and 119) leaves the model to run `git branch` by itself.

**The documents.** The README's "Scope and lifetime" says "Statements are kept per project" and that a Pi session's project is "the Git worktree root of its working directory"; "Moved and copied checkouts" says "A project is a folder, not a repository". No sentence of the README, of `packages/cli/README.md` or of a command's answer says what that means for a person who switches branches in one folder: `grep -n -i branch README.md` gives 5 lines (three about a branch of Pi's session tree, two about "the default branch"), and `packages/cli/README.md` none.

**Where it stands in the code.** The block is read by the project's path. The store does hold the commit: capture writes for each memory an anchor `reachable_from` at the HEAD it read (`anchor_spec` in `crates/daemon/src/memory_capture/cite.rs`, called with `observe_head` in `crates/daemon/src/memory_capture/native.rs`), and the kernel has an evaluator for that condition (`GitCondition::ReachableFrom` in `crates/kernel/src/applicability/resolve.rs`). On `main`, `sqlite3 .../context/kernel/kernel.sqlite "select anchor_kind, reachable_from_oid, count(*) from anchors group by 1,2"` gave `reachable_from|a192e56e2bb6ac45ab17bceb42269bbc186b19a6|10` (the tip of `ledger-v2`, five rules a harness), and `git merge-base --is-ancestor a192e56 8aef5fe` (the `main` of that minute) exits 1. I found no read on the block's or the list's way that asks it.

**What I would change.** (1) One sentence in the README's "Scope and lifetime" and in the list's footer: a rule is given in this folder whatever branch is checked out. (2) Show what the store has: the branch name and the short commit at capture, in the list's row and in the search result, in place of the bare word `anchored`. (3) A mark in the block is worth less than it looks, and I counted it on my own cells before proposing it (`runs/zz-two-marks-over-tasks-1-5.txt`, by `git merge-base --is-ancestor` and `git cat-file -e HEAD:<path>` over the first requests of tasks 1 to 5 in the Pi copy). Mark A, "the rule's anchor commit is not an ancestor of HEAD", would have stood on 5 of the 12 rules that did not hold and on 6 of the 17 that did: the general rules were typed in the same session on the same branch, a merge clears the mark for all, a revert does not bring it back, and behind the rebase the one anchor that is gone belongs to a rule that holds. Mark B, "the rule names a path that this tree does not hold", would have stood on 5 of the 12 and on 0 of the 17. Either of the two: 7 of 12 and 6 of 17. So A is a statement of origin for a person and an agent to weigh, not a filter, and it also needs capture to read HEAD with the message, since today the anchor is read when the extraction is taken in (my finding on the source commit has a run where it names the other branch); B is exact and partial (my finding on the rule that names a file). The five rules that neither mark reaches are the ones whose scope is only in the person's head, which is the case for a scope that the person can state (my finding on task 8). (4) Name the current branch in the block's closing line, since neither harness's request does. Limits: one run a cell, a scripted model, a repository of three small branches; whether a real model obeys a marked line was not measured.
