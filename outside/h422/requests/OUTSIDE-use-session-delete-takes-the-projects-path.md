OUTSIDE use: deleting a project's session takes the project's path out of `eidnara projects` while its memories stay: the line becomes a bare digest

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h422 (use, ergonomics; statement O5.1). Build of the default branch at `4a6ff1b9eb`, host x86_64, 31 December 2026. Real OpenCode 1.19.6 with the suite's mock provider in the model's place, the fixture daemon; `opencode session delete` at a shell as the suite's `shell-delete-opencode` test runs it; `eidnara projects` from a process of its own with the daemon's data home. The test: `packages/e2e-tests/tests/operators-count-deleted-session-opencode.test.ts` on the seat's branch, 3 fail of 3 runs (records `e2e-deleted-session-run1.txt` to `-run3.txt`, and the `.record` beside each with every line printed).

**What I saw.** The agent of an OpenCode session writes a note with `eidnara_memory`; the operator's list names the project by its path with `memories stored: 1`. The person deletes that one session. The README says what stays behind a session's delete: the memories. The operator's list then still counts the memory, under `project:<64 hex>  (no path is kept for it)`: the path went with the session. From the list alone the operator can no longer say which project holds the memory, and no `eidnara-host workspace` command takes the digest (finding `OUTSIDE-use-tool-only-host-projects-are-bare-digests`).

**The run (run 1, word for word).**

```
OpenCode, eidnara_memory create
  answer: {"action":"create","outcome":"applied","commitSeq":1,"knownAsOf":1,"objectId":"mem_293e7d3f8febecce3c25bd8228307a20","served":"search_only",...}
## behind the agent's create
$ eidnara projects
/data/tsw/tmp/h422.yRZDYV/t/opencode-e2e-mybcek88r8wf/work  directory: here  memories stored: 1  waiting: none
[status 0]
$ opencode session delete ses_d34a35546ffeTeOTcxF16Uw87r
Session ses_d34a35546ffeTeOTcxF16Uw87r deleted
[status 0]
## behind the session's delete
$ eidnara projects
project:5c34515b939117de75288bc9c63e27f5e6aefe1264a7aa7100496a08fddaca41  (no path is kept for it)  memories stored: 1  waiting: none
[status 0]
```

(The run's `eidnara` is built from the seat's branch, so each list has a first line `Data root: ...` and, below a line by digest, one sentence on `--directory`; I left both out above. The tip's build prints the two project lines as shown.)

**Who meets it.** The README's own path for a value that must not be sent again ("Erasing one memory") tells the person to end every session that typed the text or was shown it, and says that on OpenCode deleting that session removes its history. A person who follows it, and anyone who tidies old sessions in OpenCode, turns the project's line into a digest at the moment of the last session's delete, also where they then need the operator's commands for that very project (`erase-record`, `delete-memory`, `show`, each by `--directory`). A project that was moved and whose sessions were deleted reads the same, with no old path either.

**The sentences.**

- README lines 868 to 870: "The store names a project by a digest of its root's path, and the command prints the path where the store keeps one. Moving a project leaves its memories under the old project's digest, and the command shows the old path if the store still keeps it." The run contradicts neither: "where the store keeps one" and "if the store still keeps it" carry the whole case, and no sentence says that the store keeps the path with a session and drops it with the last one.
- README, "Deleting what is stored of one Pi session", "What stays": "the memories made of what you typed in the session ... The session's id stays with these memories, with the paths of files that the session used". The project's own path is not among what stays.
- The command's words "(no path is kept for it)" give no cause and no next step.

**Where it stands.** `crates/daemon/src/projects.rs`, `read_stores`: the path is a `project_root` of `transform_session_roots` (`crates/memory-store/src/memory_capture.rs`, `project_traces`), and the comment at `prune_transform_session_roots` in `crates/memory-store/src/lib.rs` states the rule: "Each write of a root commits beside its session's stored state, and `session.delete` takes both".

**What I would change.** The smallest change that keeps the operator able to act is the third prototype on the seat's branch (`d3e2393104`): `eidnara projects --directory <dir>` prints the line of the project that holds a directory, by the digest of its root, so a person who still knows where the project lies finds its count. The fuller one is the store's: keep a project's root for as long as the project holds a live memory or a waiting message, apart from any session (one row a project, written at the first bind and ended by `delete-memory`), so that a session's delete does not take the name from what it leaves behind. Until then the README's sentence could say when a path goes: "The store keeps a project's path with its sessions: once the last session of a project is deleted, the line names the project by its digest alone."
