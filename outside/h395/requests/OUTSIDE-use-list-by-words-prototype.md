OUTSIDE use: a prototype of the list by words (pages, a lone number, ids), with the tests that fail at the tip and pass under it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

This is the measured remedy for `OUTSIDE-use-list-words-shows-three`, `OUTSIDE-use-list-number-is-a-page` and `OUTSIDE-use-list-words-match-ids`. Seat h395 (use, usability; statement O5.1), host x86_64, 31 December 2026. Branch `eid-outside/eid-1/outside-h395-usability`, cut from the default branch at `9d78a21f2e`; no pull request belongs to it.

**The prototype.** Commit `331114ecbb`, one source file, `packages/opencode-plugin/src/shared/memory-list.ts`, 50 lines added and 11 taken out (Pi's command takes the same file), with its unit tests in `memory-list.test.ts` (45 added, 3 taken out):

- A list by words has its pages. Its first line reads `12 of 40 memories of <project> with "tests", page 1 of 4.`, and the answer ends its rows with `Next page:` and `/eidnara-memory-mark list tests --page=2`, as the plain list ends with `list 2`. `--page=<n>` is a flag, since a number between words is a word; it stands anywhere behind `list`. The sentence "The first 3 are listed; add a word to narrow them." goes.
- A number typed alone is a page, as before. Past the last page it is looked for as a word where a memory's text holds it, and the answer says so in its first line: `The list has 14 pages, so "8080" was looked for as a word.` Where no text holds it the last page is shown, as before, and an id that is a number keeps its own form (`--id=`).
- A word is looked for in the ids as before, unless it is a short word that stands in ids by chance: fewer than eight characters, each of them one that an id of `mem_` and hexadecimal characters holds. Such a word finds an id that it is the whole of, and no part of one. So `db`, `ad`, `24`, `e2e`, `mem` are looked for in the text alone; a whole id, an encoded id, `id:rule`, `café` and a part of eight characters and more find their memory as before.

**Measured, at the tip against the prototype.** The seat's tests in the real harnesses, `bun test` in `packages/e2e-tests` with Node 24 first on the PATH and Bun 1.3.14, 3 runs each on this host:

| Test | Harness | Tip `9d78a21f2e` | Prototype `331114ecbb` |
| --- | --- | --- | --- |
| `rule-file-list-by-words-pi.test.ts`: leads to every memory that holds the word, by the commands its answers name | Pi 1.10.0, RPC mode | fails 3 of 3 (3 of 12 reached) | passes 3 of 3 (12 of 12) |
| the same file: goes on to the next three once the person has marked the first three stale | Pi | fails 3 of 3 | passes 3 of 3 |
| the same file: looks for a number typed alone, or says that it read a page | Pi | fails 3 of 3 | passes 3 of 3 |
| the same file: counts the memories whose text holds the word | Pi | fails 3 of 3 (3 counted, 2 hold it) | passes 3 of 3 |
| `rule-file-section-opencode.test.ts`: names a way to every memory that holds the word | OpenCode 1.19.6, `opencode run --command` | fails 3 of 3 | passes 3 of 3 |
| the same file: looks for a number typed alone, or says that it read a page | OpenCode | fails 3 of 3 | passes 3 of 3 |

The unit tests of the file: 91 pass at the prototype; the four that the prototype adds or changes fail against the tip's source (`records/unit-memory-list-new-tests-at-the-tips-source.txt`), and the 87 others pass there as well. The other suites that take the list: `bun test src/shared/memory-list.test.ts src/shared/memory-mark-command.test.ts src/shared/drop-waiting.test.ts src/hooks/context/command-handler.test.ts` in `packages/opencode-plugin`, 350 pass; `bun test src/commands` in `packages/pi-plugin`, 163 pass; `bun run typecheck` in `packages/opencode-plugin` and in `packages/e2e-tests`, and `biome check` on the changed files, pass. Records: `e2e-list-by-words-pi-tip-run1.txt` to `-run3.txt`, `e2e-section-opencode-tip-run1.txt` to `-run3.txt`, `e2e-list-prototype-run1.txt` to `-run3.txt`.

**What the prototype leaves.** The README's line 72 and the usage line of the command still read `list [<page>|<words>]`; they would name the flag. In `opencode run` the flag needs the `--` that the README asks for ahead of any flag (`opencode run --command eidnara-memory-mark -- list tests --page=2` answers page 2; without the `--` OpenCode prints its own usage), and behind that `--` a number among the words still ends OpenCode 1.19.6 with "Unexpected error" (`OUTSIDE-use-opencode-run-number-behind-dashes`; record `explore-opencode-run-page-flag-prototype.txt`), so a number as a word with a page cannot be asked for there; the number alone can. A dash or quotes among the words are still words (`OUTSIDE-use-list-pasted-line-finds-nothing`). The order of the rows is as it was: a memory that was marked stale keeps its place, and the next page leads past it.

**A decision I took.** I held the three findings with one change of one file, since each is the same function's reading of the words behind `list`; the three can be taken apart (the pages, the number, the ids), and each has its own unit test.
