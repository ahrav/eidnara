OUTSIDE use: turned on, the review read none of the sessions of the last two days, until one was opened again

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h198 (use, usability), build of the tip `3bf3cb084d`, Pi 1.10.0 and OpenCode 1.19.6, scripted model behind my proxy (`~/research/outside/proxy/model-requests.jsonl`), the run of `OUTSIDE-use-review-command-shows-nothing.md`.

**The sentence.** `docs/memory-reviewer-operations.md`, section 2, "When a session is read": the loop "leaves unread a session whose newest message was written more than two days before that time", "so a session that ended while the daemon was down is still read, and turning the switch on sends the model the sessions of the last two days and none older."

**The run.** Each project (Pi's `pier`, OpenCode's `quay`) got three sessions between 13:54 and 13:59 UTC: forty statements, and in the third session two later messages, "Indent every source file with four spaces from now on." (against "Indent every source file with two spaces.") and "The billing module was removed from this repository." (against "Ask the platform team before changing the billing module."). Capture stored 41 memories a project. The switch went on at 13:59:37, three to five minutes behind those sessions.

- Review requests that held a message of the six earlier sessions, from the switch to 14:17:58: 0 of 9 (table below; the proxy's log by `kind == "review_session"`). The fourth session of each project, typed with the switch on, was read (six messages each).
- So both pairs stayed as they were: the block of a new Pi session at 14:06:41 (proxy seq 77) held "Indent every source file with two spaces." and "Indent every source file with four spaces from now on." side by side, and the billing rule.
- At 14:17:32 I opened the third Pi session again (`pi --resume`, the fifth row of the picker) and typed one line, "Carry on with the question about the src folder.", closed it and began a new session. The pass of 14:17:59 then sent four messages, three of them typed at 13:56, before the switch:

      2026-12-28T14:17:59Z daemon: memory_reviewer change detection session=40307f9616709a32 messages=4 ... findings=2 ungrounded=0 replaced=1 contested=0 retired=1 ended=0 refused=0 covered=true

  and the two-space rule was replaced and the billing rule taken out.

    seq   sent      harness   times of the messages in the request
    76    14:03:53  pi        14:01 x3, 14:02 x3
    90    14:13:26  opencode  14:02 x3, 14:03 x3
    86..91 14:12 to 14:15  pi  14:03, 14:06, 14:09  (one session; four of these five sends failed by a fault of my own rig)
    92, 99 14:15:28, 14:17:58  pi  14:12
    100   14:17:59  pi        13:56 x3, 14:17

**What this is for the person.** Of ten wrong memories a project, the two whose correcting sentence was typed minutes before the switch were left, with no word; whether an earlier session counts depends on whether the person happens to continue it, and the document's sentence promises the last two days. The cause is in another place of the same section ("An enabled switch also sets `source_capture.enabled`": a message is stored for review from the bind behind the switch on) and in the README's update notes ("Where you turned `source_capture.enabled` or `memory_reviewer.enabled` on, these texts of the last 48 hours are stored for it as well", said of a session that goes on). The other face of it: what was typed before the person turned the review on goes to the review's model once that session is continued, three messages here.

**Where it stands.** `crates/daemon/src/memory_reviewer/change_detection.rs`: a pass finds sessions by the message descriptors that source capture published (`HISTORY`, `MAX_SESSIONS_CONSIDERED`); a session with no descriptor is no candidate.

**What I would change.** Reword the sentence to what holds: "turning the switch on reads the sessions that go on or begin behind it; a session that ended before is read only once you continue it, and then with what you typed in its last 48 hours." And say it where the person turns the switch on (see `OUTSIDE-use-review-switch-says-nothing.md`): one line at the first bind behind the switch, "memory review is on for this project; it reads sessions from now on".
