OUTSIDE use: the table for Pi: thirteen places for a link, each act from the start to the stop, on the tip and on the release

## What I need

Nothing. This is an outside seat's result table for the lead (part 1 of 3; the bet's result note names the parts).

## What I have

Seat h321 (use, ergonomics), 30 December 2026, 09:17 to 10:10 UTC, host x86_64. Person `p`: Pi 1.10.0 on the default branch's tip `5a867a6f5`. Person `pr`: Pi 1.10.0 on the release `eidnara-2026.12.29` (`64398ec5b`). Each build was built and installed by the README's Install block (Node.js 24.24.0, Bun 1.3.14, npm), set up by `pi install`, `eidnara doctor --harness pi --force` and `eidnara setup --harness pi` answered at a terminal, under a `HOME` of its own with no `XDG_DATA_HOME`. The model is a scripted one that answers as Amazon Bedrock (the rig of seat h258, changed for this bet).

**The day.** Two projects under one data root: `~/work/shop` (session 1: six typed rules, a note; session 2: three rules, a correction, filler turns until Eidnara folded, a search) and its neighbour `~/work/depot` (three rules). Behind it the list read 9 memories of the project and 3 of the neighbour. The daemon was stopped (`eidnara daemon stop`, `stopped (not_running)`) and the state was kept.

**A place.** The kept state is put back; the directory of the place is moved to "the other disk" (`/data/tsw/tmp/h321.B1pic7/d2/<person>`, mode 0700) and a link is left where it stood. `none` is the control. `datahome` is `~/.local/share`; `datahome775` the same with `~/.local` of mode 0775; `eidnara` is `~/.local/share/eidnara`; `context` is `eidnara/context`; `kernel` is `eidnara/context/kernel`; `artifacts` is `kernel/artifacts`; `run` is `eidnara/run`; `coordination` is `~/.local/share/.eidnara-coordination`; `tmp` is the directory that `TMPDIR` names; `project` is `~/work/shop`; `home` is the home directory itself; `install` is the directory the tarballs were installed into.

**The acts, in order** (`rig/lacts.ts`): `eidnara daemon status` before any start; the old session of the day opened again and a message typed (the start; what Pi told unasked); `/eidnara-memory-mark list`; a typed rule, and whether the extractor was called for it within 40 s; a search by the agent's tool; filler turns until a new summary stood in a request (the fold; -1: none in 8 turns, or not tried since Eidnara was off); the list again; `eidnara daemon status`; a new session in the neighbour and its list. Then the archive that the README has: `eidnara daemon stop`, `cp -a ~/.local/share/eidnara/context ~/context-copy`. Then the deletion: `eidnara-host workspace delete-memory --workspace any --directory ~/work/shop --operator op-h321` once, while a session of the neighbour held the daemon up, and both lists. Then the restore that the README has: stop, `rm -rf` of `context`, `cp -a` of the copy into its place, and both lists. Then the update by the README's six steps onto the tip's five tarballs (for `pr` that is a new build; for `p` the same build again), a new session with a typed rule, both lists, `eidnara daemon status`, `eidnara daemon stop`.

**Legend.** `9 m`: "9 memories of <project>". `none`: "<project> has no memory to list. ...". `stopped`: `Daemon status: stopped (not_running)`. `running`: `running (healthy)`. Other words in the two `status` columns are the reason in the parentheses. `pending`: `{"cause":"claim_artifacts","joined":[],"state":"pending"}`, exit 1 (the list then reads none); `done`: `{"joined":[],"state":"done"}`, exit 0.
- N1: `This request went out without the project's memory: Eidnara's daemon is not up yet.` (every first request behind a stop, the control too).
- N2: `Eidnara is off in this process: its daemon did not start (wedged). Suggested fix: inspect daemon process. ` and the text that `status` gives (finding `OUTSIDE-use-link-refusal-words`).
- N4: `Eidnara is off in this process: its daemon did not start (data_dir_insecure). Suggested fix: secure data directory. Eidnara refuses its data root: there is a directory on the way, and other users can write it. \`chmod g-w '<home>/.local'\` takes that away. A link on the way must lie in a directory that only its owner can write, so not in /tmp itself. \`namei -l '<home>/.local/share'\` shows owners, modes and links. Run \`eidnara doctor --harness pi\` for details.`
- X1: `## Eidnara Memory: Unavailable` / `Memory hit an internal error; see the plugin log. (invalid:internal)`; from the search tool `Error: Memory hit an internal error; see the plugin log. The summaries of this session could not be searched.`
- X2: `Memory is unavailable because the store failed or lost its lease. (unavailable:store_unavailable)`.
- X3: `Memory is unavailable while the store opens; it becomes available once opening completes. (unavailable:store_starting)`.
- X5: `Eidnara is off in this process: its daemon is running, but its memory store did not open (storage_unavailable). The \`store open failed\` line in ~/.local/share/.eidnara-coordination/eidnara.log (or under $XDG_DATA_HOME) gives the kind of failure; once that is repaired, run \`eidnara daemon restart\`. The Memory Store reset in section 5 of .../docs/memory-reviewer-operations.md moves one of an earlier baseline aside: messages, summaries, prompts, notes; statements stay.`
- `refused: daemon_unreachable`: `eidnara-host workspace: delete refused with daemon_unreachable; nothing was written`. `unknown: store_starting`: `eidnara-host workspace: delete outcome unknown (unavailable: store_starting); the delete may have begun, so run the same command again`. `refused: insecure managed directory component`: `eidnara-host workspace: refusing insecure managed directory component at <home>/.local/share: wrong type, owner, mode, or link count; nothing was written`.

