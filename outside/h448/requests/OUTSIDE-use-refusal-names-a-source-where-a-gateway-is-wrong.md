OUTSIDE use: a call on a gateway that holds no binding is refused with words about a source, and the gateway is not named

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h448 (use, ergonomics; O4.4), host x86_64, default branch at `0c8b9e4804`. Part 2 of my bet: ordinary mistakes of a case's author, one a file, loaded by `load_cases` (table `OUTSIDE-use-table-mistakes`). The base file is a new shared case of 14 steps that loads and passes; each mistake changes one thing in it.

**What I saw.** Three mistakes whose cause is the gateway or the Bind draw a refusal that names a later call and speaks of a source or of a Read:

```
22  step 3 (a Find) names the gateway "frist"; the Bind at step 2 names "first"
    REFUSED 22-misspelled-gateway/shared-case-2-corrected-twice.json: step 3: a source the binding does not allow answers denied

25  the close of "first" stands at step 4, one step too early; step 5 is a Read on "first"
    REFUSED 25-call-behind-a-close/shared-case-2-corrected-twice.json: step 5: a Read the binding does not allow answers denied

63  the Bind at step 2 asks "operations": ["find", "reed"]; step 4 is a Read
    REFUSED 63-misspelled-operation/shared-case-2-corrected-twice.json: step 4: a Read the binding does not allow answers denied
```

In 22 and 25 there is no binding: "the binding" of the sentence does not exist. The author who reads "a source the binding does not allow" looks at `"sources": ["memory"]` of the Find and of the Bind, both of which are right, and the wrong word, `frist`, stands in neither the sentence nor a list of gateways that are bound at that step. In 63 the word that is wrong stands two steps above the step the sentence names. Beside them, the refusals of a name that is not stated do name it: `step 4: "vlave" is not declared before this step` (21), `step 1: "shard" is not declared before this step` (23). A gateway is the one case-local name that the loader cannot hold to "declared before", since a call on a gateway with no binding is a case of its own (`fixtures/denied.json` asks with no binding and expects `denied`).

Command for each row, from the branch: `outside/h448/mistakes.sh <author-run> outside/h448/cases/base/shared-case-2-corrected-twice.json <work> outside/h448/records/mistakes`; the words stand in `outside/h448/records/mistakes/22-misspelled-gateway.txt`, `25-call-behind-a-close.txt` and `63-misspelled-operation.txt`.

**Where it stands.** `crates/portable-conformance/src/case.rs`: `FindExpect::check`, the two returns of "a source the binding does not allow answers denied" (lines 1473 and 3584), where `grant` is `None` for a gateway with no binding and `Some` for one whose binding lacks the source; `ReadExpect::check`, line 3918, "a Read the binding does not allow answers denied", the same two cases in one sentence.

**What I would change.** In those returns, part the two cases that the code already holds apart (`grant.is_none()`): where the gateway holds no binding at the step, say so and name it, as `step 3: the gateway "frist" holds no binding at this step, so the call answers denied`. Where the binding lacks the operation, name what it asked: `step 4: the binding of "first" asked the operations ["find", "reed"], so a Read answers denied`. No new check and no change of what is refused. I make this a prototype on my branch and take the table again on it (`OUTSIDE-use-prototype`).

**Limits.** Three rows of 67; each run once; the scripted provider's side alone, since a file that the loader refuses reaches no provider.

**Added 16:40 UTC, behind the lead's answer of 15:49: the same class under version 2.** I drew 39 further mistakes in two shared-case files of version 2's directory (`OUTSIDE-use-table-mistakes-2`). 13 of the 38 refusals there are one sentence for six causes, `no answer to this `write` (or `reach`, `end`), which the binding does not allow, is Written { memory: "template" }` (`ReachCall::check`, `EndCall::check`, `WriteCall::check` and `CaptureCall::check` in `case.rs`, four copies of the sentence): a gateway that no Bind names (three rows, where no binding stands), a Bind that does not ask the operation, the other gateway, a misspelled source or alias, a Bind of version 1, and an `end` that the case sent. My first wording for a binding that stands, "the Bind of "run" asks … of …", was wrong behind an `end`: the loader's record of the binding then holds what the `end` left, and my words laid that on the Bind. The prototype now says what the binding holds at the step, with its version: `the binding of "run", of version 2, holds ["find", "read", "reach", "end"] of ["memory"] at this step`.
