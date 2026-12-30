OUTSIDE use: the table for OpenCode: thirteen places for a link, each act from the start to the stop, on the tip and on the release

## What I need

Nothing. This is an outside seat's result table for the lead (part 2 of 3; the bet's result note names the parts).

## What I have

Seat h321 (use, ergonomics), 30 December 2026, 09:17 to 10:10 UTC, host x86_64. Person `o`: OpenCode 1.19.6 on the default branch's tip `5a867a6f5`. Person `or`: OpenCode 1.19.6 on the release `eidnara-2026.12.29` (`64398ec5b`). Built, installed and set up as the README says (`eidnara setup --harness opencode` answered at a terminal), each under a `HOME` of its own with no `XDG_DATA_HOME`. OpenCode was driven through its own server (`opencode serve`), so what its terminal alone shows was not seen: of the product's notices I have the toasts and the answers of its commands.

The day, the places, the acts and the legend are those of part 1 (`OUTSIDE-use-table-pi`). What differs in words:
- N1 comes as a toast: `Eidnara memory: This request went out without the project's memory: Eidnara's daemon is not up yet.`
- N3, the one unasked toast in a place whose start is refused: `Eidnara memory capture: Capture incomplete. Some facts are not confirmed saved. See Eidnara logs.` No toast that a client of OpenCode's server is sent names the directory or the link. OpenCode's own terminal does show the start's notice, as Pi does (added 10:50 UTC, one run with the link at `eidnara`, `out/tui-o-eidnara.txt`): `Eidnara is off in this process: its daemon did not start ... Suggested fix: inspect daemon process. Eidnara cannot use '<root>/eidnara': ENOTDIR: not a directory. ... Run \`eidnara doctor --harness opencode\` for details.` `/eidnara-status` answers `Eidnara Status: Unavailable` / `Session status is unavailable: managed daemon demand failed: wedged` (places `eidnara`, `run`, `coordination`) or `Session status is unavailable: managed data directory is insecure` (place `datahome775`), again without the directory; `eidnara daemon status` and `eidnara doctor --harness opencode` give the text with the path.
- X4: `Eidnara Memory: Unavailable` / `The memory request was cancelled before it completed. (cancelled)`.

**Person `o` (OpenCode, the tip), the first session and the neighbour:**

| place | `status` before | the start says | list: project | typed rule taken | search | fold at turn | list: project | `status` | list: neighbour |
|---|---|---|---|---|---|---|---|---|---|
| none | stopped | N1 | 9 m | 1 | found 10 | 1 | 10 m | running | 3 m |
| datahome | stopped | N1 | 9 m | 1 | found 10 | 1 | 10 m | running | 3 m |
| datahome775 | data_dir_insecure | N3 | X1 | 0 | X1 | -1 | X1 | data_dir_insecure | X1 |
| eidnara | wedged | N3 | X1 | 0 | X1 | -1 | X1 | wedged | X1 |
| context | stopped | N1 | X4 | 0 | X2 | -1 | X2 | storage_unavailable | X2 |
| kernel | stopped | N1 | X3 | 0 | X3 | 1 | X3 | kernel_starting | X3 |
| artifacts | stopped | N1 | X3 | 0 | X3 | 1 | X3 | kernel_starting | X3 |
| run | wedged | N3 | X1 | 0 | X1 | -1 | X1 | wedged | X1 |
| coordination | wedged | N3 | X1 | 0 | X1 | -1 | X1 | wedged | X1 |
| tmp | stopped | N1 | 9 m | 1 | found 10 | 1 | 10 m | running | 3 m |
| project | stopped | N1 | none | 0 | found 0 | 1 | none | running | 3 m |
| home | stopped | N1 | none | 0 | found 0 | 1 | none | running | none |
| install | stopped | N1 | 9 m | 1 | found 10 | 1 | 10 m | running | 3 m |

**Person `o`, the archive, the deletion, the restore, the update, the stop:**

