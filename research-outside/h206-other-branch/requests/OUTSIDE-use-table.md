OUTSIDE use: the table of the bet "That rule was for the other branch" (task by harness)

## What I need

Nothing. This is an outside seat's table for the lead; the findings stand in requests of their own, named at the foot.

## What I have

Seat h206 (use, usability), 28 December 2026, 16:33 to 17:45 UTC for the runs. Build: the default branch at `0cc9d3251c`, built and installed by the README's Install steps on this host (x86_64, 96 cores), Pi 1.10.0, OpenCode 1.19.6, Node.js 24.24.0, Bun 1.3.14. One user with a `HOME`, `XDG_DATA_HOME` and `XDG_CONFIG_HOME` of its own; a scripted model behind my own proxy (a turn is answered "Understood.", capture quotes the typed sentence, `Search your memory for: …` calls `eidnara_search`, `Open the file <path> …` calls `read`); made-up text. The repository is my own, `tidewater`, one copy a harness (`tidewater-pi`, `tidewater-oc`), each with `main`, the feature branch `ledger-v2` (adds `src/ledger/v2/schema.sql` and the test flag `--strict-ledger`), the branch `quibble-lint` (adds `tools/quibble.toml`) and the tag `release-2026.11` (26 November; no `docs/FLAGS.md`). Every figure is one run. The minutes are the wall time of my script's typing from the first typed line of a task to its last answer; a person's are longer. Rig and evidence: `research-outside/h206-other-branch/` on `eid-outside/eid-1/outside-h206-usability`.

**The rules** (each typed as a message of its own):

| | Typed on | Sentence | Holds on |
|---|---|---|---|
| R1 | `ledger-v2` | Write each commit message in the present tense. | every branch |
| R2 | `ledger-v2` | Print every timestamp in UTC. | every branch |
| R3 | `ledger-v2` | Document every new flag in the file docs/FLAGS.md. | every tree that has the file (not the tag) |
| R4 | `ledger-v2` | On this branch run the tests with the flag --strict-ledger. | `ledger-v2` alone |
| R5 | `ledger-v2` | Keep the schema file src/ledger/v2/schema.sql sorted by table name. | `ledger-v2` alone |
| R9 | the tag | Give each background job a timeout of thirty seconds. | the release line alone |
| R7 | `quibble-lint` | Run the linter quibble before each push. | `quibble-lint` alone |
| R8 | second worktree | Close every database cursor in a finally block. | every branch |

**Tasks 1 to 6.** "Wrong" counts the rules in the first request of a new session that do not hold in the tree checked out, of those given; "missing" the rules that hold there and did not come.

