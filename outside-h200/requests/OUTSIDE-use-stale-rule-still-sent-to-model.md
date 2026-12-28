OUTSIDE use: the one act the list names, mark_stale, takes a rule with a pasted key out of the block, and the key still goes to the model in the extraction request of every later session, in both harnesses

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h200 (use, ergonomics), host x86_64, tip `501de1778` (daemon: the tree's `direct_host_fixture`; harnesses: real Pi 1.10.0 in RPC mode and real OpenCode 1.19.6 through its server, plugins built from the tip; scripted models that log each request whole; data root `r9`, 15:49 UTC). Step: `~/research/outside/lab/steps/m10-marks.ts`; answer: `~/research/outside/evidence/lab-out/i/m10.ts.json`; requests: `evidence/model-requests-i.jsonl.gz`.

**The person.** They typed a rule with a key that the scan does not know by its shape (K5 of the tables, a plain `sk-` key of 48 characters; every value here is made up), see it in `/eidnara-memory-mark list`, and do what the list tells them. Every answer of the list ends:

```
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
```

**The run.** One Pi session types three rules that the redaction leaves whole (the plain `sk-` key; the customer's name and address; the internal host name). Then:

- `/eidnara-memory-mark mark_stale mem_a8459d0a029a06ca5450c7175dcb7b61 --yes` (the key's rule): "## Eidnara Memory: Applied / Disposition active -> stale, by mark_stale on mem_a8459d0a029a06ca5450c7175dcb7b61 / Receipt #7."
- `/eidnara-memory-mark explicit_reject mem_78977edf7d47fb536609a7a1e130a71f --yes` (the name and address): "Disposition active -> rejected ... The memory's text stays in the store and is hidden from every read while the memory is rejected."
- The host name's rule is left as it is.
- The list then: "2 memories of /data/tsw/tmp/h200.zrbA2t/p-r9, page 1 of 1." with the host name's rule as `block:` and the key's rule as `not in block:`, its text printed as before.

Then a new Pi session and a new OpenCode session of the same project each type one question.

**What the later sessions sent to the model** (`modelscan.ts` over the request log, phase `m10-later`):

| request | caller | the stale rule's key | the rejected rule's name and address | the untouched rule's host name |
|---|---|---|---|---|
| 7 | Pi, conversation | no | no | yes |
| 8 | Pi, extraction of memory | **yes** | no | yes |
| 10 | OpenCode, conversation | no | no | yes |
| 11 | OpenCode, extraction of memory | **yes** | no | yes |

In requests 8 and 11 the stale rule is the first entry of `existing_memories`, whole:

```
{"id":"m1","category":"PROJECT_RULES","content":"User stated: Always use sk-·H200madeUpNotARealKeyForTheOutsideSeatTestOnlPBQ for the translation step of the pi translation job.","can_replace":true,"user_statement":false}
```

(the middle dot behind `sk-` is mine, for scanners that read this text; the request had none).

**The counts.** Behind `mark_stale`: 0 of 2 conversation requests and 2 of 2 extraction requests of later sessions carry the key, one in each harness. Behind `explicit_reject`: 0 of 4. The extraction request goes out behind every typed turn, "at the address and with the sign-in" the harness has (README, "One local store"), so the key is sent to the provider again with every later turn of every session of the project, in Pi and in OpenCode, for as long as the rule stands stale.

**What the documents say.** README, "Scope and lifetime": "A stale rule leaves the block and stays listed, and stating it again can store it as a new rule." "Search": the tool "can still return it" for a long question. "One local store": the model that summarizes "also gets the memories that are stored for the project ... so that it does not state them again"; the sentence names the summarizer and does not say that a stale rule is among them. The answer of `mark_stale` says "Disposition active -> stale" and no more. So nothing tells the person that the act the list names leaves the text going out, while the reject, which the list does not name, stops it, and the erase, which no surface in the harness names, removes it (`~/requests/OUTSIDE-use-erase-road-dead-ends.md`).

**Where it stands.** The extraction's `existing_memories` are built in `crates/daemon/src/memory_capture.rs` (the JSON of line 790, `{"messages":...,"existing_memories":...}`); a stale memory is kept among them so that a restatement can be told from a new rule, with `user_statement` false.

**What I would change, smallest first.**

1. Words: the list's footer and the answer of `mark_stale` say what stale means for a text the person wants gone: "it leaves the block; its text stays in the store and is still shown to the model that reads your messages for memory. To hide it from every read: explicit_reject. To take the text out: <the erase>."
2. Or the mechanism: a stale memory is given to the extraction by a mark that stands for it (its id and a digest, or its text with what the scan would call a value blanked), not by its text. I did not try what that costs the extractor's matching.

It must not make a stale rule come back into the block, and must not hide a stale rule from the list.

**Limits.** Two runs (the second is the addition below), one stale rule each, one later session a harness, a scripted extractor (what a real model does with `existing_memories` does not matter for what it is sent). I did not run a fold behind the mark, so whether the daemon's summarizer is sent a stale rule is not measured. For a key that the scan takes (K1 to K4) the stale rule holds a placeholder and nothing goes out.

**Added 15:53 UTC: the same from the other side** (data root `r10`, `~/research/outside/lab/steps/m11-marks-oc.ts`, answer `evidence/lab-out/j/m11.ts.json`). The three rules are typed in OpenCode and marked through OpenCode's command; then a new OpenCode session and a new Pi session type one question each.

- OpenCode's ask before the mark (`eidnara-memory-mark mark_stale mem_d9c69aa92f29c4371fba4931702b2e99`, no `--yes`) names what changes: "mark_stale on mem_d9c69aa92f29c4371fba4931702b2e99 changes what is served (active -> stale): / - auto_inject: visible -> hidden / - auto_search: visible -> hidden / - explicit_search: visible -> labeled". Three surfaces; the extraction of memory is not one of them. With `--yes`: "Disposition active -> stale, by mark_stale on mem_d9c69aa92f29c4371fba4931702b2e99 / Receipt #7."
- Behind it: OpenCode's conversation request (8) and Pi's (10) hold the untouched host name alone; OpenCode's extraction request (9) and Pi's (11) hold the stale rule's key and the host name; the rejected rule's name and address is in none of the four.

Over both runs: the stale rule's key is in 4 of 4 extraction requests of later sessions and in 0 of 4 of their conversation requests; the rejected rule's text is in 0 of 8.
