OUTSIDE use: OpenCode's own update leads to OpenCode 2, where Eidnara's plugin does not load, and nothing of Eidnara's says so

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h258 (use, ergonomics), 29 December, host x86_64. Build: the default branch at `6b2eedd55f0a60c04bc155e449c62652fe15ed71`, built and installed by the README's Install block (eidnara-host SHA-256 `311d9aeb18e3…`), one person with OpenCode 1.19.6 from `npm install -g opencode-ai@1.19.6` (the README's first way), setup run at a terminal, a scripted model behind Amazon Bedrock's name. The person worked a scripted week (fifteen typed rules, a correction, a folded session, a note, a to-do list, a waiting message), then moved the harness alone. Records: `~/research/outside/out/` on the seat's host (and on the seat's branch, see the result note); the rig is `~/research/outside/rig/`.

**What the harness says to a person on the README's release.** Four places, word for word:

- The home screen of OpenCode 1.19.6's terminal, at every start (`out/tui-o-1196.txt`): `~/work/shop:main 1.19.6` and beside it `/update to upgrade to OpenCode 2.0`.
- `opencode upgrade` on 1.19.6 (`out/move-o-5.txt`): `▲ opencode upgrade skipped: 1.19.6 is already installed` / `● OpenCode 2 is available. Upgrade with `opencode upgrade --major``.
- `opencode upgrade 1.19.5` and `opencode upgrade 1.18.35` end with the same line (`out/move-o-1.txt`, `out/move-o-4.txt`).
- `/update` typed in 1.19.6's terminal, then Enter twice (`out/tui-o-1196-update.txt`): a dialog `OpenCode 2.0 is the next major release. Read more about it: https://anoma.ly/notes/opencode-2-0 It contains some breaking changes.` with `Dismiss` and `Upgrade`, then `Installing OpenCode 2.0…`, then `Update successful! A restart is required. Run `opencode` to start OpenCode 2.0.` Behind it `opencode --version` prints `opencode v2.7.0`. Eidnara's own commands stand in the same list that `/update` is picked from (`/eidnara-status Show Eidnara status…`, `/eidnara-memory-mark …`), and no line of Eidnara's stands beside the dialog.

**The move.** By `/update` as above, or by `opencode upgrade --major` (`out/move-o-2.txt`, 8 seconds): `● From 1.19.5 → OpenCode 2` / `◇ OpenCode 2 installed` / exit 0. Behind it `opencode --version` prints `opencode v2.7.0`; the npm package is now `@opencode/cli` and `opencode-ai` is gone from the prefix. 2.7.0 was published at 08:51 UTC today; `https://opencode.ai/update/api/latest/cli/npm` answers `"version":"2.7.0","package":"@opencode/cli"`. On npm, `opencode-ai`'s tag `latest` is still 1.19.6, so a look at the registry alone does not show it.

**What OpenCode 2.7.0 does with Eidnara's plugin.** Its own log, `~/.local/share/opencode/log/opencode.log`, at each start of a server (one line at each start: 23 by the end of the acts at 12:23 UTC, 76 by the end of the seat's runs at 13:14 UTC; beside them only the two lines of `OUTSIDE-use-opencode-2-tool-mode-works` name Eidnara at WARN or ERROR):

```
level=WARN message="failed to load plugin" target=/…/eidnara-install/node_modules/@eidnara/opencode cause="Cause([Fail(PluginModule.LoadError: Plugin must export a default definition with an id and an effect or setup function. (cause: SchemaError(Missing key
  at ["default"]["effect"]
Missing key
  at ["default"]["setup"])))])"
```

OpenCode 2's terminal shows a notice of its own at start (`out/tui-o-270.txt`): `Plugin failed: /…/eidnara-install/node_modules/@eidnara/opencode` / `Run /plugins to view details.` and in the footer `1 plugin failed /plugins`. `opencode run` prints nothing about it. `opencode plugin list` printed `No plugins found` at its first call (12:17 UTC) and from the next call on `ID  VERSION  SOURCE` / `-   local    /…/@eidnara/opencode`, with no word that the listed plugin is not loaded.

**The acts behind the move** (`out/acts-o-r270.json`, each typed line one `opencode run --standalone [--session ID] "<line>"`; every request the scripted model got is in `peer-logs/o/r270-old.jsonl` and `r270-new.jsonl`):

