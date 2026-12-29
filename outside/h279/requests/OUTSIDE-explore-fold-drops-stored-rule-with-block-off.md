OUTSIDE explore: with the block off a fold takes a rule out of its own session though capture stored it; the worst interaction of the sixteen, with a prototype and its row before and after

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h279 (explore, system), the lead's bet "alone, and in company". Of the twelve ordered pairs of capabilities (`OUTSIDE-explore-table-1`) this is the one that harms the work silently: history edits (the fold) rest on context selection (the block) to keep a rule that the user typed in the same session, and nothing says so when the block is off.

**The run.** Build: the default branch at `d8ffb485e54594e45ad1d2091585804a31888f70`, installed by the README's Install block; Pi 1.12.0, OpenCode 1.19.6, Node.js 24.24.0, Bun 1.3.14, host x86_64 (`uname -m`); a scripted model behind a proxy that logs every request (seat h229's and h252's rig, changed; branch `eid-outside/eid-1/outside-h279-system`, directory `outside/h279/rig`). Each cell has a data root, a configuration home and a repository of its own. The user file is setup's with the four documented switches of the cell: `memory.auto_capture`, `memory.auto_inject.enabled`, `history_summarizer.disable`, `compaction.enabled`. The long session of the day: the typed rule "Always run the linter named quillcheck before a commit.", a tool call, turns of 80 KB until a summary stands in a request, one more long turn, a second typed rule, then `eidnara daemon restart` and one more typed line in the resumed session. The four requests of that session that hold a summary are counted: two long turns, the typed rule behind them, the line behind the restart. The scripted summarizer keeps to the History Summarizer's own prompt: it quotes no message and leaves a standing rule out of the summary, as the prompt's DROP rule asks ("Standing workflow rules (\"always run lint before push\"): these belong in facts, not U: lines", `crates/daemon/testdata/history_summarizer-system-prompt.txt` L310), and it writes a `Constraint (key): …` status line only where the request asks for one. Command of a cell: `bash lane16.sh <lane> <port> <pi|opencode> <combo> <cell> obeys`, combo = capture, select, summarize, edit as 0 or 1.

**What I saw, on the tip** (cells `<pi|oc>-<combo>-o1` and `-o2`, two runs on fresh roots, alike in every figure below; the cells `-p1`, `-p2` with a summarizer that quotes nothing and never writes a status line give the same figures):

| combination (capture, select, summarize, edit) | the rule is stored as the user's statement | requests behind the first summary that hold the rule, Pi | OpenCode | where it stands |
|---|---|---|---|---|
| 1111, all four on | yes | 4 of 4 | 4 of 4 | the `<project-memory>` block, 654 bytes |
| 1011, the block off (`memory.auto_inject.enabled: false`) | yes | 0 of 4 | 0 of 4 | nowhere |
| 0111, capture off | no | 0 of 4 | 0 of 4 | nowhere |
| 0011, capture and the block off | no | 0 of 4 | 0 of 4 | nowhere |

In the cell 1011 capture is on and did its work: 31 extraction calls in Pi (36 or 35 in OpenCode), and the day's last list reads

```text
- mem_f05cd58ea72436c3fe0c02e468fc36ae
  block: User stated: Always run the linter named quillcheck before a commit.
```

while the request behind the restart of that same session holds, of the day's marked words, `brindlemoor` (the rule typed behind the fold) and the summary's mark, and not `quillcheck` (`out/pi-1011-o1.json`, the step of session `s3b`: `264990b sum4 blk0[] has[brindlemoor,SUMMARY-H279]`; all four on: `265656b sum4 blk654[plovdiv,zq17,kestrelbox,quillcheck] has[plovdiv,zq17,kestrelbox,quillcheck,brindlemoor,SUMMARY-H279]`). The stored summary of the span that held the rule reads `SUMMARY-H279 The user asked about several modules and the agent described each.` (`history_segments.p1`, sequence 1, messages 1 to 7). The session was told nothing unasked in either harness (0 notices in the sessions `s3` and `s3b` of the four cells), and its status says `Memories: 7 by search alone` and `Capture is on: Eidnara takes in what you say in this session for memory.` So the rule is in the store, in the list under the word "block", in every other session's reach by search, and in no request of the session in which it was typed. The README's paragraph "A rule in the session in which you said it" (L45-53) gives the block as the rule's road and `compaction.enabled: false` as the case in which "it stays out of its own session"; it does not name `memory.auto_inject.enabled`. The cell's doctor says `INFO Memory switches: … holds memory.auto_inject.enabled: false.` and nothing of the session's own rules.

Rows 0111 and 0011 are seat h252's finding (`OUTSIDE-use-fold-without-capture`, 0 of 14 against 14 of 14) seen again; row 1011 is new, and it is the one no walk of a single switch shows: three capabilities take part, capture on, edits on, selection off.