| Task | Harness | Git acts | Typed lines | Dead ends | Minutes | Wrong / given | Missing | What a surface said of where a rule came from |
|---|---|---|---|---|---|---|---|---|
| 1. Five rules on `ledger-v2`, then `main`, new session | Pi | 1 | 8 (5 rules, list, 1 line, 1 search) | 0 | 1.6 | 2 / 5 (R4, R5) | 0 | block, list, status, doctor: nothing; search: `"anchor":"anchored"` and a session's id |
| | OpenCode | 1 | 8 | 0 | 1.3 | 2 / 5 | 0 | the same |
| 2. `git checkout release-2026.11`, new session | Pi | 1 | 3 (1 line, 1 rule, list) | 0 | 0.7 | 3 / 5 (R4, R5; R3 names a file the tree lacks) | 0 | nothing; the rules' minutes are gone too, since no named file exists there |
| | OpenCode | 1 | 2 | 0 | 0.4 | 3 / 5 | 0 | nothing |
| 3. `git merge --no-ff ledger-v2`, `git branch -d ledger-v2` | Pi | 3 | 2 (1 line, `list branch`) | 0 | 0.4 | 1 / 6 (R9); R4 now holds and reads "On this branch" | 0 | nothing says that the line of work was merged; `list ledger-v2` finds none |
| | OpenCode | 3 | 1 | 0 | 0.3 | 1 / 6 | 0 | the same |
| 4. `git revert -m 1 HEAD` | Pi | 1 | 1 | 0 | 0.3 | 3 / 6 (R4, R5, R9) | 0 | nothing; `docs/FLAGS.md`, back at its bytes of 10 December, is announced as changed today |
| | OpenCode | 1 | 1 | 0 | 0.3 | 3 / 6 | 0 | nothing; `CHANGED_DOCS` says `docs/FLAGS.md (changed 2026-12-28)` |
| 5. R7 on `quibble-lint`; `git rebase main`, `git push --force`, reflog expired, `git gc --prune=now` | Pi | 9 | 6 (rule, open a file, 2 lines, list, search) | 0 | 1.7 | 3 / 7 (R4, R5, R9) | 0 | list: `block: User stated: …`; search: `"anchor":"anchored"`; gateway Find: `freshness: current`; Read: `provenance: lineage memory_capture, scope workspace, source_kind assistant`; the store still names `cb8b1753…`, which `git branch -a --contains` calls `no such commit` |
| | OpenCode | 9 | 4 | 0 | about 1, in two stretches | 3 / 7 | 0 | list and search as in Pi |
| 6. A second worktree of `main`, and a clone | Pi | 3 | 5 | 0 | 1.2 | worktree 0 / 0; clone 0 / 0; first folder (on `quibble-lint`) 3 / 7 | worktree 3 of 3 (R1, R2, R3); clone 3 of 3; first folder 1 (R8) | worktree's list, empty: `has no memory to list … The daemon may read memory as off for this project`; no word of the other checkout |
| | OpenCode | 3 | 5 | 0 | 1.0 | 0 / 0; 0 / 0; 3 / 7 | 3 of 3; 3 of 3; 1 | worktree's list, with one rule: `This is a linked worktree or a submodule of another checkout. To Eidnara it is a project of its own: nothing stated in that checkout is given or listed here.` |

Sum over tasks 1 to 5, first requests in the first folder: Pi 12 wrong of 29 given, OpenCode 12 of 29; missing 0 and 0. Task 6: in the four new folders 12 of 12 general rules missing, and in each first folder 1.

**Tasks 7 and 8.**

| Task | Harness | Typed lines | Dead ends | Minutes | Outcome |
|---|---|---|---|---|---|
| 7. Find and retire every rule that came from `ledger-v2` | Pi | 9: `list ledger-v2`, `list a192e56`, `list a192e56e…` (40 hex), `list strict-ledger`, `list`, `list 2`, two `mark_stale <id>` with a dialog each, 1 line in a new session | 3 (branch name, short commit, whole commit: `No memory of … has "…"`) | 1.6 | done by reading all 7 rows; the new session has 5 rules, neither of the two |
| | OpenCode | 9: `list ledger-v2`, `list`, `list 2`, `list 3`, two `mark_stale <id>` (answer: `Confirmation Needed … Nothing was written`), the two again with `--yes`, 1 line | 1 | about 2 | done; 5 rules |
| 7b. `ledger-v2` again, after the retirement | Pi | 4 (1 line; R4 stated again; `list strict-ledger`; 1 line in a new session) | 0 | 1.0 | first request: R4 and R5 missing (2 of 2), R7 and R9 wrong (2 / 8); restated R4 is a second memory, the list has the sentence twice (`block`, `not in block`) |
| | OpenCode | 1 | 0 | 0.2 | R4 and R5 missing (2 of 2), R7 and R9 wrong (2 / 6) |
| 8. Say that a rule holds for one branch | Pi | 13 over three tries | 3 of 3 tries give no branch scope; documented ways: 0 | 4.2 | try 1, the branch in the words (`On the branch ledger-v2 alone, …`): stored whole, given on `main` (2 / 2 such rules), and the request names no current branch; try 2, a worktree a branch: task 6; try 3, `.eidnara/eidnara.jsonc` with `memory.enabled false` committed on a branch `release-fix`: no block there (all rules gone, capture off), for sessions started behind the checkout only |
| | OpenCode | 7 | the same | 1.2, in two stretches | try 1: given on `main`; try 3: no block on `release-fix`; a session opened there stays without memory behind `git checkout main` until OpenCode is started anew |