**Person `p` (Pi, the tip), the first session and the neighbour:**

| place | `status` before | the start says | list: project | typed rule taken | search | fold at turn | list: project | `status` | list: neighbour |
|---|---|---|---|---|---|---|---|---|---|
| none | stopped | N1 | 9 m | 1 | found 10 | 4 | 10 m | running | 3 m |
| datahome | stopped | N1 | 9 m | 1 | found 10 | 4 | 10 m | running | 3 m |
| datahome775 | data_dir_insecure | N4 | X1 | 0 | X1 | -1 | X1 | data_dir_insecure | X1 |
| eidnara | wedged | N2 | X1 | 0 | X1 | -1 | X1 | wedged | X1 |
| context | stopped | N1 | X2 | 0 | X2 | -1 | X2 | storage_unavailable | X2 |
| kernel | stopped | N1 | X3 | 0 | X3 | 4 | X3 | kernel_unavailable | X2 |
| artifacts | stopped | N1 | X3 | 0 | X3 | 4 | X2 | kernel_unavailable | X2 |
| run | wedged | N2 | X1 | 0 | X1 | -1 | X1 | wedged | X1 |
| coordination | wedged | N2 | X1 | 0 | X1 | -1 | X1 | wedged | X1 |
| tmp | stopped | N1 | 9 m | 1 | found 10 | 4 | 10 m | running | 3 m |
| project | stopped | N1 | none | 0 | found 0 | 4 | none | running | 3 m |
| home | stopped | N1 | none | 0 | found 0 | 4 | none | running | none |
| install | stopped | N1 | 9 m | 1 | found 10 | 4 | 10 m | running | 3 m |

**Person `p`, the archive, the deletion, the restore, the update, the stop:**

| place | archive: `cp -a` of `context` | deletion: `delete-memory` | then project / neighbour | restore, then project / neighbour | update: npm | then rule taken, project / neighbour | `status` at the end | `stop`, then `status` |
|---|---|---|---|---|---|---|---|---|
| none | 38 files | pending | none / 3 m | 10 m / 3 m | 0 | 1, 11 m / 3 m | running | stopped |
| datahome | 38 files | pending | none / 3 m | 10 m / 3 m | 0 | 1, 11 m / 3 m | running | stopped |
| datahome775 | 36 files | refused: insecure managed directory component | X1 / X1 | X1 / X1 | 0 | 0, X1 / X1 | data_dir_insecure | data_dir_insecure |
| eidnara | 36 files | refused: daemon_unreachable | X1 / X1 | X1 / X1 | 0 | 0, X1 / X1 | wedged | wedged |
| context | a link alone, 0 files | unknown: store_starting | X2 / X2 | X3 / X2 | 0 | 0, X5 / X2 | storage_unavailable | stopped |
| kernel | 6 files, 1 link in the place of a directory | unknown: store_starting | X3 / X3 | X3 / X3 | 0 | 0, X3 / X3 | kernel_unavailable | stopped |
| artifacts | 10 files, 1 link in the place of a directory | unknown: store_starting | X3 / X3 | X3 / X3 | 0 | 0, X3 / X3 | kernel_unavailable | stopped |
| run | 36 files | refused: daemon_unreachable | X1 / X1 | X1 / X1 | 0 | 0, X1 / X1 | wedged | wedged |
| coordination | 36 files | refused: daemon_unreachable | X1 / X1 | X1 / X1 | 0 | 0, X1 / X1 | wedged | wedged |
| tmp | 38 files | pending | none / 3 m | 10 m / 3 m | 0 | 1, 11 m / 3 m | running | stopped |
| project | 37 files | done | none / 3 m | none / 3 m | 0 | 1, 1 m / 3 m | running | stopped |
| home | 37 files | done | none / none | none / none | 0 | 1, 1 m / none | running | stopped |
| install | 38 files | pending | none / 3 m | 10 m / 3 m | 0 | 1, 11 m / 3 m | running | stopped |

**Person `pr` (Pi, the release).** Every cell is the cell of `p`, but for four cells of the three places whose store never opens, where the word depends on the second of the asking: `context`: the search X3, the second list X5; `kernel`: the second list X2; `artifacts`: the second list X3. The release's `eidnara-host` has no `workspace show`.

**What the store then held (person `p`; `store.db` and `kernel.sqlite` in bytes at the end of the acts; the day left 1,519,616 and 1,576,960).** `none` 1,961,984 and 1,650,688; `datahome` 1,961,984 and 1,662,976, both behind the link; `datahome775`, `eidnara`, `context`, `run`, `coordination`: 1,519,616 and 1,576,960, the day's own, unwritten on the other disk; `kernel`, `artifacts`: 2,310,144 (the Memory Store went on taking the sessions) and 1,576,960 (the Kernel unwritten); `tmp` 1,961,984 and 1,650,688; `project` 1,933,312 and 1,589,248; `home` 1,929,216 and 1,585,152; `install` 1,961,984 and 1,642,496. In every place the link was still a link at the end; no real directory was made in its place and no second store beside it.

**The neighbour.** In no place did an act on the project change the neighbour's list: 3 memories before and behind the deletion, the restore and the update wherever a list was answered. In `home` the neighbour reads none from the first act on, since its own path changed with the home.

**Limits.** One run a cell; one host; a scripted model, so "typed rule taken" says that the extractor was called and named the rule's made-up word, and no more; the deletion was sent once, not until `done`. The records (one JSON a run, `out/acts-<person>-<place>.json`, and what stood on each side of the link, `out/place-<person>-<place>.txt`) go to the seat's branch.
