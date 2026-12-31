OUTSIDE use: the list of `eidnara projects` reads alike for a project that the operator archived and for one that is open, while each explicit write to the archived one is refused

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h422 (use, ergonomics; statement O5.1). Build of the default branch at `4a6ff1b9eb`, host x86_64, 31 December 2026. The plugins' own `eidnara_memory` body and the words typed behind `/eidnara-memory-mark` over the plugins' transport (the rig after seats h354, h383 and h395), the fixture daemon, `eidnara-host workspace` and `eidnara projects` from a shell with the daemon's data home. Records: `phase-k-m.txt`, `phase-p.txt`.

**What I saw.** `eidnara-host workspace archive` makes every explicit write and every mark of the project's people a refusal, and their list reads "has no memory to list". The operator's one list of the data root prints the project as before: the same line in text, and the same object in `--json`, which has no member for the state. To learn which of the listed projects are archived a person runs `eidnara-host workspace show --directory` once a line. The same holds for how many of a project's memories are kept for one person, which `workspace show` prints and the list does not.

**The run.**

```
before:
eidnara projects: .../proj/gamma  directory: here  memories stored: 3  waiting: none
## M01 the operator archives the project's memory
$ eidnara-host workspace archive --workspace any --directory .../proj/gamma --operator h422
{"state":"archived","at":"2026-12-31T08:51:01Z"}
eidnara projects: .../proj/gamma  directory: here  memories stored: 3  waiting: none
eidnara projects --json: {"digest":"85a693a0...c8f3","path":".../proj/gamma","directory":"present","memories":3,"waiting":{}}
workspace show: {"memories":3,"kept_for_one_person":1,"state":"archived","operator":"h422","at":"2026-12-31T08:51:01Z","root":".../proj/gamma"}
## M02 a create in Pi while the workspace is archived
{"answer":"Error: Admission policy rejected the request and this delivery wrote nothing: either the policy refuses this content, or the daemon reads memory as off for this session (memory.enabled is false, or it could not read a configuration file whole; its log names the file, or the operator archived it), and then no retry can succeed, or none before the operator's restore."}
eidnara projects: .../proj/gamma  directory: here  memories stored: 3  waiting: none
## M03 the list in Pi while the workspace is archived
list: .../proj/gamma has no memory to list. ... The project's operator may have archived it as well.
## M04 the operator restores it
{"state":"open"}
eidnara projects: .../proj/gamma  directory: here  memories stored: 3  waiting: none
```

The line of `eidnara projects` is the same 1 line in all 4 cells; `workspace show` has 3 members more while archived (`state`, `operator`, `at`) and `kept_for_one_person` throughout.

**Why it matters for O5.1.** The refusal that the agent is given (M02) and the list that the person sees (M03) both say "may": the configuration, a file that could not be read, or the operator's archive. The person's next step is the operator's view, and the one command that lists every project of the data root does not settle which of the three it is.

**The sentences.** No sentence of the README on `eidnara projects` promises the state, so the run contradicts none. README line 867 says what the command shows: "their stored memory counts and what waits in each". Wire Section 7.24 gives each object `digest`, `path`, `directory`, `memories` and `waiting`.

**Where it stands.** `crates/daemon/src/projects.rs`, `read_stores` (the object's members); `crates/host-runtime` `StoredProject`; `packages/cli/src/commands/projects.ts`, `projectLines`. The archive's record is what `kernel.project.show` reads for `workspace show` (wire Section 7.19).

**What I would change.** One member more on the object, `archived` (present and `true` where the workspace is archived), read in the same preview as the count, and in the line the word `archived` behind the count: `memories stored: 3 (archived)  waiting: none`. It is a change of the wire's shape in Section 7.24 and so the lead's to order; I made no prototype of it.
