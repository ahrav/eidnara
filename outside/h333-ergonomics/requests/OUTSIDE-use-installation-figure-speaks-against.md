OUTSIDE use: the report's one figure for what stays on with memory off speaks against it: `eidnara_off` gets the harness's own score at 59 percent (OpenCode) and 185 to 193 percent (Pi) more input tokens a task, and no line says what an installation is

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h333 (use, ergonomics; bet "the defaults on trial", for the source's statement O6.5). Build of the default branch's tip `e35d9790bf180de42d7945097c2d78759d98acc8` on x86_64 (`uname -m`), release `direct_host_fixture`, OpenCode 1.19.6, Pi 1.10.0, the repository's scripted model. Kit on `eid-outside/eid-1/outside-h333-ergonomics`.

**What I saw.** The report's reading aid gives a person two differences: "`eidnara_off` less `none` is what the installation adds, and `eidnara` less `eidnara_off` is what memory adds." The first is the only figure of the page that speaks to the defaults that stay on when memory is off: tool access, memory writes, history editing, the guidance text in OpenCode, the to-do tool in Pi. In both of my whole runs it is a cost with no gain.

**Run 1, the command as the documents give it** (`--harnesses harnesses/opencode.json,harnesses/pi.json`, all four means, the seat h304's workflow `tide-gauge` of 4 tasks, thresholds, the isolation target behind it; 459 s with the builds, status 0; `sed -n '/^### opencode, fresh$/,/^### Fault/p' <scratch>/runs/r0/report/report.md`):

| cell | score | `none` | `eidnara_off` | `eidnara` | `keyed` |
|---|---|---|---|---|---|
| opencode, fresh | correctness | 2/4 | 2/4 | 4/4 | 4/4 |
| opencode, fresh | tokens_in | 54,895 | 87,699 | 88,978 | 115,700 |
| opencode, fresh | latency p50, ms | 53 | 72 | 74 | 108 |
| opencode, fresh | scripted work turns, input tokens | 81,923 | 131,119 | 131,412 | 84,261 |
| pi, fresh | correctness | 2/4 | 2/4 | 4/4 | 4/4 |
| pi, fresh | tokens_in | 10,729 | 31,447 | 34,326 | 27,380 |
| pi, fresh | latency p50, ms | 6 | 22 | 36 | 11 |
| pi, fresh | scripted work turns, input tokens | 15,345 | 46,384 | 47,098 | 17,564 |

`eidnara_off` less `none`: 0 of 4 tasks, +32,804 tokens in (59.8 percent) in OpenCode and +20,718 (193 percent) in Pi, for four tasks. In the aged cells `none` and `eidnara_off` read the same to within 4 tokens.

**Run 2, the day that folds once** (`harbor-day`, 5 tasks, all four means, one harness a run: `four-means_______-o`, `-p`): fresh, OpenCode: 3/5 and 69,297 for `none`, 3/5 and 110,344 for `eidnara_off` (+59.2 percent), 5/5 and 111,897 for `eidnara`; fresh, Pi: 3/5 and 14,018, 3/5 and 39,954 (+185 percent), 5/5 and 43,507. Aged, where history is folded: OpenCode 181,709, 186,012 and 157,406; Pi 115,191, 106,958 and 112,574.

**What the figure is made of, which the page cannot say.** With one default turned in the arm `eidnara` (my hook; `OUTSIDE-use-turned-defaults-one-page.md`), the same row `tokens` of the fresh project moves by: the guidance text (`system_prompt_injection.enabled`, OpenCode alone) 19,396 of 111,897 tokens in, 17.3 percent; Eidnara's four tools (OpenCode's own `"tools"` switch in the project's `opencode.jsonc`) 21,293, 19.0 percent, of which `eidnara_memory` is 7,621, so that the guidance and the tools together are 40,689 of the 41,047 by which `eidnara_off` stands over `none`; history editing with its tool (`compaction.enabled`) 8,919 in OpenCode and 3,434 of 43,507 in Pi; Pi's to-do tool (`todowrite.enabled`) 3,786, 8.7 percent; and `enabled` off gives the harness alone back (69,311 against 69,297; 14,026 against 14,018). The score stays 5/5 with the guidance, the fold or the to-do tool off, and is the harness's 3/5 with `enabled` off.

**What the documents say beside it.** README, under the support matrix: "Whether a capability earns its place by a measured benefit is not measured by the repository's standing comparison yet." README, Configuration: "No entry records a measurement of what the history fold, the search hint or Eidnara in OpenCode gains." The matrix states tool access and memory writes as "yes", and automatic capture and history editing as "on by default". So for three of the matrix's four capabilities the one figure that the report holds is a cost, and the page has no sentence that keeps a reader from taking it as the capabilities' whole account.

**The limit, which the page does not state either.** The scripted model answers from what a request shows and calls no tool of Eidnara's, so a tool, the guidance and a fold cannot earn in such a run; a live model could turn the figure. The page's "Limits" say that a grade goes by the value in the answer; they do not say that the arms' model was one that cannot use what `eidnara_off` still offers.

**Where it stands.** `crates/eval-core/src/compare_report.rs` (`HOW_TO_READ_OFF`, `LIMITS`), `packages/e2e-tests/src/ab-eval/arms.ts` (the arm `eidnara_off` is `memory.enabled: false` and everything else as `eidnara`), README.md lines 305 to 315.

**What I would change.** (1) Under "What each arm lived", one line for an arm with Eidnara that names what it had: the tools offered beyond the harness's own (the manifest's `permissions` holds them already), whether the guidance stood in the system prompt, and how many summaries the task requests held. (2) In the reading aid, behind "is what the installation adds": "with the tools, the guidance and the history fold on, and with a model that used none of them where the arm's calls show no call of a tool of Eidnara's" (the record's `tool_calls` gives that count). (3) For O6.5, an arm for each capability of the matrix, or a means `eidnara` less one capability, so that tool access, memory writes, capture and history editing each get a difference of their own; today one arm stands for three of them.

**What this leaves unestablished.** Two workflows of 4 and 5 tasks, each arm lived once in run 1 and twice in run 2's arm `eidnara` (the controls); the tokens are the driver's estimate from the requests' bytes; no live model.
