OUTSIDE use: of 33 planted faults of a client, the README's run shows the 19 misreadings and none of the 14 broken client rules, the varied run shows 32, and a client that never answers its own `unavailable` passes every run

## What I need

Nothing. This is an outside seat's finding for the lead. It puts counts behind `OUTSIDE-use-program-road-holds-no-client` and adds one thing that neither run shows.

## What I have

Seat h414 (use, usability; O4.4), host x86_64, default branch at `48b3349841`, branch `eid-outside/eid-1/outside-h414-usability`.

**What I did.** I planted 33 faults in the client that I wrote from the documents (`outside/h414/second/filter.ts`), one at a time, each a change of one to four lines (`second/faults.list`; each fault's diff stands beside its reports), and ran each faulty client through `ThroughProgram` on the scripted provider, on both case directories, as the README's block runs it (plain) and with every variation of the answer lines (`.varied(Variation::ALL)`): 132 runs, `outside/h414/second/faults.sh <records dir>`, records in `outside/h414/records/faults-run-1` (`faults.tsv`). A fault is shown where the run does not pass.

- 19 faults of class a misread a member or a word that the contract defines: the client drops `provenance` from a Find's result, drops `author` and `applies_to`, drops `unsupported`, `retention` or `candidates` from Bind's answer, reads `changed`, `missing` or `denied` of a `write` as `unavailable`, `work`, `idle`, `expired` or `denied` of a `capture`, `denied` of a `reach` or an `end`, drops a label, reads `stale` as `current`, reads the scope `principal` as `workspace`.
- 14 faults of class b break a client rule on what to discard, to pass over or to hold an answer to.

**What I saw.**

| | plain, release (51) | plain, version 2 (83) | varied, release | varied, version 2 |
| --- | --- | --- | --- | --- |
| class a, 19 faults: shown | 5 | 19 | 5 | 19 |
| class b, 14 faults: shown | 0 | 0 | 13 | 13 |

Class a: each of the 19 fails between 1 and 78 of version 2's 83 cases in the plain run, so version 2's directory holds a client's reading of every member and word of version 2 that I misread. The eleven shared-case files alone show 8 of the 19.

Class b, passed and failed of each run:

| fault | plain, release | plain, version 2 | varied, release | varied, version 2 |
| --- | --- | --- | --- | --- |
| b01 takes an answer under another request id | 51, 0 | 83, 0 | 0, 51 | 0, 83 |
| b02 takes a member that is held twice | 51, 0 | 83, 0 | 0, 51 | 1, 82 |
| b03 takes `1.0` as an integer | 51, 0 | 83, 0 | 0, 51 | 1, 82 |
| b04 holds no text to its bound | 51, 0 | 83, 0 | 0, 51 | 1, 82 |
| b05 takes the escape of a lone surrogate | 51, 0 | 83, 0 | 0, 51 | 1, 82 |
| b06 holds no Find's answer to its request | 51, 0 | 83, 0 | 1, 50 | 4, 79 |
| b07 holds no Read's answer to its request | 51, 0 | 83, 0 | 18, 33 | 19, 64 |
| b08 hands an unknown word on as it was sent | 51, 0 | 83, 0 | 41, 10 | 72, 11 |
| b09 keeps an entry that is no capability | 51, 0 | 83, 0 | not ended in 300 s | not ended in 300 s |
| b10 keeps an operation word it does not know | 51, 0 | 83, 0 | 1, 50 | 0, 83 |
| b11 hands on every member that it read | 51, 0 | 83, 0 | 0, 51 | 0, 83 |
| b12 waits past the deadline and the grace, and never answers its own `unavailable` | 51, 0 | 83, 0 | **51, 0** | **83, 0** |
| b13 ends at a line that it cannot read | 51, 0 | 83, 0 | 0, 51 | 0, 83 |
| b14 takes a refusal under no request id as its pending request's | 51, 0 | 83, 0 | 0, 51 | 0, 83 |

(b09: the faulty client throws on the entry `{"source":"varied"}` and gives its Bind no answer, so each case waits the client's 120 s; I ended each run at 300 s and count it as shown.)

So the run of the README's block shows 19 of the 33, every one of them a fault that also changes what a relay would hand on; it shows none of the 14 client rules. The varied run shows 32. The words of a varied failure name the place and the rule, for example "the program failed: the client's program delivered an answer that the contract has it discard, for its handle, held twice".

**The one that passes everything: b12.** The client rule: "At a Find's or a Read's deadline plus a grace of 250 ms, both counted from when the client hands the line to be written, whether or not the write has ended, it answers a request that holds no answer `unavailable` itself, and it drops an answer that arrives later." A client with no such clock passes all four runs on the scripted provider and, on the release build with the production payload, both directories plain and varied (42, 0, 9 and 41, 0, 42, four runs; `records/faults-run-1/b12-waits-past-the-deadline.*.package.*`). No case of either directory gives a Find, a Read, a `write` or a `capture` an answer that comes late or not at all while the gateway's output stays open, and no variation holds an answer back. A host whose client hangs on a slow gateway gets the green joint result of one that does not.

**For the statement O4.4.** For it: the fixtures, the shared-case files among them, do hold a host's client to its reading of version 2 (19 of 19 misreadings shown). Against the result's weight: the run that the README gives holds a client to none of the rules by which it stays whole against a later build or a wrong line, and neither run holds it to the deadline.

**What I would change.** (1) The README's block runs the varied form (the prototype `bae6204875` has the words). (2) One more variation of the far ends, or one case with a short deadline: the answer to a Find and to a Read is held back past the deadline and the grace, the step expects the client's own `unavailable`, and the answer that then comes must not be handed on. It costs each such step its deadline and 250 ms, so one or two steps with `deadline_ms` of a few milliseconds would do.

**Limits.** One run of each cell, on one host. The faults are mine and of one client; another client breaks its rules elsewhere. Class b was run on the scripted provider alone, but for b12. A fault counts as shown where one case fails; I did not weigh whether the failure's words lead to the fault, but for the two that I quote here and in the earlier request.

**Added at 08:15 UTC.** (1) A second run of all 33 faults agrees with the first in every cell (`records/faults-run-2/faults.tsv` against `faults-run-1`). (2) Two more faults of class b, two runs each, pass every run as b12 does, 51, 0 and 83, 0, plain and varied: **b15**, the client takes a bound answer at a version that its Bind did not offer (the client rule "It takes a bound answer only where `version` is one of the versions its Bind offered"), and **b16**, the client takes for a `capture` an outcome word of another form (the client rule "An outcome of a `capture` fits where its word is one that the section on Capture gives for the form the request holds"). (3) A fourth rule was never in my client at all, and nothing asked for it: the rule that holds a `write`'s answer to its request ("A `written` answer fits where it names a key and a revision within their bounds and, for a `correct`, the request's key and another revision …"). `filter.ts` reads a `write`'s outcome and its pair and holds neither to the request, and it passes 83 of 83 with every variation. The page says why: the variations that send a line which does not fit "write no line for a `reach`, an `end`, a `write` or a `capture`". So the count stands at 35 planted faults: the README's run shows 19, the varied run 32, and three pass every run; and of the client rules of version 2's own operations (`write` and `capture`: fit, deadline) no run holds a client to any.
