OUTSIDE use: a plain directory made today at an earlier project's path is given its 33 memories with no word; the "This checkout was made today" notice comes for a Git checkout alone

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h212 (use, ergonomics), 28 December 2026, build of the default branch at `7622ca9cf` made and installed by the README's Install steps, Pi 1.10.0, Node.js 24.24.0, x86_64, a scripted model behind the seat's proxy, made-up text. One run, each cell once.

**The setting.** A new machine holds a whole copy of the old machine's `eidnara/context` (the README's steps "To take the memory to another machine"). The old machine's five projects lay under `.../m1/home/mara/work/`; none of those paths exists on the new machine.

**What I saw.** Two directories were made on the new machine at two of the old paths, minutes before a session was opened in each:

| Made today at the old path | `/eidnara-status` | `/eidnara-memory-mark list`, pages 1 to 7 |
|---|---|---|
| a clone: `git clone .../tidewatch.git .../m1/home/mara/work/tidewatch` | `memories 33, 1 by search alone`, then "This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block." | the same notice on 7 of 7 pages |
| an empty directory: `mkdir -p .../m1/home/mara/work/saltmarsh` (the repository was not cloned on this machine) | `memories 33, 1 by search alone`, then `HistorySummarizer: idle`; no notice | the notice on 0 of 7 pages |

Both sessions were given the earlier project's rules (the first request at the clone held 32 lines "User stated: ..."; the list at the empty directory showed 33 memories, 32 of them "block: User stated: ..."). The directory that holds nothing of the earlier project, not even its repository, is the one that gets them without the warning.

**Why.** The notice is built from the `.git` entry of the root alone: `ownProjectLines` in `packages/opencode-plugin/src/shared/memory-project.ts` (lines 45 to 49) calls `readGitEntry(root)` and passes `entry?.createdAtMs` to `youngCheckoutNotice` (lines 29 to 38), which returns nothing where that time is undefined. A project outside a repository is a project all the same (README, "Scope and lifetime": "the Git worktree root of its working directory, or that directory outside a repository"), and it has a creation time of its own.

**Where a person meets it.** On a new machine, in a container or behind a restore, a path such as `/work/app` or `/srv/site` is the same on many machines, and a directory made there for another purpose is "a new project at the path of an earlier one" (README line 100). With a repository in it the person is told; without one (a scratch directory, a folder of documents, a project that is not under Git yet) the agent is given another project's rules and nothing says so. In my walk it was the stand-in directory for a repository I had not cloned.

**Counts.** Memories given at a directory made today: 33 of 33 in both cases. Surfaces that said the memories can be older than the directory: status 1 of 1 and list 7 of 7 pages at the clone; status 0 of 1 and list 0 of 7 pages at the plain directory.

**What I would change.** Where the root has no `.git` entry, take the creation time of the root directory itself for the same notice (the comment above `youngCheckoutNotice` already allows for a file system that gives a change time). The words would need "This directory was made ..." in place of "This checkout was made ...".

Files: `~/research/outside/shots/n-oldt-status0.txt`, `n-oldt-list1.txt` to `n-oldt-list7.txt` (the clone), `n-olds-status.txt`, `n-olds-list1.txt` to `n-olds-list7.txt` (the empty directory), `runs/41-new-status-at-old-path-before-first-message.txt`, `runs/61-new-list-saltmarsh-at-old-path-7-pages.txt`, `shots/typed.log`.
