OUTSIDE use: the reads that do not say whose, seen in real OpenCode 1.19.6 as well (a failing test; it passes at the second prototype)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h383 (use, usability; statement O5.1). This adds to `OUTSIDE-use-reads-do-not-say-whose` and to `OUTSIDE-use-reads-say-whose-prototype`, whose limit named the driver in the model's place. Branch `eid-outside/eid-1/outside-h383-usability`; host x86_64, 31 December 2026, 00:06 to 00:09 UTC.

**The run.** `packages/e2e-tests/tests/reads-say-whose-opencode.test.ts`: a real OpenCode 1.19.6 with the built plugin over the fixture daemon, the user file with `"principal": "alice"`. Four real sessions, one tool call of the scripted model each: `eidnara_memory` `create` of "Alice wants the bandicoot report on Fridays." (her own), `create` with `forProject: true` of "The bandicoot report goes to the whole team on Fridays.", `eidnara_search` for "bandicoot report", and `eidnara_memory` `get` of both ids.

What held in both builds (5 of the test's expectations): the answers to the two writes say `Kept for alice alone` and `Kept for the project and stored for search`, and the search's line for the project's note says `(kept for search;`.

What did not at the tip's reads (the default branch at `33bded449b` with the first prototype alone, which touches no read), 3 runs of 3:

```
error: expect(received).not.toContain(expected)

Expected to not contain: "(kept for search;"
Received: "[2] [memory] score=1.00 id=mem_865e8bbcce4886195a5b2fbfafe07787 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)"
(fail) whom a memory is kept for, as the agent's reads say it in OpenCode > a search's line and a get tell a note of the person's own from one of the project's [3482.06ms]
```

That line is the search's line for Alice's own note. At the second prototype (`b53a541435`) the same test passes 3 runs of 3: the line reads `(kept for this user alone, not for the project; ...)`, and the two memories of the `get` differ, apart from id and text, in `keptFor`.

| Test | Harness | Tip's reads | Second prototype |
| --- | --- | --- | --- |
| `reads-say-whose-opencode.test.ts` | OpenCode 1.19.6, four real sessions, the scripted model's calls | fails 3 of 3 | passes 3 of 3 |

Records: `outside/h383/records/e2e-reads-say-whose-opencode-tip-run1.txt` to `-run3.txt` and `-prototype-run1.txt` to `-run3.txt`.

**Limits.** The model is scripted: the test shows what a model is given, and not what one does with it. The fixture daemon; no ranked search.
