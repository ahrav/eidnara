OUTSIDE use: additions to the copied id, the prototype's commits and its run with the real harnesses

## What I need

Nothing. This adds to an outside seat's finding, `OUTSIDE-use-copied-id-answered-as-rejected.md`, which I leave as filed.

## What I have

Seat h429 (use, ergonomics; the source's statement O5.5), host x86_64.

**The commits.** On `eid-outside/eid-1/outside-h429-ergonomics`, cut from `0826bd0a30d993465cb880482994c2e49a7394cc` and pushed at 10:32 UTC on 31 December; no pull request. `4830e34a1d`: the instrument, `packages/e2e-tests/scripts/h429-ids.ts`. `8d727a20ef`: the prototype, `packages/opencode-plugin/src/shared/earlier-version.ts` (`copiedId`, `copiedIdText`) and `memory-list.ts` (`listedCopied` behind `listedNewest`; the mark's answer), 53 lines added and 8 taken out, with the test's 11 cases in `src/hooks/context/earlier-id.test.ts`. Both plugins share the two files, so Pi's doors change with OpenCode's.

**The test.** `bun test src/hooks/context/earlier-id.test.ts` in `packages/opencode-plugin`: with the prototype 77 pass, 0 fail; with the two source files as the tip has them 70 pass and 7 fail, the seven being the six copies (the quotes and the comma of a JSON line, the period and the semicolon of the sentence that names the id, backquotes, capitals) and the copy of an earlier id, each failing on the tip's sentence "No memory of /repo/project has ...". The expected row is the one that the table of #2601 holds for the same store (`- <newest id>` and `block: User stated: Run clippy with --locked.`), not a value of the changed code. A mark with `--yes` under a copied word sends previews alone and leaves no receipt, which rejects a door that would write under an id nobody typed.

**The run with the real harnesses.** Run 4: the plugins built from `8d727a20ef`, two cells (Pi first at a checkout's root, OpenCode first in a folder with no repository), 10:26 to 10:31 UTC, exit 0, records in `~/research/outside/h429/run4-prototype/`. Step 7 of the walk, both harnesses, three doors, a count of the answers that show the rule that stands (`pm29`), tip (run 3, four cells) against prototype (run 4, two cells):

| the word handed in | tip: list, show, mark | prototype: list, show, mark |
|---|---|---|
| the key in the quotes of the task's line | 0/8, 0/8, 0/8 | 4/4, 4/4, 4/4 |
| the key with the comma of the task's line | 0/8, 0/8, 0/8 | 4/4, 4/4, 4/4 |
| the newest id with the period of the sentence that names it | 0/8, 0/8, 0/8 | 4/4, 4/4, 4/4 |
| the newest id with the semicolon of the sentence that names it | 0/8, 0/8, 0/8 | 4/4, 4/4, 4/4 |
| the key in backquotes | 0/8, 0/8, 0/8 | 4/4, 4/4, 4/4 |
| the key in capitals | 8/8, 0/8, 0/8 | 4/4, 4/4, 4/4 |
| the newest id in capitals | 8/8, 0/8, 0/8 | 4/4, 4/4, 4/4 |
| the first twelve characters of the newest id | 8/8, 0/8, 0/8 | 4/4, 0/4, 0/4 |
| the first twelve characters of the key; the key without `mem_`; the key and its revision; an id that no memory has; the session and the message that `show` named | 0 of 144 | 0 of 72 |

So 84 of 84 answers under a copied or capital id show the rule with the prototype, against 16 of 168 at the tip (the list's own lowering of capitals), and the seven kinds of word that hold no whole id are answered as before. In Pi, for the key as the host's task prints it, word for word:

    /eidnara-memory-mark show "mem_12eb97c568e4dcdea4ac895e3156d5c6"
    ""mem_12eb97c568e4dcdea4ac895e3156d5c6"" is not the id of a memory as it stands. It was read as mem_12eb97c568e4dcdea4ac895e3156d5c6, the id that it holds. mem_12eb97c568e4dcdea4ac895e3156d5c6 is an earlier version of mem_0e711e91d3a720df76359e5945b9a227; this answer is for the newest.
    - mem_0e711e91d3a720df76359e5945b9a227
      block: User stated: Name every temporary file with the prefix pm29.
    (the source lines follow)

    /eidnara-memory-mark mark_stale mem_0e711e91d3a720df76359e5945b9a227.
    Eidnara Memory: Not Applied
    "mem_0e711e91d3a720df76359e5945b9a227." is not the id of a memory as it stands. It was read as mem_0e711e91d3a720df76359e5945b9a227, the id that it holds.
    - mem_0e711e91d3a720df76359e5945b9a227
      block: User stated: Name every temporary file with the prefix pm29.

    Nothing was written. To mark it, run:
    /eidnara-memory-mark mark_stale mem_0e711e91d3a720df76359e5945b9a227

The other steps of run 4 read as run 3's in the same cells.

**Local checks at `8d727a20ef`.** `tsc --noEmit` in `packages/opencode-plugin`, `packages/pi-plugin` and `packages/e2e-tests`; `biome check .` in `packages/opencode-plugin` and `packages/e2e-tests`; `scripts/forbid-comment-markers.sh`; `bun test` in `packages/opencode-plugin` (7,753 tests, 0 fail, 220 s) and in `packages/pi-plugin` (1,821 tests, 0 fail, 93 s): green. The logs are in `~/research/outside/h429/checks/` and go to the branch with the records. Not run: the root's `check:repo` as a whole, the Rust lanes (no Rust file changed) and the smoke of the plugin's bundle.

**What the prototype leaves.** The sentence prints the word inside quotes, so a word that holds quotes reads with two (`""mem_...""`), as the tip's sentence does. A copied earlier id takes two steps at a mark: the line names the bare earlier id, whose own answer then says that it was replaced. An id of another form than capture's and the reviewer's (a seeded name, an older store's) is not looked for inside a word. The agent's tools (`eidnara_memory`, `eidnara_search`) are untouched, and Pi's side has no test of its own for the copies. The README's bullet on ids would take one clause more.
