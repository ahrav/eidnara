OUTSIDE use: the moved project starts empty with no word of the 111 memories at its old path, any folder put at that path is given them, and OpenCode's old session there ends a turn in silence

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h210 (use, usability), bet "I have not touched this project for three months"; build `61e637ee4` installed by the README's steps, Pi 1.10.0, OpenCode 1.19.6, x86_64; the run is described in `OUTSIDE-use-gone-paths-given-as-current`. Task 8 of the bet: bring the project's memory to the state of the repository, for the project at a new path. With every harness closed I ran `mv …/work/saltmarsh …/work/harbour/saltmarsh` (the daemon ran on). The old path's memory then held 111 rows: 92 that can enter the block, 18 stale, one tool failure.

**At the new path.**

| surface | typed | answer |
|---|---|---|
| the doctor | `eidnara doctor --harness pi` | `Project: …/work/harbour/saltmarsh. Memory is kept under this path; another worktree or clone has its own.` · `Summary: PASS 10 / WARN 0 / FAIL 0` |
| Pi, new session | `pi`, a first typed line | request 377 holds no `<project-memory>` rule (0 of 92); footer `eidnara: 3K (2%) · on` |
| Pi | `/eidnara-status` | `Counts: 0 history_segments · memories 0` · `Memory of …/work/harbour/saltmarsh` |
| Pi | `/eidnara-memory-mark list` | `…/work/harbour/saltmarsh has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list.` and how to state a rule |
| Pi | `pi -c` | Pi keeps its sessions by folder (`sessions/--…-work-saltmarsh--/` holds the 12 of the old path, `…-work-harbour-saltmarsh--/` those made since the move); run at the new path once sessions stood there, `pi -c` continued the newest of the new folder, not the session of 27 September |
| OpenCode | `opencode session list` | the three sessions of the old path, by the repository's first commit |
| OpenCode, the old session | `opencode -s ses_f1bb…`, then a typed line | the sidebar reads `Memories 111, 19 by search alone` · `Count of …/work/saltmarsh` and the foot line shows the old path; the typed line gets an empty `▣ Build · Claude Haiku 4.5 (US)` and no answer; no request reached the proxy. OpenCode's log: `PlatformError: NotFound: FileSystem.realPath (…/work/saltmarsh) (cause: Error: ENOENT: no such file or directory, lstat '…/work/saltmarsh')`. Neither OpenCode nor Eidnara put a word on the screen. |

No surface names the old path, counts what stands under it, or says that this repository was known elsewhere. The README does say it ("A project that is moved or renamed … begins without its statements; they stay in the store, no command moves them"), and seats h146 and h169 found the empty start; I add three things.

**1. Any folder at the old path is given the old memory.** With the project gone from there, I ran `mkdir …/work/saltmarsh` (an empty directory, no repository) and opened Pi in it: `/eidnara-memory-mark list` answered `111 memories of …/work/saltmarsh, page 1 of 23.` and the first request (379) held 92 of my rule sentences. That is the README's sentence "A new project at the path of an earlier one is given the earlier one's statements" at its plainest: the memory of the project that moved away is given to nobody until something else stands at its old path, and then to that. It is also the only way I found to read the old rules at all once the folder has moved: put a folder there.

**2. What bringing the memory over costs.** No command. By hand: make a folder at the old path, read 23 pages there (23 typed lines) or move the project back for the reading, then state every rule again at the new path. I typed five lines of three rules (15 rules, 12 s by the driver); a new session there held those 15 and the scripted agent ran `make verify` from them and passed. The other 77 rules would be 26 more lines of three, not typed. Each restated rule is recorded as of today: the day it was first stated (31 July to 19 September) does not come along. The 111 rows at the old path stay; the README's `eidnara-host workspace delete-memory … --directory` is the one command for them, not run here.

**3. OpenCode's old session.** It opens at the new path by its id, binds the old path's memory, and its first turn dies on OpenCode's own `realPath` of the folder that is gone. The fault is OpenCode's, the silence is both programs'. Eidnara's sidebar could say here what its README says of this case ("A session that began in another folder can be refused in this one … Eidnara says so"): it said nothing, and showed the count of the other folder as this one's.

**What I would change.** (1) Where a session's project has no memory and the store holds a project whose path no longer exists and whose repository is the same (first commit, or remote), say so once: `No memory under this path. 111 memories stand under …/work/saltmarsh, which is gone: /eidnara-memory-mark adopt …/work/saltmarsh moves them here.` Seat h172 prototyped the identity; the sentence and the command are what a returning person lacks. (2) Until then, `/eidnara-memory-mark list --path OLD` to read another path's rows without a folder there. (3) A project whose path is gone is given to no new folder at that path without a word: at least the notice that today's young-checkout line gives (`Memory is kept by path: anything that was stated at this path before then …`), which showed for the empty folder only because it was made today.

**Limits.** One run, one move, one host. I did not run the delete, a second move, or a new OpenCode session at the new path. The checkout's `.git` was made on this host today, so the young-checkout line also showed at the old path throughout; at the new path it did not, because no memory stood there.

Files on `eid-outside/eid-1/outside-h210-usability` under `research-outside/h210-three-months/`: `runs/t8-doctor-pi-new-path.txt`, `shots/t8-pi-newpath-status.txt`, `runs/t8-pi-newpath-list.txt`, `runs/t8-pi-oldpath-emptydir-list.txt`, `shots/t8-oc-old-at-new-path-open.txt`, `shots/t8-oc-old-at-new-path-after.txt`, `runs/t8-opencode-log-lines.txt`, `shots/t8-pi-newpath-check.txt`, `shots/t8-pi-continue-at-new-path.txt`, `shots/typed.log`.
