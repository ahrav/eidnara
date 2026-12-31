OUTSIDE use: the rejected words written again, seen in real OpenCode 1.19.6 as well (a failing test, 3 runs of 3)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h383 (use, usability; statement O5.1). This adds to `OUTSIDE-use-reject-does-not-hold-the-words`, whose limit named the driver in the model's place. Branch `eid-outside/eid-1/outside-h383-usability`; the default branch at `33bded449b` with the seat's two prototypes, which touch neither the tool's `create` nor a reject; host x86_64, 31 December 2026, 00:02 to 00:04 UTC.

**The run.** `packages/e2e-tests/tests/rejected-words-written-again-opencode.test.ts`, after the repository's `command-run-opencode.test.ts`: a real OpenCode 1.19.6 with the built plugin over the fixture daemon, no name set. In a real session the scripted model calls `eidnara_memory` with `{"action":"create","content":"The kowari cache is flushed every night at two.","category":"CONFIG_VALUES"}`; `opencode run --command eidnara-memory-mark -- explicit_reject <id> --yes` rejects it; the list then says `has no memory to list`; in a second session the scripted model makes the same call; the list is read again.

What held (9 of the test's expectations): the first write is `applied`; the reject answers `Error: Eidnara Memory: Applied` with `explicit_reject: you do not want it.`; the list behind it holds no memory.

What did not, 3 runs of 3, against README line 106 ("the same words are normally kept out when the agent reports them again") as a person reads it:

```
-   "list": StringContaining "has no memory to list",
-   "second": StringNotContaining ""outcome":"applied"",
+   "list":
+ "Error: Eidnara Memory
+
+ 1 memory of /data/tsw/tmp/opencode-e2e-myasudl08jgt/work, page 1 of 1.
+
+ - mem_70f2622b51b37c61845ff32646a1bd0a
+   not in block (written with the memory tool; a search finds it): The kowari cache is flushed every night at two.
+ ...
+   "second": "§2§ {"action":"create","outcome":"applied","commitSeq":5,"knownAsOf":5,"objectId":"mem_70f2622b51b37c61845ff32646a1bd0a","served":"search_only","note":"Stored for search. ..."}",
(fail) the words of a rejected note of the memory tool's, in OpenCode > are kept out when the agent writes them again [8221.59ms]
```

Records: `outside/h383/records/e2e-rejected-words-opencode-run1.txt` to `-run3.txt`.

**What the test is and is not.** It holds the README's sentence in the reading that a person has of it. If the sentence is meant of words that capture recorded from the agent's reply alone, the test's expectation is the wrong one and the README's sentence is what changes (remedy (a) of the finding); the run is the same either way: the person's reject of a note of the tool's does not keep the agent from storing the same words in the next session, and no answer tells the agent or the person.

**Limits.** `opencode run --command` for the person's commands; the fixture daemon; no capture ran.
