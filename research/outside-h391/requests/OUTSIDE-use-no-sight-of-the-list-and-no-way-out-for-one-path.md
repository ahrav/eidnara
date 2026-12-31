OUTSIDE use: no surface shows a person the list of named files, and no way takes one path out: seven ways tried, the one that works takes the whole project's memory

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h391 (use, usability; for the source's statement O3.2). Build: the default branch's tip `74b2e19ffc`, host x86_64, a real Pi 1.10.0 (RPC mode) with the built plugin over the repository's `direct_host_fixture` (debug), a scripted model; `eidnara-host` of the same build (`target/debug/eidnara-host`) run with a home of its own and `XDG_DATA_HOME` at the fixture daemon's data root. Rig and records: `eid-outside/eid-1/outside-h391-usability`, `research/outside-h391/`; the run is `records/out/out.json`, the second look at the mark `records/switches/switches.json`.

    cd packages/e2e-tests
    TMPDIR=<a scratch directory> H391_NAME=out bun test ../../research/outside-h391/rig/out.test.ts --timeout 1800000

**What I did.** One project. A first session named and read four files (`docs/a.md`, `docs/b.md`, `src/c.rs`, `ops/secret-plan.md`); three later sessions added three more. Seven records stood in the store, and a new session's first request held seven lines, `ops/secret-plan.md` among them. Then, as a person who wants to know what the list holds and to have `ops/secret-plan.md` off it, I tried each surface and each way that the README names, and those a person would try first.

**The sight: 0 of 4 surfaces.**

| What I typed | What came back, word for word |
| --- | --- |
| `/eidnara-status` | no line on files; its part on memory reads "### Memory Project […] Memories: 0 (unavailable:no_required_consumer)" |
| `/eidnara-memory-mark list` | "[…] has no memory to list yet […] A rejected memory is not listed, and files that a session named are no part of this list." |
| `/eidnara-memory-mark list docs/a.md` | the same text |
| the agent's `eidnara_search` with the query `docs/a.md`, then `secret-plan` | "No results found for "docs/a.md" in the memories of /…/p/out." and the same for the second |

`eidnara-host workspace show --workspace any --directory <root>` printed `{"memories":0,"kept_for_one_person":0,"state":"open","root":"…"}` while seven records stood. The README has a person read the workspace with `show` before a delete ("which prints how many memories it holds: an id under which nothing is stored reads zero there"); a project whose whole memory is a list of files reads zero there too. The one sight is the model's: a person can ask the agent what its block lists. No document says so.

**The way out for one path: 0 of 6.**

| What I tried | What came back, word for word | The next session |
| --- | --- | --- |
| `/eidnara-memory-mark mark_stale nfu_…` (the record's id; I took it from the store's file, since no surface shows it), and the same with `--yes` | "## Eidnara Memory: Invalid Arguments / An id of the form nfu_ or dnf_ and 32 hex characters is a named file's. No mark and no tool takes a named file out: later sessions can be given its path while the file exists, and again when it is back." | 7 lines |
| the agent's `eidnara_memory`, `get` of that id | `{"action":"get","knownAsOf":16,"memories":[],"missingObjectIds":["nfu_3bcd…"]}` | |
| the agent's `eidnara_memory`, `archive` of that id | "Error: An id of the form nfu_ or dnf_ and 32 hex characters is a named file's. No mark and no tool takes a named file out […]" | 7 lines |
| `eidnara-host workspace erase-record --workspace any --directory <root> --key nfu_a1c2… --operator seat-h391` (the README's "Erasing one memory") | "eidnara-host workspace: erase rejected (invalid: invalid_input); nothing was written; data root: …", exit 1 | 7 lines, `ops/secret-plan.md` among them |
| `"memory": {"auto_inject": {"enabled": false}}` in the person's file and the daemon's | no block at all in that session (0 bytes); a file named there was recorded all the same and given later | the list is back with the switch |
| `"memory": {"auto_capture": false}` in both files | the list is still given; a file named there was not recorded | the list as before |

**The way that works takes everything.** `eidnara-host workspace delete-memory --workspace any --directory <root> --operator seat-h391` printed `{"joined":[],"state":"done"}` and, on standard error, "the delete is applied; it does not reach the stored history and prompt text of a session, the project's notes, […]". Behind it: 7 of 7 records read `[redacted:operator]` and are invalidated, a new session got no block (0 bytes), and a file named and read again was recorded anew and given. So the delete does what its section of the README says ("It does the same for the list of files that your messages named").

**Two sentences of the README that disagree, and which one the run bears out.** "What it does", the item "Scope and lifetime": "No mark and no tool takes a named file out: later sessions can be given its path while the file exists, and again when it is back. With `memory.auto_inject.enabled` set to `false` in your user configuration it stays out with the whole block, and the stored path goes only when all of the store is deleted." Against "Deleting one project's memory": "It does the same for the list of files that your messages named." The run bears out the second for the records and the first for what is left: behind the delete each of the four first paths still stood in the daemon's data root, 9 times each in the bytes of `data/eidnara/context/store.db` (`docs/a.md` 10 times, one of them new), in `cache_state.core_state`, which is the stored first message of each session that was given the list. `kernel.sqlite` and its write-ahead log held none of the old paths (11 files, 2,229,953 bytes searched for the eight paths; `records/out/out.json`, step "5.11 scan").

**What this is for the statement.** O3.2 has a reference-only source leave identifiers and permitted metadata alone in the store. Here the identifier is the path and the permission is implied by one typed sentence. The body is not kept (the other request holds the scan). But the permission cannot be taken back for one path: a person who once typed "read ops/secret-plan.md" has that name given to every later session of the project, and to a session that goes by another person's name (`OUTSIDE-use-a-path-named-under-one-name-is-given-to-another.md`), until the file is moved or the project's whole memory is deleted. The product says so in plain words at three places (the mark, the tool, the README), so this is a decision that stands and no slip; I name it as a case in which the statement's "permitted" has no second half.

**Where in the code.** `crates/daemon/src/named_files.rs` (`DOMAIN_ID`, `is_reserved_id`: "The daemon alone writes and changes its rows"); `crates/daemon/src/kernel_routes/mod.rs` (the reserved ids that a commit, a mark and an erase refuse); the erase of a project takes the domain's rows (`docs/host-wire-protocol.md`, section 7.9, "including when it takes rows in an `erase_project`").

**What I would change.** Three sizes. (1) Sentences alone: the README's item "Scope and lifetime" says "and the stored path goes when the project's memory is deleted, as Deleting one project's memory says; the first message of each session that was given the list keeps it"; `workspace show` gains a count, `"named_files": 7`, so that zero does not read as nothing. (2) A sight: `/eidnara-memory-mark list` ends with the files that the block could list, under a heading of their own, each with its path and the day of its last use. (3) A way out for one path: `erase-record` takes the id that such a list shows, since the daemon already takes these rows in a project's erase. I built none of the three; (2) and (3) are new surface, which the pause on new work leaves to the lead's ruling.

**Limits.** One build (debug), one host, the fixture daemon; the run twice (`records/out-run2/`), equal in every line given, every answer of `eidnara-host` and every count of the scan; the mark's answer was read in the walk of the switches (in the first run my rig waited for a notice and the answer is an entry of the session, so the first run holds "NO ANSWER" for the mark and for an `explicit_reject` with `--yes`; the session behind them was given the same 7 lines). The two rows on the switches are from the walk of the switches, a project of its own. `/eidnara-forget` was not run: the rig names its daemon by `host.connection_file`, where the README says that the command deletes nothing; the README states that a deleted session's "paths of files that the session used" stay. In this rig the person's file and the daemon's are two files, so each switch was written into both and the daemon started anew; with the switch in the person's file alone, `auto_capture` set to `false` did not keep a named file from being recorded (`records/out/out.json`, step "6.4 recorded"), which is what the README's table says of a daemon with a file of its own.
