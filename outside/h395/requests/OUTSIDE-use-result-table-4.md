OUTSIDE use: result table, part 4 of 4 (the tests in the real harnesses, the prototype, the sentences, the limits)

## What I need

Nothing. This is the result table of an outside seat, for the lead.

## What I have

Seat h395, as in part 1. Branch `eid-outside/eid-1/outside-h395-usability`, cut from the default branch at `9d78a21f2e`; no pull request belongs to it.

**The tests** (`packages/e2e-tests/tests/`, `bun test tests/<file>` with `/opt/node/line-24/bin` first on the PATH and Bun 1.3.14; each starts a fixture daemon and the real harness; 3 runs each on this host, 2 to 17 seconds a file):

| File | Harness | Tests | Tip `9d78a21f2e` | Prototype `331114ecbb` |
| --- | --- | --- | --- | --- |
| `rule-file-list-by-words-pi.test.ts` | Pi 1.10.0, RPC mode | 4 (a way to all twelve; the next three behind three marks; a number alone; the count of a word) | 4 fail, 3 runs of 3 | 4 pass, 3 of 3 |
| `rule-file-section-opencode.test.ts` | OpenCode 1.19.6, `opencode run --command`, the agent's calls by the session's agent | 4 (a way to all; a number alone; get of a stale note; the mark behind a revise) | 4 fail, 3 of 3 | the 2 of the list pass, the 2 of the mark fail, 3 of 3 |
| `stale-mark-and-the-agents-revise-pi.test.ts` | Pi, the agent's calls by the plugin's tool body | 2 (get of a stale note; the mark behind a revise) | 2 fail, 3 of 3 | not touched by it |
| `note-against-the-rule-file-pi.test.ts` | Pi, a scripted model | 2 (the control: a line of the block; a note found by search) | the control passes, the note's case fails, 3 of 3 | not touched by it |

The files are in no entry of `mode-manifest.json`: they are a seat's evidence, and the branch is no pull request's.

**The prototype and the tried remedy.** Commit `331114ecbb`: the list by words has pages, a lone number past the last page is looked for as a word, a short word of an id's own characters finds no id by chance; 50 lines added and 11 taken out in one source file (`OUTSIDE-use-list-by-words-prototype`). A remedy for the stale mark in the plugin, 34 lines, made the four tests of the mark pass in 1 run of 1 and 10 unit tests of the repository fail, so it stands as a patch file and no commit (`OUTSIDE-use-stale-mark-tests-and-a-tried-remedy`).

**In OpenCode's own command line.** `opencode run --command eidnara-memory-mark -- list 2`, `-- list 8080` and `-- list port 8080` each end with "Error: Unexpected error / t.includes is not a function", exit 1, 3 of 3; the same words without `--` answer; `-- list` and `-- list tests` answer; the words in one quoted argument are answered "Invalid Arguments: Unknown event ""list"" (`OUTSIDE-use-opencode-run-number-behind-dashes`, record `explore-opencode-run-number.txt`).

**Each sentence of the documents that a run contradicts.**

| Sentence | Where | The run |
| --- | --- | --- |
| "`/eidnara-memory-mark list WORDS` finds memories that hold those words" | README 371 to 373 | finds three of them (L1, L5; the Pi and OpenCode tests); finds none for a number alone (E5, L9, L10); counts and lists memories that hold the word in the id alone (L12, L14); finds none where the pasted line has its dash or quotes (L15, L16, E4, F0) |
| "A memory that you rejected is normally kept out when the agent reads the same line in a file again and reports it in the same words" | README 375 to 376 | the agent's `eidnara_memory` stores the rejected words again, 4 of 4 (G6, G7, I2, I3) |
| "Where a rule of yours and a file of the project disagree, the agent is told to name the disagreement to you before it acts on either." | README 374 to 375 | not told where the rule is a note that the agent was asked to remember: 0 requests of 3 (the Pi test) |
| "put `--` after the command name and before its arguments if they include a flag ..." | README 81 to 83, with the form that a mark's answer prints | a number behind that `--` ends OpenCode 1.19.6 with an error of its own, 3 of 3 |
| the list's footer: "Take one out of the block. You confirm it first, and it stays listed here" | the list's answer | a `mark_stale` on a note asks nothing (F2, L2 to L4, M4); seat h383 filed this for a named person's mark, and it is unchanged at the tip |

**The sentences that held in every cell tried.** README 1792 to 1793 and 1834 to 1836 with the tool's description and the refusal's sentence (the word `forProject`; 27 cells of part 1); README 72 for a page and for words; README 84 ("A stale rule leaves the block and stays listed"); README 366 to 367 ("a second clone at another path has none of it"); the second half of README 376 ("a report in other words is stored as a new one"); README 1400 (a list by an earlier id answers for the newest version, H1, H2).

**Each case in which the statement O5.1 was not met.** (a) A person's `mark_stale` on a note of the agent's does not stand behind the agent's next `revise`, in either harness and across them, 2 of 2, and neither is told. (b) A person's `explicit_reject` does not stand against the agent's next `create` of the same words, 4 of 4 (seat h383's fourth finding, at the tip, with a second sentence of the README against it). In every other cell the statement was met: 7 corrections of 7 with `forProject` took effect, each once, 5 of them in the other harness than the one that wrote the memory; 6 marks of 6 took effect once and showed in the other harness; 6 second sends of 6 (4 of the tool under the first call's id, 2 of a mark) wrote nothing more; 5 changes of 5 that a named session sent without the word, 2 mixed merges and 2 rewrites of the user's own rule were refused with nothing written.

**The limits.** The agent's calls in the cells of parts 1 to 3 are made by a driver in the model's place: the plugins' own tool bodies and command code over the plugins' transport, one process a cell, against the fixture daemon; what a real model would send is not judged. One run a cell. The tests add the real Pi 1.10.0 and the real OpenCode 1.19.6 for the findings that have one, with a scripted model. This host has no ranked search (the fixture answers a search by the plugins' own scan), so "leaves the ranked search" of a stale mark is not shown, and no typed sentence is read by capture, so README lines 362 to 368, 373 to 374 and 1808 to 1812 were not walked. Counts are of this host's stores of 6 to 40 memories; the share of ids that hold a two-character word (about 1 in 9) is arithmetic and was met in the one store of 40.

**Decisions.** I took the two passages that came to the default branch behind every earlier O5.1 seat (#2558 at 00:34 UTC and #2540 at 01:00 UTC on 31 December). I drove the plugins' tool bodies and commands from a rig after the rigs of seats h354 and h383, and then held each finding that a run could reach with a test in the real harnesses. I wrote one prototype, because three findings sit in one function; I set the second aside when it broke tests that guard the tool's calls. I filed the `--` finding though the fault is OpenCode's, because the README and a mark's answer write that form.
