OUTSIDE use: words that a person rejected stand in the block again when the same sentence is typed as a correction, and the person-facing texts name no such case

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h468 (use, usability), host x86_64 by `uname -m`, for the source's statement O5.5. Build: the default branch at `77cc66a2066f25e6b247a503f3099ffd30109e1d`, debug profile, the typed walk's fixture daemon, scripted model, Pi 1.10.0 and OpenCode 1.19.6 as it pins them. Instrument: `packages/e2e-tests/scripts/h468-repeat.ts` on `eid-outside/eid-1/outside-h468-usability`; records `outside/h468/runs/run9a`, `run9b`, `run10a` there.

**What I did.** A person who tried the story of O5.5 once tidies up before repeating it. The list's own text offers the way: "Hide one from every list and every search. ... `/eidnara-memory-mark explicit_reject ID`". So behind each run the person rejects the rule that the run left (the correction), with `--yes`, and then repeats the run on the same installation with the harnesses reversed.

```
cd packages/e2e-tests
TMPDIR=<dir> H468_OUT=<records> bun scripts/h468-repeat.ts literal:new:d:reject literal:new:e:reject back:new:d:reject back:new:e:reject next:new:d:reject
```

`literal`: every run types the same two sentences, `Name every temporary file with the prefix zq17.` and then `Name every temporary file with the prefix kw83.`. `back`: a run's decision states what the run before it ended with, and its correction a new value. `d`: four runs at a checkout's root; `e`: four in a directory with no repository.

**What the reject answers** (OpenCode's text, run 2 of `literal:new:d:reject`, word for word; Pi's is the same under `## Eidnara Memory: Applied`):

```
Eidnara Memory: Applied

explicit_reject: you do not want it. No list and no search shows it, and the same words of a rule that was approved for the block are normally kept out when you state them again.
Disposition active -> rejected, by explicit_reject on mem_4c18b42a92c183628d1f754e259ab06c
The memory's text stays in the store and is hidden from every read while the memory is rejected.
To take it back, run:
/eidnara-memory-mark mark_stale mem_4c18b42a92c183628d1f754e259ab06c
Once that is applied, state the rule again. A rule stored again has a new id.
The command is refused when this memory has no valid approval.
Another copy of the same words that you took out can still hold them back.
Receipt #21.
```

**What I saw.**

1. `literal`, 6 of 6 repeated runs (runs 2 to 4 of `literal:new:d:reject` and of `literal:new:e:reject`; 6 more of 6 in an earlier form of the instrument, `runs/run8a` and `run8b`): the rejected sentence, typed again as the run's correction, stands in the block again one run later. In run 2 the first sentence (`zq17`) is stored as a new rule, since nothing of the subject is offered to the extractor. The second sentence is the rejected rule's own words; the extractor is offered the `zq17` rule and names it under `replaces`, and the daemon stores the sentence as a visible rule under a new id: the store's rows read `visible: User stated: Name every temporary file with the prefix kw83.`, the next session's block holds that line alone, the tool mode's Read gives it with no label, the host's task prints it, and the list shows `1 memory ... block: User stated: Name every temporary file with the prefix kw83.`. Where that sentence was typed in Pi, Pi said `Memory replaced this rule with what you said:` and the id of the `zq17` rule; no line of any session names the earlier reject. Every reading of these runs meets the statement, so for the story this is the good outcome; it is the sentence of the answer, and the README's, that the runs contradict.
2. `back`, 9 of 9 repeated runs (`back:new:d:reject` twice, `back:new:e:reject` once): the rejected sentence typed again as the run's decision, where no rule of the subject stands, is kept out. The second harness's first block holds nothing of it, the task's first start ends with status 1 and `resumed_task: the Find named no result`, and the run does not meet the statement, as the answer above says it would not. Where it was typed in Pi, Pi said: `You took this rule out of memory before, so it stays out: "Name every temporary file with the prefix tb64.…". To bring it back, try this and then state it again:` and the `mark_stale` line. That is the documents' own case, and it holds.
3. `next` (a new value in each run): 4 of 4 runs met; a reject of the old rule holds nothing back.

So whether rejected words are "kept out when you state them again" turns on something that the person cannot see: whether the extractor names a standing rule that the sentence replaces.

**Where it stands.** `crates/daemon/src/memory_capture.rs`, `is_checked_statement` (line 7719): a memory with `replaces` or `also_replaces` is not looked up among the statements that the user took out. The wire document rules it, section 7.9: "A statement whose stored plan names `replaces` or `also_replaces` is not looked up, so a correction in the words of a fact that was rejected or quarantined can be approved". So the daemon does what its contract says.

**The sentences that the runs contradict, and what I would change.** The reject's answer, "the same words of a rule that was approved for the block are normally kept out when you state them again", and the README, "If it is a rule of yours that capture had approved for the block, the same words stated again are normally kept out as well, and that session says so once". Both rest on "normally", and neither they nor any other text a person is given names the case that the wire document rules. The README sends a person to the reject for more than tidying: "Where the value is one that must not be sent again, reject or erase the rule that holds it and do not mark it stale". A person who reads that takes the reject as a hold on the value's sentence, and it is none wherever a rule of the same subject stands when the sentence is typed or read again.

1. Name the case where the person reads it: in the answer and in the README, "unless the sentence corrects a rule that stands: it then takes that rule's place".
2. In the session where it happens, say that the words had been rejected: the notice `Memory replaced this rule with what you said:` could carry one more line with the rejected memory's id, as the kept-out notice carries it.
3. Or close the case: look a correction up as well, and where its words are those of a memory that the user rejected, keep it for search and say so, as the kept-out notice does. That changes the wire document's ruled sentence, so it is the lead's to weigh against the story's repeat, which today works because of it.

What I did not measure: `quarantine`, a session review's rewrite of such a sentence, and what OpenCode shows of either notice outside its terminal (my instrument reads Pi's notices alone).