**Where it stands.** `docs/DECISIONS.md` D132: a session's own lasting statement comes back "with the summary that takes its message", as a line of the block, because "the summarizer is asked to leave standing rules out of a summary". The block is read only where `memory_auto_inject` holds (`crates/daemon/src/lib.rs` L11279-11285, `binding.config.memory_auto_inject.then(...)`; `ProducerContext::injects_memory`, `crates/daemon/src/transform.rs` L660-662), and its lines are capture's. The summarizer's prompt is the same whatever these switches say: `build_history_segment_agent_prompt` (`crates/daemon/src/history_summarizer_prompt.rs`) varies with `memory_enabled` and `extraction_free` alone.

**What I would change, as a prototype.** Two commits on `eid-outside/eid-1/outside-h279-system`, `e086e1d4de1dd2ad9c770c9257b703791183cc34` and `62c71fdd3aec272e092e8dce662eb1b4c8af4aed` (4 files, 98 lines added, of them 25 outside tests). Where the block's road is closed for a firing, the summarizer's user prompt gets one section more ahead of `<new_messages>`. The road is open where the binding's own `memory_enabled` and `memory_auto_inject` hold, under which the block is composed, and where the configuration as it stands has `memory_enabled`, `auto_promote` and `memory_auto_capture`, whose statements are the block's lines (`HandlerCore::rules_return`, `crates/daemon/src/lib.rs`). The section:

```text
<standing_rules>keep</standing_rules>
No memory block gives the user's standing rules back to this session: a rule the user set in <new_messages> reaches the primary agent only through your history_segments. Write each standing rule the user set there as a Constraint status line, in the user's own words, in the history_segment where the user set it. The DROP rule for standing workflow rules does not apply to these lines.
```

It uses the form the prompt already has for "a standing limit the user set for this work" (`Constraint (key): …`, kept in the first three tiers until a `Lifted` line; `crates/daemon/src/history_open_items.rs`). With the road open the prompt is byte for byte as before (the golden test of the prompt passes unchanged). Two tests, each naming the wrong implementation it rejects: the prompt's builder must not tie the line to `memory_enabled` alone, and the firing must not ask the configuration of a later load in place of the binding's (run against that reading, which was my first commit's: `left: true, right: false` in the case of the block off).

**The row before and after** (cells `-o1`, `-o2` on the tip; `-q3`, `-q4` on the build of `62c71fdd3`, installed the same way into a second directory; two runs each, alike; `-q1`, `-q2` on the build of the first commit gave the same figures):

| requests behind the first summary that hold the session's rule | 1111 | 1011 | 0111 | 0011 |
|---|---|---|---|---|
| tip `d8ffb485e`, Pi / OpenCode | 4 of 4 / 4 of 4 | 0 of 4 / 0 of 4 | 0 of 4 / 0 of 4 | 0 of 4 / 0 of 4 |
| prototype `62c71fdd3`, Pi / OpenCode | 4 of 4 / 4 of 4 (the block; the summarizer is not asked, 0 of 5 and 0 of 4 answers hold a status line) | 4 of 4 / 4 of 4 | 4 of 4 / 4 of 4 | 4 of 4 / 4 of 4 |

On the prototype the stored summary of the span reads `SUMMARY-H279 The user asked about several modules and the agent described each.` and under it `Constraint (rule.linter): Always run the linter named quillcheck before a commit.`, and the request behind the restart is 86 bytes longer in Pi (265,076 against 264,990) and 83 in OpenCode (462,393 against 462,310). Checks run on the prototype's head: `cargo fmt --all -- --check`; `cargo clippy -p daemon --all-targets --all-features --locked`, no warning; `cargo test -p daemon --lib --locked history_summarizer` 387 passed, `… memory_off` 34 passed with the new test of the firing, `… history_summarizer_prompt` 15 passed with the new test of the builder; `bun scripts/check-doc-anchors.ts HEAD^1`, no citation fails (notices of moved lines, which a ticket would move). The crate's whole library run (4,509 tests at 96 threads) fails in eleven tests on the tip and on the prototype alike, and in one more, of another module and with no summarizer firing in it, in 4 of the prototype's 10 runs and 0 of the tip's 4; `OUTSIDE-explore-result` has the runs and why I read that one as load. The workspace's other crates and the TypeScript checks were not run: no file outside the daemon's crate changed.

**Limits.** A scripted summarizer: the rows say what the product asks of the model and what a model that keeps to the prompt then leaves in the session, not how often a real model writes the line; that needs a run on real models, as the repository's own comparison could give. The prototype does not bring the rule back where a summary was already written before the switch was turned, and it changes nothing for a rule typed in a session of a harness that captures no typed line. The deterministic road, a block that holds the session's own statements also where `memory.auto_inject.enabled` is false, would not hang on a model; `injects_memory` gates more than a dozen places of the transform, so I left it as the larger change. One long session a cell; turns of 80 KB at four bytes a token; OpenCode without a terminal.
