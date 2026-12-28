OUTSIDE use: `delete-memory --directory <a package>` deletes the whole repository's memory, leaves the package's own, and names neither

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h214 (use, usability), bet "My repository is a monorepo". Build: default branch at `d46840105`, made and packed by the README's Install steps, Pi 1.10.0 and OpenCode 1.19.6, x86_64 Linux; a scripted model behind the seat's proxy; made-up text; the seat's own data root. One run.

**The person.** Works in OpenCode inside the package `packages/ingest` of the repository `~/work/orchard` and wants that package's memory gone (tasks 5 and 7: correct the rules of one package alone; clear what a package left behind). What the product has told them:

- `eidnara doctor --harness opencode`, run in a package (`~/research/outside/runs/t0-doctor-webui-oc.txt`, `t3-doctor-reports-oc.txt`): "Project: /data/tsw/tmp/h214.paKp8r/h/work/orchard/packages/web-ui. Memory is kept under this path; another worktree or clone has its own."
- `/eidnara-memory-mark list` in an OpenCode session in a package names the package: "3 memories of /data/tsw/tmp/h214.paKp8r/h/work/orchard/packages/web-ui, page 1 of 1." (`shots/t5-oc-webui-list.txt`)
- README, "Deleting one project's memory": "`eidnara-host workspace delete-memory --workspace <id> --operator <id>` erases every memory of one workspace ... for the memory of a project that a harness works in add `--directory` in the same way. The directory alone then says whose memory is deleted, and the id is not read, so check the directory before you run it."

They check the directory: it is the one that `doctor` and the list name as the project. With every session closed:

```
$ cd ~/eidnara-install
$ node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host workspace delete-memory --workspace any --directory ~/work/orchard/packages/ingest --operator nora
{"cause":"claim_artifacts","joined":[],"state":"pending"}
eidnara-host workspace: the memories that the delete took have their text replaced in the store; with the cause records memories or waiting messages can be left, and with another cause a file that the cause names may still hold a text; a delete does not reach ...
exit 1
$ (the same command again, as the README says for that cause)
{"joined":[],"state":"done"}
eidnara-host workspace: the delete is applied; it does not reach the stored history and prompt text of a session, the project's notes, a stored source message, a page that an earlier build freed, or a copy of a waiting message's text in a gap of the Memory Store's file
exit 0
```

(`runs/t5-delete-memory-ingest.txt`, `t5-delete-memory-ingest-again.txt`.) What a new session at each place was given before and after (`runs/t5-delete-memory-of-one-package.txt`):

```
before delete-memory: pi root seq=228 holds: [p1 p3 p5 p6 p10 p11 p12 o1 p13 p14 p15 p16 o16 ]
after delete-memory --directory packages/ingest: pi root seq=230 holds: []
after: pi packages/web-ui seq=232 holds: []
after: opencode packages/ingest (the package whose memory was to go) seq=235 holds: [o5 ]
after: opencode root seq=238 holds: []
```

**Count.** 13 of 13 statements that the repository's sessions were being given are gone (of the 18 that the list showed, five were marked stale before): everything typed in Pi anywhere in the repository and in OpenCode at its root, of all packages. 1 of 1 statement of the package that was named is still there and still given ("In this package every parser raises a ParseFault and never returns None."; `/eidnara-memory-mark list` in `packages/ingest` afterwards: "1 memory of .../packages/ingest, page 1 of 1.", `shots/t5-oc-ingest-after-delete-list.txt`). `/eidnara-memory-mark list` at the root: ".../work/orchard has no memory to list" (`shots/t5-pi-root-after-delete-list.txt`). "There is no way back."

**What the surfaces said.** The command printed no path, no project and no count: `{"joined":[],"state":"done"}`. Nothing in its two lines tells a person that the directory they gave was resolved to another one. The same build's `doctor` calls that directory the project.

The README does have the rule, one section earlier, under "Erasing one memory": "The project is the Git worktree root that holds the directory, or the directory itself outside a repository. So the command does not reach what OpenCode captured in a session started below a checkout's root". For `erase-record` that reads as a limit ("does not reach") and it behaves as one: `erase-record --workspace any --directory ~/work/orchard/packages/web-ui --key mem_8a7cf9dfd1005f5ae7be2b8d55eeb97e --operator nora`, with an id from that package's own list, answered "no memory of that workspace or project has that key; nothing was written", exit 1 (`runs/t5-erase-record-oc-webui.txt`). For `delete-memory` the same rule is not a limit: it deletes something else. "Deleting one project's memory" has "in the same way" and "check the directory" and no word that a directory below a checkout's root means the checkout.

**Two more runs of the same command** (`runs/t6-delete-memory-old-path.txt`, `runs/t8-delete-memory-nested.txt`, `runs/t8-delete-memory-nested-after.txt`). With the old path of the package that `git mv` had moved away, `--directory ~/work/orchard/packages/billing`: "delete refused with directory_unresolved; nothing was written", exit 1; so what OpenCode left at that path is out of the command's reach twice over (the README's "a project that has moved is named by a directory at its old path" needs the directory made again, and then it names the checkout). With a directory inside the nested repository, `--directory ~/work/orchard/packages/vendor-kit/src`: `done` at the second run, the nested repository's block empty afterwards (seq 752) and the outer repository's 52 statements untouched (seq 754). So the rule is "the checkout that holds the directory", and the command says so nowhere in its answer.

**Also: no way for the task itself.** By the documents no command deletes or erases what OpenCode stored for a directory below a checkout's root. The one way I found is `/eidnara-memory-mark explicit_reject ID` and the same line again with `--yes`, for each statement, in an OpenCode session started in that directory (`shots/t5-oc-ingest-reject.txt`, `t5-oc-ingest-reject-yes.txt`: "The memory's text stays in the store and is hidden from every read while the memory is rejected."), which hides it and erases nothing; once the directory is deleted or moved (finding `OUTSIDE-use-moved-renamed-split-package-and-its-rules`) the folder has to be made again to reach it.

**Where in the code.** `eidnara-host workspace` resolves `--directory` as a Bind with `existing_project` (README) to the Git worktree root: `crates/daemon/src/bin/eidnara-host.rs` (the `delete-memory` arm at line 546, the answer printed near lines 1030 and 1059), `crates/portable-gateway/src/delete.rs`, and the root rule `mapped_root` in `crates/portable-gateway/src/identity.rs` (line 166); the answer's JSON has `state`, `cause` and `joined` alone.

**What I would change.** (1) Print what was resolved before anything is written and in the answer: the project's path as resolved and the number of memories taken (`{"project":"/home/you/repo","memories":18,...}`), and refuse, or ask for a `--yes`, where the resolved root is not the directory that was given. (2) Let `--directory` name the memory OpenCode keeps for a directory below a checkout's root (one more flag, or the directory itself where such a memory exists), so that the README's "For one project alone" holds for the projects that `doctor --harness opencode` prints. (3) One sentence in "Deleting one project's memory": "a directory inside a checkout means the whole checkout".
