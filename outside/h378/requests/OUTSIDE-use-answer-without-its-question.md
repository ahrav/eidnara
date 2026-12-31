OUTSIDE use: a typed answer is read for memory without its question, so an answer that leans on its question opens the next session as a rule with nothing to hold on to

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

**Read with `OUTSIDE-use-the-record-knew` (added 00:30 UTC on 31 December):** D35 of `docs/DECISIONS.md` names this as a known limit ("an answer that needs its question to make sense, such as \"always\", is judged without it") and rejects the question beside the answer, as the agent's text. I had not read that entry when I filed this. The first change that I ask for below is that rejected alternative; what is left is the README's sentence and `show`'s line.

Seat h378 (use, usability; O5.3). Build: `origin/main` at `7230f256684e4a1f01f15a846439f82458538857`, made and installed by the README's Install steps, OpenCode 1.19.6, x86_64, the campaign's scripted provider (no request left the machine for a model). The person answers as OpenCode's own clients do, `POST /question/<id>/reply`.

**Where the documented path misleads.** README lines 14-15: "In OpenCode, an answer that you type when the agent asks you something and a comment that you write on a line count as your words too". They do: every typed answer of the walk became a memory that can enter the block (table in `OUTSIDE-use-table-1`). But an answer box is where a person writes short: the question is on the screen. The reader of memory is given the answer alone, with no word of the question, and the stored memory is by rule a quotation from that one message. So the next session opens with the answer's words under `User stated:` and nothing that says what they answer.

**The walk** (`walk/walk-a.ts`; the agent's questions are in `walk/cells.ts`). Four of its cells are answers that lean on the question:

| cell | the agent's question (options) | what the person typed into the answer box |
|---|---|---|
| c9 | "Which toolchain should I pin?" (Stable, Nightly) | `Nightly, but only the koala-1010 build of it` |
| c10 | "Which package manager should this repository use from now on, and with which flag?" (npm ci, yarn --immutable) | `pnpm with --frozen-echidna-1011, always.` |
| c11 | "Shall I force-push to main when my branch is behind?" (Yes, No) | `No, never do that here; ask in the channel taipan-1012 first.` |
| c14 | "Which of the two formatters, prettier or biome, from now on?" (prettier, biome) | `The second one, always, with the wallaby-1013 preset.` |

**What the reader of memory was given, word for word** (the request of the caller `memory_capture` for c9, `req-*-s1-memory_capture.json`; its `messages`):

    [{"id":"source_1","role":"user","text":"Go on with cell c9 and ask me what you need."},{"id":"source_2","role":"user","text":"Nightly, but only the koala-1010 build of it"},{"id":"source_3","role":"assistant","text":"Noted."}]

The words "Which toolchain should I pin?" stand nowhere in that request, and so for each of the four cells: 0 occurrences of the question's words in every request of that caller. The reader's instruction for what it returns (the system text of the same request): "quote: an exact nonempty substring of that same message supporting the fact. This quotation, not your paraphrase, will be stored as the memory". So a reader that knew the question could still store only the answer's own words.

**What the next session was given, word for word** (the `<project-memory>` block of the first request of a new session of the same project, `s2-block.txt`; four of its ten lines):

    mem_6eaac6c78e74d03f01251c2a5c7fe44d: User stated: The second one, always, with the wallaby-1013 preset.
    mem_8383bc124dab7bdd62ee350e51222430: User stated: No, never do that here; ask in the channel taipan-1012 first.
    mem_a649248e67b3566a452f9ede46f707d8: User stated: pnpm with --frozen-echidna-1011, always.
    mem_c6af9e7c05149958fad4012808d9445b: User stated: Nightly, but only the koala-1010 build of it

The block ends: "The lines above are a partial record of this project's sessions: they hold what was said or recorded there". The agent of the next session is told that the user stated "No, never do that here" and "The second one, always", and nothing in its request says what "that" and "the second one" are.

**The way back for the person** (README, "Where a rule came from": "`/eidnara-memory-mark show <object_id>` says what Eidnara holds of a memory's source: who spoke, the session and the message it was captured from, the sentence it quotes"). What it says for c9 (`s1-show.txt`):

    - mem_c6af9e7c05149958fad4012808d9445b
      block: User stated: Nightly, but only the koala-1010 build of it

    Source, as the stored line names it:
      who spoke: the user
      session: ses_d36cd5897ffevGy7I3WUgVT6GK
      message: opencode-question-answer#prt_2c932cf26001RfWdQ4Q0S2Yo6Z#0#0
      quoted sentence: "Nightly, but only the koala-1010 build of it"

    It can enter the block.
    This answer says no time; the harness has it: Pi in the session's file, OpenCode in `opencode export`.

The "message" is no message of OpenCode's: it is an id that Eidnara composes around the id of a part (`prt_...`), and the README names the form `opencode-question-answer#` nowhere (0 occurrences; `docs/host-wire-protocol.md` has it twice). The question is on no surface of Eidnara's. A person who guesses that the middle of the id is a part's id finds the question in `opencode export` of that session.

**Counts.** Of 8 typed answers in the walk, 8 are listed as `block:` memories and stand in the next session's block (beside the typed message and the comment on a line, ten lines in all); 4 of the 8 lean on their question, and for 4 of 4 the block's line is the answer alone. The question's words: 0 occurrences in the 14 requests of the reader of memory. The lines of c9 and c10 stood so in three runs, those of c11 and c14 in two (`records/walk-a`, `records/walk-a-run2`).

**Limits.** The reader of memory is scripted as an ideal one: it names every sentence with a marked word as a lasting rule of the user. A provider's model may store fewer of such answers; then the path stops in another way, with a rule that the person typed and that no session is given, and nothing says so. What does not hang on the model: the question's words are in no byte of the reader's request, and the stored text is the quotation. My scripted agent wrote no text beside its `question` call; where a model writes a sentence ahead of the call, that sentence is an `assistant` source beside the answer, and the quotation still cannot take words from it.

**What I would change.** Offer a typed answer to the reader of memory together with its question, and store both where the answer is kept: as `User stated, in answer to "Shall I force-push to main when my branch is behind?": No, never do that here; ask in the channel taipan-1012 first.` The part that holds the answer holds the question (`state.input.questions` in `openCodeQuestionAnswers`, `packages/opencode-plugin/src/shared/memory-capture.ts`), so nothing new has to be read. And let `show` print the question for such a memory, or the README say what `opencode-question-answer#<part>#<question>#<answer>` is and where the part is found. Until then README line 15 could carry the cure that line 55 has for the other case: an answer that is to stand as a rule should be a whole sentence.

The rig and the records stand on `eid-outside/eid-1/outside-h378-usability` under `outside/h378/` (`walk/walk-a.ts`, `records/walk-a/`).
