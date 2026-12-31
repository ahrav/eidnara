OUTSIDE use: where Eidnara is off in an editor's session the person is shown nothing, and the agent is told "internal error" (the seventeenth process; a prototype on the branch)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h450 (use, usability; O5.2), host x86_64, build of the default branch's tip `0c8b9e4804b92669dc511758c4ad47831fb3e77d`, OpenCode 1.19.6, a scripted model. Cells `acp-many`, `serve-many`, `acp-many-proto`, and the first starts of the fourteen cells of the hour and of `acp-cold` and `serve-cold`.

**The README's sentences.** Line 437: "The daemon serves sixteen terminals at once, and several sessions in one OpenCode count as one. A seventeenth runs without Eidnara and says so." Lines 376 to 377: "In either harness a notice says once that a request went out without the project's memory because the daemon was not up yet, and once more when a request carries it again."

**What I did.** One person, one data root, one stored rule ("We always deploy from the branch named ostrava."). Then eighteen editor processes (`opencode acp`) opened one after the other and left open, in each a new session, the message "Good morning.", a search by the tool (`eidnara_search` for "deploy branch") and `/eidnara-status`. The same with eighteen `opencode serve` processes as the control.

**What I saw.**

| process | door | first request, bytes | `<project-memory>`, bytes | Eidnara's tools named | the search's answer to the agent | what the person's client was handed unasked | `/eidnara-status`, bytes of answer |
|---|---|---|---|---|---|---|---|
| 1 to 16 | editor | 51,439 | 485, with the rule | 4 | the stored rule | nothing | 0 (the internal error of `OUTSIDE-use-editor-commands-answer-internal-error`) |
| 17, 18 | editor | 41,280 | 0 | 4 | "Error: Memory hit an internal error; see the plugin log. / The summaries of this session could not be searched." | nothing | 0 (the same internal error) |
| 1 to 15 | `opencode serve` | 52,867 | 485, with the rule | 4 | the stored rule | nothing | 2,297 to 2,299 |
| 16 | `opencode serve` | 52,233 | 0 | 4 | the stored rule | nothing | 2,276 |
| 17, 18 | `opencode serve` | 42,708 | 0 | 4 | the same "internal error" | a toast: "Eidnara memory capture: Capture incomplete. Some facts are not confirmed saved. See Eidnara logs." | 184: "Eidnara Status: Unavailable / Session status is unavailable: managed daemon demand failed: connections_full" |

