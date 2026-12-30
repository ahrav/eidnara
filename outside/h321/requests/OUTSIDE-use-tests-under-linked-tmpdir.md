OUTSIDE use: under a temporary directory that is a link 3,455 daemon tests fail by their fixtures, and four of their messages are what a person is given

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h321 (use, ergonomics), 30 December 2026, host x86_64, the default branch's tip `5a867a6f5`. The lane's question: of the 142 standing tests that fail under a `TMPDIR` that is a link, which point at the product and which at their fixtures. I ran every test target of the daemon crate, not eleven.

**The run.** `cargo test -p daemon --no-run --locked` built 154 test programs. Each was run once from `crates/daemon` with `--test-threads 8`, ten programs side by side, under three temporary directories (`~/research/outside/rig/runtests.sh`; the outputs are under `/data/tsw/tmp/h321.B1pic7/tests/` and go to the seat's branch as counts and message tables):

| `TMPDIR` | what it is | passed | failed | ignored |
|---|---|---|---|---|
| `real` | a directory of mode 0700 | 7,559 | 12 | 114 |
| `link` | a link of mine to a directory of mode 0700; the link lies in a directory of mode 0700 | 4,104 | 3,477 | 114 |
| `open` | the same link, lying in the scratch root itself (mode 1777, as `/tmp` is) | 3,627 | 3,959 | 114 |

The 12 of `real` are this host's own (11 names in `aws_credential_transaction`, the crate's unit tests, `direct_host`, `kernel_routes`, `lifecycle_status_query`; they ran beside four scripted persons). 3,455 names fail under `link` and pass under `real`, in 56 programs: `daemon` (the unit tests) 2,366; `kernel_routes` 167; `search_replacement` 152; `search_lifecycle_owner` 114; `memory_reviewer_coordinator` 57; `embedding_dispatch` 52; `search_catchup` 36; `memory_reviewer_settlement` 34; `eidnara_host` 31; 47 further programs with 27 or fewer each. One run a mode; the `real` and `link` runs ran side by side.

**The failures by their first panic line** (`link`: 3,465 lines read; `open`: 3,943):

| | first panic line, paths made plain | `link` | `open` | whose |
|---|---|---|---|---|
| A | `Store(Backend("unable to open database file: <TMPDIR>/..."))` and its wrappings | 3,074 | 2,896 | the fixture's call; the product's words |
| B | `kernel state stayed Starting, expected Ready` | 167 | 167 | the fixture's call; the product's words |
| C | `Intent(Denied(NoManifest))` | 90 | 90 | the fixture's (point 3) |
| D | `HarnessClosureError { detail: "closure store path is insecure" }`, `"harness closure root is insecure"` | 26 | 26 | the fixture's call; the product's words |
| E | a wait that ran out, a child that was lost | 25 | 63 | follows from A to D |
| F | `Instance(Insecure { what: "runtime directory component", path: "<the link>" })` | 0 | 347 | the rule, as the wire document has it |
| G | `SQLite temporary directory could not be secured: refusing insecure runtime directory component at <the link>: wrong type, owner, mode, or link count` | 0 | 231 | the rule; the product's words |
| H | `start failed: {... "state":"unavailable","reason":"data_dir_insecure" ...}` | 0 | 25 | the rule |
| | other (an assertion on a path's spelling, a count) | 83 | 98 | the fixture's |

**Why they are the fixtures'.** Each failing call is handed the temporary directory as it is spelled: `std::env::temp_dir().join(...)` goes straight to the store (`crates/storage/src/lib.rs:2331` opens with `SQLITE_OPEN_NOFOLLOW`, and SQLite answers a link in the path with its "unable to open database file"), to the Kernel (`crates/kernel/src/durable_fs.rs:152` opens each directory with `O_NOFOLLOW`), to the harness closure store (`crates/host-runtime/src/harness_closure.rs:699`) or to the in-process host. The product does not do that: its entry resolves the data root once (`host_runtime::data_dir_path`, the rule of the wire document's section 4.2) and derives every path from the directory behind the links. The proof that the product is whole: with `~/.local/share` moved to another directory and a link left, both builds pass every act in Pi and in OpenCode (the result's table, place `datahome`), and with `TMPDIR` itself a link they pass every act too (place `tmp`). One line cures the fixtures: take `std::fs::canonicalize(std::env::temp_dir())` where a fixture makes its root, as `crates/host-runtime/src/instance.rs:1164` already does for one test; or the lane exports `TMPDIR` as `realpath` gives it. Under `open` the rule itself refuses: a link that lies in a directory others can write is not followed, sticky or not (`release/data-root-links.json`, "a link in one that others can write, with the sticky bit").

**Where they point at the product.** Four of the messages (A, B, D and, under `open`, G) are what a person is given once a link stands below the data root or in a directory that others can write (the finding `OUTSIDE-use-link-refusal-words` has the commands):

1. A is the line in the daemon's log behind a link at `eidnara/context`: `daemon: store open attempt failed: store: storage backend: unable to open database file: file:<root>/eidnara/context/store.db?immutable=1; trying again for up to 60s`. The store knows that it asked for no link to be followed and tells the person that the file cannot be opened.
2. B is `Daemon status: running (kernel_starting)` / `Remediation: wait_and_retry` behind a link at `eidnara/context/kernel` or at its `artifacts`: `Daemon start` has said `running (started)` with exit 0, and 60 s later the log names the file, `kernel store I/O failed: "<root>/eidnara/context/kernel/kernel.sqlite"`, and no link.
3. C (corrected 10:40 UTC, after I installed an admission to try it; the first wording of this point said that the cause is swallowed for the person, and that is not so). Inside the daemon `crates/daemon/src/search_lifecycle_owner.rs:700`, `:749`, `:795` and `:1062` map every failure of reading the admission's records to `Denial::NoManifest` for the owner's own intents, and that is what the tests print. The surface a person reads keeps the cause apart: with an admission installed (`eidnara-host install-search-admission`, then `search status`: `"admission":{"state":"admitted"}`) and `~/.local/share/search-admission` then moved and a link left, `eidnara-host search status` reads `"admission":{"reason":"records_unreadable","state":"refused"}` with `"blocked":"admission closed: runtime-manifest.json could not be read: managed directory component"`, and the daemon's log `daemon: search admission record refused: runtime-manifest.json could not be read: managed directory component` (`out/probe/search-admission-link.txt`). So C is the fixtures' alone. What the product owes here is the word again: "managed directory component" for a link, and `Daemon status: running (healthy)` with no line of the search that went off.
4. D is `Daemon start: stopped (harness_unavailable)` with no further line behind a link at `eidnara/harness-closures`.
5. G names the link and not what is wrong with it: `wrong type, owner, mode, or link count`. Of a link whose own owner and mode are right, the fault is the directory that holds it. The CLI's text for the same state says it (`Eidnara refuses its data root: there is a directory on the way, and other users can write it. \`chmod g-w '<home>/.local'\` takes that away. A link on the way must lie in a directory that only its owner can write, so not in /tmp itself.`); the host's own line, which `eidnara-host status` and the daemon's log carry, does not.

**What I would change.** In the tests: one helper for a fixture's root that resolves the temporary directory, and the lane's `TMPDIR` exported resolved until then. In the product: the three texts of finding `OUTSIDE-use-link-refusal-words`.

**Limits.** One run a mode on one host with other work beside it; I read the first panic line of each failing test and no further; the 142 of the lane are not reproduced by name, since I do not know its eleven programs: the lane's two messages are A and C here, and its "insecure runtime directory component" is F.
