OUTSIDE explore: prototype: the scan asks the stale marks while it still holds the rows (10 of 10 live where the tip answers 0 of 10)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h469 (explore, fields), host x86_64, default branch at 77cc66a2066f25e6b247a503f3099ffd30109e1d. The prototype behind the finding `OUTSIDE-explore-stale-marks-take-every-place`, as the commit "Prototype (outside seat h469): the scan asks the stale marks while it holds the rows" (e62e801df4) on the branch `eid-outside/eid-1/outside-h469-fields`. The idea is the one a filtered nearest-neighbour search uses against the same fault, and the daemon's dense lane with it: test before the cut, and ask again until the cut is full or a bound on the work is met.

**What it changes.** Three files of `packages/opencode-plugin/src/tools/eidnara-search/`: `kernel-memory-search.ts` (+100, -18, comments among them), `execute.ts` (+10, -1) and their test (+26, -12):

- `retainRankedRows` keeps the labeled rows that are known to be marked stale in a group of their own, of at most `limit` rows, beside the 64 labeled rows that are not; it says whether a labeled row found no room.
- `scanSnapshotForLexicalSearch` asks `kernel.chain` (the client's `staleMarks`, at most 64 ids a question) for the kept labeled rows it has not asked about, only behind a page's merge that left a labeled row out; where the answer names a stale one it keeps the page's rows anew and asks about the rows that moved up; it stops at 16 questions, and `marksCut` says that it stopped there.
- `execute.ts` says so in a line of the answer, and still asks the marks of the kept rows once behind the scan, so a mark that lands while the scan reads counts as it does today.
- While every labeled row has room (64 or fewer labeled matches) the scan asks nothing, and a search costs the one question it costs today.

**The comparison.** The probe of the finding (`bun test src/tools/eidnara-search/h469-stale-places.test.ts` from `packages/opencode-plugin`, Bun 1.3.14, `/opt/node/line-24/bin` first on the path): ten live labeled memories that hold the word, `stale` newer ones marked stale, limit 10, pages of 64 rows. Live memories in the answer, the questions for marks (`kernel.chain`) and the page reads (`kernel.read`) of one search:

| stale-marked memories | tip: live | tip: questions | tip: reads | prototype: live | prototype: questions | prototype: reads |
|---|---|---|---|---|---|---|
| 0 | 10 of 10 | 1 | 1 | 10 of 10 | 1 | 1 |
| 10 | 10 of 10 | 1 | 1 | 10 of 10 | 1 | 1 |
| 54 | 10 of 10 | 1 | 1 | 10 of 10 | 1 | 1 |
| 55 | 9 of 10 | 1 | 2 | 10 of 10 | 2 | 2 |
| 60 | 4 of 10 | 1 | 2 | 10 of 10 | 2 | 2 |
| 63 | 1 of 10 | 1 | 2 | 10 of 10 | 2 | 2 |
| 64 | 0 of 10 | 1 | 2 | 10 of 10 | 2 | 2 |
| 100 | 0 of 10 | 1 | 2 | 10 of 10 | 2 | 2 |
| 640 | 0 of 10 | 1 | 11 | 10 of 10 | 11 | 11 |
| 2,000 in one page of 4,096 rows | 0 of 10 | 1 | 1 | 0 of 10 | 18 | 1 |

At limits 3 and 32 the prototype holds every live memory in every cell of the first nine rows as well (limit 32 at 64 stale: 10 live and 22 stale behind them, where the tip holds 32 stale). The last row is the prototype's bound: 16 questions name 1,024 rows, all stale, so the live ones are not reached, and the answer says so, which the tip's does not: "Memory: more labeled memories hold these words than the search asked about for a stale mark; one that still holds can stand behind those shown."

**What holds on the prototype.** From `packages/opencode-plugin` and `packages/pi-plugin`, with the prototype: `bun run typecheck` exit 0; `bun run lint` exit 0 (35 warnings, none in the three files); the directory's tests `369 pass 0 fail`; the package's whole suite `7820 pass 0 fail` (7,822 tests across 239 files); the Pi plugin's `1835 pass 0 fail`. Three cases of `kernel-memory-search.test.ts` changed: two gain the member `marksCut`; the case that pinned the limit ("asks about the best 64 labeled memories at once, also where the answer holds fewer": 63 stale, limit 3, answer `[99, 5, 68]`) now holds `[99, 5, 4]` behind two questions, where a scan that asked behind every page would send seven.

**What a pass leaves unestablished.** The store is the tests' `FakeKernel`, so the cost is counted in calls and not in milliseconds; on the fixture daemon a Find that names eight results took 0.7 ms longer than one that names none, and its `kernel.chain` for the eight ids is a part of that. The marks are the tip's and the rows a snapshot's, as today. A mark that lands between the scan's question and the caller's leaves one kept place to a stale row, as a mark that lands during today's scan does. The bound of 16 questions is a working value. The list (`memory-list.ts`) has a bound of its own on the marks it asks (`STALE_MARKS_ROWS`, four requests) and says "at least" where it passes it; I did not change it. The README's sentence (lines 180 to 181) is not changed either: with the prototype it holds up to 1,024 stale memories ahead of a live one, and behind that the answer says what it left.