| place | archive: `cp -a` of `context` | deletion: `delete-memory` | then project / neighbour | restore, then project / neighbour | update: npm | then rule taken, project / neighbour | `status` at the end | `stop`, then `status` |
|---|---|---|---|---|---|---|---|---|
| none | 36 files | pending | none / 3 m | 10 m / 3 m | 0 | 1, 11 m / 3 m | running | stopped |
| datahome | 36 files | pending | none / 3 m | 10 m / 3 m | 0 | 1, (the rig's connection closed; no answer) / 3 m | running | stopping (stopping) |
| datahome775 | 34 files | refused: insecure managed directory component | X1 / X1 | X1 / X1 | 0 | 0, X1 / X1 | data_dir_insecure | data_dir_insecure |
| eidnara | 34 files | refused: daemon_unreachable | X1 / X1 | X1 / X1 | 0 | 0, X1 / X1 | wedged | wedged |
| context | a link alone, 0 files | unknown: store_starting | X2 / X2 | X2 / X2 | 0 | 0, X2 / X2 | storage_unavailable | stopped |
| kernel | 4 files, 1 link in the place of a directory | unknown: store_starting | X3 / X3 | X3 / X3 | 0 | 0, X3 / X3 | kernel_starting | stopped |
| artifacts | 8 files, 1 link in the place of a directory | unknown: store_starting | X3 / X3 | X3 / X3 | 0 | 0, X3 / X3 | kernel_starting | stopped |
| run | 34 files | refused: daemon_unreachable | X1 / X1 | X1 / X1 | 0 | 0, X1 / X1 | wedged | wedged |
| coordination | 34 files | refused: daemon_unreachable | X1 / X1 | X1 / X1 | 0 | 0, X1 / X1 | wedged | wedged |
| tmp | 36 files | pending | none / 3 m | 10 m / 3 m | 0 | 1, 11 m / 3 m | running | stopped |
| project | 35 files | done | none / 3 m | none / 3 m | 0 | 1, 1 m / 3 m | running | stopped |
| home | 36 files | done | none / none | none / none | 0 | 1, 1 m / none | running | stopped |
| install | 36 files | pending | none / 3 m | 10 m / 3 m | 0 | 1, 11 m / 3 m | running | stopped |

**Person `or` (OpenCode, the release).** Every cell is the cell of `o`, but for four: `context`: the first list X2 and the search X3; `datahome`: behind the update the project's list reads `11 m` and the last `status` reads `stopped` (the two cells where `o`'s run lost its connection to OpenCode's server and asked while the daemon was still stopping).

**Against Pi (part 1).** The same places pass and the same places are refused, with the same words from the daemon and the commands. Three differences: the fold comes at turn 1 in OpenCode and at turn 4 in Pi (the old session is longer there); in a refused place Pi's session names the directory in its first notice (N2, N4), and so does OpenCode's terminal, while a client of OpenCode's server is sent N3 alone; at the first `status` behind the session the Kernel's two places read `kernel_starting` here and `kernel_unavailable` in Pi, since Pi's first session lasts past the 60 s of the Kernel's tries.

**In the places `kernel` and `artifacts`** (the Kernel's directory, or its `artifacts`, behind a link) both harnesses give the same picture: `eidnara daemon start` or the session's start succeeds, the Memory Store opens, the session is folded as on any day, and every act on a memory is answered X3, "it becomes available once opening completes", which never comes. A rule typed then is not taken, and after the one N1 no notice says so. `Daemon status` reads `running (kernel_starting)` / `Remediation: wait_and_retry` for 60 s and `running (kernel_unavailable)` behind them.

**In the places `project` and `home`** the old session, opened at the path that was typed before, is told once: `Another session goes on in a folder that its memory does not belong to, so its messages are not queued for new memory. To save memory in that folder, start a new session there.` (a toast; Pi: `This session's memory belongs to another folder, so its messages are not queued for new memory here. Eidnara can still keep other records of the session for this folder. To save memory here, fork this session.`). `eidnara-host workspace show --directory ~/work/shop` names the root behind the link: `{"memories":0,"kept_for_one_person":0,"state":"open","root":"/data/tsw/tmp/h321.B1pic7/d2/o/shop"}`. `delete-memory` by the same directory answers `done`, exit 0, and the nine memories under the old path stay in the store (finding `OUTSIDE-use-documents-for-another-disk`, sentence 4, has the one way to delete them).

**Limits.** As in part 1. One cell of `o` has no answer by the rig's fault and was not run again.
