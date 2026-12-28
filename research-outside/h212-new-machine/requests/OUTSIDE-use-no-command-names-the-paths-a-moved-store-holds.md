OUTSIDE use: on the new machine no command names the paths a store holds memory under, and the two acts that reach that memory both need them

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h212 (use, ergonomics), 28 December 2026, build of the default branch at `7622ca9cf` made and installed by the README's Install steps, Pi 1.10.0, Node.js 24.24.0, x86_64, a scripted model behind the seat's proxy, made-up text. One run, each surface once.

**How this differs from what is filed.** Seat h208's `OUTSIDE-use-copy-serves-first-persons-path-alone` shows that a copied store serves nothing at another path and that four surfaces say "no memory"; it asks for a count "without naming the paths where that would tell too much", since there the store was another person's. Here the store is the person's own, moved to their new machine, and the thing missing is the names: both acts that reach the old memory take a path, and only the person's own recollection of the old machine has it.

**The run.** The new machine holds a whole copy of the old `eidnara/context`: five projects, 155 memories, 5 notes, 20 waiting rows, all under `/.../m1/home/mara/work/<name>`, a home that does not exist here. I asked every surface I could find which projects the store holds:

| Surface | What it named |
|---|---|
| `/eidnara-status` in each of the five new directories | its own new path, `memories 0`, five times |
| `/eidnara-memory-mark list` | its own new path: "... has no memory to list" |
| `eidnara doctor --harness pi` | "Project: .../src/tidewatch. Memory is kept under this path; another worktree or clone has its own." |
| `eidnara daemon status`, `eidnara daemon doctor`, `eidnara daemon status --json` | no project, no count of memories; `retrying 20` |
| `eidnara-host status`, `eidnara review status`, `eidnara review list --project <clone>` | none |
| the daemon's log (`.eidnara-coordination/eidnara.log`) | an old path 0 times |
| the agent's `eidnara_search` | "No results found ... in the memories of .../m2/home/mkessler/src/ledgerbook." |
| `eidnara --help`, `eidnara-host --help` | no command that lists projects |

0 of 8 kinds of surface named an old path or said how many projects the store holds.

**What needs the path.**

1. Being served: a directory at the old path, also an empty one, is given the project's memory (`mkdir -p .../m1/home/mara/work/saltmarsh`, Pi there: `memories 33, 1 by search alone`). So the memory of a repository that was never cloned on this machine is one `mkdir` away, if the person knows the path byte for byte.
2. Taking it out: `eidnara-host workspace delete-memory --workspace any --directory <old path> --operator <id>` answered "delete refused with directory_unresolved; nothing was written" while the path was absent (h208 has this), and `done` for each of the five once I had made five directories at the old paths. The README's sentence "so a project that has moved is named by a directory at its old path" (lines 1233 to 1234) holds only while that directory exists and its path is known.
3. Knowing that nothing of the old machine is served any more: the only check is a session at each old path (`memories 0`), again one directory a project.

A person who kept ten projects for a year and no longer has the old machine cannot list them. A mistyped path is not told from a project that has no memory: an empty directory elsewhere says `memories 0` (of the delete's workspace id the README says, line 1288, "a mistyped one prints `done` too"; a mistyped directory I did not run).

**Where the paths are.** The Kernel store names a project by a digest (`scopes` holds `project:<64 hex>`; `strings` finds the old home 0 times in `kernel.sqlite`). The Memory Store has them in the clear: `transform_session_roots(session_id, project_root, observed_at, session_activity_at)` held 10 rows with the five old roots, `notes.project_path` 5, the change feed 5 (`strings` finds the old home 45 times in `store.db`). So a read that lists the roots the store has seen sessions under, with the count of memories and of waiting rows for each and whether a directory stands there now, needs no new stored data for projects that had a session.

**Counts.** Surfaces that name a path the store holds memory under: 0 of 8. Old paths the person must supply from recollection to be served, to delete or to check: 5 of 5. Rows of the store that hold those paths in the clear: 20.

**What I would change.** One read, as a subcommand of `eidnara` or beside `workspace` in `eidnara-host`, that prints for the user's own store each project root it knows, the number of memories and waiting messages under it, and whether the directory exists; and one line in the empty list and in the doctor that names that command where the store holds memory under other roots. It is the same read that h208's proposal (2) wants as a count; for a person's own store the names are the point. `--directory` of the delete could then take a root that the list printed without the directory having to exist; that is a change of a refusal and wants the owner's word.

Files: `~/research/outside/runs/21-new-status-tidewatch-after-copy.txt`, `21-new-list-tidewatch-after-copy.txt`, `30-new-doctor-tidewatch.txt`, `30-new-daemon-status.txt`, `30-new-daemon-doctor.txt`, `30-new-host-status.txt`, `30-new-review-status.txt`, `30-new-review-list.txt`, `31-new-status-five-projects-after-copy.txt`, `32-new-agent-search-in-empty-project.txt`, `80-new-daemon-status-json.txt`, `91-new-delete-ledgerbook-old-path-absent.txt`, `92-*`, `93-new-delete-*.txt`, `95-new-status-after-deletes.txt`, `shots/n-olds-status.txt`, `shots/typed.log`.
