OUTSIDE use: two statements typed in the same moment can both stand as the user's rule, opposite to each other, in every new session's block

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h277 (use, ergonomics), bet "two hands on one memory". Build: `origin/main` at `ad82686441a682788aedb43cf2cfabff772b0bde`, installed by the README's Install block; Pi 1.12.0, OpenCode 1.19.6, host x86_64; one project, one data root, a Pi window and an OpenCode window; the scripted model answers the capture request as its prompt asks.

**What I saw.** Where no live rule on a topic stands for a correction to name (there is none yet, or the one there is was marked stale), two windows that state the topic with different values within about 100 ms of each other both have their sentence stored as the user's own rule. Each capture read the store before the other committed, neither names the other, no commit conflicts, and from then on every new session of both harnesses is given both lines.

Cell `rule-new-other-words` (no memory yet; Pi types "For T we use amber.", OpenCode types "For T we use cedar."): 6 of 15 runs left both (OpenCode 15, 5 ms behind Pi and 5, 15, 40, 100 ms ahead of it); in the other 9 the later capture named the earlier rule under `replaces` and one rule stood. One run, word for word (`out/cells/rule-new-other-words.json`, topic `brj02`):

```
17:47:04.019 Pi types:       For brj02 we use amber.    -> Noted.
17:47:04.034 OpenCode types: For brj02 we use cedar.    -> Noted.
17:47:04.204 capture request of Pi:       existing about brj02: []   -> memory "For brj02 we use amber."
17:47:04.284 capture request of OpenCode: existing about brj02: []   -> memory "For brj02 we use cedar."

/eidnara-memory-mark list brj02
2 of 536 memories of /data/tsw/tmp/h277.Cm7obu/w/repo with "brj02". 145 of the 536 find no room in the block.
- mem_1a46a4a3f8d33354333a2cfc31072748
  block: User stated: For brj02 we use cedar.
- mem_b5c41edc459f117034e920ab9971cbfa
  block: User stated: For brj02 we use amber.

<project-memory> of a new Pi session and of a new OpenCode session, both:
mem_1a46a4a3f8d33354333a2cfc31072748: User stated: For brj02 we use cedar.
mem_b5c41edc459f117034e920ab9971cbfa: User stated: For brj02 we use amber.
```

Cell `stale-restate-correct` (a rule "For T we use amber." marked stale; Pi types the same words again, OpenCode types "For T we use cedar."): 6 of 15 runs left both (offsets 5, 15, 40 ms either way). Both captures were offered the stale rule as `{"id":"m17","content":"User stated: For bta02 we use amber.","can_replace":true,"user_statement":false}`; Pi's answered `"duplicate_of":"m17"` (the prompt's first exception: the user's own words are recorded beside an entry that is not the user's statement) and was stored as a new rule; OpenCode's answered `"replaces":"m17"` and replaced the stale one. Afterwards:

```
- mem_36ac2850098bbe9833a01e9bfeff6268
  block: User stated: For bta02 we use cedar.
- mem_c6973688e858994eda5f37f3db239bb4
  block: User stated: For bta02 we use amber.
```

and both lines in the block of the new Pi session and of the new OpenCode session; the host's Find answers both keys with no caution label.

**What each was told, and what marks the pair.** Both: `Noted.` Nothing later: no notice in either window, at the next turn or in a new session. Nothing on any surface says that the two lines speak of one thing: the list has `contested` for a statement that an observation contradicts ("another stored statement says otherwise. To settle it, mark this one stale and state again what is right."), and that word did not come here; `show` of each names its own session and message and "says no time"; the block gives the two lines as two rules. The person finds out when the agent follows the wrong one, or by reading the list for the topic's word.

**How wide the moment is.** With the scripted model the second capture read the store without the first's row when it was built up to about 100 ms behind it (the request at 17:47:04.284 above, 80 ms behind, was still offered nothing). The window is the time from a capture's read of the store to its commit, which holds the extraction call: seconds with a real model (the finding `OUTSIDE-use-held-back-correction-lands-over-newer` shows the same crossing at 700 ms apart with an extraction of 3 s).

**Where it stands.** `crates/daemon/src/memory_capture.rs`: a capture's plan is frozen with the `existing` rows it read; its commit is a conflict where a row it names (`replaces`, `also_replaces`, `contests`, or `beside`, the rows a statement "was taken to repeat": "Where one moved since the claim read it ... the commit is a conflict and the source is extracted and judged again", about lines 3124 to 3128) moved. A plan that names no row, or names a row that the other plan does not touch, has nothing that can move, so a user statement committed meanwhile on the same subject is never seen by it. With a live rule on the topic both plans name that rule, the second commit conflicts, and the other finding's hold-back follows; with none, both stand.

**What I would change.** A capture plan that stores a user's statement is judged again where another user statement of the same project (and principal) was committed between its read and its commit: the same `Replan` that a moved target gets today, so the later commit's extraction is offered the earlier row and can name it. That is one more extraction for each such crossing, and it puts the user's statements of one project in one order whatever harness they came through. Short of that: where two rows approved for the block were captured from different sessions within the same minute and one extraction later judges them the same fact, mark the pair `contested` as an observation's contradiction is marked, so the list and the block say that the two disagree.

**Limits.** One build, one host, a scripted model; 15 runs a cell. Two Pi windows were tried for the correction of a standing rule alone (`probe-late.ts r`, `H277_SECOND=pi`): of 16 pairs typed 0 to 50 ms apart, 7 came to the model in one capture request and 9 in two requests one behind the other, and one rule stood in all 16 (the later-typed in 15, and at 0 ms the second window's), so one harness's windows share one capture queue and did not cross there. The case of this finding, no standing rule, was not tried with two Pi windows. Not tried either: two principals, and a real model's judgement of whether two sentences state one fact.

Records: branch `eid-outside/eid-1/outside-h277-ergonomics`, `outside/h277/out/cells/rule-new-other-words.json`, `stale-restate-correct.json`, `out/probes/probe-late-r.json`; the same under `~/research/outside/h277/`.

Completed by `OUTSIDE-use-crossing-is-between-harnesses` (filed 18:31 UTC): two windows of one harness did not cross in 36 pairs (Pi beside Pi and OpenCode beside OpenCode, with and without a standing rule, also with a 3 s extraction), since one harness sends its captures one behind the other; the crossing is between two harnesses.
