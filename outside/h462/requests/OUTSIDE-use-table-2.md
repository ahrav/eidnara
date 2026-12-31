OUTSIDE use: table, part 2 of 2: setup, the sessions at the provider, the prototype, Pi, and the sentences of the documents

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h462 (use, ergonomics; O5.3). Build `origin/main` at `77cc66a2066f25e6b247a503f3099ffd30109e1d`, x86_64, OpenCode 1.19.6, `@tarquinen/opencode-dcp` 3.2.2, Pi 1.10.0. Records on the branch `eid-outside/eid-1/outside-h462-ergonomics` under `outside/h462/` (`s/`, `r/`, `m/<state>-proto*/`, `proto/`, `pi/`).

### A. `eidnara setup --harness opencode` at a pseudo-terminal, in a fresh home

`s-run.sh <state>`: "Choose a summarizer model", `anthropic/claude-haiku-4-5`, then Enter at every question, but where the row says yes. "In effect" is `opencode debug config` in the session's directory straight behind setup; "plugin" is its log at that start.

| state | what stands before setup | setup says of compaction and conflicts | exit | in effect behind it | plugin |
|---|---|---|---|---|---|
| s00 (control) | nothing | "OpenCode compaction.auto=false and compaction.prune=false (Eidnara folds; OpenCode's compaction would interfere)" | 0 | auto false, prune false | on |
| s05 (control) | user's `opencode.json`: auto true, prune true | the same line; both conflicts named | 0 | auto false, prune false | on |
| s06 (control) | `proj/opencode.json`: auto true | the same line, and "Disabled auto-compaction" (it wrote `proj/opencode.json`, which no line names) | 0 | auto false, prune false | on |
| s01 | `proj/opencode.json`: auto true, prune true; setup run in `proj/packages/app` | the same line; "No additional conflict changes were needed"; "Read back: ... opencode.jsonc → compaction.auto=false, compaction.prune=false" | 0 | auto true, prune true | on |
| s04 | `~/.opencode/opencode.json`: auto true | the same three lines | 0 | auto true, prune false | on |
| s03 | `opencode plugin @tarquinen/opencode-dcp@latest` run in `proj/packages/app`; setup run there, Enter | no question on DCP; "No additional conflict changes were needed"; "Verify with: eidnara doctor" | 0 | DCP loads beside Eidnara | on |
| s08 | the same, the questions answered yes | no question on DCP | 0 | DCP loads beside Eidnara | on |
| s09 | `opencode plugin -g @tarquinen/opencode-dcp@latest` | "Found conflicting plugin"; yes; "Removed opencode-dcp from plugin list" | 0 | Eidnara alone in `plugin_origins`; `tui.json` still lists DCP | on |
| s02 | user's `opencode.json` lists `oh-my-opencode`, no OMO file; Enter (no) | "Skipped automatic conflict fixes ..."; "For oh-my-opencode without a config file, add `disabled_hooks` (...) to its config, then rerun setup." | 1 | no `compaction` key (OpenCode's default, on) | off |
| s07 | the same; yes | "OpenCode compaction.auto=false and compaction.prune=false (Eidnara folds; ...)"; "Conflicts remain after the automatic fixes; Eidnara stays disabled until they are resolved"; summary "Fold authority: Eidnara folds" | 1 | auto false, prune false | off |

s01, s04, s03 and s08 end with a second editor in effect and Eidnara on; s07 ends with OpenCode's compaction off and Eidnara off under the heading "Eidnara folds".

### B. Sessions at the provider

Real OpenCode 1.19.6 sessions over the repository's runner (mock provider, fixture daemon, `fixture/deterministic` summarizer, `execute_threshold_percentage` 65). The scripted provider counts a request at a quarter of the bytes of its messages plus 2,000. `packages/e2e-tests/outside-h462/two-editors.ts` and `prune.ts`; one arm differs from its control by one file of OpenCode's or one plugin entry. "Fold" is a request that holds a summary of Eidnara's (`## n-m ·`).