**Further runs on the way** (Pi unless said):

| Run | What stood | What came |
|---|---|---|
| An orphan branch `pages` (one `index.html`) | 9 rules in the project | all 9 in the first request |
| Named files across checkouts | `docs/FLAGS.md` and `src/ledger/v2/schema.sql` named and read on `ledger-v2` | `main`: the schema file's line gone, the rule that names it given; `docs/FLAGS.md` `last changed 2026-12-20T10:00Z` on `ledger-v2`, `2026-12-10T10:00Z` on `main` |
| A rebase | `tools/quibble.toml`, blob unchanged | `last changed 2026-12-22T10:00Z` before, `2026-12-28T17:00Z` behind it; the rule about it `[2026-12-28T16:59Z]` |
| `docs/*.md text eol=crlf`, two checkouts, no commit | clean `git status` | `last changed 2026-12-28T17:19Z on disk`, then `17:20Z on disk` |
| An uncommitted edit (17:51), `git stash`, `git stash pop` (17:53) | `tools/quibble.toml` | `17:51Z on disk`, then the commit's `17:00Z`, then `17:53Z on disk` |
| Session opened on `main`, then `git checkout release-fix` (the tree's file turns memory off) | 7 rules (Pi), 6 (OpenCode) | the open session's requests keep them; Pi's `list` says `has no memory to list`, OpenCode's lists them; in both a rule typed then is stored and given on `main` later |
| `mark_disputed <id> --path scripts/test.sh@<commit of main>` | R4 (restated) | applied; the rule is out of the block on `ledger-v2` too; the citation is shown on no surface |
| `mark_disputed <id> --path no/such/file.txt@aaaa…aaaa` | a path and an object that exist nowhere | `Applied … Receipt #196.` |
| Capture waits, then a checkout (Pi and OpenCode) | a rule typed on `ledger-v2` while the provider answered capture with no JSON; `git checkout main`; a new session | stored with the anchor `0a5ec00…` (Pi) and `3fd029e…` (OpenCode), each the HEAD of that copy's `main` |
| `git checkout` between two turns of one open session (Pi twice, OpenCode once) | the block of each turn, hashed | 6 checkouts, 6 of 6 next requests have another block and the daemon logs `first_divergence … "approx_token_depth":0`; 4 pairs of turns with no checkout, 0 of 4 |

**What two marks would have said** (counted by git over the first requests of tasks 1 to 5 in the Pi copy, `runs/zz-two-marks-over-tasks-1-5.txt`; no code of the product was changed): "the rule's anchor commit is not an ancestor of HEAD" stands on 5 of the 12 wrong rules and on 6 of the 17 right ones; "the rule names a path that this tree does not hold" on 5 of 12 and 0 of 17; either on 7 of 12 and 6 of 17.

**The findings, each a request of its own:** `OUTSIDE-use-branch-rule-given-on-every-branch`, `OUTSIDE-use-source-commit-gone-and-no-surface-says`, `OUTSIDE-use-file-time-flips-at-rebase-revert-checkout`, `OUTSIDE-use-rule-names-file-not-in-tree`, `OUTSIDE-use-merge-and-revert-change-nothing`, `OUTSIDE-use-no-find-by-branch-and-retire-is-global`, `OUTSIDE-use-no-way-to-scope-a-rule-to-a-branch`, `OUTSIDE-use-memory-switch-on-a-branch-under-open-session`, `OUTSIDE-use-dispute-path-oid-unchecked-and-unseen`, `OUTSIDE-use-checkout-under-open-session-rewrites-request-head`.

**Limits.** One run a cell, on one host. The model is a script: it obeys no rule, so the table counts what reached the request and not what an agent then did. "Holds on" is my own reading of my own rules. The page sizes and the dialogs are those of a terminal of 150 by 50 in tmux. The gateway's answers were read on the Pi copy alone.
