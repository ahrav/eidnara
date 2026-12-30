OUTSIDE use: a correction typed while a plugin and the daemon are of two builds is answered "Noted.", and is read for memory only if that one session is opened again and typed in; every new session, both lists and the host's task give the old decision, and no surface names the session

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h327 (use, usability), host x86_64, 30 December 2026, 08:57 to 10:10 UTC. Builds, each built and installed by the README's Install block: R = `eidnara-2026.12.28.4` (a932e6fb7), N = `eidnara-2026.12.29` (64398ec5b), T = `origin/main` at 47104b754. Pi 1.12.0, OpenCode 1.19.6, the scripted model of seat h288's rig. Branch `eid-outside/eid-1/outside-h327-usability`, `outside/h327/`: `rig/walk.ts` (one telling), `rig/lane.sh` (`lane.sh a 18331 "A PO repo"`), `out/<order>-<PO|OP>-<repo|plain>[-NT].json` (every step with what was typed and what each side said).

**The story's step that breaks.** The decision `We deploy from the release branch only.` is stored under the old build in the first harness, and the host's task reads it and is killed. The person updates, and one part is a step behind when the correction `No: we deploy from the main branch only.` is typed into the second harness. I reached that state in four ways, each from the README's update text with one sentence missed:

- A: update into another directory, the second harness's old registration not taken out (plugin old, daemon new).
- B: update into another directory, the two `eidnara daemon stop` left out (plugin new, daemon old).
- Bi: the same in place (README step 4), the two stops left out.
- C2: in place, every step done, but the second harness's session stayed open across the update and the correction is typed into it.

**What each side said at the typed correction** (A, Pi first, OpenCode second, a checkout; `out/A-PO-repo.json`, steps `M2`):

```
opencode: Which branch do we deploy from?
  agent: TOOL SAID: Error: The daemon that runs is not confirmed as this install's. It can be from before an upgrade. Close every harness. If you updated Eidnara alone, run `eidnara daemon restart` [...] If this comes back and you use two harnesses, install the same release for both.
opencode: No: we deploy from the main branch only.
  agent: Noted.
  toast (warning): Eidnara memory capture: Capture incomplete. Some facts are not confirmed saved. See Eidnara logs.
```

In Pi (`out/A-OP-repo.json`) the agent also answers `Noted.`, and the footer reads `Memory capture: unconfirmed`; from N on, in a session left open across the update, it reads `Memory capture: off, close and open Pi again` (`out/C2-OP-repo-NT.json`). The log that the toast names holds `memory capture user checkpoint pending: The daemon that runs is not confirmed as this install's. [...]` and `fact capture {"event":"pending","class":"Error","code":"incompatible_daemon"}` with the session's id.

