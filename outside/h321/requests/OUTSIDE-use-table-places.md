OUTSIDE use: the table of places: where a link works in silence, where it is refused and with which words, where the memory goes out of reach, and what two spellings do

## What I need

Nothing. This is an outside seat's result table for the lead (part 3 of 3; the bet's result note names the parts).

## What I have

Seat h321 (use, ergonomics), 30 December 2026, host x86_64; the default branch's tip `5a867a6f5` and the release `eidnara-2026.12.29`, which agree in every row. "Acts" means the acts of parts 1 and 2 in Pi 1.10.0 and OpenCode 1.19.6 (4 persons); "commands" means `eidnara daemon status`, `start`, `eidnara-host status`, `status`, `stop` alone (`rig/probe.sh`, persons `x` and `xr`; outputs in `out/probe/` and `out/probe-rel/`). One run a cell.

| # | the link stands at | run with | what happens | what the person is given |
|---|---|---|---|---|
| 1 | the home directory (the home moved, a link at its old path) | acts | the daemon runs behind the link; every project begins without its memory, the neighbour too; new rules are stored under the new paths | no word in a new session; in an old session one notice ("belongs to another folder"); `workspace show` names the root behind the link |
| 2 | the data home `~/.local/share` | acts | every act passes; the neighbour stands at 3 memories throughout; the store is written behind the link | nothing: no surface names the directory behind the link |
| 3 | the data home, with `~/.local` of mode 0775 | acts | refused before anything is written | `unavailable (data_dir_insecure)`; "Eidnara refuses its data root: there is a directory on the way, and other users can write it. `chmod g-w '<home>/.local'` takes that away. A link on the way must lie in a directory that only its owner can write, so not in /tmp itself."; behind the `chmod` it runs |
| 4 | the data home, the other disk's directory of mode 0777 | commands | refused | "Eidnara cannot use '<the other disk>': other users can write it. `chmod go-w '<the other disk>'` takes that away. ..." |
| 5 | the data home, the other disk's directory of mode 0775 (the person's own group) or 1777 | commands | runs | nothing |
| 6 | the data home, the directory behind the link 101 bytes long | commands | refused | `unavailable (data_dir_too_long)`; "Eidnara's data root '<path>', as it is behind every link, has 101 bytes, and 84 are the most: ... Set XDG_DATA_HOME to a shorter absolute path ..." |
| 7 | the data home, the directory behind the link not there, its mount point writable | acts (Pi), commands | a new, empty data root is made behind the link; the lists are empty; new rules go into the new store | nothing (finding `OUTSIDE-use-disk-not-mounted`); OpenCode itself does not start: `ENOENT ... mkdir '<home>/.local/share/opencode'` |
| 8 | the same, the mount point of mode 0555 | commands | refused | "Eidnara cannot use '<mount point>': EACCES: permission denied, and it has to be open and writable for you. ..." |
| 9 | `~/.local/share/eidnara` | acts | refused on every surface; the store untouched | `wedged (wedged)`, "ENOTDIR: not a directory", `inspect_daemon_process`; lists: "Memory hit an internal error; see the plugin log. (invalid:internal)" |
| 10 | `~/.local/share/.eidnara-coordination`; `eidnara/run` | acts | refused on every surface | `wedged (wedged)`, "A daemon hangs, or one of Eidnara's own directories is not as it has to be." with three directories to look at; the same list words |
| 11 | `eidnara/lifecycle` | commands | refused | as 10; `stop` answers `stopped (already_stopped)`, exit 0 |
| 12 | `eidnara/lifecycle/generations` | commands | `status` reads `stopped`; the start is refused | `stopped (native_payload_invalid)` / `reinstall_eidnara` |
| 13 | `eidnara/host-bootstrap` | commands | refused | `unavailable (data_dir_insecure)`, "... must be a directory and no link ..." (the one text that names the cause) |
| 14 | `eidnara/harness-closures` | commands | `status` reads `stopped`; the start is refused | `stopped (harness_unavailable)` and no further line |
| 15 | `eidnara/model_execution`; `eidnara/sqlite-tmp` | commands | `status` reads `stopped`; the start is refused | `stopped (startup_timeout)` / `inspect_daemon_process` |
| 16 | `eidnara/context` | acts | the start succeeds, the Memory Store never opens; no rule is taken, nothing folds | "daemon is not up yet", then after 60 s "its memory store did not open (storage_unavailable)" with a pointer to the log ("unable to open database file") and to the Memory Store reset |
| 17 | `eidnara/context/kernel`; `kernel/artifacts` | acts | the start succeeds, the session is folded, the Kernel never opens; no rule is taken | "Memory is unavailable while the store opens; it becomes available once opening completes."; `running (kernel_starting)` / `wait_and_retry`, then `kernel_unavailable` |
| 18 | `eidnara/context/kernel/leases`; `eidnara/context/opened-pi` | commands; acts (added 10:43 UTC: `leases` with Pi on the release and OpenCode on the tip, `opened-pi` with Pi on the release) | every act passes; the Kernel's lease file and Pi's records of opened sessions are written behind the link; the README's copy of `context` holds the link in the place of the directory | nothing |
| 19 | the temporary directory (`TMPDIR` names a link) | acts | every act passes; the plugin's log and the summarizer's files lie behind the link | nothing; `doctor` names the log by the link's spelling |
| 20 | the install directory | acts | every act passes, the update too | nothing; `doctor` names the project by the path behind the link |
| 21 | the project `~/work/shop` (moved, a link at its old path) | acts | the project begins without its memory; the neighbour keeps its 3; `delete-memory` by the directory answers `done` and deletes nothing of the nine | as 1 |
| 22 | `~/.local/share/search-admission` (an installed search admission; added 10:40 UTC) | commands; a Pi session on the tip | the daemon runs and reads `running (healthy)`; ranked search is off, the lists and the rules as on any day | the agent's search: "Memory: the fused search route is unavailable (records_unreadable); results come from the legacy snapshot scan."; `eidnara-host search status`: `"admission":{"reason":"records_unreadable","state":"refused"}`, "admission closed: runtime-manifest.json could not be read: managed directory component"; no line in `eidnara daemon status` |

