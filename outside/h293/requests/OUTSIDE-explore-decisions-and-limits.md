OUTSIDE explore: the decisions of the seat h293, what was not run, and what stands where

## What I need

Nothing. This is an outside seat's record for the lead, beside its result.

## What I have

Seat h293 (explore, system), 4 hours from 21:11 UTC on 29 December 2026, host x86_64 (`uname -m`; the session text named aarch64).

**Decisions that change what a ticket would deliver** (the question, what I chose, why).

1. Take the lead's bet or replace it? Taken as dealt. The nearest earlier bets are h279 (the sixteen combinations: no cell with an edit and no summarizer), h266 (the edit that was never applied) and h252 (one capability at a time); I built the cell that h279 found empty.
2. Which tip? origin/main at 619d64fd7 as it stood at 21:11 UTC. The checkout stood at ec3143933, a commit of weeks ago; the branch is cut from the tip.
3. Which shape for the prototype: the fold engine as the editor of a session that it does not summarize, or the drop grafted into the additive pass? The first, for 68 lines: the engine already serves a session whose summarizer cannot run, and the owner's rule asks to reuse a mechanism that does the job. The additive pass mints no tag and refuses a frozen set with a `red:` unit, so the second shape is a change of that pass and of the plugins' reading of it. The price of my choice is argument 3 of `OUTSIDE-explore-smallest-ticket`: more than the drop rides along. The half-drop day showed how much (`OUTSIDE-explore-engine-takes-kept-outputs`), and the third commit takes the engine's own selection out.
4. The switch: on in all three sessions, or a key? A user-tier key, `compaction.edits`, false where it is not set. `compaction.enabled` false promises today that Eidnara stops managing the window, and a default would break that for every person who set it. Without the key the prototype changes nothing (4,348,665 tokens against 4,348,665).
5. A second commit? Added when the first runs showed that the first commit serves nothing without a pause, and kept apart so that each can be read alone. It changes the default path too (a session with the fold on before its first summary), which is why it cures the finding about the fold on and why one test of the daemon fails on it.
6. The day. Two outputs of 26 KB a turn, so that the harness's own compaction falls inside 25 turns; the drop asked by a call beside the turn's tool calls, so that every arm makes the same number of requests; a day with no pause and a day with four, the pause made by `cache_ttl` "10s" and 14 s of waiting, since no test may change the host's clock; then the same day with an agent that reasons, with one that asks for no drop, with one that drops one output of two, and at 60 turns.
7. The counting. Tokens as bytes/4, which the scripted provider also reports as the usage. The cache as an ideal prefix cache (the prefix a request shares with the conversation's request before it, cache points left out, cold behind a pause). Priced = 1.25 × uncached + 0.1 × cached. Production lines by `git diff --numstat` outside tests and documents: I found no script of the repository that counts them.
8. The repository's checks on the prototype. Run: `tsc` and lint of both plugin packages, the comment-marker and Python-file scripts, `cargo fmt --check`, the daemon's `transform::`, `config::`, `who_is_asked` and `fold_authority` tests, `context-core` and `cache-stability`, and `bun test` of both plugin packages. Not made green: 1 + 2 daemon tests and 4 + 3 plugin tests fail on expectations that the key or the second commit changes; they are listed in `OUTSIDE-explore-smallest-ticket` as what a ticket owes. With the third commit: `cargo fmt --check`, the comment-marker script, and the daemon's `selection::` (38 of 38), `transform::` (479 of 480) and `config::` (230 of 232, the filter alone) tests, the same three failing; the plugin packages are not touched by it. No review panel was run, by the lead's bound, and no pull request was opened.
9. The daemon's kill in one probe: SIGKILL went only to the daemon that the probe's own harness had started, found by the pid in the record under the cell's own data root and by the binary's name.
10. A third commit? Added at 23:33 UTC, when the half-drop day showed that the engine selects outputs by itself, and kept apart as the second is. Build C is the branch at `a4084fb32`. Build D (commits 1 and 3) is no commit of the branch: it is that head with `git revert --no-commit 85370488d` in the tree, built and put back; its patch is `outside/h293/records/build-D.patch`. Builds C and D were installed by putting their host package (`eidnara-host-linux-x64-gnu-0.1.0.tgz` of the same `build.sh`) into a copy of build B's install, since the daemon alone differs; the binaries' sums are in `outside/h293/records/builds-c-d.txt`.

**What was not run, and what a pass leaves open.**
- No real model and no real provider. The scripted model writes no prose, drops every output one turn after it used it (or one of two, or none), and in the reasoning cells every step is reasoning and tool calls alone; a real model stands between these.
- The cache figures are a model. They say which bytes a provider could have read from its cache, not what one billed.
- In Pi I did not get an extension behind Eidnara's handler, so the edit that the harness does not apply is shown in OpenCode alone.
- Claude Code's profile, subagents, and a session with a `<project-memory>` block of real size were not run.
- The half-drop day was not run on build B with pauses, and no cell has `smart_drops` on, so supersession by itself is not shown.
- Two runs of each of the 34 cells of the matrix, one run of the cells with other settings and of the probes. 33 cells differ by at most 80 tokens of 3 to 5 million between their runs; `oc-B-on-N` differs by 1.0 percent, since the summarizer's answers land at other turns. In the second run of the matrix 17 lanes were given ports that the probes' scripted providers still held; their records were empty and I ran those 17 again on free ports.

**A slip of mine.** At about 21:37 UTC one shell line of mine held `python3 --version` with its output thrown away, beside a search for the schema's script. The lead's bound says to start no Python interpreter, also not for its version. Nothing was written in Python and none was started otherwise.

**Further avenues, one line each.**
- `crates/daemon/src/selection.rs:746` (`select_agent_drops`) with the scheduler: serve agent drops under pressure down to a low mark instead of behind 20 tags; 588.8k uncached tokens at 20 protected tags against 371.3k at 5 in the same day.
- `crates/daemon/src/boundary.rs:864`, `:919` with `crates/context-core/src/lib.rs:100`: the summarizer counts on queued drops that no pass can serve before a first fold; 11 refused turns in OpenCode.
- `crates/daemon/src/transform.rs:9472`: the tag of a tool result in OpenCode's exempt message; 632.8k uncached tokens against 356.1k.
- The fold under a full window: a low mark for the fold; 1,736.4k uncached against 321.4k and 17 summarizer calls in 25 turns.
- `pending_agent_drops`: rows whose block no request holds any more stay and show as pending; 12 of 18 rows behind one compaction.
- An undo and the queue: a drop outlives the undo of the call that asked for it; 4 of 12 rows behind one revert.
- A fork: the parent's frozen `red:` units are not carried; 52,700 tokens come back for two turns.
- The drop in the additive pass: the shape that brings the drop alone, with no tag and no engine in a session that asks for neither.

**What stands where.**
- The branch `eid-outside/eid-1/outside-h293-system` on the remote: the prototype's three commits (`e620f5029`, `85370488d`, `a4084fb32`), and `outside/h293/` with the rig, the tables, the records and the requests as filed. No pull request.
- `~/research/outside/h293/` on the seat's host: the tables, every cell's record, the store's dump and the daemon's log of the cell with the fold on, the build and test logs, a copy of `outside/h293/` of the branch, `peer-logs-all.tar.gz` (the scripted provider's line for every request) and `bodies-all.tar.gz` (every request body it kept, 332 MB); its `README.md` lists them.
- The scratch directory `/data/tsw/tmp/h293.fyB2Cg` was removed at 00:06 UTC on 30 December; the 204 scripted models of the seat were stopped before that (each by its own pid file and command line), no daemon of the seat ran, and every data root is gone. One build tree stands, the checkout's own `target/`.
- Requests of the seat: `OUTSIDE-explore-bet`, `-road-of-a-drop`, `-table-requests-1`, `-2`, `-3`, `-table-ways-wrong`, `-cache-cost-of-a-drop`, `-fold-on-drops-nothing-without-a-pause`, `-fold-on-reasoning-a-summary-a-turn`, `-opencode-late-tag-writes-output-twice`, `-engine-takes-kept-outputs`, `-smallest-ticket`, this one, and `-result`. No answer to any of them had arrived when the seat ended.
