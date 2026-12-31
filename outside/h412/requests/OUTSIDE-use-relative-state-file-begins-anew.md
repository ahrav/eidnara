OUTSIDE use: a state file named relatively begins the host's task anew under another working directory, with status 0 and the words of a first start

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h412 (use, ergonomics), statement O5.5, host x86_64. Build: the default branch at `3e3647d13c315b07269661fe9cf0387a148b221d`, debug profile; the instrument `packages/e2e-tests/scripts/h412-second-start.ts` at `914d1654b8` on `eid-outside/eid-1/outside-h412-ergonomics`; records under `~/research/outside/h412/out/run1/`, `run2/` and `pinned-by-hand/relative-state.txt`.

**What I did.** In each of the typed walk's four tellings the person begins the example `resumed_task` behind the decision from the home, with the state file named as a person names a file, `cd ~; resumed_task task-rel.json <directory> "temporary file prefix" <eidnara-host> gateway`. The task says `resumed_task: half way; the state is in `task-rel.json``. Behind the correction and the second restart the same line is started again from another working directory, which is all that differs: `/`, the default of a system unit (`d1`); the workspace itself (`d2`); the home again, as a control (`d3`); and with the state file written `~/task.json`, which no shell expands in a unit file or behind `env` (`d4`). `TMPDIR=<dir> H412_OUT=<records> bun scripts/h412-second-start.ts "" "d"` from `packages/e2e-tests`.

**What I saw, word for word**, each 8 of 8 (four tellings, two runs):

- `d2`, from the workspace: status 0, nothing on standard output, and on standard error, behind the gateway's three lines of a Bind, a Find and a Read, `resumed_task: half way; the state is in `task-rel.json``. These are the words and the status of the first start. The task has begun anew and left a second state file in the person's project. By hand on the pinned build of release 1's daemon: `-rw-------. 1 tsw tsw 110 Dec 31 05:37 proj/task-rel.json` beside the one in the home. The same line a third time, from the workspace, prints a result, of the task that was begun there.
- `d1`, from `/`: status 1, `resumed_task: the state file was not written`. The gateway's log ahead of it shows `bound`, `complete`, `content`: the first half ran whole and failed at its last act. An operator who started a task again reads that a file was "not written" and is not told that none was read.
- `d4`, `~/task.json`: status 1, the same line.
- `d3`, from the home: the correction, told `changed`, status 0.

**Why it matters for the statement.** At the restart that the statement names, the task of `d2` gives its supervisor a success and no result, and the half of the work that the first start did with the decision is dropped without a word; it "finds the correction" only as a task that never knew the decision. Nothing in the line tells the two starts apart: the half-way line prints the name as it was given, so a log of the unit reads the same at the first start and at the mistaken one.

**Where it stands in the code.** `crates/portable-conformance/examples/resumed_task.rs`: `Task::run` opens `self.state_file` as given and takes `ErrorKind::NotFound` for "no state yet" (line 168); line 178 prints the path as given; `Task::of` (line 150) holds the directory to an absolute path and the state file to none. The header says "Where the state file does not stand, the task finds with the query", which is what it does.

**What I would change.** One line on standard error before the first half: that no state stands at the path, with the path made absolute against the working directory, and that the task begins; and the half-way line with the same absolute path. Then `d1`, `d2` and `d4` name their own cause (`no state at `/task-rel.json`; beginning the task`) and the supervisor's log differs between a first start and a mistaken one. I am prototyping it on my branch. Holding the state file to an absolute path, as the directory is held, would close the case whole and break a line that a person types today.

**What this leaves unestablished.** The example is the tree's own stand-in for another system's host; a host that keeps its state elsewhere has none of this. The fixture daemon for the 32 starts, the pinned build's daemon for the listing by hand. One host, two runs.