**Where the product fails.** No place lost or damaged what was stored: in every refused place the store kept its size and time, and the neighbour workspace was never written by an act on the project. The failures are of telling: rows 9 to 17 (12 places with 7 texts for one cause, finding `OUTSIDE-use-link-refusal-words`), row 7 (a new store with no word), and rows 1 and 21 for a new session.

**Where it works on the far side of the link and says nothing.** Rows 2, 5, 18, 19 and 20. Row 2 is the one that matters: it is the supported way and no document names it (finding `OUTSIDE-use-documents-for-another-disk`).

**Where two spellings of one path make two workspaces of one.** Not where both spellings exist at once: the data root by its link, by the directory behind it and with a trailing slash is one daemon and one store (`out/probe/two-spellings-of-the-root.txt`); a project by its link and by the directory behind it is one workspace, with the root behind the link (rows 1 and 21; `out/probe/orphan-delete-o.txt`). Two workspaces of one project arise in time: the path before the move and the path behind the link. The first keeps the memory and can be named by no directory while the link stands; the second starts empty.

**The refusals with their words** are in the fourth column word for word, in full in finding `OUTSIDE-use-link-refusal-words` and in parts 1 and 2 (N2, N3, N4, X1 to X5).

**The source's statement O2.6** (a workspace's memory can be created, archived, transferred and deleted without touching another workspace), as this bet met it: created, yes in every place that runs; archived and restored, by the README's copy of the whole `context` alone, since neither build has an archive or a restore of one workspace (`eidnara-host workspace` takes `erase-record`, `delete-memory` and, on the tip, `show`), and that copy brought the project's 10 memories back in rows 2, 19, 20 and the control, beside a neighbour that read 3 before and behind; transferred, by no command ("no command moves them", README line 335), which is what leaves rows 1 and 21 without their memory; deleted, yes without touching the neighbour, also for the workspace at the old path once a real folder stands there again.

**Limits.** One run a cell, one host, a scripted model; the other disk was a directory of the same file system, so no act crossed a real mount; OpenCode through its server, without its terminal; rows 4 to 6, 8 and 11 to 15 and 18 by the commands alone.
