OUTSIDE use: a second person's typed mark on a note of the project's is applied with no question, though the README and the list say "you confirm it first"

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h405 (use, usability; statement O2.5). Build: the default branch's tip `97144c3e11`, the direct host fixture in debug, Pi 1.10.0 and OpenCode 1.19.6 with a scripted model, host x86_64.

**What I did.** mirel (`"principal": "mirel"`) has the agent write one note for the project: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02.","forProject":true}`. tovik (`"principal": "tovik"`), in a session of his own on the same project and data root, types one line with no `--yes`: `/eidnara-memory-mark mark_stale <the note's id>`.

**What I saw, word for word.** Pi (the answer is an entry appended to the session; the RPC shows no `confirm` request at all):

    ## Eidnara Memory: Applied

    mark_stale: it no longer holds. It leaves the block and the ranked search, and stays listed. [...]
    Disposition active -> stale, by mark_stale on mem_10fb9f6d928106fc74a863de8810a0d9
    To have it back, state the rule again. A rule stored again has a new id.
    Receipt #2.
    This memory is kept for the project and not under the name "tovik": a mark on it holds for every session of this project, whatever name it has.

The entry's details hold `"outcome":{"kind":"applied", ... "visibilityChanged":false, ...}`. OpenCode answers the same text under `Eidnara Memory: Applied`, with `Receipt #295` in my run. mirel's next list, in a new session: `stale, not in block, the project's: The nightly build writes every log below the directory hx02.` The gateway's tool mode then reads the note with `"label":"outdated"` for every principal.

Count: 1 typed line, 0 questions, 1 note of the project's changed for all three readers (mirel, tovik, the session that names nobody), in 2 of 2 harnesses. No command takes a stale mark back; the answer's way back is "state the rule again", which for an agent's note makes another memory.

**The mark that does ask.** On the same kind of note, `/eidnara-memory-mark explicit_reject <id>` with no `--yes` asks first in both harnesses (OpenCode: `Eidnara Memory: Confirmation Needed ... Nothing was written.`; Pi: a `confirm` request, `Apply explicit_reject to mem_…`), and its question ends with the sentence on every session of the project. So of the 2 marks that I typed on a note of the project's, 1 asked. The difference is the one named under "Where it stands": a reject changes what a search serves (`- explicit_search: labeled -> hidden`), a stale mark on a note changes no surface's verdict and changes the note all the same (the list's `stale`, the tool mode's `"label":"outdated"`, its place behind the others in a search). Records: `outside-h405/walk-pi-tip.md` and `outside-h405/walk-opencode-tip.md`, section G.

**The sentences that the run contradicts.**

1. README, Configuration (lines 1812 to 1814 at `97144c3e11`): "in a session that names a person, the list says of each memory `yours` or `the project's`, and a mark on one of the project's says before you confirm that it holds for all of them." Here the line that says so stands under `Applied`.
2. The list's own footer, printed to tovik just before: "Take one out of the block. You confirm it first, and it stays listed here:\n/eidnara-memory-mark mark_stale ID".

The README's earlier sentence ("For a rule that can enter the block the first answer only names the change, and nothing is written until you confirm it", lines 79 to 80) agrees with the run: a note cannot enter the block. So the product is consistent with one sentence and the two above overstate it.

**Where it stands.** `packages/opencode-plugin/src/shared/memory-mark-command.ts` asks only where the preview reports a visibility change (`if (preview.visibility_changes && !args.confirmed)`, near line 494); a note that the memory tool wrote is `labeled` before and after, so nothing is asked, and `reachLines` then adds the sentence on every session to the applied answer. Both harnesses call it (`hooks/context/command-handler.ts`, `packages/pi-plugin/src/commands/eidnara-memory-mark.ts`).

**What I would change.** One of two, the lead's to choose. Either ask first whenever `projectMemoryReach` answers, that is whenever a session that names a person marks a memory of the project's, whatever the visibility does; that is one more condition beside `preview.visibility_changes` and keeps the README's sentence true. Or say in the README and in the list's footer that a memory which is not in the block is marked at once. The first serves the statement: a mark that changes what every other person's agent finds is then never one unconfirmed line.

**A prototype of the first, added 05:41 UTC.** Commit `e1fced5b1c` on the branch `eid-outside/eid-1/outside-h405-usability`: one production file, `packages/opencode-plugin/src/shared/memory-mark-command.ts` (11 lines added, 4 removed), which both harnesses call, and one test for each harness. The command asks where the preview reports a visibility change or where the mark reaches other people's sessions; a session under no name and a mark on a memory of one's own are as they were. Behind it the same typed line answers, in OpenCode:

    Eidnara Memory: Confirmation Needed

    Nothing was written. To apply it, run:
    /eidnara-memory-mark mark_stale mem_8eb91c85671c7bd4a4379c406bc28da0 --yes
    [...]
    mark_stale on mem_8eb91c85671c7bd4a4379c406bc28da0 changes how it is marked (active -> stale), and no surface that serves it.
    This memory is kept for the project and not under the name "tovik": a mark on it holds for every session of this project, whatever name it has.

and in Pi a `confirm` request with the title `Apply mark_stale to mem_…` and the same two last sentences; with nobody answering it, mirel's next list shows the note without `stale`. mirel's stale mark on a note of her own still answers `Eidnara Memory: Applied` at once. Checks at that commit, on this host: the two new tests fail on the default branch's code and pass with the change; `bun run typecheck`, `bun run lint` and `bun run test` of `packages/opencode-plugin` (7,624 tests, 0 fail) and `packages/pi-plugin` (1,779 tests, 0 fail); the end-to-end files `named-session-pi`, `command-run-opencode`, `two-people-pi` and `two-people-opencode` (43 pass, 0 fail, 3 skipped that ask for an environment variable). Records: `outside-h405/mark-pi-proto.md` and `outside-h405/walk-opencode-proto2.md` (section G). What it leaves: the word "you confirm it first" in the list's footer is still not so for a session under no name that marks a note, which reaches nobody under another name; and the wording of the new question's first sentence is mine, for the lead to change.

**The runs.** `cd packages/e2e-tests && H405_OUT=<file> bun scripts/outside-h405-mark.ts` (Pi, every RPC event behind the line; record `outside-h405/mark-pi-run1.md`) and `bun scripts/outside-h405-walk.ts opencode` (section G; record `outside-h405/walk-opencode-run2.md`), on the branch `eid-outside/eid-1/outside-h405-usability`.
