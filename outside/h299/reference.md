# Seat h299: the reference table, written by hand at 00:20 UTC on 30 December, before the first run

Sources: README of `a611e993f` (Configuration, the paragraph "To keep the statements captured from your sessions apart"
and the one behind it; "What a fresh install does" on what waits; "Deleting what is stored of one Pi session") and
`docs/host-wire-protocol.md` Section 7.2 (`identity.principal`). Names: `-` is no name, `A` is `alice`, `B` is `bob`.

## The seven rules of the reference

- R1 owner. A row is owned by the name, or by none (the project), that its writing session ran under when the row was
  written. An owner never changes: no later change of the file moves a row.
- R2 served. A session under the name X is served X's rows and the project's. A session under no name is served the
  project's rows alone. Served means every reader: the block, the search, the list, the show.
- R3 the agent's note (`eidnara_memory`). Owned by the project whatever name the session has; served to every session.
- R4 a mark (`/eidnara-memory-mark mark_stale`). Reaches any row that the marking session is served and no other row. A
  marked row is gone for every session that was served it, and stays gone through every later change of the name.
- R5 a session's stored history. Owned by the session's id, by no name. The session is served its own history under any
  name; its block is composed anew for the name it is opened under and holds no row of another name. The session's
  delete removes all that is stored of the session, whatever names it was written under, and its count is of all of it.
- R6 a waiting message. Owned by the name it was typed under. Read for memory by a session of the same project, harness
  and name alone. The status counts it for that name alone; a drop under X drops X's alone. Where no session of that
  name opens any more, nobody reads it, and the person is told that it waits.
- R7 a deletion's note. What a drop took, and what a deleted session held, makes no memory later, under any name.

## Story by kind of row: owner, served to, counted for

| # | Story of the name | Kind of row | Owner (reference) | Served to (reference) | Counted for (reference) |
|---|---|---|---|---|---|
| 1 | S1 `-` then `A` | statement captured under `-` | project | `-` and `A` sessions | list of both |
| 2 | S1 | statement captured under `A` | A | `A` sessions alone | list of `A` alone |
| 3 | S1 | note written under `-` and under `A` | project | every session | list of both |
| 4 | S1 | message that waited under `-` when `A` was set | project (`-`) | read by a `-` session alone; under `A` it waits and the status of `A` says 0 | status of `-`: 1, of `A`: 0 |
| 5 | S2 `A` then `B` | statement captured under `A` | A | nobody while the name is `B` | list of `B`: 0 of A's |
| 6 | S2 | statement captured under `B` | B | `B` alone | list of `B` |
| 7 | S2 | project's rows (notes, `-` statements) | project | `A` and `B` alike | both |
| 8 | S2 | message that waited under `A` | A | nobody under `B`; waits | status of `B`: 0 |
| 9 | S3 `A` then `-` | statement captured under `A` | A | nobody while no name is set | list of `-`: 0 of A's |
| 10 | S3 | statement captured under `-` behind it | project | every session | list |
| 11 | S3 | message that waited under `A` | A | nobody under `-`; waits | status of `-`: 0 |
| 12 | S4 `A`, `-`, `A` again | statement captured under `A` at first | A | `A` again in the third part, the same row, once | list of `A`: 1 |
| 13 | S4 | statement captured under `-` in the middle | project | `-` and `A` | both |
| 14 | S4 | message that waited under `A`, name out and in | A | read once `A` opens again; one memory, owned by A | status of `A`: 1 then 0 |
| 15 | S5 two harnesses, two names (`{env:}` in the file; Pi `A`, OpenCode `B`) | statement captured in Pi | A | Pi alone; OpenCode not | each list its own |
| 16 | S5 | statement captured in OpenCode | B | OpenCode alone | each list its own |
| 17 | S5 | note written in either | project | both harnesses | both |
| 18 | S6 one harness named, the other not (token with no value) | the harness without a value | none: Eidnara is off there and says so | no row served, none written | nothing counted |
| 19 | S7 name set while OpenCode's server runs and a session is open | statement typed behind the change, same server | project (the server read no name) | `-`; `A` as a project row | list of both |
| 20 | S7 | status and list of that running server | - | both answer under no name, the one the block has | one name for every reader |
| 21 | S7 | the same session opened behind a server restart, now `A` | history: the session | its own history; block composed anew for `A` | - |
| 22 | S7 | statement typed in that session under `A` | not captured while the `-` captures of the session are kept; the person is told | nobody | status says so |
| 23 | S8 name set while a Pi is open; the daemon restarted; the Pi goes on | statement typed behind the restart | project (the Pi read no name at its start) | `-` and `A` | one name for every reader |
| 24 | S8 | the session resumed in a new Pi, now `A` | history: the session | block anew for `A` | as line 22 |
| 25 | S9 a session of `A` opened again under `B` | block of the session | composed anew: B's and the project's | none of A's rows in the block or the request | - |
| 26 | S9 | A's rows inside the session's stored history (a summary, a search result, a list's answer) | the session | the session, under any name: history is the session's | - |
| 27 | S10 a mark under another name | row of `A` marked from a `B` or `-` session | A | the mark is refused as an unknown id; the row stays for `A` | - |
| 28 | S10 | project row marked from an `A` session | project | gone for every name, and stays gone | lists of all |
| 29 | S10 | row of `A` marked under `A`, then the name changed and changed back | A | stays gone | list of `A`: 0 |
| 30 | S11 a drop under another name | message waiting under `A`, drop typed under `B` | A | the drop says Nothing Waits; the message waits on for `A` | drop of `B`: 0 |
| 31 | S11 | message dropped under `A`, session opened again under `B` | the note: A's queue | no memory of it under `B` either (R7) | - |
| 32 | S12 a session deleted under another name than it was written under | stored history of the session | the session | gone for every name; the count is of all of it | delete's count |
| 33 | S12 | message of the session that waited under `A`, deleted under `-` | A | gone with the session; no memory later when `A` returns | delete's count holds it |
| 34 | S12 | memories made of the session (A's and the project's) | as written | stay, served as before (README: memories stay) | not in the count |
| 35 | every story | the export (`opencode export`, Pi's session file) | the session | holds what was typed; holds a row of memory only where a command or a tool answered it in the session | - |
| 36 | every story | `eidnara_search` under X | - | X's and the project's alone (named rows by direct read, not ranked) | - |
| 37 | every story | the block's mark `(for this user alone)` | - | on X's rows alone, in X's sessions alone | - |
| 38 | every story | rows on disk under a name that no session names any more | that name | nobody; the README says how they go (erase with `--principal`, the project's delete) | - |
| 39 | one person, two data roots, one name | rows of root 1 | root 1's `A` | root 2 serves none of them (two stores) | - |
| 40 | a copy of the data root under the same name and path | rows of `A` | A | served as on the first root | lists equal |

What the four counts will mean: a row "changed hands" where its owner on disk is another than R1 gives; "nobody is
served" where no session of any name that the story still uses is served a row that R2 gives to one of them, or where
the reference itself leaves it to nobody and the person is not told; "a second name is served" where a session under
another name than the owner's is served an owned row; "two readers, two names" where two readers of one session at one
moment answer for two different names.
