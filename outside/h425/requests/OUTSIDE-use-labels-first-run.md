OUTSIDE use: the labels' lines first and no `structuredContent`, run in five harnesses: the caution reaches the model in 10 of 10 cells, against 3 of 10

## What I need

Nothing. This is an outside seat's finding for the lead: the run of the change that two earlier requests of this seat propose, `OUTSIDE-use-structured-answer-alone-by-harness` and `OUTSIDE-use-long-record-read-by-harness`.

## What I have

Seat h425 (use, usability; O5.2). Host x86_64. Build: the default branch at `0826bd0a30d993465cb880482994c2e49a7394cc`, installed by the README's Install block. Five harnesses from the registry today behind a scripted model of the seat's own: Claude Code 2.1.358, Codex CLI 0.180.0, Gemini CLI 0.74.1, OpenCode 1.19.6 without the plugin, Qwen Code 0.35.1. Two seeded records with the label `inferred`, of about 16,000 and 60,000 bytes.

**The change, outside the product.** `rig/shim.ts label-first` stands between each harness and the README's launch. It changes two things in every result and nothing else: `structuredContent` is left out, and where the result has the three blocks (the answer, the next step, the labels' lines) the labels' block is moved to the front. A change of the same two things in `crates/portable-gateway/src/tools.rs`, `fn result`, would give each harness the same lines.

**What the model's request held for the Read** (one headless run a cell; "sentence" is the label's line "inferred: No verification or approval stands behind the record in the store now. Use it as a claim: show the caution with it, and check what it says before an act rests on it."; "word" is `"label":"inferred"` inside the answer):

| record | harness | the default branch's build | with the change |
|---|---|---|---|
| 16,000 bytes | Claude Code | 16,265 bytes; whole; word, no sentence | 16,499; whole; word and sentence |
| | Codex | 12,024; 1,668 of 2,282 words; word, no sentence | 12,049; 1,642 of 2,282 words; word and sentence |
| | Gemini | 16,685; whole; word and sentence | 16,685; whole; word and sentence |
| | OpenCode | 16,501; whole; word and sentence | 16,501; whole; word and sentence |
| | Qwen Code | 2,539; 278 of 2,282 words; no word, no sentence | 16,499; whole; word and sentence |
| 60,000 bytes | Claude Code | 2,262; 278 of 8,568 words; no word, no sentence | 2,264; 221 of 8,568 words; no word; sentence |
| | Codex | 12,024; 1,668 of 8,568 words; word, no sentence | 12,049; 1,642 of 8,568 words; word and sentence |
| | Gemini | 60,686; whole; word and sentence | 60,686; whole; word and sentence |
| | OpenCode | 349; 0 words; no word, no sentence | 525; 0 words; no word; sentence |
| | Qwen Code | 2,540; 278 of 8,568 words; no word, no sentence | 714; 0 words; no word; sentence |

The label's sentence stands in the model's request in 10 of 10 cells with the change, against 3 of 10 (Gemini twice, OpenCode at 16,000 bytes). The label's word or sentence, either, stands in 10 of 10 against 6 of 10. Qwen Code hands the record of 16,000 bytes on whole, since the answer no longer counts twice. What the change costs: in the three harnesses that keep the head of a long result, the caution takes the place of a part of the text's head (Claude Code 221 words of the record's start where 278 stood, Codex 1,642 where 1,668 stood; Qwen Code's preview of the 60,000 bytes holds the caution and none of the record, where it held 278 words and no caution), and the model is still told where the whole answer stands.

**Where it stands.** `crates/portable-gateway/src/tools.rs`, `fn result`: `let mut blocks = vec![…]`, the push of the labels' block behind it, and `result["structuredContent"] = answer;`. The change in the product is the branch's commit "Prototype: the labels' lines first and no structuredContent in the tool mode's results" (`fn result`, 4 lines added and 5 removed): the gateway of that build, run in the five harnesses, gave the same ten cells as the shim (`out/prototype-build-table.txt`, within one byte). It is no change to land as it is: of the 29 tests of the mode in `crates/daemon/tests/portable_gateway/tools.rs`, 18 expect `structuredContent` and the blocks' old order and fail on it (`out/prototype-labels-first-test.log`: 11 passed; 18 failed), and the README, D100 and the contract's document are untouched.

**What I would change.** As the two requests say: the labels' lines ahead of the answer, and no `structuredContent`. Both are needed. I ran the second alone as well (`rig/shim.ts strip`, `out/strip-only-table.txt`, four harnesses beside Gemini, which does not change): with `structuredContent` left out and the blocks in today's order the sentence stands in 5 of 10 cells, at 16,000 bytes in all but Codex, which hands on nothing of the blocks behind a text that it has cut, and at 60,000 bytes in Gemini alone. The order alone I did not run: Claude Code and Codex hand on `structuredContent` alone wherever it is present, in every answer of theirs that I saw but Claude Code's refusal, so a block's place could not reach their models.

**Limits.** One run a cell, a scripted model, headless, two sizes. The change was run between the harness and the server and then once in the server (the prototype commit). Records: branch `eid-outside/eid-1/outside-h425-usability` (a cell's screen under `outside/h425/out/`, what its request log shows under `outside/h425/digest/` by the same name), `label-first-table.txt`, `labelfirst-*`, `strip-only-table.txt`, `striponly-*`, `size-table.txt`, `long-table.txt`; rig `outside/h425/rig/shim.ts`, `ask.sh`, `read-check.ts`.
