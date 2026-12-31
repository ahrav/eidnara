OUTSIDE use: a rule that the agent was asked to remember comes with no word on a disagreement with the rule file, where the section says the agent is told

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h395 (use, usability; statement O5.1), build of the default branch at `9d78a21f2e`, host x86_64, 31 December 2026, real Pi 1.10.0 in RPC mode over the fixture daemon, with a scripted model.

**The sentence walked.** README lines 374 to 375, section "A rule file beside memory" (#2540): "Where a rule of yours and a file of the project disagree, the agent is told to name the disagreement to you before it acts on either."

**What I saw.** The agent is told so by one sentence, which closes the `<project-memory>` block: "Where a line above and a file of the project disagree, neither outranks the other: tell the user of the disagreement before you act on either." It speaks of the block's lines. A rule that the person had the agent remember is written with `eidnara_memory` (README line 40: "also when you ask it to remember something") and "has no line of its own in the block"; a later session's agent is given it by its own search alone. In that case the agent holds both sides, the file's line from the harness and the remembered rule from the search, and no request tells it to name the disagreement.

The project's `AGENTS.md` holds "Indent with four spaces." and memory holds "Indent with tabs, never with spaces.", once in each of two ways.

As a note of the agent's (the explicit road), the turn in which the agent searches. The search's result as the model was given it:

```
Found 1 result for "indent tabs spaces":

[1] [memory] score=1.00 id=mem_5612c9aeb15d70c895e00893a7625b67 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Indent with tabs, never with spaces.
```

The request that carries this result holds "Indent with four spaces." (Pi gives its model the rule file) and the remembered rule, and the word "disagree" stands nowhere in it, nor in the two other requests of that session (3 requests of 3 without it).

As a memory that can enter the block (the control; the fixture's `memory-seed`, visibility `automatic`), the first request of a new Pi:

```
<project-memory>
<PROJECT_RULES>
mem_aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa: Indent with tabs, never with spaces.
</PROJECT_RULES>
The lines above are a partial record of this project's sessions: they hold what was said or recorded there, and conventions kept in the repository's files stay in those files. Where a line above and a file of the project disagree, neither outranks the other: tell the user of the disagreement before you act on either.
</project-memory>
```

**The test.** `packages/e2e-tests/tests/note-against-the-rule-file-pi.test.ts` on the seat's branch holds both: the control passes and the note's case fails, 3 runs of 3 at the tip (`bun test tests/note-against-the-rule-file-pi.test.ts` in `packages/e2e-tests`, about 3 seconds a run; records `e2e-note-against-rule-file-pi-tip-run1.txt` to `-run3.txt`, and the first look in `explore-note-against-rule-file-pi.txt`).

**Where it stands in the code.** `crates/daemon/src/memory_render.rs`, `DISAGREEMENT_SENTENCE` (line 437), part of the block's note alone. The plugins' search (`packages/opencode-plugin/src/tools/eidnara-search/`) and the description of `eidnara_search` hold no such sentence; `grep -rn -i disagree packages/opencode-plugin/src packages/pi-plugin/src` finds it in no text that reaches a model.

**What I would change.** Close a search's result that holds a memory with the same sentence in the search's words ("Where a memory above and a file of the project disagree, neither outranks the other: tell the user of the disagreement before you act on either."), or put it into the description of `eidnara_search`, which every session has whether its block has lines or not. Short of that, the README's sentence can say what is built: "Where a rule of yours in the block and a file of the project disagree, ...; a rule that the agent wrote with `eidnara_memory` comes without that sentence."

**For the statement.** O5.1: the explicit write worked and reached the later session by its search, once. What the section adds for "a rule of yours" does not reach a rule written by that road.
