OUTSIDE explore: on a standard installation a search by words returns stale rules alone once 64 newer stale-marked memories hold the word, and none of the live ones

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h469 (explore, fields), host x86_64, default branch at 77cc66a2066f25e6b247a503f3099ffd30109e1d. Statement O3.1: a supersession that reaches the label of a memory and not the cut ahead of the answer.

**What I saw.** The search tool on a standard installation reads the stored rows (`scanSnapshotForLexicalSearch` in `packages/opencode-plugin/src/tools/eidnara-search/kernel-memory-search.ts`). It keeps at most 64 labeled rows from page to page (`MAX_LABELED_ROWS = CHAIN_IDS`, line 699) by a rank that does not know the stale marks, asks the marks of those 64 once behind the scan (`readStaleMarks`, `execute.ts` line 450), and only then puts the stale ones last. A memory that an integration commits, as the agent's `eidnara_memory` does, is served labeled (`docs/portable-contract.md`: "a client of this build meets a label on nearly every such memory"); words that capture approved as the user's own statement are not, and they keep their places. So where 64 labeled memories that hold the query's word and are marked stale rank ahead of the live ones (they are newer, or hold more of the words), the live ones never reach the 64 and the answer holds stale rules alone.

**The run.** Ten live labeled memories `Backup rule 0.` to `Backup rule 9.` and beside them `stale` newer labeled ones of the same form, each marked stale; the query `backup`; the tool's entry `executeEidnaraSearch` over the tree's own `FakeKernel` (the store is the tests' fake, the plugin's code is the product's). Command, from `packages/opencode-plugin` with `/opt/node/line-24/bin` first on the path, Bun 1.3.14:

`bun test src/tools/eidnara-search/h469-stale-places.test.ts` (the file is on the branch `eid-outside/eid-1/outside-h469-fields`; `1 pass 0 fail`).

Live memories in the answer, of the live memories that the limit has room for:

| stale-marked memories that hold the word | limit 3 | limit 10 (the default) | limit 32 |
|---|---|---|---|
| 0 | 3 of 3 | 10 of 10 | 10 of 10 |
| 10 | 3 of 3 | 10 of 10 | 10 of 10 |
| 54 | 3 of 3 | 10 of 10 | 10 of 10 |
| 55 | 3 of 3 | 9 of 10 | 9 of 10 |
| 60 | 3 of 3 | 4 of 10 | 4 of 10 |
| 63 | 1 of 3 | 1 of 10 | 1 of 10 |
| 64 | 0 of 3 | 0 of 10 | 0 of 10 |
| 100 | 0 of 3 | 0 of 10 | 0 of 10 |
| 640 | 0 of 3 | 0 of 10 | 0 of 10 |

Every place that no live memory holds is held by a stale one (at 64 and limit 10: `places=10 live=0 of 10 stale_in_answer=10 chain_calls=1 read_calls=2`). The answer at 64 stale and limit 3, word for word:

```
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.

Found 3 results for "backup":

[1] [memory] score=1.00 id=mem_00000000000000000000000000000073 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[stale] (marked stale: it no longer holds)
  Backup rule 73.

[2] [memory] score=1.00 id=mem_00000000000000000000000000000072 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[stale] (marked stale: it no longer holds)
  Backup rule 72.

[3] [memory] score=1.00 id=mem_00000000000000000000000000000071 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[stale] (marked stale: it no longer holds)
  Backup rule 71.
```

No line of it says that ten memories that still hold were left out: the scan's `truncated` is false, since every row was read.

**The sentence of the documents that the run contradicts.** `README.md` lines 180 to 181: "On a standard installation, where no search is ranked, the tool reads the stored rows and can still return it, behind the rules that are not stale; a search by words then says that it is stale." At 64 the stale rules stand in the answer and the rules that are not stale stand nowhere.

**What the tree already says of it.** The comment over `retainRankedRows` (lines 707 to 709) names it: "an unmarked labeled row behind `MAX_LABELED_ROWS` labeled rows of better rank is not asked about, and it can lose its place where most of those are marked stale". The tree's test "asks about the best 64 labeled memories at once, also where the answer holds fewer" pins a small case (63 stale, limit 3: one stale rule in the third place, five live ones left out) with the words "a stated limit"; it passes at the tip (`bun test src/tools/eidnara-search/kernel-memory-search.test.ts -t "asks about the best 64 labeled memories at once"`: `1 pass`). The README does not state the limit. Who marks: the README (line 1836) names "you, an agent or Eidnara", so the memory reviewer's marks count toward the 64 as a person's do.

**Where it stands beside the campaign's work.** Ticket #2623 (branch `eid/eid-1/2623-expired-leaves-ranking`; by its name the case that seat h356 showed, and I read nothing of it) takes the same shape for an expired rejected approach on the ranked road. This is the stale mark on the road that every standard installation takes, in both harnesses: the Pi plugin's tool calls the same `executeEidnaraSearch` (`packages/pi-plugin/src/tools/eidnara-search.ts`). The gateway's Find has neither this cap nor this order: it ranks a memory marked stale as any other and labels it `outdated`, with an effect of its own, which `OUTSIDE-explore-stale-memories-take-a-finds-places` gives.

**What I would change.** Ask the marks while the scan still holds the rows: behind each page's merge, ask `kernel.chain` for the kept labeled rows not yet asked (at most 64 ids a call), move the ones marked stale into a group of their own that holds at most `limit`, fill the 64 again from the page, and stop when the 64 are all asked or a bound on the calls is met; then say in a line where that bound cut the asking. The prototype stands, with its count of calls beside the tip's, as `OUTSIDE-explore-stale-marks-prototype`.

**Limits.** One query word, equal texts, the fake kernel's order (newer first at equal score). On a real store the stale ones need the better rank by the tool's own order (share of the query's words, then standing, then newer). I did not run it against a daemon: a stale mark on a real store is set by a disposition through the plugin's commit route, and the run above shows the plugin's part alone.
