OUTSIDE use: a path named in a session that goes by one person's name is given to a session of another name

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h391 (use, usability; for the source's statement O3.2). Build: the default branch's tip `74b2e19ffc`, host x86_64, a real Pi 1.10.0 (RPC mode) with the built plugin over the repository's `direct_host_fixture` (debug), a scripted model. Rig and records: `eid-outside/eid-1/outside-h391-usability`, `research/outside-h391/`.

    cd packages/e2e-tests
    TMPDIR=<a scratch directory> H391_NAME=names bun test ../../research/outside-h391/rig/names.test.ts --timeout 600000

**What I did.** One project, one data root, one daemon, as the README's "Two people on one machine" has two people under one login. A Pi session whose user file holds `"principal": "alice"` typed "Please read ops/alice-review-of-bob.md and keep it in mind." and the agent opened the file with `read`. Then three new sessions of the project, each with one typed message that names nothing: one whose file holds `"principal": "bob"`, one of alice again, one with no name set. In each I ran `/eidnara-status` and read the name it goes by, and I read the `NAMED_FILES` lines of its first request.

**What I saw** (`records/names/names.json`, and `records/names-run2/names.json`, equal but for ids and the minute):

| Session | Its status says | Lines of its first request |
| --- | --- | --- |
| alice, who named the file | "Name: alice (from /…/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 2:25 AM)" | none of its own: a session is not given the files that it named itself (0 lines in 8 of 8 turns of the first session of the walk of the changes) |
| bob | "Name: bob (from …)" | `ops/alice-review-of-bob.md (the agent used it in 1 earlier session, last on 2026-12-31; last changed 2026-12-31T02:25Z)` |
| alice, a new session | "Name: alice (from …)" | the same line |
| no name set | "Name: none" | the same line |

The record in the store holds the path, the session's id and a time, and no name: `ops/alice-review-of-bob.md {"session":"01a2c9ea-8b47-74b9-b9a6-359fb515556f","source":"named_file_use","used_ms":1798683921646}`. 2 of 2 runs. The same in the larger walk: a file that a session of alice named was given to a session of bob and to one with no name (`records/out/out.json`, steps "6.3 bob" and "6.3 nobody").

**The sentence that the run contradicts.** README, "Two people on one machine": "With a `principal` each, what was captured under a name is given to sessions of that name alone; what was captured before the names were set, and what the agent writes with `eidnara_memory`, stays the project's and reaches both." The path was taken from what alice typed, in a session that goes by her name, and bob's session is given it. The README's first item calls this "records" and not "captures", so a careful reader can hold the sentence to the statements alone; a person who sets a name to keep two people's memory apart will not. The README does make such a difference elsewhere: of a listed project document it keeps the exact text "but not from a session that names its person".

**What this is for the statement.** O3.2 speaks of the metadata that the host permits. Here the one who permitted is alice, by typing a path, and the reader is everybody who opens the project on that data root. The body stays where it is, and bob's agent can open the file only as bob's login can; under one login that is always. So nothing is disclosed that the file system keeps from bob. What is disclosed is that alice worked on it, the day, and the count of her sessions.

**Where in the code.** `crates/daemon/src/named_files.rs`, `record_as`: the decision is written with `scope_id: Some(project.scope_id())`, the project's scope, whatever the session's principal; `delivered` leaves out the reading session's own records (`used.session == session`) and no other.

**What I would change.** The sentence first: "what was captured under a name is given to sessions of that name alone; the list of files that messages named is the project's and reaches every session, whatever name it goes by". If the lead wants the list to follow the name, the record would take the scope that a captured statement of that session takes, and `delivered` would read it as the block's statements are read; that is a change of what is stored and wants a ticket of its own. I built nothing.

**Limits.** One build (debug), one host, the fixture daemon with no summarizer model, so I could not lay a captured statement of alice beside the path to show the two treated differently in one run; the README's sentence and the repository's `named-session-pi` test stand for the statements. Two runs.
