OUTSIDE use: a rule the first person retires stays on the second machine for good, under another id, and the list does not say "stale"

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h208 (use, ergonomics), build of the default branch at `61d414d03`, packed by the README's Install steps, Pi 1.10.0, x86_64; two people with a home and a data root each, one repository both cloned; a scripted model. Ben holds Ada's 30 rules (taken in by a paste of plain lines, 18:31 UTC).

**What I saw.** Ada retires one rule on her machine (18:32 UTC): `/eidnara-memory-mark list slow suite`, then `/eidnara-memory-mark mark_stale mem_99c75df902d51607e10f2311353a1fbe`, then Enter on "Yes" in Pi's dialog ("mark_stale on mem_99c7... changes what is served (active -> stale): auto_inject: visible -> hidden ..."). Answer: "Eidnara Memory: Applied / Disposition active -> stale, by mark_stale on mem_99c7... / Receipt #121." Her next session's request held 29 rules and not this one.

Ben's next session, opened after that, still held `mem_b106ec5f7fcafb50e7f22b7d75098a9b: User stated: Run the slow suite only on the nightly build.` Nothing on either machine can carry the retirement across:

- The rule has another id on Ben's machine (`mem_b106...` against Ada's `mem_99c7...`), so the command Ada ran, sent to Ben as it stands, names nothing there. A memory's id is of its store; the receipt number as well (#121 at Ada's, #28 at Ben's).
- By the whole copy of the store, the only cure is the whole copy again, which once more takes Ben's own memory of every project away (README, step 4: "two stores cannot be joined").
- By the file in the repository, the retirement in memory changes nothing: the rule's line stays in `AGENTS.md` until someone edits and pushes it, and Ada's own agent is given it from the file as well.
- So Ada tells Ben in words, and Ben repeats the act: `/eidnara-memory-mark list slow suite`, `mark_stale <his id>`, Enter. 2 typed lines and a key on each machine for one rule, and it rests on Ben being told. Without that, the second machine keeps the rule without an end: a rule has no expiry (README lines 49 to 50: "is kept with those words and no expiry").

Behind the mark, both lists show the rule as:

```
- mem_99c75df902d51607e10f2311353a1fbe
  not in block: User stated: Run the slow suite only on the nightly build.
```

and still count it ("1 of 33 memories ... with "slow suite""). The same words, "not in block: User stated:", stand before a rule that was pasted as a list item and never was in the block (`OUTSIDE-use-pasted-rules-become-the-receivers-own`). The list has no word for "stale", and its closing lines still offer "/eidnara-memory-mark mark_stale ID takes one out of the block" for a rule that is stale already. A third person who is handed the list a month later (seven pages copied out by hand) gets the retired rule among the others and can tell it from a live one only by "not in block", which it shares with rules that are live and merely search-only.

**Counts.** Machines that knew of the retirement: 1 of 2. Typed lines to retire one rule on both: 4 and 2 keys, and one message between two people. Words in the list that tell a stale rule from a search-only one: 0.

**Where it stands.** The row labels: `packages/opencode-plugin/src/shared/memory-list.ts` lines 160 to 166 ("not in block"). The mark: `packages/pi-plugin/src/commands/eidnara-memory-mark.ts`.

**What I would change.** (1) Say "stale" in the row ("not in block (marked stale on <day>)"), and do not offer `mark_stale` under a list of stale rows. (2) A hand-over between two stores needs a name for a rule that both hold, which an id of one store is not; the rule's words are the only name both have. If an export existed (`OUTSIDE-use-no-way-to-get-a-projects-rules-out`), a retired rule could be a line of it that the receiving side reads as "mark stale the rule with these words".

Evidence on this host: `~/research/outside/shots/a-retire-*.txt`, `b-retire-*.txt`, `typed.log` (18:32 to 18:34 UTC).
