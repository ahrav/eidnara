OUTSIDE use: the 256 lines of `eidnara projects` can all be directories with nothing stored, while the one project that holds a memory is among those "not shown"

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h422 (use, ergonomics; statement O5.1). Build of the default branch at `4a6ff1b9eb` for the daemon's list (the build of the run also has the seat's prototypes, which leave the choice of the 256 as the tip makes it), host x86_64, 31 December 2026. 261 real Pi 1.10.0 sessions in RPC mode on one fixture daemon under a data root of the seat's own, twelve at a time; `eidnara projects` from a shell with that data home. Record: `phase-y.txt`, `phase-y-pi.jsonl`.

**What I saw.** The list holds one object for each project that has a session root, also where nothing is stored for it, and where there are more than 256 it shows the first 256 in the order of their digests. A person whose agents work in a directory a task (a worktree, a checkout, a scratch folder: the README says that each is a project of its own) reaches 256 such roots in ordinary use, and from then on the cut falls on projects by the digest of their path, whatever they hold. In the run the data root had 260 directories in which a session typed one sentence and nothing was stored, and one project in which the agent wrote a note with the memory tool. The list printed 256 lines, each `memories stored: 0  waiting: none`, and "5 more projects are not shown."; the project with the note was one of the 5. The command takes no argument that asks for one project.

**The run.**

```
# 260 directories (w1 to w260), each: a real Pi session, the typed sentence "hello", nothing stored
$ eidnara projects | tail -2
.../wt/w99  directory: here  memories stored: 0  waiting: none
4 more projects are not shown.
## Y01 the agent writes a note in the one project that has work in it (.../wt/keep-2673)
  call: {"action":"create","content":"The kookaburramelon release is cut from the stable branch.","category":"PROJECT_RULES"} toolCallId=toolu_y01
  answer: {"action":"create","outcome":"applied","commitSeq":1,"knownAsOf":1,"objectId":"mem_13ddad2946848f30e6631ae187a7ee89",...}
## Y02 the list in the session
  answer: ## Eidnara Memory | 1 memory of .../wt/keep-2673, page 1 of 1. ...
$ eidnara projects | grep -c 'memories stored: 0  waiting: none'
256
$ eidnara projects | grep -c 'memories stored: [1-9]'
0
$ eidnara projects | grep -c keep-
0
$ eidnara projects | tail -1
5 more projects are not shown.
$ eidnara projects --json | (projects, more, those with a memory)
256 5 0
$ eidnara-host workspace show --workspace any --directory .../wt/keep-2673
{"memories":1,"kept_for_one_person":0,"state":"open","root":".../wt/keep-2673"}
```

**What the run establishes and what it does not.** I chose the name of the project with the note so that the SHA-256 of its path begins with `fff` (the 2,674th name tried), which puts it behind every other digest: the run shows that the case exists and what the command then prints, not how often it comes. With n projects of which the list shows 256, a given project is left out with the share (n - 256) / n where the digests fall evenly: 5 of 261 here, half of them at 512 roots. The 260 sessions took 29 seconds on this host, and the command answered in under a second.

**The sentences.**

- README lines 867 to 868: "shows up to 256 projects of your data root, with their stored memory counts and what waits in each, says how many more were not shown". Held to its letter. README line 873 says of the cut only: "What waits in projects that are not shown is not told." No sentence says that a project with memories can be among them while empty ones are shown, or which ones are cut.
- Wire Section 7.24: "The array holds the first projects in that order whose objects fit the bound of a channel-0 body (Section 7.1), and at most 256. There is one object for each project for which the stores hold a live memory, a pending capture source (Section 7.9) or a session root." Held; it is the cause.

**Where it stands.** `crates/daemon/src/projects.rs`, `read_stores`: `found.into_iter().take(MAX_LISTED)` over a map in the digests' order, filled from the session roots, the waiting queues and the projects with a memory alike. `packages/cli/src/commands/projects.ts` takes `--json` alone.

**What I would change.** Where more than 256 projects are found, choose the 256 so that a project with a memory or a waiting message stands ahead of one with a session root alone, and keep the array in the digests' order: the daemon knows both groups before it counts (the projects with a memory from one statement, those with something waiting from the queues), so the choice costs no further read. The sentence of Section 7.24 on the cut then names the choice. Beside it, the argument of the seat's third prototype (`eidnara projects --directory <dir>`) can only say "it can be one of them" for a project behind the cut (in this run: "... among the projects that the daemon listed; 5 more are not shown, and it can be one of them.", status 1); a request member that names one digest would let it answer. A prototype of the choice follows on the seat's branch if the bet's time allows, and the result names it.
