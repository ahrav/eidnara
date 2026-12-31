OUTSIDE use: a line of `eidnara projects` cannot be laid beside any `workspace` line: the list names what it counts by 64 digits that no command prints and no document derives, and a project past the 256th can be asked for by no line

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h439 (use, ergonomics), host x86_64 by `uname -m`, for the source's statement O3.1. Release build of the default branch at 92e7843059a468ee462ce5c7177fbfa0b19b807f, installed by the README's Install block (`eidnara-host --version`: `sha256: 8e3b9013a4280825619f03c939216f13fd5b4e3d93eb837c9c8fe23c7a9b9811`). One daemon under a data root of the seat's own; no harness, so the store holds no session root; memories made with the README's seeding statement. `eidnara projects` came to the default branch with ticket #2212 at 08:06 UTC on 31 December; seat h407 read that ticket's diff before it landed and asked for a digest in `workspace show`; this is the first walk of the landed command that I know of.

**What I did.** I seeded eight places (six host workspaces by id, two projects by `--directory`), later two more workspaces, and after each event of the walk (a correction, a retirement, an expiry, an erase, a delete, an archive) I wanted to read the same place in the list and in `eidnara-host workspace show`.

**What I saw, word for word (`acts.log` L01).** `eidnara projects` printed eight lines of this form and no other:

`project:7f4249124429a4a582ce56f4b73b45caf5a3e04bdd95ed4b370a1c9fadb03b83  (no path is kept for it)  memories stored: 3  waiting: none`

Six of the eight read `memories stored: 3` and two read `2`, so within each group the lines differ in the 64 digits alone. The other side of the join:

- `eidnara-host workspace show --workspace w-plain` prints `{"memories":3,"kept_for_one_person":0,"state":"open"}`; with `--directory` it adds `"root":"$S/p/proj"`. Neither holds a digest (`show ... | grep -c 7f424912`: 0, record E24).
- `eidnara-host --help` holds the word `digest` on 6 lines, each of the payload's manifest or the input lock; `host status`: 0 digits of the list.
- Every act of `workspace` (`show`, `archive`, `restore`, `export`, `erase-record`, `delete-memory`) takes `--workspace <id>` or `--directory <dir>`; none takes a digest, and `eidnara projects` takes no argument but `--json` (`eidnara projects extra`: `Usage: eidnara projects [--json]`, exit 2).
- The file that `workspace export` writes begins `{"form":"eidnara-workspace-memory","version":1}` and ends `{"lines":4,"sha256":"…"}`; it holds neither the id nor the digest.
- Under the data root the id `w-plain` stands in 0 files and the digest in 2 (`kernel.sqlite`, `kernel.sqlite-wal`), so the store cannot give the id back either.

