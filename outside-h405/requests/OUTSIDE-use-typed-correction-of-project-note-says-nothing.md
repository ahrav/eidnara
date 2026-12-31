OUTSIDE use: a named person's typed correction of a note of the project's stays that person's alone, and the session says nothing of it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h405 (use, usability; statement O2.5). Build: the default branch's tip `97144c3e11`, the direct host fixture in debug, Pi 1.10.0 with a scripted model, host x86_64. The extractor is scripted: for the correcting message it quotes the whole sentence and names the old memory under `replaces`.

**The sentence under test.** README, Configuration: "a correction of another person's rule, of what you said before you set the name, or of a note that the agent wrote for the project, is kept for you alone and leaves the old memory as it is". The run agrees with it. What the run adds is what the person is told at that moment, which is nothing, beside two neighbouring cases in which the same sentence is answered.

**What I did and saw, word for word.** mirel's agent wrote for the project `The nightly build writes every log below the directory hz02.` and `The staging host of the project is named hz03.`, and for her alone `Open every report for me in the viewer hz01.` Then three people type one correction each:

| who types | the sentence | what the reading model is shown of the old memory | what the session shows behind the turn | the old note afterwards |
|---|---|---|---|---|
| tovik (`"principal": "tovik"`) | `The nightly build writes every log below the directory hz20 now, and no longer below hz02.` | `"can_replace":false,"user_statement":false` | `(nothing)` | stands for all three readers; tovik's list holds both: `block, yours: User stated: The nightly build writes every log below the directory hz20 now, and no longe…` and `not in block (...), the project's: The nightly build writes every log below the directory hz02.` |
| mirel, of her own note | `Open every report for me in the viewer hz21 now, and no longer in hz01.` | `"can_replace":true,"user_statement":false` | `Memory replaced this rule with what you said:\nmem_e6526451c642488a9b820e7ba2bc8957` | gone from her list; the sentence stands as `block, yours` |
| a session that names nobody | `The staging host of the project is named hz22 now, and no longer hz03.` | `"can_replace":true,"user_statement":false` | `Memory replaced this rule with what you said:\nmem_e948cc43efa1a6adb4cdb65082fe92f7` | gone for everyone; mirel and tovik list `block, the project's: User stated: The staging host of the project is named hz22 now, and no longer hz03.` |

Counts: 3 corrections typed, 2 answered with the replaced rule's id, 1 answered with nothing; behind the silent one the old fact still reaches 3 of 3 readers by a search and the list, and the new one reaches 1.

**Where the path misleads.** tovik said "and no longer below hz02" and saw the same quiet turn as any turn in which nothing was wrong. His own sessions now carry the new sentence in the block and the old one in a search, with no mark that one contests the other; mirel's agent and every session with no name keep finding hz02 alone. The README's cure for it (`mark_stale` on the project's note, or the agent's revise with `forProject: true`, which the walk shows applied) is a step he has no cause to take. The reverse of the statement's sentence holds here: a correction of a team's fact became a personal preference with no word.

**Why nothing can be said today.** The prompt marks every memory of the project's `"can_replace":false` on a route that names a person, so a model that follows the prompt names no `replaces`, and the daemon then holds a new statement and no correction. In my run the scripted extractor named `replaces` all the same, and the daemon dropped it without a notice. The stored memories are shown to the reading model as `{"id","category","content","can_replace","user_statement"}`: no member says whose a memory is.

**What I would change.** The smallest that tells the person: let the prompt allow the model to name the project's memory that a named person's sentence corrects, under a member of its own beside `replaces` (the note stays as it is), and have the session say behind the turn, in the form it already has: "Your correction is kept for you alone. The project's memory mem_… still says the old value to every other session: mark it stale, or have the agent revise it for the project." That is a prompt member, a notice and no change to what is stored. A row for the lead; I prototyped nothing here.

**The run.** `cd packages/e2e-tests && H405_OUT=<file> bun scripts/outside-h405-correction.ts`; record `outside-h405/correction-pi-run1.md` on the branch `eid-outside/eid-1/outside-h405-usability`.

**Limits.** One run in Pi; one more in OpenCode (`bun scripts/outside-h405-correction-opencode.ts`, record `outside-h405/correction-opencode-run1.md`), where what is stored and what each reader lists is the same in all three rows, and where no notice could be observed for any row, the two that Pi answers among them: a server that the harness starts has no terminal, and the plugin then logs a correction's notice and shows none. A scripted extractor that does what the prompt forbids for the first row. I did not run an extractor that keeps to `can_replace`; the prompt leaves it no member by which to name the project's memory, so the daemon would have still less to tell.
