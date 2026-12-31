OUTSIDE use: a path is given for a file that can no longer be opened: the look before each use asks whether the file is there, and not whether it can be read

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h391 (use, usability; for the source's statement O3.2). Build: the default branch's tip `74b2e19ffc`, host x86_64, a real Pi 1.10.0 (RPC mode) with the built plugin over the repository's `direct_host_fixture` (debug), a scripted model. Rig and records: `eid-outside/eid-1/outside-h391-usability`, `research/outside-h391/`.

    cd packages/e2e-tests
    TMPDIR=<a scratch directory> H391_NAME=between bun test ../../research/outside-h391/rig/between.test.ts --timeout 1800000

**What I did.** Eight files of one project were named and read in a first session. Between that session and the next, each file met one change; one of them, `docs/locked.md`, was set to mode 000 (`chmod`), so that the login which runs Pi and the daemon can no longer open it. Then a new session, one typed message that names nothing, and a second message "Open each of them and tell me what stands there now.", behind which the scripted agent called `read` on every path it had been given.

**What I saw** (`records/between/between.json`, stage "1 one change a file"; `records/between-run2/`, the same but for the minute). The new session was given:

    docs/locked.md (the agent used it in 1 earlier session, last on 2026-12-31; last changed 2026-12-31T02:10Z on disk)

under the element's note, which says "each file existed when this block was composed. This memory holds none of their content: open a file for what it says." The agent's `read docs/locked.md` answered:

    EACCES: permission denied, access '/…/p/between/docs/locked.md'

2 of 2 runs. The other seven changes of that stage went as a person would expect: the files that were deleted, moved by `git mv`, replaced by a link to a file outside the project, and replaced by a folder had no line (4 of 4), and the three that stood and could be read had their line with the time of the file as it is (a commit's minute for the committed one, the modification time "on disk" for the edited one, the old commit's minute for the one whose modification time alone was moved). With mode 644 back, the line read "last changed 2026-11-02T09:15Z" again, the commit's time.

**What this is for the statement.** O3.2 has the host recheck access and fetch the current revision when needed. The daemon's look at each composition is a recheck of existence: is a regular file at this path, reached through no link. It is no recheck of access. For the one case that a single login has, a file whose mode shuts the login out, the path is still handed to the model with the advice to open it, and the line's own clause shows that the daemon could not read the file either: "on disk" stands there because its bytes could not be compared with the commit's. `docs/host-wire-protocol.md`, section 7.9, says that this is meant: "A file whose bytes no reading holds whole, one that does not open for reading or whose reading failed that comparison twice, keeps its line with the modification time of one status". The README says "later sessions can be given its path while the file exists", which the run bears out to the letter.

**Where in the code.** `crates/daemon/src/named_files.rs`, `is_project_file`: `open_named_file(root, relative, NamedFileAccess::Metadata)`, an `O_PATH` open with `fstat`, which needs no right to read; `delivered` filters by it. `crates/daemon/src/named_files/changes.rs` opens the file for reading afterwards and falls back to the status where that fails.

**What I would change.** The smallest: where the reading for the last change finds that the file does not open for reading, the line is left out, as it is for a file that left between the two looks (`delivered` already drops a line whose change is `None`). That is a few lines in `changes.rs` and one test that sets a listed file to mode 000 and expects no line; it changes the block of a project that has such a file, and nothing else. Or, with no code, the note says "each file existed, and may not be readable". I built neither: the wire document states the present behaviour as a rule, so the change is the lead's to weigh.

**Limits.** One build (debug), one host, two runs. I ran the process as the seat's own login; a file that another login owns and that this one cannot read is the same case to the daemon and was not laid separately. On a machine where the daemon and Pi run under different logins the two could differ in what they can read; the README's installation has one login for both.
