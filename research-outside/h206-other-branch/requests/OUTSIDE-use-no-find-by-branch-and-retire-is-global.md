OUTSIDE use: no documented command finds the rules that came from a branch, and retiring them retires them on that branch too

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h206 (use, usability), task 7 of the bet "That rule was for the other branch": find and retire every rule that came from the feature branch, by the documented commands. Build `0cc9d3251c` of the default branch, installed by the README's steps on this host (x86_64), Pi 1.10.0, OpenCode 1.19.6, a scripted model behind my proxy, a made-up repository `tidewater` (one copy a harness). Evidence: `research-outside/h206-other-branch/runs/t7-*` and `t7b-*` on `eid-outside/eid-1/outside-h206-usability`.

**The state.** Seven rules in the project: five typed on `ledger-v2` in one session (two of them true of that branch alone), one at a release tag, one on `quibble-lint`. The branch was merged, deleted and the merge reverted. The person wants the rules of `ledger-v2` out.

**Finding them.** The documents give one command, `/eidnara-memory-mark list [<page>|<words>]`. Its row is an id, the word `block` and the start of the text; no date, no session, no branch, no commit. What I typed in Pi and what came back:

| Typed | Answer |
|---|---|
| `/eidnara-memory-mark list ledger-v2` | `No memory of /data/tsw/tmp/h206.cRSP/p/tidewater-pi has "ledger-v2". A rejected memory is not listed, and one that a correction replaced can be missing as well.` |
| `/eidnara-memory-mark list a192e56` (the branch's commit, which the store holds for each of the five) | `No memory of … has "a192e56". …` |
| `/eidnara-memory-mark list a192e56e2bb6ac45ab17bceb42269bbc186b19a6` | `No memory of … has "a192e56e2bb6ac45ab17bceb42269bbc186b19a6". …` |
| `/eidnara-memory-mark list strict-ledger` | `1 of 7 memories … with "strict-ledger".` (one of the two, by a word of its text) |
| `/eidnara-memory-mark list 01a2bd8e-673b-7028-b10a-bb8e6e12a53a` (the session that the search tool prints for each of the five; typed at 17:45 UTC) | `No memory of … has "01a2bd8e-673b-7028-b10a-bb8e6e12a53a". …` |
| `/eidnara-memory-mark list 2026-12-28` (the day that the block prints behind each rule) | `No memory of … has "2026-12-28". …` |
| `/eidnara-memory-mark list`, `/eidnara-memory-mark list 2` | all seven rows, five a page |

So three of the first four tries are dead ends, the two fields that other surfaces print for a memory (its session, its day) find nothing either, and the task is done by reading every row and remembering which sentence was said for which branch: 7 rows on 2 pages in Pi, and 3 pages in OpenCode (three a page in its dialog; I read its pages at 17:26 UTC, when it had 8 rows). At the three hundred rules of a month (seat h192's state) that is 60 pages in Pi and 100 in OpenCode. The one place that holds a hint is the search tool's result, which names the session of each memory (`"session":"01a2bd8e-673b-7028-b10a-bb8e6e12a53a"`); a person cannot ask the list for a session, and the five rules of that session are not all the branch's.

**A search of commits that a document names and no surface has.** One document does say that commits are searched: `docs/search-projection.md`, "The projection indexes six Kernel source classes: `messages`, `canonical_claims`, `promoted_memory`, `git_commits`, `raw_tool_spans`, and `repository_documents`." On this install, made by the README's steps, the search tool offers two sources, `memory` and `session` (`packages/opencode-plugin/src/tools/eidnara-search/tools.ts`); each of its answers in my run began `Memory: the fused search route is unavailable (no_manifest); results come from the legacy snapshot scan.`; after an hour and a half of commits, merges and rebases in the repository the kernel store held source descriptors of two classes (`canonical_claims` 48, `promoted_memory` 24) and none of `git_commits`; and OpenCode's system text tells the agent that with `memory` alone the tool "does not search git commits". The README says that "A standard installation has neither" of the search index's two admission records. So the one search by commit that a document suggests is there for neither a person nor an agent of a standard install, and no user-facing text says what would bring it.

**Retiring them.** Pi: `/eidnara-memory-mark mark_stale mem_85ce50a819cecec2aa1f9089760427a0`, a dialog (`Apply mark_stale to mem_85ce…` / `- auto_inject: visible -> hidden` / `- auto_search: visible -> hidden` / `- explicit_search: visible -> labeled` / `→ Yes`), Enter, `## Eidnara Memory: Applied` / `Disposition active -> stale, by mark_stale on mem_85ce50a819cecec2aa1f9089760427a0` / `Receipt #127.`; the same for the second. OpenCode: the first line answers `Eidnara Memory: Confirmation Needed` / `Nothing was written. To apply it, run:` / `/eidnara-memory-mark mark_stale mem_05abdc6590058b45fc78ce6fdec943b8 --yes`, and the second line applies it. A new session in each harness then has five rules and neither of the two (requests 102 and 105). This part works as documented.

Typed lines for the whole task: Pi 9 (4 searches, 2 pages, 2 marks with a dialog each, 1 line in a new session to check), about 1.5 minutes of typing in my script; OpenCode 9 (1 search, 3 pages, 2 previews, 2 applies, 1 check), about 2 minutes.

**What the retirement does on the branch.** A mark is the project's, not a branch's. I made `ledger-v2` again at its old commit and checked it out: the first request there holds neither of the branch's own two rules (Pi request 131, OpenCode request 148), while it holds the rule of `quibble-lint` and the rule of the release line. To have a rule back on its branch the README's way is to state it again; that stores a second memory, and the list then shows the same sentence twice (`runs/t7b-pi-list-after-restate.txt`):

```
2 of 11 memories of /data/tsw/tmp/h206.cRSP/p/tidewater-pi with "strict-ledger".
- mem_82bb502fa1e4983881cba738d134697f
  block: User stated: On this branch run the tests with the flag --strict-ledger.
- mem_85ce50a819cecec2aa1f9089760427a0
  not in block: User stated: On this branch run the tests with the flag --strict-ledger.
```

and the restated rule is given on `main` again at the next switch. A person who keeps a branch's rule to its branch by hand pays, a rule and a round trip, one mark with its confirmation, one typed sentence, and one more row in the list.

**What I would change.** (1) Let `list` take what the store has: `list --session <id>` and `list --commit <oid>` or `--branch <name>` (the rules whose anchor commit that branch contains and the default branch does not), and print the day and the short commit in each row. (2) Say in the list's footer that a mark holds on every branch. Limits: one run a harness; the minutes are a script's typing, a person's are longer; page sizes are those of a terminal of 150 by 50.
