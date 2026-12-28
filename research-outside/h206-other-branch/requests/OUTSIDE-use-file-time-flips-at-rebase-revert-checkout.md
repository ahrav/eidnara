OUTSIDE use: the block's "last changed" time of a file follows the commit that HEAD shows, so a rebase, a revert and (with a line-end attribute) a plain checkout make an unchanged file "newer" than the rule about it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h206 (use, usability), bet "That rule was for the other branch". Build `0cc9d3251c` of the default branch, installed by the README's steps on this host (x86_64), Pi 1.10.0, a scripted model behind my proxy (for a typed `Open the file <path> …` it calls Pi's own `read`), a made-up repository `tidewater-pi`. Pi alone has the element; OpenCode's block has `CHANGED_DOCS` and no `NAMED_FILES`. Evidence: `research-outside/h206-other-branch/runs/t2-pi-*`, `t4-pi-reverted-block.txt`, `t5-pi-*`, `t5-blob-checks.txt`, `t10-pi-crlf-block.txt` on `eid-outside/eid-1/outside-h206-usability`.

**What the block tells the agent.** Once a session has named and read a file, later blocks open with

```
<NAMED_FILES note="… A line here ends with when the file last changed: its last commit's time or, marked on disk, its modification time, which a checkout also sets. A User stated line below that ends with a time in square brackets was recorded then, at or after the user made it. A statement made after a file's last change is newer than that file, and a file committed after a statement was recorded is newer than the statement in the lines changed since then.">
```

and each rule ends with its minute. So the agent is given an order between a rule and the file it speaks of. That order moved in five ways in my run; in the first and the third no byte of the file had changed, and in the second the file had gone back to older bytes.

**1. A rebase.** On `quibble-lint` I named and read `tools/quibble.toml` and typed `Run the linter quibble before each push.` Block before the rebase (request 70):

```
tools/quibble.toml (the agent used it in 1 earlier session, last on 2026-12-28; last changed 2026-12-22T10:00Z)
mem_769e545b47e5f20d50f3467ec8ea0e33: User stated: Run the linter quibble before each push. [2026-12-28T16:59Z]
```

After `git rebase main` (request 72): `tools/quibble.toml (… last changed 2026-12-28T17:00Z)`, the rule still `[2026-12-28T16:59Z]`. The file's blob is the one of 22 December (`git rev-parse quibble-lint:tools/quibble.toml` = `32e10d9b…`, equal to the hash of the bytes I wrote then); the rebased commit's author time is `2026-12-22T10:00:00Z` and its committer time `2026-12-28T17:00:01Z`. By the note, the file is now "newer than the statement".

**2. A revert.** `git revert -m 1` of the merge put `docs/FLAGS.md` back to its bytes of 10 December (blob `7527262…` at the revert and at the commit of 10 December). The block then said (request 57; OpenCode's request 60 has the first element too):

```
<CHANGED_DOCS note="Documents committed after this project began. This memory holds none of their text. A line stays after the document is read. Open one before writing code it may govern.">
docs/FLAGS.md (changed 2026-12-28)
</CHANGED_DOCS>
…
docs/FLAGS.md (the agent used it in 1 earlier session, last on 2026-12-28; last changed 2026-12-28T16:57Z)
mem_cc20e0942a5e4d3f2680c79c7333160f: User stated: Document every new flag in the file docs/FLAGS.md. [2026-12-28T16:49Z]
```

The oldest text of the document is announced as changed today and as newer than the rule that names it.

**3. A checkout, in a repository with a line-end attribute.** With `.gitattributes` holding `docs/*.md text eol=crlf` (committed; `git status` clean; `file docs/FLAGS.md` says "with CRLF line terminators"), the line reads `docs/FLAGS.md (… last changed 2026-12-28T17:19Z on disk)` (request 143). After `git checkout ledger-v2` and `git checkout main`, with no commit and a clean status, a new session has `last changed 2026-12-28T17:20Z on disk` (request 145). Every switch between two branches that differ in the file stamps it with the minute of the switch, so a rule typed between two switches is "newer than the file" before the second and older behind it. The same holds for any file whose bytes on disk are not the blob's: a smudge filter, `ident`, Git LFS.

**4. The minutes come and go with the tree.** At the tag `release-2026.11`, where neither named file exists, the block has no `NAMED_FILES` and the rules carry no minute at all (request 43); on `main` they carry it (request 41). On `main` the line of `src/ledger/v2/schema.sql` is gone and `docs/FLAGS.md` reads `last changed 2026-12-10T10:00Z`; on `ledger-v2`, `2026-12-20T10:00Z`. This last pair is right: the two trees hold different text.

**5. A stash and its pop.** An uncommitted edit of `tools/quibble.toml` at 17:51 UTC reads `last changed 2026-12-28T17:51Z on disk`; behind `git stash` the line is back at `2026-12-28T17:00Z`; behind `git stash pop` at 17:53 it reads `last changed 2026-12-28T17:53Z on disk`, the pop's minute and not the edit's (`runs/t15-pi-stash.txt`). A rule typed between the edit and the pop is thereby older than the file it was said about.

**Where it stands in the code.** `crates/daemon/src/named_files/changes.rs`, whose head says: "A file whose bytes are the blob HEAD holds for its path last changed with the newest commit after which that blob stayed … Its committer time is the time the change entered this history: a clone or a checkout writes the file anew and leaves that time as it is … Every other file shows its modification time on disk". The rule holds for a clone and a plain checkout. It does not hold for a history that is written again (rebase, amend, cherry-pick), for a revert, or for a work tree whose bytes pass a filter.

**What I would change.** Compare content, not clocks, where the store can: each rule has an anchor commit (`anchors.reachable_from_oid`); where the blob of the path at that commit equals the blob at HEAD, the file has not changed since the rule was stated, whatever the commit's time says, and the line can say so. Where the anchor commit is gone, take the author time in place of the committer time, which a rebase keeps. For case 3, compare the cleaned bytes (as `git status` does) before falling back to the time on disk. Limits: one run a case, on Pi; I did not measure whether a model acts on the order the note gives it, since my model is a script.
