OUTSIDE use: on one data root, one person's `drop-waiting all` counts and drops the other person's waiting messages as "all your projects", and nothing tells the person who lost them

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h239 (use, usability). Build: default branch at `823552134`, installed by the README, Pi 1.10.0, x86_64, a scripted model, made-up text. Two people, mira and otto: a home, a user file and a project `~/work/harbor` each (two different absolute paths), both with `XDG_DATA_HOME` on one directory (arrangement 2 of the bet; both are one uid). No `principal` set.

**The run.** The scripted model answered capture with prose from 06:24 UTC, so that typed messages waited. Mira typed two rules in a new session in her folder:

```
mira: Name every migration file with the prefix dovetail.
mira: Keep the staging port under the name heronsgate.
mira: /eidnara-status   ->  4 messages wait to be read for memory, the oldest since Dec 29, 2026, 6:24 AM. A long one counts as several.
```

Otto then opened a new session in his own folder, where he had typed nothing since:

```
otto: /eidnara-status   ->  Capture is on: Eidnara takes in what you say in this session for memory.     (no line about waiting messages)
otto: eidnara daemon status  ->  Capture queue: waiting 0, leased 0, retrying 4, paused 0, prepared 0; oldest 42 s; sampled 15 s ago
otto: /eidnara-memory-mark drop-waiting all
```

Pi's dialog asked otto, word for word:

```
Drop 4 messages
Drop 4 messages of all your projects in Pi that wait to be read for memory? A long one counts as several. One that a model gives back before you answer is dropped as well. Capture makes no memory of them, also when a session of theirs is opened again within 30 days. …
→ Yes
  No
```

Otto chose Yes: `4 messages of all your projects in Pi dropped. …`. The store then held mira's four jobs with `last_error = dropped_by_user` and empty text (`select project, session_id, last_error from memory_capture_jobs`: one project key, mira's session id `01a2c078-…`, four rows). Mira's next `/eidnara-status`: `Capture is on: Eidnara takes in what you say in this session for memory.` and no word of waiting or dropped messages; `eidnara daemon status`: `Capture queue: waiting 0, leased 0, retrying 0, …`. Her two rules are in no memory and will be in none: "Capture makes no memory of what a drop took, also when its session is opened again within 30 days" (README line 635-636).

**The count.** Surfaces that showed otto a count of mira's messages: 2 (the drop dialog's "4 messages", `eidnara daemon status`' "retrying 4"). Messages of mira's that otto's one command took: 4 of 4. Words that told mira of it, on any surface: 0.

**Where the path misleads.** The dialog says "your projects". Otto has one project on this machine and nothing waited in it; `/eidnara-status` had just told him so by saying nothing. The four were another person's, in a folder he never opened. The README does state the scope ("drops what waits in all projects of the harness you type it in, under the `principal` that you have set, or under none where you have set none", line 606-607), and says of one data root that it "tells people apart only by a name that each sets" (line 226), but the dialog repeats neither, and the person who loses the messages is told nothing at all: not in the status, not in a notice, not in the list.

**Where in the code.** `packages/opencode-plugin/src/shared/drop-waiting.ts:141` (the words "all your projects in <harness>"); the count comes from the store-wide queue for the harness and the route's principal.

**What I would change.** (a) In the dialog, name what is dropped: the number of projects (folders) the messages belong to and, where it is short, their paths ("4 messages in 1 other project: …/h/mira/work/harbor"), so that a count that is not the person's own is seen before Yes. (b) Tell the session whose messages were dropped: one notice or one status line ("4 messages of this project were dropped unread on Dec 29 by `drop-waiting all` typed in another project"). (c) In the README's sentence on `drop-waiting all`, add that on a data root that more than one person uses and where no `principal` is set, it drops the other people's waiting messages too.

Not run: the same with a `principal` each (the README says the drop is then kept to the name), and OpenCode.

Evidence on the seat's branch `eid-outside/eid-1/outside-h239-usability`, under `research-outside/h239-two-people/`: `shots/a2-mira-wait-status.txt`, `shots/a2-otto-wait-status.txt`, `shots/a2-otto-drop-all.txt` (the dialog), `shots/a2-otto-drop-all-yes.txt`, `shots/a2-mira-wait-status-after.txt`, `shots/typed.log`.
