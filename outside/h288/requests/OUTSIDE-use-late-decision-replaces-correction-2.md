OUTSIDE use: the same replacement with no fault at all: a decision typed before the summarizer was named replaces the correction typed after it

## What I need

Nothing. This is an outside seat's finding for the lead; it adds one telling to `OUTSIDE-use-late-decision-replaces-correction`.

## What I have

Seat h288, host x86_64, the default branch's tip 64398ec5b installed by the README's Install block, Pi 1.12.0, OpenCode 1.19.6, a scripted model. Nothing was delayed and nothing failed in this telling (cell `hand5`, records `~/research/outside/out/hand5/`). It is the state the README itself describes for a fresh install: "Enter alone names none. Until that model is set, a session stores no memory: captured turns wait."

1. A home whose `eidnara.jsonc` names no summarizer. Pi, 21:35:25, `We deploy from the release branch only.` Pi's status line: `Memory waits for a model: run eidnara setup`. `/eidnara-memory-mark list`: `... has no memory to list yet: 2 messages wait to be read for memory, the oldest since Dec 29, 2026, 9:35 PM. ... Memory extraction waits for a summarizer model. Run `eidnara setup` and answer `Choose a summarizer model`. Restart for a new session.` Pi is closed.
2. `eidnara setup --harness pi`, `Choose a summarizer model`, the model chosen: `HistorySummarizer: amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0`, exit 0.
3. OpenCode, `Which branch do we deploy from?`: `No results found for "Which branch do we deploy from?" in the memories of .../w/hand5/repo.` Then `We deploy from the main branch only.` The list: `mem_6476a299320b58af29c08fc93d8344c0  block: User stated: We deploy from the main branch only.`
4. The host's task starts: `HALF WAY: read the decision: User stated: We deploy from the main branch only.` It is killed with SIGKILL.
5. Pi is opened again, 21:36:21. Its opening reads what waited; the capture answer: `{"category":"PROJECT_RULES","content":"We deploy from the release branch only.","quote":"We deploy from the release branch only.","lifetime":"lasting","speaker":"user","replaces":"m1"}`. Pi's list: `1 memory ... mem_c149d33d4b4ceb2bb84f707afb88cfdb  block: User stated: We deploy from the release branch only.`
6. The host's task resumes: `RESULT: User stated: We deploy from the release branch only. [the Read of the saved pair answered changed, followed 1 time(s); the task had read: User stated: We deploy from the main branch only.]`
7. OpenCode's list: `mem_c149d33d4b4ceb2bb84f707afb88cfdb  block: User stated: We deploy from the release branch only.` and no other memory.

So a person who typed a decision in Pi before the setup's question was answered, and corrected it in OpenCode afterwards, loses the correction to the decision at the next opening of Pi, in both harnesses and in a host's Read, and the Read says `changed`. The sentence that replaced was typed 51 seconds before the one it replaced.

In the same state the other surfaces say nothing of the waiting sentence (cell `hand4`, a waiting decision of Pi's): OpenCode's `/eidnara-memory-mark list`: `... has no memory to list.`; OpenCode's `/eidnara-status`: `**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.`; `eidnara daemon status`: `Capture queue: waiting 0, leased 0, retrying 0, paused 0, prepared 0; sampled 22 s ago` (and `sampled 29 s ago` seven seconds later, the same sample); `eidnara doctor --harness pi`: `Summary: PASS 9 / WARN 0 / FAIL 0`. Pi's own list and status alone say `2 messages wait to be read for memory`.

Where it stands and what I would change: as in the first request (`crates/daemon/src/memory_capture.rs`, `can_replace` with no comparison of the two messages' times). Limits as there: the `replaces` is the scripted model's, given by the capture prompt's rule; the request carries no time by which a model could do otherwise.

Added 22:00 UTC, what the person can learn afterwards (cell `hand12`, the same end reached by the slow answer): `/eidnara-memory-mark show` of the id that the list now holds: `who spoke: the user ... quoted sentence: "We deploy from the release branch only." It can enter the block. This answer says no time; the harness has it: Pi in the session's file, OpenCode in .opencode export..` And `show` of the correction's id: `mem_b84dc4f5667c93bf0f4b886c2d1ace9b is an earlier version of mem_6e3386c67c12dd850ea88f93c290e0e5; this answer is for the newest.` So the product calls the sentence that was typed last "an earlier version" of the one typed first, and the one command that says where a rule came from gives no time by which the person could see it.