| Act on OpenCode 2.7.0 | What happened | Word to the person |
|---|---|---|
| A new session, a typed message | answered; the request holds no `<project-memory>` block, none of `eidnara_search`, `eidnara_memory`, `eidnara_note`, `eidnara_reduce`, no `todowrite`, and the string "eidnara" 0 times | none |
| State a rule (`…the seed import with the zarquon45 profile…`) | answered "Noted."; no capture call reached the model in 30 s, and none later | none |
| Correct a rule (`zarquon01` to `zarquon65`) | the same: no capture call | none |
| `/eidnara-status` typed | by `opencode run`: sent to the model as a user's text, which answered "Noted.". In OpenCode 2's terminal (`out/tui-o-270-status.txt`): `No matching commands`, and nothing is sent | none in `run`; OpenCode's in the terminal |
| Search (`eidnara_search`) | the scripted agent: `NO SUCH TOOL eidnara_search; tools: edit, glob, grep, question, read, shell, skill, subagent, websearch, write, execute` | the agent's |
| A note of the agent (`eidnara_note`) | `NO SUCH TOOL eidnara_note; …` | the agent's |
| Mark a memory (`/eidnara-memory-mark list zarquon14`) | sent to the model as text, "Noted." | none |
| The old, folded session of the week, 13 typed lines (a message, `/eidnara-status`, a rule, a correction, four long turns, `/compact`, a message, a search, a mark, the to-do list) | each: `Error: Input is too long for requested model.`, exit 1; the request was the session's whole unfolded history, 1,398,657 to 1,399,723 bytes, against the scripted model's bound of 800,000 bytes (a window of 200,000 tokens at four bytes) | OpenCode's, 13 of 13 |

Counts: of 8 requests of the new session, 8 lacked the block, 8 lacked every Eidnara tool, 8 lacked `todowrite`. Of 13 requests of the old session, 13 were refused, and 13 lacked the fold's summaries (on 1.19.6, 1.19.5 and 1.18.35 the same session's 78 requests were 113,239 to 453,934 bytes with 7 to 43 marks of a summary each, and 0 of 78 lacked them). Of 4 statements typed on OpenCode 2 (two rules, two corrections), 0 reached capture; back on 1.19.6, `/eidnara-memory-mark list zarquon44`, `zarquon64`, `zarquon45` and `zarquon65` each list no memory, and a new session's first request still gives `zarquon06` and `zarquon01`, the two rules the person had corrected.

**The old session, and Eidnara's part in it.** `eidnara setup` wrote `"compaction": {"auto":false,"prune":false}` into `~/.config/opencode/opencode.json`, and that stays when the plugin no longer loads. Under it OpenCode 2 made no attempt to shorten: 13 requests, each the whole history. With the key taken out by hand (`out/probe-o-270-compaction-back.txt`, `-back2.txt`), OpenCode 2 sent, behind each refused request, two requests of 162,622 and 162,800 bytes of its own; the scripted model has no summary for OpenCode 2's prompt, so the line still ended in the same error, and what a real model brings there is not established. Seat h253's `OUTSIDE-use-opencode-compact-first-is-refused` met the same wall behind taking Eidnara out by the documents; here the person took nothing out.

**A new session meets the same wall, and here the key decides.** A new session on OpenCode 2.7.0 that grows by 48 KB a turn (`out/long2-r270-long-keyin.json`, `out/long2-r270-long-keyout.json`; `rig/long2.ts`). With `opencode.json` as Eidnara's setup left it: 16 turns answered, the request growing from 21,659 to 761,580 bytes, then `Error: Input is too long for requested model.` at turns 17, 18 and 19 (810,923 bytes and more), and 0 requests of OpenCode's own compaction among the 21. With the `compaction` key taken out and nothing else changed: from turn 9 on (419,004 bytes) OpenCode 2 sends requests of its own compaction ("You MUST summarize the conversation above into a structured summary…"), 18 of 34 requests; the scripted model cannot write OpenCode 2's summary, so from turn 15 the line ends in `Error: Compaction summary did not match the required template`, and what a real model brings there is not established. What is established is the difference: under the setting that Eidnara wrote and no longer serves, OpenCode 2 never starts to shorten a session.

**What Eidnara's own surfaces say on OpenCode 2.7.0.**

