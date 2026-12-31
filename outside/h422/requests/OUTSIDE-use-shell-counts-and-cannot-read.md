OUTSIDE use: from a shell the operator can count a project's memories and cannot read them: the one command that prints them needs the workspace archived first

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h422 (use, ergonomics; statement O5.1). Build of the default branch at `4a6ff1b9eb`, host x86_64, 31 December 2026. `eidnara-host workspace` and `eidnara projects` from a shell with the daemon's data home, on the data root that the seat's real-Pi walks filled. Record: `phase-q.txt`.

**What I saw.** The operator's question behind O5.1 is "which write took effect, and once?". Since #2593 a shell answers "how many" (`eidnara projects`, `eidnara-host workspace show`). For "which", the one command that prints a project's memories is `eidnara-host workspace export`, and it refuses an open workspace. To read what the agents wrote, the operator first archives the workspace, which stops every write, every mark and every served memory of the project's people for as long as the look takes, then exports, then restores. No command of `eidnara` or `eidnara-host` lists a project's memories and leaves the project in service; the list that does is `/eidnara-memory-mark list`, inside a session of a harness.

**The run.**

```
## Q01 the export of an open workspace
$ eidnara-host workspace export --workspace any --directory .../proj/beta --operator h422 --to .../export-beta.jsonl
eidnara-host workspace: archive the workspace first; nothing was written; data root: .../d2
[status 1]
## Q02 archive first, as the refusal says, then the export, then restore
{"state":"archived","at":"2026-12-31T09:13:00Z"}
{"records":1,"revisions":1,"retired":0,"kept_for_one_person":0,"left_out":{"hidden":2,"disputed":1,"stale":1,"erased":3,"joined":1,"daemon_written":0},"state":"written"}
{"form":"eidnara-workspace-memory","version":1}
{"object_id":"mem_e135564380f6df0da9e20b8834a7b344",...,"summary":"Deploys run scripts/ship.sh over the VPN.","rationale":"one rule","state":"live"}
{"lines":1,"sha256":"a1232ff4..."}
{"state":"open"}
```

Three acts for one look, and while the workspace is archived a write of the agent is refused (`phase-k-m.txt`, M02: "Error: Admission policy rejected the request and this delivery wrote nothing: ... or the operator archived it), and then no retry can succeed, or none before the operator's restore."). The file also holds 1 of the 5 memories that `eidnara projects` counts for the project: the export leaves out the stale one, the disputed one and the two hidden ones, by design of a hand-over, and its first line counts them (`left_out`). So even behind the archive the operator reads the text of 1 memory of 5.

The commands that I looked through for a list of a project's memories: `eidnara help` (setup, doctor, daemon, review, projects) and `eidnara-host` (its usage text: serve, start, stop, restart, status, probe, release-info, input-lock-digest, build-profile, install-search-admission, search, the six `workspace` commands erase-record, delete-memory, show, archive, restore and export, and gateway with `--tools` and `--seed`). `eidnara review list --project` lists the memory reviewer's outcomes, not the memories. The gateway answers a Find by words, not a list.

**The sentences.** None is contradicted: the README's section on a hand-over says that an export needs the archive. The README sends the operator to the harness for ids ("The harness's `/eidnara-memory-mark list` shows object ids for the records it lists; the list is not exhaustive") in the section on an erase, which is the place where the operator needs them at a shell.

**Where it stands.** `crates/daemon/src/kernel_routes/export.rs` (`kernel.project.export`, wire Section 7.23) and the launcher's `workspace export`; `packages/cli/src/dispatch.ts` for the commands of `eidnara`.

**What I would change.** A read for the operator that needs no archive: `eidnara-host workspace list --workspace <id> [--directory <dir>]`, one line a memory with its object id, its state (live, stale, disputed, rejected, quarantined, contradicted, archived) and the first words of its text, over the same rows that `kernel.project.export` reads, with nothing written and nothing taken out of service. It would also give the erase section's reader the ids that no list shows today (an archived memory's, a rejected one's). I made no prototype: it is a new method of the wire and a new command, which is a ticket's size.
