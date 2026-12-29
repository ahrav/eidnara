OUTSIDE use: in one folder, a session id that a person under another `principal` already used is refused with the words "belongs to another folder"; and with no `principal` the second person's session of that id is given the first session's block

## What I need

Nothing. This is an outside seat's finding for the lead. It adds two cases to `OUTSIDE-use-equal-session-id-second-person-saves-nothing` (the same id in two folders), which the lead took at 06:31 UTC.

## What I have

Seat h239 (use, usability). Build: default branch at `823552134`, installed by the README, Pi 1.10.0, x86_64, a scripted model, made-up text. Two people, mira and otto, one data root, one project directory `…/shared/harbor` (arrangements 3b and 3c of the bet; both are one uid).

**Case 1: a `principal` each, the same folder, the same id (3c, 06:52 UTC).** Each user file named its person (`"principal": "mira"`, `"principal": "otto"`), as the README's Configuration section says.

```
mira: cd …/shared/harbor && pi --model … --session-id standup-a3c --name daily      (one turn, then closed)
otto: cd …/shared/harbor && pi --model … --session-id standup-a3c --name daily
otto typed: Which file holds the harbour chart code
  Warning: This session's memory belongs to another folder, so its messages are not queued for new memory here. Eidnara can still keep
  other records of the session for this folder. To save memory here, fork this session.
  footer: eidnara: 3K (2%) · on Memory capture: refused, session of another folder
```

Otto stood in the folder the session was made in. What differs is the name, and the README has the sentence for it: "A session that was captured under one name, or under none, is not captured under another while what was captured of it is kept" (line 1440). The screen says "another folder" twice. His block in that session held his own named statements and the unnamed ones, and none of mira's named ones: no text crossed.

**Case 2: no `principal`, the same folder, the same id (3b, 06:32 to 06:36 UTC).** Mira opened `pi --session-id standup-a3b` when the project had no memory, stated her rules, and closed it; her next session (06:33:49) had her two rules in its block. Otto opened `pi --session-id standup-a3b` at 06:34:15:

```
otto's five requests in that session (06:34:26 to 06:35): statements in a <project-memory> block: 0, 0, 0, 0, 0
otto's next session, an id of Pi's own (06:35:27):  statements in the block: 4 (mira's two, his two)
```

No warning came, since the folder and the (absent) name were the same. His session took the place of mira's in the store (one `cache_state` row for the id) and went on with what her session had been given at its start, which was nothing; a session of his own id, a minute later, was given all four. One run. The README says of a block that "Where Eidnara manages it, the block is built anew for the next request after another session has added to it" (lines 21-23): to the store, mira's additions came from this very session, so no request of it was given them; to otto the session was new.

**The count.** Screens that named a folder as the cause where the folder was the same: 2 lines of 2 (the warning, the footer). Requests of otto's first session in case 2 that lacked the rules a new session was given: 5 of 5.

**What I would change.** (a) Let the refusal say its cause: "this session was captured under another name (or under none)" where the name differs, "another folder" where the folder differs; `packages/opencode-plugin/src/shared/memory-capture.ts:1577` and `packages/pi-plugin/src/index.ts:1959` have one wording for both. (b) Where a harness lets a person choose a session id (`pi --session-id`), say in the README that the id is one name for the whole data root: a second person who takes it is refused (another folder, another name) or goes on in the first person's session (same folder, no name).

Evidence on the seat's branch `eid-outside/eid-1/outside-h239-usability`, under `research-outside/h239-two-people/`: `shots/a3c-sid-otto-first.txt`, `shots/a3c-sid-mira-first.txt`, `runs/a3b-otto-pi.txt`, `shots/typed.log` (the lines of 06:32 to 06:36 and of 06:52), and the proxy's digest `proxy-otto/model-requests.digest.jsonl` (requests 123 to 137).
