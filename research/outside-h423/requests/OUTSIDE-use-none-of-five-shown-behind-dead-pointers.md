OUTSIDE use: one question, 32 dead pointers, none of five live records shown, and the report reads `complete`; no sentence says whether the host asks again or what it passes on

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h423 (use, usability; O3.2). Build: the default branch's tip `4a6ff1b9eb`, host x86_64, on the scripted provider (`ScriptedProvider::optional_operations().with_write()`), the one thing at the tip that serves `host_references`. Seat h291 filed "dead references fill the cut" on a prototype of 29 December; #2544 then wrote the rule into the contract. This is the landed rule, run from the host's chair, with what the landed text leaves the host to guess.

**What the documents say.** `docs/portable-contract.md`, 669 to 673: the host "retires the reference when the record is deleted or the principal's access ends, and also where its fetch shows either, before it asks again. ... Until the host retires it, a dead reference can still match and take a place at `limit`." Lines 691 to 692: "`complete` for it speaks of the references handed in for the binding's principal, and says nothing of the host's records." The row `complete` of the action table (1215): "fewer results in the whole answer than the limit means no other record of the source matched, and zero results in the whole answer means no match there". No sentence says that the host asks again for the same question, how often, or what it tells its reader, or a tool caller whose Find it forwards, once its own fetch has taken results out.

**What I did.** In the scripted day (rows 12 to 14) the host makes two piles of 45 records for bob, each pile under one word of its titles; then a job removes 40 of each pile and sends no line, as a retention job or a cascade in the host's own database would. Bob asks the first pile's word three times, the host sending one Find a question; then the second pile's word once, the host asking again behind each Find that made it retire. From `research/outside-h423/second` on the branch `eid-outside/eid-1/outside-h423-usability`:

```
CARGO_TARGET_DIR=../../../target cargo run --offline --bin day -- letter <dir>
```

Run twice, equal byte for byte with the handles cut; the same rows stand in `day-careful.tsv` and `day-end-first.tsv`.

**What I saw, word for word** (`day-letter.tsv`, rows 13 and 14; `day-letter.transcript`, lines 367, 433, 451):

- First question: `bob asks quarterly: 0 of 5; not shown: q-41,q-42,q-43,q-44,q-45 [1 find, 32 fetch, 32 retire]`. The Find at `limit` 32 named `q-01` to `q-32`, all 32 of them removed records, with the report `"sources":[{"source":"host_references","outcome":"complete","freshness":"stale"}]`. The host fetched 32 records, retired 32 pointers and had nothing to show. Five records that bob may read and that hold the word stood below the cut.
- Second question, the same words: `bob asks quarterly: 5 of 5 [1 find, 13 fetch, 8 retire]`. Third: `5 of 5 [1 find, 5 fetch, 0 retire]`.
- With the host asking again: `bob asks roster: 6 of 6 [3 find, 53 fetch, 40 retire]`: one question cost 3 Finds, 53 fetches of the host's own and 40 `retire` lines, and each of the three Finds reported `complete`.
- The column "pointers that stand for no reader" reads 80 behind the job (row 13) and 40 behind the first pile's three questions (row 14), and the count at the day's end finds none of the 80 standing (`day-letter.census`): the dead pointers go only as questions happen to meet them.

So for a host that sends one Find a question, the first answer is empty beside `complete`, and the count of empty or short answers grows with the dead pointers ahead of the live ones: one Find more for each 32 of them (`limit` is at most 32).

**What the host holds in its hand at that moment** is an answer with 32 results and the word `complete`, of which it shows 0. If it passes the report on beside what is left, as a host does that forwards a tool caller's Find and takes out what its fetch refused, the caller reads "zero results in the whole answer means no match there" for a source in which five records match.

**Three fresh readers** (three helper sessions with the documents alone; `research/outside-h423/out/readers/`). Asked what the host does behind a Find of 32 results of which its fetch finds 30 deleted: 3 of 3 retire the 30 and send the Find again, "a bounded number of times; the bound is my own" (reader one), each sure for the reader and each marking "guess" for the tool caller; 3 of 3 found no sentence on what to forward about coverage and would not pass `complete` on ("Do not forward '2 results, `complete`', since the caller would read it as 'no other record matched'", reader three). 2 of 3 listed that "before it asks again" (670) does not say whether the host must ask again or how often. They are sessions of language models and no persons.

**For and against O3.2.** For: the second half held in every one of these questions; no removed record was shown, and each dead pointer met was retired before the next Find. Against: the reader who may read five records is shown none of them at the first question, with every written duty done, and the word the provider sends beside it says nothing of that.

**Where it stands.** The paragraph at 668 to 674 and the row `complete` at 1215. The provider does what the text says: a pointer that stands takes its place until its `retire`. No code is at fault.

**What I would change.** Two sentences behind "take a place at `limit`" (673): "Where its fetch took a result out, the host asks the same Find again once the `retire`s are answered, a bounded number of times, until a Find's results all pass or none is left. It passes no `complete` of the source on beside results that it took out: what it shows is partial until such a Find has passed." Where the lead wants the cut itself changed (a provider that is told at Find which keys the host has just seen dead, or a larger `limit` for this source), that is a ticket and no sentence; I built nothing for it.

**What this leaves unestablished.** A real build, since none serves the source; the time of a fetch and of a `retire` there. The pile's order is the scripted provider's (the lower key first), so the worst case is drawn on purpose: a host whose live records rank first would see them at once. What a real model does with an empty answer beside `complete`.
