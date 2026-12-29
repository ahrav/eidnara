OUTSIDE use: "The defaults are the measured configuration", and of eight capabilities that are on as shipped one has a measured figure

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h229 (use, usability). The lead's sentence under test: "a feature is on by default only where it earned a measured benefit". The documents at the default branch's tip `0ecf6da830e4` say it of themselves in `README.md` L1435: "The defaults are the measured configuration." I read every figure that a document gives for a benefit and set it beside what the walk found on as shipped (`OUTSIDE-use-matrix-1` to `-4`).

**What is on as shipped** (the README's table of keys, L1445-1452, and the runs): `memory.enabled` `true`, `memory.auto_capture` `true`, `memory.auto_inject.enabled` `true`, `memory.auto_search.enabled` `true`, `compaction.enabled` `true`; `history_summarizer.model` unset, which setup asks for and without which capture and folding wait. Behind the README's setup, in Pi 1.12.0 and in OpenCode 1.19.6 alike: the agent's search tool answered, the agent's memory tool wrote, a sentence typed in passing was stored and given to the next session, a long session was folded (first summary in the request of turn 6 in Pi and of turn 7 in OpenCode, three and two requests of about 180 KB to the summarizer in 8 and 9 turns), a search hint stood beside a typed line that shared words with the folded history, and Pi had Eidnara's to-do list.

**Every measured figure for a benefit that I found, with its line.**

| Where | The figure | What it was measured on |
|---|---|---|
| README L1665-1670 | "Pi alone answers 8% correctly, Pi with Eidnara 80%, and Pi with the answer in its prompt 98%" | "public coding-agent histories, replayed through the real Pi agent loop, with a build of 2 December 2026 and Pi 0.80.2. Eidnara has changed since, and the figures were not measured again on this release" |
| README L1673-1676 | "73% with Eidnara" on the ten projects of more than 1,000 turns; "the turn is stored for 11%" of pasted-log probes | the same |
| README L1678-1681 | "67, 67 and 77 of 100 cases"; "Pi alone followed 33 and 37 of 100" in two earlier runs | the commit of contract release 1, live, five projects, Pi; "None of these sessions was long enough for a summary, so the figure says nothing about folded history." |
| README L1651-1652 | extraction "about 0.05 USD per user turn", sorting "about 0.002 USD per session" | a build of 2 December, a cost and no benefit |
| README L42-43 (D11) | statement reading: "66 % of the rules typed in long projects with them on and 74 % with them off" | Pi 0.80.2, a build of 4 December; the key is off |
| setup's own text (D16) | pasted blocks: "about 8 of 10 questions about earlier sessions were answered right with it, and about 7 of 10 without" | the key is off, and setup asks |
| `docs/DECISIONS.md` D17, D18, D19 (L231-286) | the numbered block (off), the campaign's final "0.813 against 0.666", the documents listing "0.726 against the reference's 0.587" (on) | D18's limits, L268: "the campaign measured on Pi 0.80.2, while `main` requires Pi 1.8 (#1270)" |
| `docs/ROADMAP.md` L285 | "The history fold: 12 failing probes; it needs harder evaluation items before a loop can size it." | no figure |

I read `README.md`, `packages/cli/README.md`, `docs/DECISIONS.md` and `docs/ROADMAP.md`, and searched `docs/evaluator.md`, `docs/compression-fidelity.md` and `docs/memory-reviewer-operations.md` by word (fold, summar, OpenCode, percent, "of 100") for a figure of a benefit; those three describe how an evaluation is made and give none.

**The cells that are on as shipped, against the figures.**

| | Pi | OpenCode |
|---|---|---|
| tool access (`eidnara_search`) | no figure of its own; inside "Pi with Eidnara 80%" | none: no figure was taken on OpenCode |
| memory writes (`eidnara_memory`) | no figure of its own; inside the same | none |
| automatic capture | **measured**: L1665-1681, on Pi 0.80.2 and a build of 2 December | none |
| history editing (the fold) | **none**, and the README says so (L1681); ROADMAP L285 | none |
| beside the four: the search hint (`memory.auto_search.enabled`) | none | none |
| beside the four: the to-do list (`todowrite`) | none | (OpenCode's own) |

**The counts.** Of the 8 cells of Pi and OpenCode that are on as shipped: 1 has a measured figure for its benefit (Pi × automatic capture), 2 stand inside that figure with none of their own (Pi × tool access, Pi × memory writes), 5 have none (Pi × history editing and the four of OpenCode). By capability: history editing has no figure on either harness; automatic capture has one on Pi alone. Features that are off by default and carry a figure in the documents: 3 (statement reading, pasted blocks, the numbered block). So the documents show the discipline where a feature was held back, and not where one is on: the fold, the hint, the to-do list, and OpenCode as a whole. The figures that exist are of Pi 0.80.2, and the table's first row names Pi 1.8.0 and later.

**What the fold costs while it is unmeasured** (from the run, as a size and no price): in Pi as shipped, 3 requests to the summarizer in 8 turns of 48 KB, of 184,091, 182,275 and 179,225 bytes; and each turn's extraction request, 61,188 bytes, the agent's reply inside.

**Where it stands.** `README.md` L1435 (the sentence), L1445-1452 (the keys), L1663-1701 ("What the measurements say"); `docs/DECISIONS.md` D9 ("the Pi plugin is left as measured"), D11, D16 to D19; `docs/ROADMAP.md` L285.

**What I would change.** (1) L1435 as it reads claims more than L1681 grants: say what was measured, "The defaults of memory capture and delivery are the configuration measured on Pi 0.80.2; the history fold, the search hint, the to-do list and OpenCode have no measured benefit yet". (2) The table of harnesses that the ticket in work generates should carry, for each harness and each capability, three things: on as shipped or not, the key, and the figure with its date and harness release, or "not measured". Then the statement that the campaign's reading of the source waits on can be read off the table: today it holds for 1 of 8 cells. (3) A figure for the fold is the missing measurement; ROADMAP L285 already says what it needs.

**Limits.** I measured no benefit myself; the figures are the documents'. A document outside those I named can hold a figure that I did not find. The scripted model's turn of a fold is its own.
