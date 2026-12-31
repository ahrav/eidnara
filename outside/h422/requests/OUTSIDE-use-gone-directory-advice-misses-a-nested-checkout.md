OUTSIDE use: the advice of `eidnara projects` for a directory that is gone does not reach the memories where the project lay inside another checkout, and the line then says "here"

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h422 (use, ergonomics; statement O5.1). Build of the default branch at `4a6ff1b9eb`, host x86_64, 31 December 2026. Real Pi 1.10.0 in RPC mode wrote the memory; `eidnara projects` and `eidnara-host workspace show` are run from a shell with the daemon's data home. Records: `phase-i-pi.txt`, `phase-i-moved.txt`.

**What I saw.** For a project whose directory is gone, `eidnara projects` prints one sentence of advice: "An empty directory at that path, with no link on the way to it, reaches these memories again." I followed it to the letter for a project that was a checkout of its own inside another checkout (a nested repository; a worktree made below the main checkout's directory is the same case). Behind the `mkdir` the command says `directory: here` and prints no advice, and every command that takes `--directory` then reaches the outer checkout's project, which holds nothing of these memories. The memories are reached only with an empty `.git` inside the new directory, which the README's section on an erase says and the command's sentence leaves out.

**The run.** `outer` is a Git checkout; `outer/inner` is a Git checkout of its own. A real Pi session in `outer/inner` wrote one note with the memory tool (I01), and the line read `.../outer/inner  directory: here  memories stored: 1  waiting: none`.

```
## I03 the project's directory is moved: mv .../outer/inner .../inner-moved
$ eidnara projects
/data/tsw/tmp/h422.yRZDYV/outer/inner  directory: gone  memories stored: 1  waiting: none
An empty directory at that path, with no link on the way to it, reaches these memories again. Making it can need rights that you do not have, as under another person's home.
## I04 the advice followed: an empty directory at that path (mkdir .../outer/inner)
$ eidnara projects
/data/tsw/tmp/h422.yRZDYV/outer/inner  directory: here  memories stored: 1  waiting: none
$ eidnara-host workspace show --workspace any --directory /data/tsw/tmp/h422.yRZDYV/outer/inner
{"memories":0,"kept_for_one_person":0,"state":"open","root":"/data/tsw/tmp/h422.yRZDYV/outer"}
## I05 the same with an empty .git in it (mkdir .../outer/inner/.git)
$ eidnara-host workspace show --workspace any --directory /data/tsw/tmp/h422.yRZDYV/outer/inner
{"memories":1,"kept_for_one_person":0,"state":"open","root":"/data/tsw/tmp/h422.yRZDYV/outer/inner"}
```

In I04 the count that `workspace show` prints for the directory the advice had me make is 0, and its `root` is the outer checkout: an `erase-record`, a `delete-memory` or an `export` with that `--directory` would act on the outer project, and a Pi session opened there is a session of the outer project. The line of `eidnara projects` meanwhile reads `directory: here` with the 1 memory, so the command that gave the advice confirms it.

**The sentences.**

- The command's own sentence (`GONE` in `packages/cli/src/commands/projects.ts`): "An empty directory at that path, with no link on the way to it, reaches these memories again." Contradicted by I04.
- README lines 1660 to 1662, on `--directory` of an erase, have the whole rule: "a project that has moved or was deleted is named by its old path once a directory stands there again; an empty one is enough, and where a directory above it holds a `.git`, one that holds an empty `.git` of its own." The command's sentence is this rule without its second half.
- `directory: here` (wire Section 7.24: `present` "where `path` resolves to itself and a directory stands there") is true to its definition and reads to a person as "this project is in place", which I04 shows it is not: a directory stands there, and it is no longer this project's root.

**Where it stands.** `packages/cli/src/commands/projects.ts`, the constant `GONE`; `crates/daemon/src/projects.rs`, the look at each directory (`canonicalize` and `is_dir` alone, with no look at whether the path is still a project root of its own).

**What I would change.** The sentence takes the README's second half: "An empty directory at that path, with no link on the way to it, reaches these memories again; where a directory above it holds a `.git`, put an empty `.git` into the new one." For the word `here`, either the daemon's look says `present` only where the path would still be bound as a root of its own (the bind's own rule: the directory holds a `.git`, or no directory above it does), or the line keeps `here` and adds the advice whenever a directory above holds a `.git` and this one holds none.