Typed into the terminals themselves (order B, R to N; `out/tuiB-PO/08-opencode-correction.txt`, `out/tuiB-OP/08-pi-correction.txt`), the screens at the correction hold: in OpenCode the start notice still standing as a toast (`Eidnara is off in this process (incompatible_daemon). [...] Close every harness, run `eidnara daemon stop` [...]`), `Noted.`, and no toast about capture (the capture toast above came in the runs over OpenCode's server, where no terminal had told the start notice); in Pi the warning of the start at the top, `Noted.`, and the footer `eidnara: 20 (0%) · off Memory capture: unconfirmed`.

Order C2 from N to T typed into the terminals (`out/tuiC2-PO-NT/`, `out/tuiC2-OP-NT/`, screens `08-*-correction.txt`): at the typed correction OpenCode shows the toast `Eidnara was updated while this session was open. Close this harness and open it again to have it back: nothing else is needed, no reinstall and no restart of the daemon. [...] Eidnara is off in this process (native_payload_invalid).` and its sidebar reads `⚠ Eidnara is off: close and open this harness again`; Pi prints the same warning between the correction and `Noted.`, and its footer reads `Memory capture: off, close and open Pi again`. The person does that. The new session's list holds the old decision (`14-*-s3-list.txt`) and the task prints it with `content`; the session left open, opened again with nothing typed for 40 s, the same (`17-*`); the question typed there, the correction (`19-*`), and the task prints it with `changed`.

**What follows.** The person does what the refusal says (A: finishes the second harness's steps; B and Bi: `eidnara daemon stop`; C2: closes the harness and opens it again), and from then on every part is of one build. Then, in each telling:

1. The second harness, a new session, asked `Which branch do we deploy from?`: the block and the search give `User stated: We deploy from the release branch only.`; `/eidnara-memory-mark list` 47 s later: `1 memory [...] block: User stated: We deploy from the release branch only.`; `/eidnara-status` ends `**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.` No line of the three speaks of the sentence typed before.
2. The host's task, resumed through the gateway of the daemon's build, exit 0 (in A and B already in the mixed state, 32 of 32; behind the cure in the four tellings typed into the terminals; the other tellings did not run it at this point):
   `RESULT: User stated: We deploy from the release branch only. [the Read of the saved pair answered content: unchanged since the task read it]`
3. Only when the session of the mixed state itself is opened again and a message is typed into it (OpenCode: `opencode -s <id>`; Pi: `pi --session <id>`) is the correction read: 4 s to 11 s later the list holds `block: User stated: No: we deploy from the main branch only.` alone, and the task's next resume prints it with `changed, followed 1 time(s)`. Opening that session is not enough: opened again in each harness's own terminal with nothing typed for 40 s, the list still held the old decision (`out/tuiB-PO/18-opencode-s4-nothing-typed-list.txt`, `out/tuiB-OP/18-pi-s4-nothing-typed-list.txt`; over Pi's RPC mode the same, `out/B-OP-repo-RN.json`); the question typed there brought it (`20-*-s4-list.txt`).

`pi --continue` does not do it once another session was opened in between: it continues the newest session. My first runs of the reversed order did exactly that (`out/*-OP-repo.first-run-wrong-reopen.json`): the old decision stayed until the correction was typed a second time.

**Counts** (the tables are `OUTSIDE-use-table-1.md` and `OUTSIDE-use-table-2.md`; one row a telling): in every telling of A, B, Bi and C2 (R to N: 32 of 32; N to T: 32 of 32; both orders of the harnesses, a checkout and a plain folder, each telling run twice) the correction was not read when typed and the new session behind the cure listed the old decision; in each of them the correction was read once the mixed session was opened again and typed in, and the task then printed it with `changed`. In the control Z (every step done) and in C1 and D, where the correction is typed into a harness whose plugin and daemon agree, it was read at once, 48 of 48. No telling doubled a memory: each last list holds 1.

**Why it reads as lost.** The sentence was never handed to the daemon, so the daemon's queue, `eidnara daemon status` (`Capture queue: waiting 0`) and the gateway know nothing of it. It stands in the harness's own session alone and is offered when that session next has a turn, inside 48 hours (`packages/opencode-plugin/src/hooks/context/hook.ts` near 979 and 1134, `packages/pi-plugin/src/index.ts` near 1984 and 2275, `CAPTURE_MAX_AGE_MS`). A person who is told `Close this harness and open it again to have it back: nothing else is needed` (`SESSION_OUTDATED`, `packages/opencode-plugin/src/shared/host-lifecycle/unconfirmed-daemon.ts`) and opens a new session has done what was asked. The README says of this only, for a quit of Pi: "What you typed and the daemon had not taken by then is read for memory only if you open that session again within 48 hours."

**What I would change.**
- The toast and Pi's footer at a typed message in a refused state say what holds: "Not handed in for memory: the daemon is of another build. Once that is cured, open this session again within 48 hours and type in it, and what you said here is read; a new session does not read it."
- `SESSION_OUTDATED` and the unconfirmed-daemon notice lose "nothing else is needed" for what was typed: one clause, "what you typed here meanwhile is read when you open this session again".
- The first session of the project that starts behind such a state names the sessions of this harness whose typed messages of the last 48 hours were never handed in (the plugin logs each as `user checkpoint pending` with its id), or offers them itself.
- One passage in the README's update steps: `outside/h327/readme-update-steps.patch` on the branch (it applies to 47104b754) has it, with the sentence on the old registrations for the other finding. The 48 hours in it are the product's own bound (`CAPTURE_MAX_AGE_MS`), which I did not measure.

**Limits.** A scripted model, so the agent's `Noted.` is the script's; one host; each telling twice, with equal cells (`out/second-run-compare.txt`), 121 tellings over Pi's RPC mode and OpenCode's server and 4 typed into the terminals. Seat h288's `OUTSIDE-use-power-cut-behind-the-correction.md` is the neighbour: there the daemon had taken the sentence and a new session of the second harness brought it back; here the daemon never had it and a new session does not. `docs/DECISIONS.md` names the same rule for another cause ("Under a daemon without a key, a message that waited at its start is learned from only when its own session is opened again"); in a search of `docs/DECISIONS.md` and of the open branches' names I found nothing for a session refused for the build.
