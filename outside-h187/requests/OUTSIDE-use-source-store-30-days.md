OUTSIDE use: the store of sources "keeps it that long" (30 days), and at day 31 the text stands in a file

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h187 (use, ergonomics), host x86_64, build of the default branch's tip `33c196b29` (daemon: the tree's `direct_host_fixture` of that commit with `"source_capture": { "enabled": true }` in the daemon's user file; harnesses: real Pi 1.10.0 and OpenCode 1.19.6 with the built plugins; models: the e2e package's scripted loopback peers; my proxy stood before the first start).

**What a person is told.** The one time the documents give for the text that `source_capture.enabled` or `memory_reviewer.enabled` stores is in the README, "What a fresh install does": "Where you turned `memory_reviewer.enabled` on, turn it off first and leave it off for 30 days: its reviews read what you said from the store of sources, which keeps it that long and which a drop leaves as it is". The schema says of `source_capture.enabled`: "retain the exact bytes of user message text, tool outputs, tool errors, and the configured repository documents ... as Kernel source descriptors for later authorized reading (default: false)" and names no time. `eidnara --help`, `eidnara daemon status`, `eidnara doctor` and `/eidnara-status` name no time for it (0 lines with a day, an hour or a word of keeping in the two help texts, `~/research/outside/evidence/cli-help.txt`, `host-help.txt`). So a person reads: 30 days, then it is gone.

**The run.** Fill (root `r6`): one Pi and one OpenCode session that typed six rules each, and one session of each with a shell call, a file read and notes; the made-up words are `h187tooloutpi001`, `h187tooloutoc001` (a tool's output) and `h187filebodypi001`, `h187filebodyoc001` (the body of a file the agent read). Stopped copy, raw scan:

```
h187tooloutpi  total=2  eidnara/context/store.db=1  eidnara/context/kernel/artifacts/objects/2a/e9e1ed50...=1
h187tooloutoc  total=2  eidnara/context/store.db=1  eidnara/context/kernel/artifacts/objects/da/811b4a7c...=1
h187filebodypi total=2  eidnara/context/store.db=1  eidnara/context/kernel/artifacts/objects/b5/fdf16980...=1
h187filebodyoc total=2  eidnara/context/store.db=1  eidnara/context/kernel/artifacts/objects/e7/db654038...=1
```

`kernel.sqlite`, `evidence_meta`: 70 rows of `retention_class='harness_capture'`, each with `retain_until` 30 days ahead of its observation (2027-01-27). In a stopped copy (`r7`) I set `retain_until` of those 70 rows back by 31 days, so that each row reads as one day past its 30 days (`sqlite3 kernel.sqlite "update evidence_meta set retain_until = retain_until - 31*24*60*60*1000 where retention_class='harness_capture'"`; no clock of the machine was changed), and started the daemon on it.

| moment | `evidence_meta` rows flagged (`invalidated_commit_seq`) | object files under `artifacts/objects` | files that hold a made-up word of a tool's output or a read file |
|---|---|---|---|
| stopped fill | 0 of 70 | 46 | 5 |
| day 31, daemon up 2 minutes (its maintenance pass wrote two retiring commits at 10:03:42 and 10:03:47 UTC) | 58 of 70 | 46 | 5 |
| the same root stopped, copied and started again (`r8`), 90 s later | 58 of 70 | 46 | 5; every one of the 34 distinct objects of the 58 flagged rows stands (34 of 34) |
| `r8` after 23 minutes of that daemon and its own shutdown | 58 of 70 | 46 | 5 |

Two things show:

1. **Behind the 30 days and the maintenance pass, the text stands in a file.** The pass flags the row and leaves the object file, in plain bytes, where it was. The code keeps it 14 more days from the retiring commit: `REFERENCED_GRACE_MS = 14 * 24 * HOUR_MS` in `crates/kernel/src/cas/gc.rs:33`, applied at `:627-650` (`deadline = max(retain_until, invalidated_at + grace)`). The retiring commit is only written while a daemon runs, so the file's end is at day 44 at the earliest and later for a person who was away. I could not watch the 14 days pass without a clock; the constant is read from the code, the standing files are counted.
2. **12 of the 70 rows are not flagged at all at day 31.** They are the twelve typed rule messages from which a memory was stored (66 to 74 bytes each; I read each object file: `h187rulepi000` to `003`, `h187stalepi000`, `001` and the six of OpenCode), which I take to be the messages that a stored memory cites; no capture pin holds them (`capture_pins` has 0 rows). The README's section on erasing says that an erase does not reach "a source message that the memory cites, which is stored only where source capture or memory review was turned on"; nothing says that such a message outlives the 30 days. In this run it does, as a live row.

Evidence: `~/research/outside/evidence/r6-stopped.wordscan.txt`, `r7-maintained.wordscan.txt`, `r8-restarted.wordscan.txt`; the counts above are `sqlite3 -readonly kernel.sqlite "select retention_class, count(*), sum(invalidated_commit_seq is not null) from evidence_meta group by 1"` and `find .../artifacts/objects -type f | wc -l` on each root.

**The way to shorten it, as the documents give it:** turn `source_capture.enabled` and `memory_reviewer.enabled` off. That stops new text; the README does not say what happens to text already stored, and no command removes it short of deleting the whole store ("Removing what Eidnara stored").

**What I would change.** The README's sentence should give the time the disk keeps: the store of sources stops serving a text 30 days after it was observed, the file that holds it is removed 14 days after the daemon next runs past that day, and a message that a stored memory cites stays for as long as that memory does. If 30 days is the promise, the collection would have to count its grace inside the 30 days for `harness_capture` text.

**What this leaves unestablished.** One fill; the fixture host and not the installed daemon; `retain_until` was moved in a stopped copy, where a real store reaches day 31 by itself; the 14 days were not run. Whether the twelve cited rows are ever flagged (for example once their memory is retired or erased) I did not test.