So in the seventeenth and the eighteenth editor all four capabilities are off (no block, about 10,000 bytes less of Eidnara's text in the request, capture "pending" in the plugin's log), the four tools are still named to the model and fail, and the person is told 0 words: nothing unasked, and nothing when asked, since the status command answers an editor with an internal error. The plugin knows the cause and writes the sentence that a terminal would show, into its log alone (`$TMPDIR/eidnara-<uid>/opencode/eidnara.log`, line 1352 of the cell's copy):

```
[eidnara] Eidnara already serves sixteen terminals, as many as it can, so it is off in this one (connections_full). Close another terminal, wait half a minute, and send your next message here.
[eidnara][ses_...] memory retrieval.query failed as invalid:internal: managed daemon demand failed: connections_full
```

The model is the one party in an editor's session that can say something to the person, and it is told "an internal error; see the plugin log", which names neither the cause nor the cure.

**The first start, the same pattern, smaller.** In each of the seven control cells (`serve-all`, `-cap`, `-sel`, `-sum`, `-edit`, `-none`, `serve-cold`) the first session of a new data root was told once, as a toast: "Eidnara memory: This request went out without the project's memory: Eidnara's daemon is not up yet." In the seven editor cells of the same build and the same steps the client was handed 0 notifications at that moment (the daemon was ready 1.7 to 10.7 seconds behind the first request in both doors). 7 of 7 against 0 of 7. In the cells `acp-cold` and `serve-cold` a daemon that the person had stopped was up again ahead of the first request, 3 of 3 in each door, with the block of 485 bytes: there nothing was missing and nothing had to be said.

**Which sentences the run contradicts.** Line 437, "and says so": in an editor the seventeenth says nothing to the person, and what the agent is told names no cause. Lines 376 to 377, "In either harness a notice says once": not in an editor. The README has the editor's case for two other notices only (lines 848 to 850: "While no terminal that loads Eidnara is connected to OpenCode, as with its desktop, its web page or an editor, both notices stand in the log of the plugin alone").

**Where it stands.** `packages/opencode-plugin/src/shared/host-lifecycle/start-notice.ts`, `CONNECTIONS_FULL_NOTICE` (line 160) and `managedStartNotice` (line 224): the words exist. `packages/opencode-plugin/src/shared/host-lifecycle/unconfirmed-daemon.ts`, `startRefusalOf`: it knows two refusals of a start (`daemon_unconfirmed`, `daemon_silent`) and no `connections_full`, so `packages/opencode-plugin/src/shared/kernel-client/client.ts` (line 644, `this.internal(method, error)`) answers `invalid:internal`, whose sentence in `kernel-client/state.ts` is "Memory hit an internal error; see the plugin log."

**The prototype.** One commit on the branch `eid-outside/eid-1/outside-h450-usability`, `e6ff087866` in the seat's clone ("Prototype: a memory tool names the sixteen-terminal bound where it named an internal error"; 5 files, 41 lines added, 15 removed): `startRefusalOf` reads the code `connections_full` as a state of its own, `unavailable:connections_full`, whose sentence is the start's own notice and a request to say it. The notice's words move from `start-notice.ts` to `unconfirmed-daemon.ts`, beside `startRefusalOf`, and `start-notice.ts` hands them on: in the first form of the commit the memory states imported `start-notice.ts`, and the repository's own test of the packed terminal code ("packed TUI import graph > every reachable module is inside the package") failed on it, since that file reaches `release/host-release.json`. The table of `client.test.ts` ("a start is told by its code and state, on the call that asked and in the pause behind it") has two rows more, which fail on the tip's two source files (run: 108 pass, 2 fail, the table and the vocabulary's test). The repository's TypeScript gate on the commit (`bun run check:repo`, the step "TypeScript" of `ci.yml`, with `scripts/forbid-tool-literals.sh` and the plugin's bundle smokes) ended with status 0 in a second clone: 7,818 tests of the OpenCode plugin, 1,836 of Pi's, 1,085 of the CLI, 1,308 of the end-to-end package and 307 of the scripts, 0 failed. In the seat's first clone two tests of the plugin's logger fail with or without the commit, because the clone's path, `h450.uJaZqH`, holds the letters `Zq` that the test's made-up secret holds; that is the seat's directory and no finding. On the prototype's build (cells `acp-many-proto` on the commit's first form and `acp-many-proto-r2` on its last, the same eighteen editors) the seventeenth and the eighteenth search answered:

```
Error: Memory is unavailable. Eidnara already serves sixteen terminals, as many as it can, so it is off in this one (connections_full). Close another terminal, wait half a minute, and send your next message here. Say this to the user, who may have been shown no notice.
```

and the scripted agent's text, which repeats a tool's answer, carried these words to the editor: 4 of 4 (two processes in each of the two runs), against 0 of 2 on the tip's build. Processes 1 to 15 were as before in both runs.

**What I would change.** (1) The prototype, or its like for every refusal of a start that has a notice: where the daemon is off in the process for a known reason, the memory tools say that reason. (2) The README's line 437 says where "says so" is said: in a terminal, and in an editor, a web page or the desktop in the plugin's log alone, as lines 848 to 850 say of the two waiting notices. (3) The four tools stay named to the model in such a session; the prototype leaves that as it is.

**What a pass leaves open.** One run of eighteen a door, one on the prototype. The model is a script that calls the search when told to and repeats its answer; whether a real model calls a memory tool in such a session, and whether it passes the sentence on, is not shown. An editor that starts one agent process for all its windows reaches the bound later than my eighteen processes do; Pi's terminals and OpenCode's count against the same sixteen. Two things beside the finding, seen and not followed. First, the sixteenth process: in 3 of 4 runs of eighteen (`serve-many`, `acp-many-proto`, `acp-many-proto-r2`; not in `acp-many`) its first request went out without the block (50,823 to 52,233 bytes against 51,439 to 52,867) and with no word to the client; the plugin's log holds for it, at its start, the same lines as for the seventeenth ("a start of the daemon failed: connections_full", `fact start_refused`, the notice "... so it is off in this one", "pass declined: discovery_declined"), and its next calls were served (the search found the rule, the control's status answered 2,276 bytes). So the bound of "sixteen terminals at once" was met one terminal early for one request, in most runs; I did not look for the cause. Second, the prototype does not touch the block-less first request itself.

**Where the records stand.** `outside/h450/out/acp-many.json`, `serve-many.json`, `acp-many-proto.json`, `acp-many-proto-r2.json` (one row a process), `outside/h450/records/acp-many-plugin.log`, `serve-many-plugin.log` and `acp-many-proto-r2-plugin.log`, `outside/h450/records/check2.log` (the gate's run), `outside/h450/rig/many.ts`.
