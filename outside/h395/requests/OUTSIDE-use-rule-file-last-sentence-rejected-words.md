OUTSIDE use: the rule-file section's last sentence does not hold for the agent's memory tool (a rejected memory's words are stored again, 4 of 4)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h395 (use, usability; statement O5.1), build of the default branch at `9d78a21f2e`, host x86_64, 31 December 2026.

**The sentence walked.** README lines 375 to 376, the last sentence of "A rule file beside memory" (#2540, on the default branch since 01:00 UTC on 31 December): "A memory that you rejected is normally kept out when the agent reads the same line in a file again and reports it in the same words; a report in other words is stored as a new one."

**What I saw.** The way an agent reports a line of a file to memory, as a person reads the documents, is its memory tool: README line 40 names `eidnara_memory` as what the agent writes with "also when you ask it to remember something", and the tool's own description calls it "Durable project memories". On that road the first half of the sentence did not hold in any cell: the person rejects a memory, the agent writes the same words with `eidnara_memory`, and the write is applied as a new memory with no word that these words were rejected. The second half held: other words are stored as a new memory.

Cells G4 to G8 (`phase-g1.txt`), a note of the agent's, rejected in Pi and written again in OpenCode and in Pi:

```
typed (Pi, its dialog answered yes): /eidnara-memory-mark explicit_reject mem_4dfe766066db680202011d06eee2d701
## Eidnara Memory: Applied
explicit_reject: you do not want it. No list and no search shows it, and the same words of a rule that was approved for the block are normally kept out when you state them again.
Disposition active -> rejected, by explicit_reject on mem_4dfe766066db680202011d06eee2d701
[...] Receipt #18.

agent (OpenCode): eidnara_memory create {"content":"Indent with tabs, never with spaces.","category":"PROJECT_RULES"}
{"action":"create","outcome":"applied","commitSeq":19,"knownAsOf":19,"objectId":"mem_d8a128b93e1c1138256942bc99462b04","served":"search_only","note":"Stored for search. [...]"}

agent (Pi): eidnara_memory create {"content":"Indent with tabs, never with spaces.","category":"PROJECT_RULES"}
{"action":"create","outcome":"applied","commitSeq":20,"knownAsOf":20,"objectId":"mem_af8ea4e6679e5ad489ae6d11b5250c33","served":"search_only","note":"Stored for search. [...]"}

typed (Pi): /eidnara-memory-mark list tabs
2 of 7 memories of /data/tsw/tmp/h395.WZkjwy/p/harbor with "tabs".
- mem_af8ea4e6679e5ad489ae6d11b5250c33
  not in block (written with the memory tool; a search finds it): Indent with tabs, never with spaces.
- mem_d8a128b93e1c1138256942bc99462b04
  not in block (written with the memory tool; a search finds it): Indent with tabs, never with spaces.
```

Cells I1 to I5 (`phase-i1.txt`), a rule that a gateway's statement had stored as the user's (`source_kind` `user`), rejected in Pi (receipt #23), then the same words written by the agent in OpenCode under no name (`mem_e5818d96bb3e3b41861bf45eb6bee64e`, applied) and in Pi under the name "alice" with `forProject: true` (`mem_0254a7bfca7e62b18143ca438fc9cac2`, applied, "Kept for the project"); other words ("Before a commit, the tests are run.") were applied as well, as the sentence's second half says.

**The counts.** 4 writes of 4 with the rejected words were applied (2 in OpenCode, 2 in Pi; 3 under no name, 1 under a name), each a new memory; the list by words went from 0 rows with "tabs" behind the reject to 2, and the count that `eidnara-host workspace show` prints went from 7 to 9 and from 9 to 11. 1 write of 1 in other words was applied, which the sentence says. Runs: one of each cell; the plugins' own tool bodies and command code against the fixture daemon.

**What stands beside this.** Seat h383 filed the same behavior on 30 December at `33bded449b` against README line 106 (`OUTSIDE-use-reject-does-not-hold-the-words`, `OUTSIDE-use-rejected-words-in-opencode`, with a test in real OpenCode that failed 3 runs of 3). The section that #2540 added says it once more, in a place where a person arrives who has just changed the rule file, and the reject's own answer says it too ("the same words ... are normally kept out when you state them again"). So this is that finding at the tip, with a second sentence of the README that the run contradicts. The daemon's own tests of #2540 hold the sentence for words that capture reads out of a session (`crates/daemon/src/memory_auto_delivery_tests.rs`); no document tells a person that "reports" means that road alone.

**What I would change.** Either hold the rejected words on the tool's road as on capture's (a `create`, a `revise` or a `merge` whose text equals a memory that the user rejected is refused with a sentence that says so and that the user states the rule to have it), or word the sentence for what is built: "... reports it in the same words in a message that memory reads; what the agent writes with `eidnara_memory` is not held to this."

**For the statement.** O5.1, the person's correction: the reject took effect once and showed in both harnesses. It did not hold against the agent's next write of the same words in either harness, 4 of 4.