- `eidnara daemon status`: `Daemon status: running (healthy)`, 14 lines of 18 with `healthy` and none with another state (the daemon of the 1.19.6 sessions runs on; nothing of OpenCode 2 reaches it).
- `eidnara doctor --harness opencode`, exit 1 (`out/doctor-o-r270-before.txt`): `■ FAIL OpenCode CLI was found at /…/o/g/bin/opencode but could not be executed`, then `◆ PASS Plugin registered in opencode.json (file:///…/@eidnara/opencode)`, `◆ PASS No conflicts detected (compaction, DCP, OMO hooks)`, `◆ PASS TUI sidebar plugin registered in tui.jsonc`, `◆ PASS Daemon check readiness.storage`, `Summary: PASS 8 / WARN 0 / FAIL 1`. The one FAIL names a cause that is not so (the program runs and prints `opencode v2.7.0`, exit 0), and names no release. A finding of its own: `OUTSIDE-use-doctor-opencode-2-could-not-be-executed`.
- `eidnara setup --harness opencode` (the README's step in an update, `out/setup-o-r270.txt`): `◇ OpenCode detected (its version could not be read)` / `▲ The OpenCode version could not be read, so setup cannot check it against OpenCode 1.19.6, the release the daemon's harness closure pins.` / `Continue with setup anyway?` (No is preset) / `Setup cancelled: make `/…/opencode --version` print its version on a line of its own, or put opencode-ai@1.19.6 first on PATH, and try again.`
- The README: no sentence names OpenCode 2, `@opencode/cli` or `opencode upgrade --major` (`rg -i 'opencode 2\b|@opencode/cli|upgrade --major' README.md packages/cli/README.md docs/*.md`: 0 lines). `docs/DECISIONS.md` names the 2.x line once, in passing (line 687, of a sentence that OpenCode writes: "its 2.5.0 writes the same sentence, by a read of the binary"), so the line was known when that record was written; no record decides for or against it, and `docs/ROADMAP.md` has none. The README's table says `OpenCode 1.19.6 | @eidnara/opencode | supported`. Its update section says "An OpenCode of another release … gives the daemon no copy. A daemon that it starts goes on with the copy from before, where there is one, so an upgrade of OpenCode does not stop the folding by itself", which the run contradicts for this upgrade, and "`eidnara doctor --harness opencode` names another release by its version", which it does not do for 2.7.0.

**Where it stands in the code.** `packages/opencode-plugin/src/index.ts` exports the plugin in OpenCode 1's form; OpenCode 2 asks for a default export with `id` and `effect` or `setup`. `packages/cli/src/lib/opencode-helpers.ts` `getOpenCodeVersion` takes a bare version on a line of its own (`standaloneVersion`), so `opencode v2.7.0` reads as no version, and `packages/cli/src/commands/doctor-opencode.ts:509` turns that into "could not be executed". `packages/opencode-plugin/package.json` declares `"peerDependencies": {"@opencode-ai/plugin": ">=1.15.0"}` with no upper bound.

**What I would change, smallest first.**

1. README, "Supported harnesses and platform": a row or a sentence that OpenCode 2 (`@opencode/cli`, what `/update`, `opencode upgrade --major` and OpenCode's install script give today) is not supported, that Eidnara does not load there, and what a person loses by the move: no block, no tools, no capture, a folded session that can no longer be sent, and, while `"compaction": {"auto":false,"prune":false}` stands in `opencode.json`, new sessions that end at the model's window. The README's section on turning Eidnara off already says how to give OpenCode its compaction back; this is one more place that needs it.
2. `eidnara doctor` and `eidnara setup`: read `opencode v2.7.0` as a version and say "This is OpenCode 2.7.0. Eidnara's plugin does not load in OpenCode 2; go back to 1.19.6 as the README says" in place of "could not be executed".
3. The smallest check that would have told of it ahead of the person: one scheduled job that asks the two places a person's harness asks (`https://opencode.ai/update/api/latest/cli/npm` and `npm view @earendil-works/pi-coding-agent dist-tags.latest`), installs what they name, loads the built plugin once against the fixture daemon with a mock turn (the repository's `pi-smoke` does this for Pi 1.10.0), and fails when the first request lacks the block or the tools. It would have been red for OpenCode since 2.0.

**Limits.** One person, one run a cell; OpenCode 2.7.0 alone of the 2.x line; `opencode run --standalone` and two looks at its terminal (the start screen, and `/eidnara-status` typed there); the model is scripted, and its bound of 800,000 bytes stands for a 200,000-token window.
