OUTSIDE use: a prototype for Pi: the first opening behind a session's deletion leaves the capture queue alone and says so, and `/eidnara-forget` typed first keeps the deleted session's text from the model (2 of 2 before, 0 of 2 with it)

## What I need

Nothing. This is an outside seat's finding for the lead: a prototype with its measured comparison, for the second change of `OUTSIDE-use-deleted-while-off-read-at-return`, which the lead's answer of 03:35 UTC leaves to be ruled.

## What I have

Seat h498 (use, usability; O4.5). The prototype is the commit `fd84d7d833` on the branch `eid-outside/eid-1/outside-h498-usability`, on top of `origin/main` at `f8c23f1c8b2cf32543630809d4ba10b9f052c248`. It opens no pull request. It changes `packages/pi-plugin/src/opened-sessions.ts` (28 lines), `packages/pi-plugin/src/index.ts` (27), `packages/pi-plugin/src/commands/eidnara-forget.ts` (7), two tests, and the README (4 lines added, 1 removed). No wire name, literal or shape changes, and the daemon is as it was.

**What it does.** Pi's plugin already knows, without a call, each session of the project whose file is gone (`goneSessions`, which `/eidnara-forget` lists). At an opening, before the queue is claimed (`drainMemoryAfterOpening`, the two claims 250 ms and 2.5 s behind a session's start), the plugin asks that list for sessions of which no opening has told yet. Where there is one, this opening claims nothing and Pi says once, word for word:

`Pi has no file any more of a session of this project. Messages of it can still wait to be read for memory. This opening reads none that wait, and your next message reads them. To delete first what Eidnara stored of it, with what waits, run /eidnara-forget.`

The first prompt claims the queue as before (`before_agent_start`), and so does every later opening: a mark beside the notes of the session's places (`<hash of the id>.told` under `eidnara/context/opened-pi`) says that it was told, and the command's yes removes it with the notes. Nothing is held where Pi has no interface, and nothing where the configuration names a daemon, since the command deletes nothing there.

**The measured comparison** (person `p4`, the tip's tarballs with this plugin's in the place of the tip's; `rec/p4.transcript`, `rec/peer-p4/`). The same steps as in my first finding: two sentences that wait in a session, Eidnara off by `"enabled": false`, the session deleted in Pi, Eidnara on again by an edit, the first Pi opened.

| | tip (`p1`, labels `c1` to `f1`) | prototype (`p4`, `c1` to `f2`) |
|---|---|---|
| told at the first opening | nothing | the sentence above, on the terminal's screen |
| capture requests that held the deleted session's sentences before a key was typed | 2 of 2 (03:15:47.245, 03:15:47.313) | 0 of 2 |
| `/eidnara-forget` and `yes` typed first | too late: the sentences were memories | `Deleted: 1. …/2027-01-01T04-25-03-023Z_01a2cf7e-7d2e-714d-8893-5bd63ca75b99.jsonl`; `ended by a delete of their session 6` |
| memories of the deleted session behind it | 2 | 0 (`f2`: the list and the block hold neither) |
| the person types a message first and no command (`l1-held`) | read at the opening | told at the opening; 0 requests in the 5 s before the message; both sentences read behind the first message, as the notice says; the block of that first request did not hold them yet |
| the next opening (`l2-later`) | reads at the opening | reads at the opening; no notice |

**Checks run** (on this host, in the seat's build tree): `bun test` in `packages/pi-plugin`: 1,839 pass, 0 fail; `bun run lint` and `bun run typecheck` there, and the two at the root of the repository: exit 0; the tests of `packages/cli`, `packages/opencode-plugin` and `scripts/` that read the README: pass. The new test at the opening (`index-session-release.test.ts`, "leaves the queue alone at the first opening behind a session that was deleted in Pi, and says so") fails on the build before the change with `Expected: 0 Received: 2` claims of the queue; the extended test of the command fails on a build that leaves the mark behind (`Expected length: 1 Received length: 2`). Not run: the Rust workspace's tests (no Rust file changed), the end-to-end package, GitHub's checks, and the release check `packages/e2e-tests/release-checks/deleted-in-pi.ts` (D133 names it): by its header its sessions are talked until nothing waits, so the hold should change none of its counts, and one more notice stands on Pi's screen at its steps behind the deletion; that is read, not run. The prototype keeps D133's "Never by itself": it deletes nothing and only leaves one opening's read undone.

**What it leaves open, for the ruling.**

1. It is one opening's grace and no lock: a person who types a message before the command has the deleted session's text read with that message. A hold until the person has answered needs an answer "keep" that is remembered, or a claim of the queue that can leave one session out, which the wire's `memory.capture.next` cannot say today.
2. It holds the project's whole queue at that one opening, so memories that would come of other sessions' waiting messages reach the model one request later (seen in `l1-held`).
3. Sessions that were deleted before this build and never forgotten are told of once, together, at the next opening.
4. Pi alone. OpenCode has no list of gone sessions at hand; the lead's answer of 04:03 UTC names what the wire lacks for it.
5. The README sentence in the commit is the smallest that keeps "Opening a Pi session can have the messages that still wait read for memory before you type" true; the helper's page for step 4 of "Turning Eidnara off" can point to it.
6. Its cost at an opening: the plugin reads the notes of where Pi kept each session, as `/eidnara-forget` does, once at each of the opening's two claims. I did not measure it with many sessions; with the seven notes of `p4` nothing showed.

**A second run, which shows the first open point with a count** (added 04:40 UTC; `p4`, labels `m1` to `n1-second-opening`; the road over `pi remove` and `pi install`). Two sessions with one waiting sentence each were deleted in Pi while the package was out. The first Pi behind `pi install` said `Pi has no file any more of 2 sessions of this project. …` and claimed nothing for the 40 s that it stood open (0 capture requests under the label `forget-two`). `/eidnara-forget` with the first of its list and `yes` deleted that one: 0 of 1 of its sentences reached the model. The second session I left for a later Pi, as a person who closes the terminal would. That Pi's opening is an ordinary one, since the sessions were told of: it read the second session's sentence about a second behind its start, before a key was typed, and the sentence is a memory (`1 of 5 memories … with "qvx8"`): 1 of 1. So with several deleted sessions the grace is the one opening for all of them. A variant that closes this: the mark is written when the person has answered the command's question for that session, with a yes or a no, and until then each opening holds and tells; its cost is a notice at every opening for a person who never answers.

One more cell, run at 04:54 UTC (`p4`, labels `s1-wait` to `s2-after`): a Pi without an interface behind the return. A sentence waited in a session that was deleted in Pi while off; then `pi -p "Hello."` ran once. The model was sent the conversation alone and no capture request (0 of 1 sentence), nothing was told, and the session stayed unmarked: the next Pi with an interface told of it (`Pi has no file any more of a session of this project. …`) and the list held no memory of the sentence. By the code a one-shot run can claim the queue at its prompt (`before_agent_start`); in this run no text went to a model before the process ended. I ran it on the prototype's build alone; the code on that path is the tip's.
