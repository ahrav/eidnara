OUTSIDE use: a line whose --workspace names one workspace and whose --directory names another takes the directory's memory, and no act's answer names what it took (5 of 5 such slips changed a workspace that the line's id does not name)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h357 (use, ergonomics), host x86_64, for the source's statement O2.6. Build: the default branch at efdde66b39fda33d8e1c8f6b65875d3486300b73, `cargo build --release -p daemon --bin eidnara-host --locked` and the README's payload steps; `eidnara-host --version` prints `sha256: 54e2ea1f0d2309b6867ec0a58ddf355bd84fc4e22e325d5be6cca6f78972f09e`. One data root `a` with four workspaces that a host names by id (`alpha` 5 memories, `beta` 4, `alpha-2` 3, `Alpha` 2) and three projects named by their folder (`$P/alpha` 6, `$P/beta` 7, `$P/plain` 8), made with the README's seeding statement; two more data roots stand beside it. `host` is the README's shell function (`XDG_DATA_HOME=<root> eidnara-host "$@"`). Before and behind every line I read `workspace show` of every workspace of every root; "moved" below is the difference of those two reads. Every line with its two streams, its exit status and both reads stands in `~/research/outside/slips.log` (97 records) and on the branch `eid-outside/eid-1/outside-h357-ergonomics` under `outside/h357/`.

**What the documents say.** README, "Turning Eidnara off": "add `--directory` with the project's root to `show`, `archive` and `restore`: the directory alone then says whose memory is meant." "Deleting one project's memory": "The directory alone then says whose memory is deleted, and the id is not read, so check the directory before you run it." "Erasing one memory": "give any id for `--workspace`". The option `--workspace` stays required (`workspace archive requires --workspace`).

**What ran.** Five lines in which the id and the directory name two different workspaces of the data root, each an ordinary slip: the id changed in a line from the shell's history and the directory left, the neighbour's directory pasted, a link that points at the neighbour's folder.

```
C01 $ host workspace archive --workspace beta --directory $P/alpha --operator op-1
    {"state":"archived","at":"2026-12-30T18:00:53Z"}
    eidnara-host workspace: the workspace is archived; its memory is kept and its people are served as with memory off; `workspace restore` ends it
    exit 0        moved: a:P/alpha 6 open -> 6 archived      (beta: 4 open, as before)
C02 $ host workspace delete-memory --workspace alpha --directory $P/beta --operator op-1
    {"cause":"claim_artifacts","joined":[],"state":"pending"}
    exit 1        moved: a:P/beta 7 -> 0                      (alpha: 5, as before)
K02 $ host workspace delete-memory --workspace alpha --directory $P/alpha-current --operator op-1      (alpha-current is a link to $P/beta)
    {"cause":"claim_artifacts","joined":[],"state":"pending"}
    exit 1        moved: a:P/beta 8 -> 0
I10 $ host workspace erase-record --workspace beta --directory $P/alpha --key mem_472ec7cdcebd4ba5fd481c4bdc5428a0 --operator op-1
    {"cause":"claim_artifacts","joined":[],"state":"pending"}
    exit 1        moved: a:P/alpha 7 -> 6
H01 $ host gateway --seed '{"workspace":"alpha","directory":"$P/beta","existing_project":true,"write":{"put":{"name":"h01","memory":{...}}}}'
    {"object_id":"mem_2d386841d0740db8b4187867aa22da0b","revision":1}
    exit 0        moved: a:P/beta 7 -> 8
```

In 5 of 5 the workspace that changed is not the one that the line's `--workspace` (or the statement's `workspace`) names, and in 5 of 5 neither stream holds the folder, the root, an id or a count: the two lines of C01 are, to the byte but for the time, the two lines of the archive typed right (record 04 of the log), and the lines of C02 and K02 are those of the delete typed right (record 06). In 0 of 5 did the workspace that the id names change. The deletes read exit 1 with `pending` because every delete of a workspace that holds memories does so at its first run on this installation (seat h342's finding `OUTSIDE-use-every-delete-answers-pending-first`); the 7 and the 8 memories were gone at that first run.

`show` is the one act that names what a directory resolved to: record K01, `host workspace show --workspace alpha --directory $P/alpha-current`, prints `{"memories":8,"kept_for_one_person":0,"state":"open","root":"$S/p/beta"}`. The four acts that change something print no `root`.

**What it costs.** The operator's own record of the act (the shell's history, a runbook, a ticket) reads `--workspace alpha`, and the memory that is gone is beta's. Nothing that the command printed, and nothing that the daemon logged (its log held three lines of its start and none of the 97 lines' acts), lets a second person find which workspace a line took: they have to read `show` for every workspace they know of and compare with counts that they kept.

**Where it stands.** `operator_bind` in `crates/portable-gateway/src/delete.rs` (line 179 at efdde66b3) makes the Bind of an order with `existing_project: directory.is_some()`, behind which the id identifies nothing; `MemoryOrder::send` (line 143) has the resolved `root` in hand and uses it for the two refusals alone; `Settled` (line 96) is the printed line and holds `state` and `at`; `order_memory` and the constants `ARCHIVED`, `RESTORED`, `DELETE_DONE`, `DELETE_PENDING` in `crates/daemon/src/bin/eidnara-host.rs` (lines 1095 to 1128) print one line an act whatever was taken. `Shown` in `crates/portable-gateway/src/show.rs` (line 29) has the member `root`.

**What I would change.** The line that an archive, a restore and a delete print on standard output names what the order took, as `show`'s line does: `root` where a directory was given, and the count of memories that the workspace held when the order arrived. A prototype of that stands on the seat's branch (commit 78e8f260f; `OUTSIDE-use-prototype-the-line-names-what-it-took.md` has what it prints for these lines: RC01, RC02 and RK02 there name `"root":"$S/p/alpha"` and `"root":"$S/p/beta"`). A refusal of an id beside a directory is not open, since the README has the operator "give any id"; a sentence in the archive paragraph that the id beside `--directory` is not read (it stands under "Deleting one project's memory" and "Erasing one memory" alone) costs one line.

**Limits.** One host, one build, one run of each line, stores of at most 12 memories a workspace, no principal, search not set up, no harness session open. The erase's cross-workspace slips without a directory are refused, 6 of 6 (see `OUTSIDE-use-done-for-nothing-and-pending-for-all.md`).

**A look past `show`.** The census reads the product's own count, so I repeated C02 once on the second pass's data root (19:03 UTC) and counted the distinct seeded texts in the Kernel store's two files (`kernel.sqlite` and its write-ahead log) with `grep -a -o`: before the line, 7 texts of the project at `$P/beta`, 8 of the workspace `alpha`, 4 of the workspace `beta`, 6 of the project at `$P/alpha`; behind the first run of `host workspace delete-memory --workspace alpha --directory $P/beta --operator op-1` (`pending`, exit 1): 0, 8, 4, 6; behind the second run 6 s later (`done`, exit 0): 0, 8, 4, 6, and `grep -rl -a` found the neighbour's marker in no file under the data root. So the texts of the folder that the directory named are gone and those of the workspace that the id named stand, as `show` said.

**The second pass.** Every record was typed a second time on fresh data roots of a second build of the same commit (`outside/h357/out/slips-2.log`): C01, C02, K02, I10 and H01 moved the same workspaces and printed the same lines but for the times.
