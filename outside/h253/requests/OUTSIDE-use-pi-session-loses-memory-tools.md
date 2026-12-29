OUTSIDE use: a Pi session opened once without Eidnara never gets the four memory tools back, and nothing says so

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h253 (use, ergonomics), host x86_64, build of `origin/main` at `41b0d4e7b56d7a339232f9f8d60012d9511bbec8` installed by the README's Install block, Pi 1.12.0 (`@earendil-works/pi-coding-agent`) under Node.js 24.24.0, over `pi --mode rpc`, behind a scripted model that logs each request's tool list. Three persons with Pi (p1, p2, p3), each with a HOME, a data root, an install directory and a repository of its own. No code changed. Rig and records: branch `eid-outside/eid-1/outside-h253-ergonomics`, `outside/h253/`.

**What I saw.** A session that Pi opens one time while the Eidnara plugin does not load is, from then on, given `todowrite` alone of Eidnara's five tools, also once Eidnara is back: `eidnara_search`, `eidnara_memory`, `eidnara_note` and `eidnara_reduce` are not in the model's request, in that session, at every later opening. A new session in the same folder has all five. No notice, no line of `/eidnara-status`, and no line of `eidnara doctor` says it; the plugin's log says the opposite.

The plugin "does not load" in each way that the README itself gives a person:

1. `"enabled": false` in the user file and out again ("Turning Eidnara off", step 2: "Turn it on by changing the file"). Run `out/followup-offon-p1.json`, one new session, four openings:

| opening | user file | tools in the model's request |
|---|---|---|
| 1, new session | Eidnara on | `read,bash,edit,write,eidnara_search,eidnara_memory,eidnara_note,eidnara_reduce,todowrite` |
| 2, same session | `"enabled": false` | `read,bash,edit,write` |
| 3, same session | key taken out again | `read,bash,edit,write,todowrite` |
| 4, a new session | as 3 | `read,bash,edit,write,eidnara_search,eidnara_memory,eidnara_note,eidnara_reduce,todowrite` |

   At opening 3 the request was 11,426 bytes, at opening 4 it was 20,905. The memory block is the same in both (one message of 3,197 characters), and so is the system text's length (3,334), so the agent still reads the stored rules. What is missing are the four tools with their descriptions.
2. Eidnara taken out and put back: the plugin out of Pi alone by `pi remove` (p1), README "Taking Eidnara out" steps 1 to 4 (p2), with "Removing what Eidnara stored" (p3). Behind each, the week's long session was opened once without the plugin, then Eidnara was put back by the README's install steps (`pi install`, `eidnara doctor --harness pi --force`, `eidnara setup --harness pi`) and the session opened again. In 3 of 3 the request then listed `read,bash,edit,write,todowrite`; the new session opened right after listed all nine. Before the way out the same session had listed all nine (label `week-s2-more` of each peer log).
3. The install directory gone for one opening (p2, `out/followup-dirgone-p2.json`): Pi opens the session with no error and no notice though `settings.json` names a package that is not there, lists `read,bash,edit,write`, and writes the removal into the session file (10:47:35, `toolsRemoved: todowrite`, the one tool of Eidnara's that this session still had). I did not put Eidnara back behind this one. The update steps pass through this state: step 4 has the person remove `node_modules` before `npm install`, and "To upgrade into another directory, run `pi remove` with the old path first".

It does not heal. p1's long session, a second opening with Eidnara back (`out/followup-tools-p1.json`): `read,bash,edit,write,todowrite` again. Behind it:

- `/eidnara-status`: "Memories: 21", "**Memory:** Capture is on: Eidnara takes in what you say in this session for memory." No word of a tool.
- `eidnara doctor --harness pi`: `Summary: PASS 9 / WARN 0 / FAIL 0`; no line holds the word "tool".
- the plugin's log, `$TMPDIR/eidnara-1001/pi/eidnara.log`, at that opening: `[eidnara][pi] registered tools: eidnara_search, eidnara_memory, eidnara_note, todowrite, eidnara_reduce; registered /todos`.

So the person who asks the agent in that session to remember, to note or to look something up gets an agent that cannot, and every surface of the product reads as in order. Counts: 4 of 4 sessions that were opened once without the plugin and then again with it (the long sessions of p1, p2 and p3, and p1's off-and-on session), 0 of 4 healed by a later opening, 0 of 3 surfaces that name it.

**Why.** Pi 1.12.0 writes the session's tool set into the session file and restores it at each opening. The session file of p1's off-and-on run holds three system messages: 10:55:23 `toolsAdded` the nine; 10:55:26 `toolsRemoved: eidnara_search, eidnara_memory, eidnara_note, eidnara_reduce, todowrite`; 10:55:28 `toolsAdded: todowrite`. Pi's `_restoreToolsFromTranscript` (`dist/core/agent-session.js` lines 1522 to 1553 of the package) says: "Tools the branch ever added or removed. Removed tools stay inactive." `todowrite` alone returns because the plugin registers it later than the others, at `session_start` (`packages/pi-plugin/src/tools/index.ts`, `registerEidnaraTools`: `if (opts.isLoading) pi.on("session_start", () => registerTodowrite(pi))`), and Pi activates a tool that registers behind the restore; the other four register while the extension loads (`pi.registerTool` at lines 85, 99, 112 and 131 of that file) and fall under the restore.

**The cure I found, which no document gives.** `pi --session <file> --tools +eidnara_search,+eidnara_memory,+eidnara_note,+eidnara_reduce` once: the request lists all nine, and the next plain opening keeps them (p1, labels `tools-plus` and `tools-after-plus`). I found it in Pi's source; `pi --help` says of `--tools` only "Only +name/-name entries add to or remove from the defaults".

**Where it stands.** `packages/pi-plugin/src/tools/index.ts` (the four registrations at load); `packages/pi-plugin/src/index.ts` line 866 to 870 (the log line that reads as all well); the status and the doctor (`packages/cli/src/commands/doctor-pi.ts`) have no check of the session's active tools. README "Turning Eidnara off", "Taking Eidnara out" step 4 ("A later install finds what Eidnara stored and uses it again") and the update steps say nothing of the sessions.

**What I would change.** One of two, the lead's to weigh. (a) Say it where the person looks: at `session_start`, where a tool that the plugin registered is not among Pi's active tools (`pi.getActiveTools()` against the names it registered), one notice and one line of `/eidnara-status` that names the tools and the `--tools +name` line; and one sentence in "Turning Eidnara off". (b) Take the road that `todowrite` already takes: the run shows that a tool registered at `session_start` comes back by itself (4 of 4), so the four registered there return too. What (b) must not do is bring back a tool that the person took out on purpose with `--tools -name` or `--exclude-tools`; `hostKeepsTool` in the same file already asks Pi's registry for that.

**Limits.** Pi 1.12.0 alone, in RPC mode; one run a cell; the scripted model does not call a missing tool, so what the agent says to "remember this" in such a session was not run. Pi 1.10.0 and 1.11.0, which the README also names, were not run.
