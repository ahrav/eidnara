OUTSIDE use: the hand-over's section does not stand alone: where `eidnara-host` is and how a project whose folder is gone is named stand under "Erasing one memory" alone

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Corrected at 21:12 UTC on 30 December, before any answer: the first form of this finding (20:43 UTC, "a project whose folder is gone cannot be handed over until an empty folder is made at its old path") said that no document names the way round. That was wrong. The README names it, under "Erasing one memory", for the erase. What stands is below; the file keeps its name.

Seat h370 (use, usability), host x86_64 by `uname -m`, for the source's statement O2.6 ("transferred"). Build: the default branch at e39478d2bd6974257ac84d897780a223775d3544, a release build by the README's Install block (`sha256: 21f67d21d13c03862f7e24cdb8cb6e3852cc63c4349b08c10c98a589bb1a7c30`), once as the build alone under data roots of the seat's own and once installed from its five tarballs with Pi 1.12.0.

### What I saw

A person who wants to hand a project's memory to another machine opens the README at "Handing one workspace's memory to another data root" and types its command. Two stops, each with its way on in another section that this one does not point to.

1. The first word. Record G09 of `harness-walk.log`, in the shell of the installed product (the README's install directory, its `node_modules/.bin` on the `PATH`, as the Install section sets it):

```
$ eidnara-host workspace show --workspace alpha --directory $W/alpha; eidnara workspace show --workspace alpha --directory $W/alpha 2>&1 | head -3
stderr: bash: line 1: eidnara-host: command not found
stdout: Unknown command: workspace
  Eidnara CLI
```

The way on stands under "Erasing one memory": "`eidnara-host` is `payload/bin/eidnara-host` in the installed package `@eidnara/host-linux-x64-gnu`; run it with the `HOME` and `XDG_DATA_HOME` that the daemon was started with." "Deleting one project's memory" points there ("Run it as that section says"). The hand-over's section and the archive's paragraph, which the section sends the person to first, name `eidnara-host workspace export`, `archive`, `restore` and `show` with no such word.

2. A project whose folder is gone, which is a common occasion for a hand-over (the checkout was moved to the new machine or removed). The project `p/gamma` held 2 memories; I removed its folder and typed the section's lines. Record X11 of `walk.log`:

```
$ host workspace show --workspace gamma --directory $P/gamma; host workspace archive --workspace gamma --directory $P/gamma --operator op-h370; host workspace export --workspace gamma --directory $P/gamma --operator op-h370 --to $C/p-gamma.mem
stderr: eidnara-host workspace: show refused with directory_unresolved; nothing was written
eidnara-host workspace: archive refused with directory_unresolved; nothing was written
eidnara-host workspace: export refused with directory_unresolved; nothing was written
exit: 1
```

Three refusals of one word, none with a next step. The way on stands, again, under "Erasing one memory", for the erase: "a project that has moved or was deleted is named by its old path once a directory stands there again; an empty one is enough, and where a directory above it holds a `.git`, one that holds an empty `.git` of its own. Remove what you made there once the erase says `done`." It holds for the hand-over's three commands as well. Record X12, an empty folder made at the old path and the same three lines:

```
stdout: {"memories":2,"kept_for_one_person":0,"state":"open","root":"$S/p/gamma"}
{"state":"archived","at":"2026-12-30T20:37:28Z"}
{"records":2,"revisions":2,"retired":0,"kept_for_one_person":0,"left_out":{"hidden":0,"disputed":0,"stale":0,"erased":0,"joined":0,"daemon_written":0},"state":"written"}
exit: 0
```

The file holds both memories (2 of 2 made-up words, 746 bytes). Seat h342 filed the archive's refusal "with no next step" for a folder that is gone; this adds the two other commands of a hand-over and where the next step stands.

Counts: 1 of 1 run of the section's command as written answered "command not found"; 3 of 3 commands refused with the folder gone and 3 of 3 answered with an empty folder at the path; 0 sentences of the hand-over's section, of the archive's paragraph or of the refusals name either way on; both ways on stand in one paragraph under "Erasing one memory".

### What it means for O2.6

Nothing was touched: the neighbours' rows were equal before and behind each of these records. The memory of a project can be archived and transferred only by a person who finds two sentences in the section of another command.

### Where it stands

- README: "Erasing one memory" (the paragraph that begins "There is no way back."), "Deleting one project's memory" ("Run it as that section says"), the archive's paragraph under "Turning Eidnara off", and "Handing one workspace's memory to another data root".
- The refusal's word comes from the route's open for a mapped Bind (`open_for` and `refused_with` in `crates/portable-gateway/src/delete.rs`, used by `show`, `archive`, `restore`, `delete-memory` and `export` alike).

### What I would change

1. One sentence in the hand-over's section and one in the archive's paragraph, as the delete's section has: "Run it as [Erasing one memory] says", or the two sentences themselves.
2. The refusal says what it needs where its word is `directory_unresolved` and a directory was given: "no directory stands at <path>; make one there again (an empty one is enough) or give the path at which the project stands now". The lines of `erase-record` and `show` with that word are held by tests (`crates/daemon/tests/workspace_lifecycle/command.rs`, `show.rs`), so it is a change of those expectations.
3. Longer term, a way to name a project's memory that needs no folder: ticket #2212's list of projects (open branch `eid/eid-1/2212-list-projects`, which I did not read) could print an id that `--workspace` takes.

### What shows it

`~/research/outside/out/walk.log` (X11, X12), `out/harness-walk.log` (G09), `files/p-gamma.mem`; the same under `outside/h370/` on the branch `eid-outside/eid-1/outside-h370-usability`.

### Limits

One host; X11 and X12 typed twice, the second time on a fresh data root (`replay.log`: the same three refusals, then the same three answers), G09 once; a project outside a harness (its 2 memories were seeded for the directory) that stood below no other checkout, so the README's case of a `.git` above was not run.
