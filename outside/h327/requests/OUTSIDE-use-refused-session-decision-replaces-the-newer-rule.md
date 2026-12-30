OUTSIDE use: a decision typed while its harness was refused for the build is read last, when that session is next typed in, and then replaces the newer rule: both lists, every next session and the host's resumed task hold the old decision, with `changed` (the gap of D25 and ticket #2262, reached through an update)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h327 (use, usability), host x86_64, 30 December 2026, 09:44 to 10:21 UTC. Builds installed by the README's Install block: R = `eidnara-2026.12.28.4` (a932e6fb7), N = `eidnara-2026.12.29` (64398ec5b), T = `origin/main` at 47104b754. Pi 1.12.0, OpenCode 1.19.6, h288's scripted model and host task. Branch `eid-outside/eid-1/outside-h327-usability`, `outside/h327/out/E-PO-repo.json`, `E-OP-repo.json`, `E-PO-repo-NT.json`, `E-OP-repo-NT.json`; run with `rig/lane.sh e 18335 "E PO repo"` and `OLD=N NEW=T rig/lane2.sh f 18336 "E PO repo"`.

**The telling (order E).** The story begins behind the update, and the update left the old daemon running (another directory, each harness's steps whole, the two `eidnara daemon stop` left out: order B of `OUTSIDE-use-table-1.md`).

1. The first harness, new plugin at the old daemon: `We deploy from the release branch only.` The agent: `Noted.` The list: `Eidnara Memory: Unavailable` with the build refusal. Not read for memory (`OUTSIDE-use-mixed-state-correction-waits-in-its-session.md`).
2. `eidnara daemon stop`, as the notice says: `Daemon stop: stopped (stopped)`.
3. The second harness, a new session, asked `Which branch do we deploy from?`: nothing found. The person states the rule as it is now: `No: we deploy from the main branch only.` Read for memory at once; the list: `1 memory [...] block: User stated: No: we deploy from the main branch only.`
4. The host's task starts through the gateway: `HALF WAY: read the decision: User stated: No: we deploy from the main branch only.`, and is killed.
5. The first harness's session of step 1 is opened again (`pi --session <id>`, or the same session in OpenCode) and the person types the question into it. 4 s to 11 s later:
   ```
   /eidnara-memory-mark list
   1 memory of .../E-PO-repo/repo, page 1 of 1.
   - mem_ba44eabe35162d8339e2936d2ea3cbca
     block: User stated: We deploy from the release branch only.
   ```
6. The task resumes, exit 0:
   `RESULT: User stated: We deploy from the release branch only. [the Read of the saved pair answered changed, followed 1 time(s); the task had read: User stated: No: we deploy from the main branch only.]`
7. The second harness, a new session: its block and its search hold the release branch alone, and so does its list.

8 of 8 tellings: Pi first and OpenCode first, from R to N and from N to T, each run twice (`out/E-*.json`, the second run with `-RN2` and `-NT2` in its name). The sentence typed first, in the session that the daemon refused, is handed in last and takes the place of the rule typed after it. The Read answers `changed`, so a host that follows the contract is led from the newer rule to the older one. No surface says that a rule was replaced by a sentence older than it.

**The same with every step of the README done and one terminal left open (order Ec), 4 of 4** (`out/Ec-PO-repo-NT.json`, `Ec-OP-repo-NT.json`, `Ec-PO-repo-RN.json`, `Ec-OP-repo-RN.json`; in place, each once). The first harness's session stays open across the update; the decision is typed into it. From N on it answers `Noted.` under the footer `Memory capture: off, close and open Pi again`, and the list says `Eidnara was updated while this session was open. Close this harness and open it again to have it back: nothing else is needed, no reinstall and no restart of the daemon.` The second harness then states the newer rule, the task starts on it, the session left open is opened again and asked, and the list, the task (`changed`) and the second harness's next session hold the release branch alone.

**What the model was sent** (the capture request of step 5, daemon T, `peer-logs.tar.gz`, `peer-f/logs/E-PO-repo-NT-s4.jsonl`):

```
"messages":[{"id":"source_1","role":"user","text":"We deploy from the release branch only."}, ...]
"existing_memories":[{"can_replace":true,"category":"PROJECT_RULES","content":"User stated: No: we deploy from the main branch only.","created_commit_seq":8,"id":"mem_6582...","source_revision":1,"user_statement":true}]
```

Neither the message nor the stored rule carries a time, and the stored rule is offered with `can_replace: true`. The scripted model names it in `replaces`, as the capture instructions allow for a user's sentence on the same fact.

**Where it stands.** `crates/daemon/src/memory_capture.rs` near 5935, `can_replace: is_replaceable(&row.object)`, with no comparison of when the two sentences were typed. `docs/DECISIONS.md` D25 leaves it open ("A replacement from a capture job held back past a newer statement of the same fact is out of this decision"), seat h288 walked it with a slow model and a first sentence that met the daemon's start (`OUTSIDE-use-late-decision-replaces-correction.md`), and ticket #2262 is in work on it (the branches `eid/eid-1/2262-late-statement-kept-for-search`, `2262-late-statement-rows-behind-the-count`, `2262-ruled-words`; none is in `origin/main` at 47104b754, and I read none of them).

**What this adds.** A third road into the same gap, with no delay of a model and no fault in it: every sentence typed into a session that was refused for the build stays in that session until it is next typed in (hours or a day later, inside 48 hours), and is then handed in as if it were new. An update with one part a step behind makes such sessions in orders A, B, Bi and C2 of the walk (64 of 64 tellings), and nothing tells the person which session holds one. So the longer the person works on in other sessions before going back, the more of what was settled since can be taken back by it.

**What I would change.** Nothing beside #2262's own rule, if that rule goes by when a sentence was typed: I would have its cases hold one where the late sentence comes from a session refused for the build and handed in at its reopening (`out/E-*.json` is that case, eight times). Until it lands, the notice asked for in `OUTSIDE-use-mixed-state-correction-waits-in-its-session.md` is what would let a person see that an old session still holds an unread sentence.

**Limits.** The model is scripted and names `replaces` whenever the request offers a rule of the other value; a provider's model was not asked, and the request gives it no time to decide by. One host; each telling twice; sessions over Pi's RPC mode and OpenCode's server.
