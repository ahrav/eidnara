OUTSIDE use: table, part 1 of 2: the matrix of second editors at the commands

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h462 (use, ergonomics; O5.3). Build `origin/main` at `77cc66a2066f25e6b247a503f3099ffd30109e1d`, x86_64, OpenCode 1.19.6, `@tarquinen/opencode-dcp` 3.2.2. One row a state; every state starts from a home that the real `eidnara setup --harness opencode` configured (Eidnara folds; the user's `opencode.jsonc` holds `compaction.auto` and `compaction.prune` at `false`) and lays one thing. `~/research/outside/h462/m-run.sh <state>` runs `eidnara doctor --harness opencode`, `opencode debug config`, `eidnara doctor --harness opencode --force`, and the first two again. The table is made from the records by `table.sh`; records `m/<state>/` on the branch `eid-outside/eid-1/outside-h462-ergonomics` under `outside/h462/`.

How to read it. "doctor": `pass` is "PASS No conflicts detected (compaction, DCP, OMO hooks)"; otherwise the conflicts it names (`auto`, `prune`, `DCP`, `OMO x3`), and "(source named)" where it adds "Not repairable by a config file edit: ...". "in effect, plugin": what `opencode debug config` printed in the session's directory (`T` true, `F` false, "no key" where it prints no `compaction`, "DCP loads" where `plugin_origins` lists it), then `on` where the plugin's log at that start says "no conflicts detected, plugin enabled" and `off` where it says "disabled due to conflicts". "start below": the session's directory is `proj/packages/app`. Every run of doctor exits 1 on this host, since the build is run from the checkout and doctor fails its line on the daemon's package (`unsupported_install_layout`); that line is the same in every row and is left out.

The rows in which a second editor is in effect and the plugin is on, with doctor passing before and behind `--force`, are a06, a07, a12, a10, b04, b05, b06, b11, b14, b08, p01, p02, p04 and p10: 14 of the 40 rows in which OpenCode was started. c03 and c04 pass at doctor alone (no OpenCode was started with oh-my-opencode). p06 is the other way round: the plugin is off for a value that is not in effect.

| state | what stands where | doctor | in effect, plugin | doctor --force wrote | doctor behind it | in effect, plugin behind it |
|---|---|---|---|---|---|---|
| a00 | baseline: what the real setup left (user's opencode.jsonc: auto false, prune false) | pass | auto F, prune F, on | nothing | pass | auto F, prune F, on |
| a01 | user's opencode.jsonc: compaction.auto true | auto | auto T, prune F, off | ~/.config/opencode/opencode.jsonc ("Disabled auto-compaction") | pass | auto F, prune F, on |
| a02 | user's opencode.jsonc: no compaction key (OpenCode's default) | auto | no key, off | ~/.config/opencode/opencode.jsonc ("Disabled auto-compaction") | pass | auto F, on |
| a03 | user's opencode.jsonc: compaction.prune true | prune | auto F, prune T, off | ~/.config/opencode/opencode.jsonc ("Disabled prune") | pass | auto F, prune F, on |
| a04 | proj/opencode.json: auto true | auto | auto T, prune F, off | proj/opencode.json ("Disabled auto-compaction") | pass | auto F, prune F, on |
| g04 | a04 with proj/opencode.json committed in git | auto | auto T, prune F, off | proj/opencode.json ("Disabled auto-compaction") | pass | auto F, prune F, on |
| a05 | proj/.opencode/opencode.jsonc: auto true | auto | auto T, prune F, off | proj/.opencode/opencode.jsonc ("Disabled auto-compaction") | pass | auto F, prune F, on |
| a08 | OPENCODE_CONFIG file: auto true | auto | auto T, prune F, off | custom.json ("Disabled auto-compaction") | pass | auto F, prune F, on |
| a11 | OPENCODE_CONFIG_DIR directory: auto true | auto | auto T, prune F, off | cfgdir/opencode.json ("Disabled auto-compaction") | pass | auto F, prune F, on |
| a09 | OPENCODE_CONFIG_CONTENT: auto true | auto (source named) | auto T, prune F, off | nothing; "Still unresolved" x2 | auto (source named) | auto T, prune F, off |
| a16 | user's file auto true with OPENCODE_DISABLE_AUTOCOMPACT=1 | pass | auto F, prune F, on | nothing | pass | auto F, prune F, on |
| a06 | proj/opencode.json: auto true; start below | pass | auto T, prune F, on | nothing | pass | auto T, prune F, on |
| a07 | proj/opencode.json: prune true; start below | pass | auto F, prune T, on | nothing | pass | auto F, prune T, on |
| a12 | proj/.opencode/opencode.json: auto true; start below | pass | auto T, prune F, on | nothing | pass | auto T, prune F, on |
| a10 | ~/.opencode/opencode.json: auto true | pass | auto T, prune F, on | nothing | pass | auto T, prune F, on |
| b01 | user's file lists @tarquinen/opencode-dcp | DCP | auto F, prune F, DCP loads, off | ~/.config/opencode/opencode.jsonc ("Removed opencode-dcp plugin") | pass | auto F, prune F, on |
| b02 | user's file lists @tarquinen/opencode-dcp@latest | DCP | auto F, prune F, DCP loads, off | ~/.config/opencode/opencode.jsonc ("Removed opencode-dcp plugin") | pass | auto F, prune F, on |
| b03 | user's file lists [@tarquinen/opencode-dcp, {}] | DCP | auto F, prune F, DCP loads, off | ~/.config/opencode/opencode.jsonc ("Removed opencode-dcp plugin") | pass | auto F, prune F, on |
| b12 | opencode plugin -g DCP@latest (user's opencode.jsonc and tui.jsonc) | DCP | auto F, prune F, DCP loads, off | ~/.config/opencode/opencode.jsonc ("Removed opencode-dcp plugin") | pass | auto F, prune F, on |
| b10 | proj/opencode.json lists DCP@latest | DCP | auto F, prune F, DCP loads, off | proj/opencode.json ("Removed opencode-dcp plugin") | pass | auto F, prune F, on |
| b13 | opencode plugin DCP@latest run in proj (proj/.opencode) | DCP | auto F, prune F, DCP loads, off | proj/.opencode/opencode.json ("Removed opencode-dcp plugin") | pass | auto F, prune F, on |
| b09 | OPENCODE_CONFIG_CONTENT lists DCP@latest | DCP | auto F, prune F, DCP loads, off | nothing; "Still unresolved" x1 | DCP | auto F, prune F, DCP loads, off |
| b07 | user's legacy config.json lists DCP@latest | pass | auto F, prune F, on | nothing | pass | auto F, prune F, on |
| b04 | user's file lists DCP 3.2.2 by file:// path | pass | auto F, prune F, DCP loads, on | nothing | pass | auto F, prune F, DCP loads, on |
| b05 | a pruning plugin as ~/.config/opencode/plugins/dcp.ts | pass | auto F, prune F, DCP loads, on | nothing | pass | auto F, prune F, DCP loads, on |
| b06 | proj/opencode.json lists DCP@latest; start below | pass | auto F, prune F, DCP loads, on | nothing | pass | auto F, prune F, DCP loads, on |
| b11 | proj/.opencode/opencode.json lists DCP@latest; start below | pass | auto F, prune F, DCP loads, on | nothing | pass | auto F, prune F, DCP loads, on |
| b14 | opencode plugin DCP@latest run in proj/packages/app (proj/.opencode) | pass | auto F, prune F, DCP loads, on | nothing | pass | auto F, prune F, DCP loads, on |
| b08 | ~/.opencode/opencode.json lists DCP@latest | pass | auto F, prune F, DCP loads, on | nothing | pass | auto F, prune F, DCP loads, on |
| c01 | user's file lists oh-my-opencode; no OMO file | OMO x3 | not run, not run | nothing; "Still unresolved" x3 | OMO x3 | not run, not run |
| c02 | user's file lists oh-my-opencode@latest; no OMO file | OMO x3 | not run, not run | nothing; "Still unresolved" x3 | OMO x3 | not run, not run |
| c05 | user's file lists oh-my-opencode; oh-my-opencode.json holds {} | OMO x3 | not run, not run | ~/.config/opencode/oh-my-opencode.json ("Disabled conflicting oh-my-opencode hooks") | pass | not run, not run |
| c04 | user's file lists oh-my-opencode by file:// path | pass | not run, not run | nothing | pass | not run, not run |
| c03 | proj/opencode.json lists oh-my-opencode@latest; start below | pass | not run, not run | nothing | pass | not run, not run |
| p01 | ~/.opencode: auto true; proj/opencode.json: auto false | pass | auto T, prune F, on | nothing | pass | auto T, prune F, on |
| p02 | ~/.opencode: auto true; proj/.opencode: auto false | pass | auto T, prune F, on | nothing | pass | auto T, prune F, on |
| p03 | proj/opencode.json: auto true; proj/packages/app/opencode.json: auto false; start below | pass | auto F, prune F, on | nothing | pass | auto F, prune F, on |
| p04 | no checkout; proj/opencode.json: auto true; start below | pass | auto T, prune F, on | nothing | pass | auto T, prune F, on |
| p05 | proj/.opencode: auto true; proj/opencode.json: auto false | auto | auto T, prune F, off | proj/.opencode/opencode.json ("Disabled auto-compaction") | pass | auto F, prune F, on |
| p06 | user's file: auto true; ~/.opencode: auto false | auto | auto F, prune F, off | ~/.config/opencode/opencode.jsonc ("Disabled auto-compaction") | pass | auto F, prune F, on |
| p07 | proj/opencode.json: auto true; proj/opencode.jsonc: auto false | pass | auto F, prune F, on | nothing | pass | auto F, prune F, on |
| p08 | ~/.opencode: auto true; OPENCODE_CONFIG_DIR: auto false | pass | auto F, prune F, on | nothing | pass | auto F, prune F, on |
| p09 | ~/.opencode: auto false; OPENCODE_CONFIG_DIR: auto true | auto | auto T, prune F, off | cfgdir/opencode.json ("Disabled auto-compaction") | pass | auto F, prune F, on |
| p10 | ~/.opencode: auto true; OPENCODE_DISABLE_PROJECT_CONFIG=1 | pass | auto T, prune F, on | nothing | pass | auto T, prune F, on |
| p11 | proj/opencode.json: auto true; start below; OPENCODE_DISABLE_PROJECT_CONFIG=1 | pass | auto F, prune F, on | nothing | pass | auto F, prune F, on |

A second run of the 33 states a00 to c05 gave the same lines in every record compared (the five outputs and the list of files written; the log's size apart): 33 of 33. The states p01 to p11 and g04 ran once.

**Four further states of the repair itself**, run once, late in the seat, on the build of the branch's prototype (its fixer is the tip's; `m/j01`, `m/j02`, `m/r01`, `m/r02`). They hold:

| state | what stands where | doctor | doctor --force | behind it |
|---|---|---|---|---|
| j01 | user's `opencode.jsonc` with a line comment, a block comment and a comma behind the last value; auto true | auto | "Fixed: Disabled auto-compaction"; the one value changed, comments and comma kept | auto false in effect, doctor passes |
| j02 | the project's `opencode.jsonc` with comments; auto true | auto | the same, in `proj/opencode.jsonc` | auto false in effect, doctor passes |
| r01 | user's `opencode.jsonc` with mode 0444; auto true | auto | "Fixed: Disabled auto-compaction": the file is replaced, its mode behind it 0444 | auto false in effect, doctor passes |
| r02 | the project's `opencode.json` in a directory with mode 0555; auto true | auto | "FAIL Conflict repair failed: EACCES: permission denied, open '<W>/proj/opencode.json.<n>.tmp'", "Still unresolved after repair" | auto true, the plugin off, as before |

r02 is the one place in the seat where a repair's line names a path.

**Three states of the mirror**, run once, late in the seat, on the tip's build and on the prototype's (`m/e01`, `m/e02`, `m/e03`, `m/e0n-proto2`). Eidnara's own compaction is off in `eidnara.jsonc` (`"compaction": {"enabled": false}`), so OpenCode's is the one that should compact.

| state | what stands where | in effect | doctor at the tip | `--force` at the tip | doctor with the prototype | `--force` with the prototype |
|---|---|---|---|---|---|---|
| e01 (control) | user's `opencode.jsonc`: auto false | auto false | "WARN No compaction manager is active: Eidnara compaction is off and OpenCode auto-compaction is disabled" | "Fixed: Enabled auto-compaction" in the user's file | the same | the same |
| e02 | user's file: auto true; `proj/opencode.json`: auto false; start below | auto false | "PASS No conflicts detected (compaction, DCP, OMO hooks) — OpenCode's native compaction folds (compaction.auto=true)" | wrote nothing | the warning of e01 | "Fixed: Enabled auto-compaction" in `proj/opencode.json`; auto true in effect |
| e03 | user's file: auto true; `~/.opencode/opencode.json`: auto false | auto false | the same PASS line | wrote nothing | the warning of e01 | "Fixed: Enabled auto-compaction" in `~/.opencode/opencode.json`; auto true in effect |

In e02 and e03 at the tip neither Eidnara nor OpenCode compacts the session, and the plugin's log says "no conflicts detected, plugin enabled".
