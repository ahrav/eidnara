OUTSIDE use: on one data root, a session id that two people both chose keeps the second person's rules out of memory, and the status of that session says "Capture is on"

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h239 (use, usability). Build: default branch at `823552134`, made and packed by the README's Install block, each person installed by the README (`npm install`, `pi install`, `eidnara doctor --harness pi --force`, `eidnara setup --harness pi`), Pi 1.10.0, Node.js 24.24.0, x86_64, a scripted model, made-up text. Two people, mira and otto: a home, a user file and a project `~/work/harbor` each (two different absolute paths), both with `XDG_DATA_HOME` on one directory (arrangement 2 of the bet; both are one uid, the worker gives no second one). No `principal` set.

**The run.** Both started Pi with the same id and name, as two people who each keep a "standup" session would:

```
mira: cd ~/work/harbor && pi --model … --session-id standup-a2 --name daily      (06:16:14 UTC)
otto: cd ~/work/harbor && pi --model … --session-id standup-a2 --name daily      (06:17:45 UTC)
```

Mira typed three rules and a correction; all four were captured and her next session's block held them. Otto typed, in his own folder:

```
Every commit message in this repository starts with the word brackenmoor.
Run the linter named thistledown before each push.
Print every timestamp in the zone named gravelhythe.
From now on print every timestamp in the zone named pewterlow.
```

What each surface told otto, word for word:

- Under his first answer, once: `Warning: This session's memory belongs to another folder, so its messages are not queued for new memory here. Eidnara can still keep other records of the session for this folder. To save memory here, fork this session.`
- Pi's footer, for the rest of the session: `eidnara: 3K (2%) · on Memory capture: refused, session of another folder`
- `/eidnara-status` typed in that same session, with the footer above still on the screen: `Capture is on: Eidnara takes in what you say in this session for memory.`
- `/eidnara-memory-mark list` in that session: `1 memory of /data/tsw/tmp/h239.btWK33/h/otto/work/harbor, page 1 of 1.` (the one the agent wrote with `eidnara_memory`); none of the four typed sentences.
- His next session there (a new id): no `<project-memory>` block in its first request; `eidnara_search` for `linter`, `commit message`, `zone`: `No results found …` three times.

**The count.** Of otto's 4 typed rules, 0 were stored as memories and 0 reached his next session; of mira's 4, 4. Otto's proxy saw 0 capture requests in that session (mira's: one a turn). The store kept otto's typed text all the same: his four made-up words stand in `eidnara/context/store.db` under the shared root (scan `runs/a2-otto-scan.txt`), and the store holds one session for both people: `transform_session_roots` has `standup-a2|…/h/mira/work/harbor` and `standup-a2|…/h/otto/work/harbor`, `cache_state` has one row `standup-a2`.

**Where the path stops or misleads.**

1. The warning names "another folder". Otto has one folder and never opened this session anywhere else; the other folder is another person's, and nothing says so, nor which folder, nor that the cause is the id he chose.
2. The status contradicts the footer in one screen: "Capture is on … in this session" while capture of this session is refused. `captureStatusText` (`packages/opencode-plugin/src/shared/memory-capture.ts:340-348`) goes by `capture` of `session.status` alone; the refusal the footer shows (`packages/pi-plugin/src/index.ts:1959`) is not read there.
3. The documents give a person no sentence for it. The README's one place on equal names is in the pinned build's section, for organizations ("a harness's session id and an object id are names of the whole store. So the names that two organizations choose must differ there", README lines 578-580); the sentence on a refused session (lines 104-106, "A session that began in another folder can be refused in this one") speaks of a session that the person moved, not of an id that someone else also took.
4. With a data root each (arrangement 1) the same two commands gave both people their four rules: the id is only unique per data root, and Pi lets a person choose it.

**What I would change.** (a) Have the status line follow the refusal: in a refused session say what the footer says, not "Capture is on". (b) Word the warning for the case that the person did not move anything: "a session with this id (`standup-a2`) already exists on this data root for another folder; start a session with another id, or fork this one". (c) One README sentence beside "Give each person an `XDG_DATA_HOME` of their own": on one data root a session id chosen with `pi --session-id` must not be one that anyone else there uses, since the second session saves no memory.

Evidence on the seat's branch `eid-outside/eid-1/outside-h239-usability`: `research-outside/h239-two-people/shots/a2-otto-pi-r1.txt` (the warning), `a2-otto-pi-status1.txt` (footer and status in one screen), `runs/a2-otto-pi.txt`, `runs/a2-otto-look-pi.txt`, `shots/typed.log`.
