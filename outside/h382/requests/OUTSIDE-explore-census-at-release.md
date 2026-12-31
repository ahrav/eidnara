OUTSIDE explore: the census a day apart, one more withheld class cost 29 more places that ask the mark

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h382 (explore, system), for the source's statement O3.3, host x86_64 (`uname -m`). An addition to `OUTSIDE-explore-readers-census.md`: the same census, by one command (`outside/h382/census/run.sh` on `eid-outside/eid-1/outside-h382-system`), at the newest release's tag and at the default branch's tip. The command marks the content fields and the doors of the transient mark by the text of their declarations, has the compiler name each use (`cargo check -p memory-store -p daemon --lib --locked --message-format=json`), and takes the marks back.

**The two runs, word for word.** At `eidnara-2026.12.29` (`64398ec5ba`, 20:41 UTC on 29 December):

```
no such door at this commit: FlatBlock::kept_input()
no such door at this commit: FlatBlock::shown_text()
no such door at this commit: TransientAnswers::cut_from()
no such door at this commit: TransientAnswers::hold()
no such door at this commit: TransientAnswers::include()
marked 25 stored fields, 5 of the flat block and 7 doors of the mark
places that name a content field: 397, of which bind nothing: 15
functions that read content: 122, of which name the mark: 11
places that ask the mark: 31
```

At the tip's code (this branch at `7f9d1aafd3`, whose daemon differs from `33bded449b` in the name of a row without an id alone):

```
marked 25 stored fields, 5 of the flat block and 12 doors of the mark
places that name a content field: 407, of which bind nothing: 17
functions that read content: 125, of which name the mark: 22
places that ask the mark: 60
```

| | newest release, `64398ec5ba` | tip, about 26 hours later |
| --- | --- | --- |
| reads of a block's content by field | 382 | 390 |
| functions that read | 122 | 125 |
| functions that name the mark | 11 | 22 |
| places that ask the mark | 31 | 60 |
| doors of the mark that exist | 7 of 12 | 12 of 12 |

**What it says.** Between the two commits the rule gained its second class, the model's first answer to a listed result (the five doors that the release does not hold are that class's). The readers hardly changed (8 reads, 3 functions), and the places that have to ask nearly doubled: 29 more, and 11 more functions that name the mark. What was paid for is the step from one kind of block to every kind: at the release the mark could stand on a tool's result alone, and the readers of texts, of reasoning, of a call's arguments and of a message as a whole had nothing to ask; the answer made each of them ask (`kept_input` at 4 places, `shown_text` at 2, `TransientAnswers::include` at 8, `hold` at 2, `cut_from` at 1, and `block.transient` at the readers of text). So in this design a class of withheld content that reaches a new kind of block, or less than a block, is paid at every reader of that kind that stands on a keeping road. A class that marks whole blocks of kinds that already ask rides on the gates that stand: h371's result note says so of its prototype for a repeat ("by the gate that stands"), and says of its cut by lines, which withholds less than a block, that it "has to be made at each reader". I did not read h371's code.

**Two things for the lead that follow from the numbers and not from a case.** (1) The newest release that a person can install does not hold the answer's rule; its own README agrees with its code ("What the agent repeats of a result, in an answer or in a later tool call, is kept as any text is", `README.md:1596` at the tag), so no sentence is contradicted there, and the rule and its sentences stand on the default branch alone until a release carries them. (2) The count is the cost side of the idea I did not build (a block's content behind two doors, `OUTSIDE-explore-readers-census.md`): with a keeping door that hands out what may be kept of a block, a class that withholds less than a block would be made at that door and not at each of the 60 places. That is still no present case: no reader is wrong today, and the one class that would need it is h371's cut by lines, which is not on the default branch. So I leave it as counted.

**Limits.** Two commits, one crate's library. The run at the tag passes over a door that the commit does not hold and names it; a content field that had moved would have ended the run, and none had. The census does not say which of the 29 places a test holds.
