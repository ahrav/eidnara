OUTSIDE use: the README names the example `resumed_task` in one sentence and gives no way to its first result (6 typed lines, 0 of them in the README, 4 stops)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h375 (use, usability; for the source's statement O3.2). Build: the default branch's tip `225fe36e0c`, host x86_64 (`uname -m`). The example was built from the checkout (`cargo build -p portable-conformance --example reference_client --example resumed_task`, 8.97 s), the daemon and the gateway are the pinned build of release 1, unpacked and started by the README's own block under a data root of the seat's own (`$contract/data`; a home and a configuration directory of the seat's own for every process). Run at 22:15 UTC on 30 December; the transcript is `~/research/outside/logs/part1-walk.log`.

**Why this path.** The example `resumed_task` (landed 30 December with #2520) is the one published program that keeps a pointer and no text and asks again before use: the host's half of O3.2 as the repository shows it to a host's developer. The README speaks of it once, inside the walk of the pinned build (README line 1105 at `225fe36e0c`):

    The reference client binds a workspace of its own and maps no project, so it finds nothing that Pi or OpenCode keep. The example `resumed_task` takes a directory and reaches it.

**What I did, as a person with the README alone, and what I saw word for word.** The README's walk up to that sentence ran as written (the block, the marker, the seeding statement, the reference client: `reference_client` printed the Bind, the Find with `mem_d811162c9a5405c613b8bfdc92466aaf` and the content "the harbor opens at six", status 0). Then, for the example:

1. *Stop 1: where is it, and how is it built.* `ls $contract/build` prints `payload`, `payload-manifest.json`, `reference_client`: the pinned archive holds no `resumed_task`. The README's one build line names the other program (line 1159): "To build the client from a checkout, run `cargo build -p portable-conformance --example reference_client`." I guessed `--example resumed_task`; it built.
2. *Stop 2: what does it take.* The README names "a directory" and nothing else. Run with no argument it prints, with status 2:

       usage: resumed_task [--principal <name>] <state file> <directory> <query> <gateway program> [<gateway argument>...]

   With a relative directory (`state/walk.json p/walk harbor ...`) it prints the same usage line and status 2, and no word that the directory has to be absolute. What a state file is, and that the program is started twice, stands in the header of `crates/portable-conformance/examples/resumed_task.rs` alone.
3. *Stop 3: it does not reach the memory that the walk just wrote.* With an absolute directory, the query `harbor` of the README's own walk and the README's gateway:

       {"event":"answered","request_id":"c1","outcome":"bound","duration_us":87806,"wait_us":372}
       {"event":"answered","request_id":"c2","outcome":"complete","duration_us":549,"wait_us":26}
       {"event":"input_ended"}
       resumed_task: the Find named no result

   status 1. The README's seeded memory stands under the unmapped workspace `ws-1`; the example maps the directory. The README's help for this line is written for the other program ("For `reference_client: the Find named no result`, first read the `outcome` that the client printed ... check the query with a word from the seeded summary and the workspace against `scope.workspace` in the Bind reply"): the example prints no Bind reply and no answer line, the outcome in the gateway's log reads `complete`, memory is on, and the query holds the summary's word. None of the four checks leads on. What leads on is a second seeding statement with `"directory":"<the directory>","existing_project":true` in the place of `"existing_project":false`, put together from the list of a statement's members 40 lines further down; it printed `{"object_id":"mem_cefe584a13a17a566a9fad06efc3f132","revision":1}`.
4. *Stop 4: the first start does not come back at a terminal.* It prints `resumed_task: half way; the state is in ...` and reads its standard input to the end (the header says so; the line does not). With `< /dev/null` it returns with status 0. Held open, as a terminal holds it, the process stood after 3 s with no child process, and a `kill -KILL` of it left no process and a whole state file (`~/research/outside/logs/kill-run1.log`), as the header promises.
5. The second start printed the result, status 0:

       {"content":{"category":"FACT","rationale":"","summary":"the harbor opens at six"},"key":"mem_cefe584a13a17a566a9fad06efc3f132","label":"inferred","revision":1,"source":"memory","told":"content"}

**The counts.** From the README's sentence to the example's first printed result: 6 typed lines (the build, the probe for the usage, the start that found nothing, the seeding statement, two starts), of which 0 stand in the README; 4 stops, each passed with the example's source or a guess; 1 README sentence that the walk it stands in contradicts as a person reads it ("takes a directory and reaches it": on the walk's own data root there is nothing behind any directory to reach, and the sentence before it has just said why the reference client finds nothing).

**Where it stands.** `README.md` lines 1099 to 1113 and 1159; `crates/portable-conformance/examples/resumed_task.rs` lines 1 to 36 (the header, which holds everything the README lacks).

**What I would change.** Three sentences and one block in the README behind the reference client's line, and no code: the build line with both examples; the two starts of the example with the walk's own values (`resumed_task "$contract/state.json" "$contract/project" harbor "$contract/build/payload/bin/eidnara-host" gateway < /dev/null`, twice) behind one seeding statement that names the directory; and that the line `resumed_task: the Find named no result` on this root means that no statement has named the directory yet. Or one sentence that sends the reader to the example's header for all of it.

**Limits.** One person, one host, one walk of each step; the counts are of this walk. I did not walk the sentence's own case, a project that Pi or OpenCode wrote, by hand here; the repository's `packages/e2e-tests/scripts/typed-walk.ts` does, and my run of it is in the result table.

**Added at 23:15 UTC: the lines I propose, run as written.** With `mkdir "$contract/project"`, the README's seeding statement with `"directory":"<$contract/project>","existing_project":true`, and then twice `XDG_DATA_HOME="$contract/data" target/debug/examples/resumed_task "$contract/state.json" "$contract/project" harbor "$contract/build/payload/bin/eidnara-host" gateway < /dev/null` from the checkout's root: the seeding printed `{"object_id":"mem_09a8d6e287c796b84b73ba7332c71c86","revision":1}`, the first start `resumed_task: half way; the state is in ...` with status 0, the second the result line with `"told":"content"` and status 0 (`~/research/outside/logs/part1-proposed-block.log`). So the README needs one build line, one statement and one line typed twice.
