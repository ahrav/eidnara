OUTSIDE use: whether the review is on is one word of one command, `open` or `missing`, and no surface names the project, the model or what it will change

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h198 (use, usability), build of the tip `3bf3cb084d`, Pi 1.10.0 and OpenCode 1.19.6, one user with a data home and a configuration home of its own, scripted model behind my proxy. The task: turn the reviewer on by `docs/memory-reviewer-operations.md` and the README alone, learn from the product that it is on; later turn it off and learn that it is off.

**Finding the switch.** The README names `memory_reviewer.enabled` four times and never says what it is or how to set it: each time it tells the reader what to turn off first ("Where you turned `memory_reviewer.enabled` on, turn it off first ..."). Its table "The keys a user is most likely to change" has no row for it, and the README names the `review` command once, in the table of packages. The operations document has the key in section 2, "The review switch": 11,431 words between that heading and the next, one paragraph of 2,551 words, and no example of the JSON; the three documents hold `"memory_reviewer"` as a JSON key 0 times. `eidnara setup` asks about the summarizer, pasted blocks and the context researcher and not about the review, though its text on pasted blocks says "If you turn on memory review, its model can read one as well." I wrote, by the README's rule for dotted names:

    "memory_reviewer": { "enabled": true }

**On by the document, `missing` by the product.** Written at 13:59:37 UTC. With no session open, 45 seconds later (`~/research/outside/runs/02-switch-on.txt`):

    $ eidnara review status
    Activation (disclosure admission, not application): missing
    $ eidnara review list
    Review access is disabled: no review store is installed, or this bound root has no active MODULE memories authority, including no authority-route binding, or memory is off for this project. The daemon does not identify which cause applies.

Both are the words of the time before the switch. The state turned `open` only behind the first session that bound a project (Pi opened 14:00:41; `open` at 14:01:29). The document has the rule ("`activation_state` reads `open` while the worker's latest pass found a switched project to review"); the person who edits the file and asks the product reads `missing` and a list of three causes of which none is theirs, and will read the same behind every restart of the daemon until a session opens.

**What says that it is on.** Lines that name the review, with the switch on and both harnesses open (`runs/13-surfaces-naming-review.txt`, the screens under `~/research/outside/shots/`): Pi's `/eidnara-status` dialog 0, OpenCode's `/eidnara-status` dialog 0, OpenCode's sidebar 0, `eidnara doctor --harness pi` 0, `eidnara doctor --harness opencode` 0, `eidnara daemon status` 0, `eidnara daemon doctor` 0. One line of `eidnara review status` carries it: `Activation (disclosure admission, not application): open`.

**What `open` does not say.** (1) Which projects: "Status is host-wide and names no project". (2) Which model: I named none, so every review request went to the summarizer's model (11 of 11 review requests at the proxy name `us.anthropic.claude-haiku-4-5-20251001-v1:0`); no surface prints the model the review uses. (3) Which mode: `session` and `contest` by default; no surface prints either. (4) That it changes memory: the line says "not application", and `eidnara review --help` says an open state "applies nothing"; in this run the review under that state changed 6 statements of one project and 6 of the other in its first two passes, and 3 more later.

**A no for one project is not taken.** I wrote `"memory_reviewer": { "enabled": false }` into `pier/.eidnara/eidnara.jsonc` at 14:11:34. A Pi session opened there showed no notice. `eidnara doctor --harness pi` said: "WARN [project config] Ignoring memory_reviewer from project config (security: sending memories and conversation text to a model for review, and applying its proposals, requires user-level consent)." The next pass over that project took a rule out (14:15:28, `findings=1 ... retired=1`). The document says a project-tier value is ignored; the reason given is consent to send, and the value here withheld it.

**Off.** Written `false` at 14:27:11 (`runs/14-switch-off.txt`): `open` at 14:27:13 and at 14:27:51, `missing` at 14:28:22. So for 40 to 71 seconds the product said `open` behind an off, and the word for off is the word a missing record has; nothing says "off". `eidnara review list` in the project now answers "No completed outcomes on this page." (exit 0) where before the first switch it answered "Review access is disabled" (exit 1): the authority that the worker took for the project "is stored and outlives the switch", as the document says, so the list cannot tell off from on either. Review requests between the off and 14:38: 0 (proxy), with one session ended and a newer one begun.

**Where it stands.** `crates/daemon/src/memory_reviewer/lifecycle.rs` (`MemoryReviewerStatus`), `worker.rs` (`Worker::switched_pass`), `packages/cli/src/commands/review.ts` (the status rendering); the status dialogs in `packages/pi-plugin` and `packages/opencode-plugin` read no reviewer state.

**What I would change.** In `eidnara review status`, and as one line of `/eidnara-status` and of `eidnara doctor`: "Memory review: on (your file), reads each ended session, model <id>, writes changes (contest); projects under review: <n>", or "off (your file)", read from the user file the daemon holds, whether or not a session is open. Drop "not application" and "applies nothing" for a switched project. A row for `memory_reviewer.enabled` in the README's table with the JSON, and a first paragraph in the operations document for the person: how to turn it on, what it reads, where its changes show, how to turn it off.
