OUTSIDE use: for a host with tool access alone, `eidnara projects` names no project: each line is a bare digest that no command prints for a directory or a workspace and none takes

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h422 (use, ergonomics; statement O5.1). Build of the default branch at `4a6ff1b9eb`, host x86_64, 31 December 2026. The fixture daemon on a data root of the seat's own; the writes are the gateway's seeding mode (`eidnara-host gateway --seed`), the reads the real tool mode (`eidnara-host gateway --tools`, revision 2025-11-25 of the Model Context Protocol); `eidnara projects` from a shell with the daemon's data home. Records: `phase-h.txt`, `phase-n.txt`.

**What I saw.** O5.1 names writes "across harnesses", and the third harness of the README's support table is a host with tool access alone. A memory that such a host writes is counted by `eidnara projects` (once, also where the statement is sent again), under a line that reads `project:<64 hex>  (no path is kept for it)`. That holds for a workspace of the host's own and also for a project that the host's Bind names by its directory with `existing_project` set to `true`, where the path was stated in the write itself and `eidnara-host workspace show --directory` prints it as `root`. A path is kept only where a session of Pi or OpenCode ran in the project. The operator who reads the line has no way from it to the memories: every `eidnara-host workspace` command takes `--workspace <id>` or `--directory <dir>`, none takes the digest, and none prints the digest of a workspace or a directory.

**The run.**

```
## H03 a put into a workspace of the host's own (team-notes, existing_project false)
statement: {"workspace":"team-notes","existing_project":false,"write":{"put":{"name":"h03","memory":{"category":"FACT","summary":"The numbatplum queue drains at midnight.",...}}}}
stdout: {"object_id":"mem_d1584d9aefa058d6f6cd7d48f0b2887c","revision":1}
eidnara projects:
  project:9e67c803bac5dda347b002ebf157a15923325e6f2883a7fc9b317089e449dfe3  (no path is kept for it)  memories stored: 1  waiting: none
## H04 the same statement sent again
stdout: {"object_id":"mem_d1584d9aefa058d6f6cd7d48f0b2887c","revision":1}
  project:9e67c803...dfe3  (no path is kept for it)  memories stored: 1  waiting: none
## H05 workspace show of team-notes
{"memories":1,"kept_for_one_person":0,"state":"open"}

## N01 a put with directory delta and existing_project true (no session of Pi or OpenCode ever ran there)
statement: {"workspace":"any","directory":"/data/tsw/tmp/h422.yRZDYV/proj/delta","existing_project":true,"write":{"put":{"name":"n01",...}}}
stdout: {"object_id":"mem_19430264200c06b684dd4c7a6426354d","revision":1}
$ eidnara projects
project:f11419219f2b963efbb14e4a329da8023a63bd570ab115a6fd18922714eccb6b  (no path is kept for it)  memories stored: 1  waiting: none
$ eidnara-host workspace show --workspace any --directory /data/tsw/tmp/h422.yRZDYV/proj/delta
{"memories":1,"kept_for_one_person":0,"state":"open","root":"/data/tsw/tmp/h422.yRZDYV/proj/delta"}
sha256 of the path's bytes: f11419219f2b963efbb14e4a329da8023a63bd570ab115a6fd18922714eccb6b
## N03 the real tool mode bound to that directory (the README's launch, "mapped":true), one Find that finds the record
{"event":"answered","request_id":"launch","outcome":"bound",...,"mapped":true,"data_root":".../d2",...}
$ eidnara projects
project:f11419219f2b963efbb14e4a329da8023a63bd570ab115a6fd18922714eccb6b  (no path is kept for it)  memories stored: 1  waiting: none
```

Counts that show it: 2 of 2 projects written by the tool-only road read as a bare digest; 0 of the 6 `eidnara-host workspace` commands (`erase-record`, `delete-memory`, `show`, `archive`, `restore`, `export`) take a digest, and 0 print one (`eidnara-host workspace --help`, and H05 and N01 above). For the mapped project a person can find the line by hashing the path by hand (`printf '%s' "$dir" | sha256sum`, which I tried and which matches); no document says that the digest is SHA-256 of the path's bytes, the README says "a digest of its root's path". For the workspace of the host's own the digest is of a reserved path and a digest of the id, and no hand computation from the published documents gives it.

**The sentences.**

- README lines 868 to 869: "The store names a project by a digest of its root's path, and the command prints the path where the store keeps one." It holds to its letter and tells the operator neither when the store keeps one (a session of Pi or OpenCode, and no Bind) nor what to do with a line that has none.
- The command's own words "(no path is kept for it)" read as a path that was lost. For a workspace of a host's own there never was one, and for the mapped project the path is known to the store's own `workspace show`.
- README, the tool mode: "A launch that reads a project's memory names the project's directory as well". The directory that the launch names does not reach the operator's list.

**Where it stands.** `crates/daemon/src/projects.rs`, `read_stores`: the path comes from `memory.project_traces`, which reads `transform_session_roots` alone (`crates/memory-store/src/memory_capture.rs`, `project_traces`); the kernel's project scope that a mapped Bind or a seed binds leaves no root there. `packages/cli/src/commands/projects.ts`, `projectLines`: `project:${digest}  (no path is kept for it)`.

**What I would change.** One of two, both small. (a) The command takes the handle that every other operator command takes and says which line it is: `eidnara projects --directory <dir>` prints the one line of that directory's project (the CLI resolves the root as a Bind does and compares digests; my prototype on the seat's branch does the comparison in the CLI alone, commit named in the result). (b) `eidnara-host workspace show` prints the digest beside `memories`, so that a person who holds a workspace id or a directory can find its line, and the line's words say what to do: "project:<digest>  (no session of Pi or OpenCode ran there; `eidnara-host workspace show` with its workspace or directory prints this digest)". With ticket 2079's `write` of the gateway the tool-only road will write far more than a seed does, and each such project will stand in this list without a name.
