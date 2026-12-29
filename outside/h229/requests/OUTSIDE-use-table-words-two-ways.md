OUTSIDE use: the words of the README's table that two readers take two ways, each with what the run showed

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h229 (use, usability). The lead's last item: "each word of the table (yes, no, partial, a footnote) that two readers could take two ways". The table at the default branch's tip `0ecf6da830e4`, `README.md` L247-251, has no yes, no or partial: it has three columns ("Harness", "Package", "State") and three rows, and one sentence under it (L253-256). The matrix that tells tool access, memory writes, automatic capture and history editing apart for each harness is not in the README: the four are named for the third row alone, and in the negative. I list each word with its two readings and what the walk of `OUTSIDE-use-matrix-1` to `-4` showed.

| # | The word (line) | Reader A | Reader B | What the run showed |
|---|---|---|---|---|
| 1 | "supported" (L249, L250) | all that the README describes works in this harness once installed | the package installs and loads in this harness | Pi 1.12.0 and OpenCode 1.19.6 behind setup with a summarizer model: 4 of 4 capabilities ran. Behind Enter alone at setup's summarizer question: 2 of 4 (0 extraction requests, 0 summarizer requests). On Pi 1.8.0: 3 of 4. The word is the same in all three states. |
| 2 | "Pi 1.8.0 or a later 1.x … ; CI tests 1.10.0" (L249) | every release from 1.8.0 is equal, and one of them is tested | 1.10.0 is the release that is known to work | Of the six releases the row covers, three fold no history (`OUTSIDE-use-table-row-pi-1-8-folds-nothing`); L473 names "Pi 1.10.0, 1.11.0 or 1.12.0" for the daemon's own calls. I ran 1.12.0 and 1.8.0, and 1.10.0, the tested one, not. |
| 3 | "OpenCode 1.19.6" (L250) | this release and later ones | this release alone | Not walked on another release; the install section (L488-493) says another release "gives the daemon no copy", so the first reading would lose the fold as Pi 1.8.0 does. |
| 4 | "State" (the column's head) | a level of support | a list of what is served | It holds a level in rows 1 and 2 ("supported") and a list in row 3 ("tool access alone: Find and Read"), so the rows cannot be compared cell by cell. |
| 5 | "tool access" (L251, L253) | the agent can use Eidnara's tools, as in Pi and OpenCode | the agent has two read-only tools and nothing else | Pi and OpenCode gave the agent five tools (`eidnara_search`, `eidnara_memory`, `eidnara_note`, `eidnara_reduce`, `todowrite`), of which `eidnara_memory` writes memory; the tool mode gave two, each `readOnlyHint: true`. "Tool access" in row 3 is narrower than the tools of rows 1 and 2, and the table has no word for those. |
| 6 | "Find and Read" (L251) | the agent finds a memory and reads it, as `eidnara_search` does in one call | the contract's two operations | The tools are named `memory_find` and `memory_read`. A Find gives a pointer (`key`, `revision`, a `label`) and no text; the sentence comes with a second call. `eidnara_search` gave the sentence in one. |
| 7 | "run once, headless, on `2.1.358`" (L251) | tested on that release | tried one time, by hand, in `claude -p` | The documents hold no test of it; I ran no Claude Code (a plain MCP client and OpenCode without the plugin stood in). "Once" is the only count in the table. |
| 8 | "none: the tool mode of `eidnara-host`" (L251, column "Package") | nothing is installed | the host package is installed, and no plugin | The person installs all five tarballs to get `eidnara-host` and `eidnara daemon start`; L1098 says where the program lies. |
| 9 | "the agent writes and marks no memory" (L256) | no memory can be added or corrected for such a harness | the agent cannot; a person can, elsewhere | The second: the seeding mode wrote and corrected (`OUTSIDE-use-tool-only-cannot-store`), and so did a Pi session on the same project. The sentence names the agent alone. |
| 10 | "which is a project's memory only where the launch maps it to the project's directory" (L254) | the server finds the project by where it runs | the launch must name the directory | The second: the README's first launch (no `directory`) found 0 results for the two queries that the mapped launch answered on the same data root. |

**Three words beside the table, on the surfaces that the table's reader meets next.**

- "Capture is on" (the status, both harnesses). Behind Enter alone at setup: `Capture is on: Eidnara takes in what you say in this session for memory. 154 messages wait to be read for memory, … Memory extraction waits for a summarizer model.` With `history_summarizer.disable: true`: `Capture is on: Eidnara takes in what you say in this session for memory. 12 messages wait … history_summarizer.disable is true: no history is folded, no memory is taken from new messages, and none is reviewed.` One paragraph says "takes in what you say … for memory" and "no memory is taken from new messages". Reader A: my sentences are being remembered. Reader B: they are queued. The run: 0 extraction requests in both.
- "`true`" in the README's table of keys (L1445-1450) for `memory.auto_capture` and `compaction.enabled`, under "The defaults are the measured configuration" (L1435). Reader A: on after install. Reader B: on once `history_summarizer.model`, "unset" two rows below, is named. The run: the second.
- "· on" in Pi's footer (`eidnara: 4.4K (3%) · on`). It read `· on` with capture off (`pi-capoff`), with the block off (`pi-injoff`), with Eidnara's folding off (`pi-compoff`, where it went on to `eidnara: 176.9K (118%) · on` while Pi compacted by itself), and on Pi 1.8.0, where nothing folds. It read `· off` for the first seconds of a first start. No README says what is on.

**The counts.** Words or phrases of the table and its sentence that two readers can take two ways: 10. Of the 12 cells of harness by capability, the table's own words state 4 (the third row); 8 are left to the one word "supported". Cells in which the word "supported" stood while the capability did not run: 4 behind Enter alone (capture and fold, two harnesses), 1 on Pi 1.8.0 (fold).

**Where it stands.** `README.md` L245-256. The ticket that generates the table from one file a harness is the place for the change.

**What I would change.** (1) Make the table the matrix: a row a harness and release set, a column for each of tool access (and which tools), memory writes (and whether a later session is given them unasked), automatic capture, history editing, and in each cell: served or not, on as shipped or behind which answer of setup, the key, and the measured figure or "not measured". (2) Give rows 1 and 2 the same kind of cell as row 3, so that "supported" is spelled out. (3) Say "tested" with what tests it (the CI job, the release) and "run once" with its date. (4) In the status, where capture waits, say "Capture waits" and not "Capture is on".

**Limits.** The readings are mine; I asked no second person. What the run showed is one run a cell behind a scripted model.
