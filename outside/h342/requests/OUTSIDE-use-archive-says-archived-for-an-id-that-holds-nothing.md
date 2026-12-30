OUTSIDE use: the first archive command that the README gives says "archived" for a harness's project and archives nothing of it; two more places where the operator's command stops without a next step

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h342 (use, usability), x86_64, build of the default branch at f5f554ed3 installed by the README's Install block. Data root with two projects that Pi and OpenCode sessions work in; `alpha` holds 2 memories when this starts. The operator has the README alone.

**1. The command as the README's first sentence gives it.** README line 1349: "To take one workspace's memory out of use and keep it, archive it: `eidnara-host workspace archive --workspace <id> --operator <id>`." Nothing in the product tells the operator of a Pi or OpenCode project what its `<id>` is, so the workspace's name is the natural value:

```
$ eidnara-host workspace archive --workspace alpha --operator ops-h342
{"state":"archived","at":"2026-12-30T14:40:27Z"}
eidnara-host workspace: the workspace is archived; its memory is kept and its people are served as with memory off; `workspace restore` ends it
(exit 0)
$ eidnara-host workspace show --workspace any --directory $S/w/alpha
{"memories":2,"kept_for_one_person":0,"state":"open","root":"$S/w/alpha"}
```

The project's memory is open, its sessions are given their block and store new rules; the command's two lines are the same two lines, to the byte but for the time, that the right command prints (`--workspace any --directory $S/w/alpha`, at 14:40:42). The README does warn, three sentences on: "An id under which nothing is stored is archived as well, so read the workspace first with `eidnara-host workspace show`", and `show --workspace alpha` prints `{"memories":0,"kept_for_one_person":0,"state":"open"}`. But the command itself, which knows that the id holds no record and names no project, says "its memory is kept and its people are served as with memory off". What the slip leaves: two commits and two receipts in the Kernel store under the operator's name for an id that never held anything (`cause` "workspace_archive" and "operator's archive or restore of a project"), and two more for the restore that undoes it; `show --workspace alpha` reads `"state":"archived","operator":"ops-h342"` in between. No row of either project changed (147 rows of the neighbour byte-equal).

**2. `--workspace` must be typed though it is not read.** With `--directory` "the directory alone then says whose memory is meant" (README line 1354). Leaving the unread option out:

```
$ eidnara-host workspace archive --directory $S/w/alpha --operator ops-h342
eidnara-host: workspace archive requires --workspace
usage: eidnara-host <command>
  [39 more lines: the whole usage of eidnara-host, 41 lines in all]
(exit 2)
```

The archive paragraph does not say which id to give; "give any id for `--workspace`" stands 130 lines further down, under "Erasing one memory". `show` answers the same way.

**3. A project whose folder is gone.** The case an archive is made for (a team dissolved, its checkout removed). A project `delta` with one rule, its folder removed with `rm -rf`:

```
$ eidnara-host workspace show --workspace any --directory $S/w/delta
eidnara-host workspace: show refused with directory_unresolved; nothing was written
(exit 1)
$ eidnara-host workspace archive --workspace any --directory $S/w/delta --operator ops-h342
eidnara-host workspace: archive refused with directory_unresolved; nothing was written
(exit 1)
```

The word names no next step, and the archive paragraph has none. The way stands under "Erasing one memory" alone ("a project that has moved or was deleted is named by its old path once a directory stands there again; an empty one is enough"): behind `mkdir $S/w/delta`, `show` read `"memories":1` and `archive` printed `"state":"archived"`. Behind `rmdir` of that folder the operator can no longer read the state: `show` is refused with `directory_unresolved` again. And no command lists the projects that a data root holds memory for, so an operator who was not told the old path has no way to find it.

**Where it stands.** `crates/daemon/src/bin/eidnara-host.rs`: `order_memory` and the constant `ARCHIVED` print one line for every archive; the workspace commands' parsing requires `--workspace` ahead of reading `--directory`. README lines 1349 to 1355.

**What I would change.** (a) Where an archive, a restore or a delete names no directory and the id holds no record, the line on standard error says so: "no memory is stored under this id; for a project that a harness works in give `--directory`". (b) The README's archive paragraph leads with the form for a harness's project (`--workspace any --directory <root>`), and the usage error prints the one line of the command in place of the whole usage. (c) `directory_unresolved` at `show`, `archive`, `restore` and `delete-memory` adds "make an empty directory at that path", and the archive paragraph says it.

**Limits.** One host, one run of each command. Records: `~/research/outside/walk.log` (acts 2.0, 2.6 and 2.7), on the branch `eid-outside/eid-1/outside-h342-usability` under `outside/h342/`.

**Replay.** Part 1 walked once more on a fresh data root (`replay.log` beside `walk.log`, part R2): the same two lines and exit 0 for `--workspace alpha`, and `show --directory` read `"memories":2,"state":"open"`.

**At the head of ticket #2270's branch** (`eid/eid-1/2270-intake-under-archive`, 96044ef09, the open change to what an archive takes in; `replay-2270.log`, part R2) the same: the two lines, exit 0, and `show --directory` `"memories":2,"state":"open"`.