| run | arm | what differs from the control | plugin's log at the start | main requests | with a fold | what else the provider got | pass lines `applied=true` |
|---|---|---|---|---|---|---|---|
| large-19500, twice | control | | enabled | 11 | 6 | | 11 of 11 |
| | above-auto | `proj/opencode.json` auto true, session below (a06) | enabled | 12 | 1 | 1 compaction call of OpenCode's own, 112,435 bytes; behind it 0 of 5 requests with Eidnara's fold, 5 of 5 with OpenCode's summary | 12 of 12, 11 of 11 |
| | root-auto | the same file, session at the root (a04) | disabled due to conflicts | 0 | 0 | OpenCode alone compacts | no pass |
| large-12000 | control, above-auto | as above | enabled | 11, 11 | 6, 6 | 0 compaction calls in both: the two arms are equal | 11 of 11 |
| dcp-path, twice | control | | enabled | 11 | 6 | `<session-history>` part in 11 of 11 | 11 of 11 |
| | dcp-path | DCP 3.2.2 by `file://` path behind Eidnara (b04) | enabled | 11 | 0 | DCP's `compress` beside Eidnara's tools in 11; `<session-history>` part in 0; from the fold on 6 of 6 requests open with an assistant's message | 11 of 11 |
| dcp-more, twice | above-dcp | DCP by name in `proj/.opencode/opencode.json`, session below (b14) | enabled | 11 | 0 | the same as dcp-path: 0 with the part, 6 of 6 open with an assistant's message | 10 of 10 |
| | dcp-first | DCP by path ahead of Eidnara | enabled | 11 | 6 | the part in 11 of 11, DCP's tags and tool beside it | 10 of 10, 11 of 11 |
| probe-info, twice | a plugin behind Eidnara that writes down what it is handed | no second editor | enabled | 11 | 6 | Eidnara's two injected messages have an `info` of `role` and `sessionID` alone in 11 of 11 requests | 10 of 10, 11 of 11 |
| dcp-shim, twice (the prototype's build) | dcp-renamed | a copy of DCP under another package name behind Eidnara | enabled | 11 | 0 | as dcp-path: the part in 0, 6 of 6 open with an assistant's message | 10 of 10, 11 of 11 |
| | dcp-shim | the same, with a plugin between the two that adds `id` and `time.created` where a message lacks them | enabled | 11 | 6 | the part in 11 of 11, DCP's tool beside it | 11 of 11 |
| prune, twice (200,000 window, 8 tool calls of 48,000 bytes) | control | | enabled | 18 | not counted | 0 tool outputs cleared | 17 of 17 |
| | above-prune | `proj/opencode.json` prune true, session below (a07) | enabled | 18 | not counted | "[Old tool result content cleared]" in 4 requests; 4 of 8 outputs cleared at the end; last request 198,309 bytes against 391,154 | 17 of 17 |

The three cases in which the first half of O5.3 was not met, each with Eidnara's log saying `applied true` for every pass and no line about the other editor: `above-auto` (a fold applied, then the history advanced by OpenCode's compaction one request later), `dcp-path` and `above-dcp` (the fold's removal reached the model, its summary did not, 0 of 6 requests), `above-prune` (four tool outputs that Eidnara served were cleared by OpenCode).

### C. The prototype on the branch, against the same states

Two commits: the conflict check reads OpenCode's project files above the session's directory and `~/.opencode/` (`cbe649f793`), and it knows a package named by its path by the name in its `package.json` (the commit behind it). `m-run.sh <state> proto` and `proto2`; "tip" is the row of part 1.

| state | second editor | tip: doctor, plugin | prototype: doctor, plugin | `doctor --force` wrote | behind it |
|---|---|---|---|---|---|
| a06, a07, a12 | project file above the session's directory | pass, on | conflict named, off | `proj/opencode.json`, `proj/.opencode/opencode.json` | off in effect, doctor passes |
| a10, p01, p02, p10 | `~/.opencode/opencode.json` | pass, on | conflict named, off | `~/.opencode/opencode.json` | off in effect, doctor passes |
| p04 | file above, no checkout | pass, on | conflict named, off | `proj/opencode.json` | off in effect, doctor passes |
| b06, b11, b14 | DCP by name in a file above | pass, on | conflict named, off | the file that lists it | DCP gone, doctor passes |
| b08 | DCP in `~/.opencode/opencode.json` | pass, on | conflict named, off | `~/.opencode/opencode.json` | DCP gone, doctor passes |
| c03 | oh-my-opencode in a file above | pass | three hooks named | nothing (no OMO file; request `OUTSIDE-use-doctor-circle`) | three hooks named |
| b04 | DCP by `file://` path | pass, on | conflict named, off (second commit) | user's `opencode.jsonc` | DCP gone, doctor passes |
| c04 | a `package.json` named `oh-my-opencode` at a `file://` path | pass | three hooks named (second commit) | | |
| b05 | a file in `plugins/` | pass, on | pass, on | nothing | stays: no name to know it by |
| p06 | user's file auto true, `~/.opencode` auto false: off in effect | conflict named, off | pass, on | nothing | |
| a00, a04, a16, b01, b10, p03, p11 (controls) | | as in part 1 | the same | the same | the same |

At the provider with the prototype's plugin: `above-auto` 0 of 14 requests with Eidnara's tools ("disabled due to conflicts: OpenCode auto-compaction is enabled"), `above-dcp` 0 of 12, `dcp-path` 0 of 12 ("disabled due to conflicts: opencode-dcp plugin is installed"), and in neither DCP arm a request that opens with an assistant's message (`r/proto-large-19500/`, `r/proto-dcp/`, `r/proto2-dcp-path/`). Checks of the first commit: the plugin's suite 7,825 pass, 2 skip, 0 fail; the CLI's 1,082 pass, 3 skip, 0 fail; typecheck, lint, comment check. The second commit's checks stand in the result note.

### D. Pi

`eidnara doctor --harness pi` in a scratch home whose `settings.json` lists Eidnara's package, a second package of mine that cuts every request to its newest six messages, and Pi's own `"compaction": {"enabled": true}` (`pi/doctor-second-package.txt`): "PASS No conflicting Eidnara entries in Pi packages[]", "INFO Other Pi extensions registered: <W>/pruner", and no line on Pi's own compaction. Doctor has no notion of a second editor in Pi: the one check is for a second entry of Eidnara's own. The README says as much in one sentence ("In Pi an extension that writes into your first prompt is not noticed either") and seat h416 has what such a package does to the report. No session was run here.

`eidnara setup --harness pi --dry-run` in the same home has no line on Pi's own compaction or on the second package either (`pi/setup-dry-run.txt`).

### E. The sentences of the documents, held against the runs

| sentence | where | runs | verdict |
|---|---|---|---|
| "while both are on, Eidnara is off in OpenCode" | README line 226 | a06, a07, a10, a12, p01, p02, p04, p10; sessions `above-auto`, `above-prune` | contradicted: both on, Eidnara on, in 8 states and 2 sessions |
| "When Eidnara compaction is on (the default), setup also turns off OpenCode's native `compaction.auto` and `compaction.prune`." | `packages/cli/README.md` lines 47 to 48 | s01, s04 | contradicted: setup wrote `false` to the user's file and OpenCode ran with `true` |
| "Read back: ... opencode.jsonc → compaction.auto=false, compaction.prune=false" and "Compaction: OpenCode compaction.auto=false and compaction.prune=false" | setup's screen | s01, s04 | contradicted by `opencode debug config` in the same directory |
| "PASS No conflicts detected (compaction, DCP, OMO hooks)" | doctor's screen | the 14 rows of part 1 | contradicted by `opencode debug config` |
| "Fold authority: Eidnara folds" | setup's summary | s07 | contradicted: the plugin's log at the next start says disabled |
| "PASS No conflicts detected (compaction, DCP, OMO hooks) — OpenCode's native compaction folds (compaction.auto=true)" | doctor's screen | e02, e03 | contradicted: `opencode debug config` in the same directory shows `"auto": false`, and nothing compacts the session |
| "Run 'doctor --force' to repair these conflicts" | doctor's screen | c01, c02, b09, a09 | not kept: `--force` wrote 0 files in 4 of 4 |
| "A conflict fix that you accept here, with `doctor --force` or in OpenCode's dialog can edit a file in your own directory too" | `packages/cli/README.md` lines 43 to 45 | a04, a05, a08, a11, b10, b13, g04, s06 | holds, and leaves out that it edits the project's file and the file that `OPENCODE_CONFIG` names |
| "a `@tarquinen/opencode-dcp` plugin entry removed" | README line 1549 | b12, b13, s09 | holds by the letter; the entry in `tui.json(c)` stays |
| "Then check OpenCode's effective configuration with `opencode debug config`, run in the directory and environment it starts with" | README lines 1552 to 1553 | all | holds, and is the one check that showed every passed state; it prints no `compaction` for a default and `"plugin": []` behind a repair (a02, b10, b13) |
| "Where a fix takes opencode-dcp out or turns off hooks of oh-my-opencode, Enter means no, and Eidnara stays off in OpenCode until that conflict is gone." | `packages/cli/README.md` lines 54 to 56 | s02 | holds |
| "declining a conflict fix that includes a compaction conflict leaves both fields as they are" | `packages/cli/README.md` lines 52 to 54 | s02 | holds |
| "Compaction check: file-based; the running server's resolved config may differ — `opencode debug config` is authoritative" | doctor's screen | all | holds; it is printed above "No conflicts detected" in the 14 rows, as information |
| "none is found once it was removed, as can happen when ... the harness has made a summary of its own" | README, "Context management" | `above-auto` | the cause was seen (the daemon starts the session over); the search itself was not run |

Fourteen sentences: seven contradicted or not kept, two that hold and leave out what the run showed, four that hold, and one whose cause was seen and whose effect was not run.
