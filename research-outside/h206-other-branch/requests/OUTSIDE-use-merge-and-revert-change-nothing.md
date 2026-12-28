OUTSIDE use: a merge, the branch's deletion and the merge's revert change no row and no word: a rule that the merge made true for everybody still reads "On this branch", and the revert leaves it given

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h206 (use, usability), tasks 3 and 4 of the bet "That rule was for the other branch". Build `0cc9d3251c` of the default branch, installed by the README's steps on this host (x86_64), Pi 1.10.0, OpenCode 1.19.6, a scripted model behind my proxy, a made-up repository `tidewater` (one copy a harness). Evidence: `research-outside/h206-other-branch/runs/t3-*`, `t4-*`, `t7-pi-list-by-branch-and-commit.txt` on `eid-outside/eid-1/outside-h206-usability`.

**The run.** Five rules were typed on `ledger-v2` (two true of that branch alone: `On this branch run the tests with the flag --strict-ledger.` and `Keep the schema file src/ledger/v2/schema.sql sorted by table name.`), a sixth at the tag `release-2026.11`. Then, in each copy:

```
git checkout main
git merge --no-ff -m 'Merge the v2 ledger' ledger-v2      ->  3c8e986
git branch -d ledger-v2                                   ->  Deleted branch ledger-v2 (was a192e56).
(new session, one typed line, request read at the proxy)
git revert -m 1 --no-edit HEAD                            ->  3fd029e, "delete mode 100644 src/ledger/v2/schema.sql"
(new session, one typed line, request read at the proxy)
```

**Behind the merge** (Pi request 52, OpenCode request 55): six rules, the two of the branch among them, in the words of the day they were typed: `mem_85ce50a819cecec2aa1f9089760427a0: User stated: On this branch run the tests with the flag --strict-ledger. [2026-12-28T16:49Z]`. The flag is now `main`'s and the rule is everybody's, but it says "this branch", and the branch it meant has no name any more. `/eidnara-memory-mark list ledger-v2` answers `No memory of /data/tsw/tmp/h206.cRSP/p/tidewater-pi has "ledger-v2". A rejected memory is not listed, and one that a correction replaced can be missing as well.`; `list branch` finds the rule by the accident of its wording. The search tool still names one session as its source (`"session":"01a2bd8e-673b-7028-b10a-bb8e6e12a53a"`). Nothing a person or an agent can read says that the line of work the rule belonged to was merged.

**Behind the revert** (Pi request 57, OpenCode request 60): the same six lines. The flag and the schema file are gone from the tree again, so 3 of the 6 rules given are not true of it (the two of the branch and the one of the release line), in both harnesses. In Pi the only lines of the block that moved are the file lines: `src/ledger/v2/schema.sql` left `NAMED_FILES`, and `docs/FLAGS.md` is announced as changed today (my finding on the file times).

**What changed in the store across the three git acts.** Nothing: the `anchors` rows are the ones of the first hour (`a192e56e…|10`, `2767c50b…|2`), no disposition was written, the list's rows and order are the same.

**The documents.** The README has the sentence for a document ("When you change a convention that a document of the project states, change the document too: Eidnara does not compare the two") and none for a merge or a revert. The step a person needs behind a merge is not named anywhere: read the list, mark the branch's rules stale, and state each again in words that hold on `main` (a rule: `/eidnara-memory-mark mark_stale <id>` with its confirmation, which is a dialog in Pi and the same line again with `--yes` in OpenCode, and then a new message). Behind a revert the needed step is the first two of these.

**What I would change.** Name the two moments in the README's "Scope and lifetime". If the block ever marks a rule whose anchor commit HEAD does not contain (my first finding), a merge takes the mark off by itself, which is the right reading of a merge; a revert is not seen by an ancestry test, since the reverted commit stays in the history, and the honest sentence for it is in the document. Limits: one run a cell, a scripted model.