So of 8 lines (9 at the walk's end, ten places seeded and one deleted) an operator with the README can name 0 by a command. I named them by seeding one place at a time and watching which line appeared (`map.log`).

**What the documents give.** README line 873: "The store names a project by a digest of its root's path, and the command prints the path where the store keeps one." It does not say which digest of which bytes. By trial, for a project that `--directory` names it is the SHA-256 of the root's path: `printf %s $P/proj | sha256sum` gives `faf0cab4914ab17e…b65606`, and that is the project's line (record E25). For a host's workspace there is no root path that a person knows. The rule stands in the source alone (`unmapped_root` in `crates/portable-gateway/src/identity.rs`, line 30): the SHA-256 of `/proc/eidnara-workspace/./` and the hexadecimal SHA-256 of the bytes `eidnara.portable.workspace.v1`, one zero byte and the id. Typed in a shell it gives the line of `w-plain` (E25):

`inner=$(printf 'eidnara.portable.workspace.v1\0%s' w-plain | sha256sum | cut -d' ' -f1); printf '/proc/eidnara-workspace/./%s' $inner | sha256sum`

`grep -c 'eidnara.portable.workspace' README.md docs/portable-contract.md docs/host-wire-protocol.md`: 0, 0, 0.

**Two cases where the missing join costs the operator the answer.**

1. A project that moved (L11, E13). I moved `p/moved` (2 memories) to `p/moved2`. `show --directory $P/moved2` prints `{"memories":0,…,"root":"$S/p/moved2"}`; `show --directory $P/moved` is refused with `show refused with directory_unresolved`; the list keeps `project:d30decc6…  (no path is kept for it)  memories stored: 2`. The README says of this "Moving a project leaves its memories under the old project's digest, and the command shows the old path if the store still keeps it" (line 874). Here the store keeps none, so the one line that holds the two memories is a line that nothing ties to the folder; the way back that the README gives (an empty directory at the old path) needs the old path, which the line does not print.
2. More than 256 places (data root b, `acts-b.log` B01 to B04). With 260 host workspaces of one memory each, `eidnara projects` prints 256 lines and `4 more projects are not shown.`; `--json` holds `"more":4` and 26,666 bytes. The four are those with the greatest digests (`many-134`, `many-41`, `many-234`, `many-34` by the shell line above). `show --workspace many-34` prints `"memories":1`; the list holds its digest 0 times before its delete and 0 times behind it, and the last line goes from `4 more` to `3 more`. So for a place past the 256th, "it is not in the list" says nothing of whether its memory was deleted, and no argument asks the list for one digest, a range or the rest.

**For O3.1.** The counts themselves followed every event that removed something (the table, `OUTSIDE-use-result-table-1.md`). What is not met is the reading: the operator who erased or deleted by an id cannot find that id's line to see that the count fell, other than by the count of `show`, which is one place at a time and needs an id that somebody remembers.

**What I would change.** The smallest: `workspace show` prints the digest of the place that it read, as the member `project` (the gateway holds the root; `shared_scope` in `identity.rs` already makes `project:<digest>` of it), so that an id or a directory leads to its line. Beside it one README sentence with the shell line for a project's path. For the 256: `eidnara projects <digest prefix>` or `--from <digest>` to read on, since the answer is in the digests' order already (`docs/host-wire-protocol.md`, Section 7.24).

**Limits.** One host, one build, two data roots, one run of each line; no harness, so no line with a path, `directory: here` or `gone`, or a `waiting` count was seen, and the README's sentences on those were not run. Records on the seat's branch `eid-outside/eid-1/outside-h439-ergonomics` under `outside/h439/out/`: `acts.log` (L01, E13, E16, E24, E25), `looks.log` (L11), `map.log`, `acts-b.log`, `digests-b.txt`.

**Added at 14:10 UTC: a third case, a person's own project, and the prototype.** With a real Pi session behind a project (the rig of `OUTSIDE-use-result-table-2.md`; `rig/roads7.ts`, `out/roads7.log`, once) the list names the project by its path: `$W  directory: here  memories stored: 1  waiting: none` (W01). Then the daemon was sent `session.delete` for the project's one session, the method that a harness sends behind a deleted session (OpenCode's plugin, Pi's `/eidnara-forget`); the rig sent it itself, so neither road of a person ran. It answered `{"deleted_rows":9,"ok":true}`, and the list read (W02):

`project:7e349120ab76b18eadf4deb40eb3427da1bac44d1908b2ec3545f60c994a2552  (no path is kept for it)  memories stored: 1  waiting: none`

So a person who deletes the sessions of a project and keeps its memories is left with a line of 64 digits for a folder that still stands, by the same rule as the README's ("the command prints the path where the store keeps one"). A delete of the project's memory behind it left `This data root holds memory for no project.` (W03), which is for the statement: the two deletes together leave no line and no path.

The smallest change is on the seat's branch as a prototype, commit `3d9e3ff9b4` (`OUTSIDE-use-prototype-show-prints-the-digest.md`): `workspace show` ends with `"project":"<digest>"`. In W02 `show --workspace any --directory $W` printed `"project":"7e349120…"`, the digits of the line.
