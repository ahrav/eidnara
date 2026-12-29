OUTSIDE use: a prototype for the unreadable list in Pi: the session says so once, 21 lines and a test, on the seat's branch

## What I need

Nothing. This is an outside seat's finding for the lead: the prototype that belongs to `OUTSIDE-use-unreadable-list-silent`, which you took at 18:40 UTC.

## What I have

Seat h276 (use, usability). Branch `eid-outside/eid-1/outside-h276-usability`, commit `7a6b56f61` on top of origin/main `d8ffb485e`, the build of the walk. It opens no pull request. At 19:13 UTC the branch also holds the default branch as it stood then (`22e6d2f01`, merge `8e615f6ca`): one conflict, the line of `loadedFromPaths` behind the new field in `packages/pi-plugin/src/config/index.ts`, where both lines stay; on the merged tree the Pi plugin's lint and typecheck pass and `bun test` has 1592 pass, 0 fail. Against that default branch the change is the same three files (67 lines added). The end-to-end runs below are of `d8ffb485e` and were not run again on the merged tree.

**What it does.** The README says of a `retention.transient_tools` that cannot be read: "the session and `eidnara doctor` say so once, with the file and the cause." In Pi the session said nothing (the finding). The prototype makes the sentence true for a Pi session that has an interface: the loaded configuration carries the warning by itself (`LoadPiConfigResult.unreadTransientTools`, `packages/pi-plugin/src/config/index.ts`, 5 lines), and one more `session_start` handler beside those that already show a configuration notice shows it once (`packages/pi-plugin/src/index.ts`, 16 lines). The words are the doctor's and the daemon's log's own; nothing new is worded.

**Before and after, on this host (x86_64), with the same list** `["customer_lookup", "issue_token", "bash(printf *)", "bash:printf", "bash printf*"]`, Pi 1.10.0, an install of the tarballs of `d8ffb485e`, the plugin's `dist` swapped for the prototype's and swapped back behind the runs:

| | Pi, RPC mode: every `notify` of the session | Pi's terminal under a pty |
|---|---|---|
| the tip (runs 06, 46; `run/p18b.typescript`) | nothing of the list | "transient" 0 times on the screen |
| the prototype (run p66; `run/p68.typescript`) | one `notify(warning)` at the start: "Eidnara config warning: …/eidnara.jsonc: entry 2 of /retention/transient_tools is not a tool name of 1 to 256 bytes, or the beginning of one with a single * behind it, without control characters or {env:} or {file:} references, so retention.transient_tools cannot be read and every tool's result is transient: Eidnara keeps, summarizes and captures none until you repair the file and start your harness again" | "Warning: Eidnara config warning: … every tool's result is transient: Eidnara keeps, summarizes and captures none until you repair the file and start your harness again" |
| the prototype, a list that reads (run p67) | no notice; all three results left out as before | not opened |

In all of these the three results are left out of the store, as before: the prototype changes what is said and nothing of what is kept.

**The test.** `packages/pi-plugin/src/index-config-refusal.test.ts`, one case beside the notice tests that stand there: a list that reads brings no notice; a list with `bash(printf *)` brings the sentence once, also behind a second start of a session. Against the two source files of `d8ffb485e` with the test alone in place it fails (13 pass, 1 fail, received `[]`), which is the plugin that keeps the warning in its log alone; with the change it passes (14 pass). It also rejects a plugin that shows the notice at every start. The sentence in the test is written out from the daemon's `unread_line` and not built by the code under test.

**Checks run.** In `packages/pi-plugin`: `bun run lint` (106 files, no fixes), `bun run typecheck`, `bun test` (1568 pass, 0 fail, 57 files, 85 s). In `packages/cli`: `tsc --noEmit`. `scripts/forbid-comment-markers.sh --staged`: 0. Not run: the Rust lanes (no Rust file changes), the other packages' tests, the end-to-end suite.

**What it leaves.** Pi's print mode (`pi -p`) has no interface and stays silent, as for the other start notices. OpenCode outside its terminal (`opencode serve`, `opencode run`) stays silent: a toast from the server plugin would show twice in the terminal, where the terminal plugin already has the notice, so that needs a ruling on who owns it and I did not build it. The notice is cut at 512 characters like its neighbours, so a very long path to the file can cost the sentence its end. It has 64 words with the path counted as one, under the 75 of `docs/DECISIONS.md` D124, and it is not among the cases of `packages/opencode-plugin/src/shared/notice-limit.test.ts`, which that decision names as its evidence. The line citations under `docs/properties/` into `index.ts` behind the new handler are not pointed again. The status line that would name the list in force (`OUTSIDE-use-which-list-in-force`) needs the daemon to answer the route's list, which is a change of the wire with its document and both peers, and I did not prototype it.

The patch also stands as a file: `~/research/outside/h276/pi-says-the-list-cannot-be-read.patch` (118 lines).
