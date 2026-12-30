OUTSIDE use: the resumed half of `resumed_task` refuses the record that a fresh start of the same task takes (7 of 7 on stores written by the README's road), and its line names no next act

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h375 (use, usability; for the source's statement O3.2). Build: the default branch's tip `225fe36e0c`, host x86_64; the example `resumed_task` from the checkout (debug); the pinned build of release 1 (rows c*) and a release build of the tip (rows t*) as gateway and daemon, each under a data root of the seat's own; records written by the README's seeding statement with `directory` and `existing_project:true`. Runs between 21:58 and 22:05 UTC on 30 December; `~/research/outside/cases-pinned.sh`, `cases-tip.sh`, logs `pinned-run1.log`, `tip-run1.log`, `tip-run3.log` under `~/research/outside/logs/`.

**What I did.** The first start of the task took a record and saved its pair. Then the record was retired and a record with the same word written in its place (a new key, as the contract says a writer does: "A writer that retires a memory and writes a new one in its place starts a new key"). Then the second start.

| Row | Build | The record left for the saved query | The second start, standard error | Status |
| --- | --- | --- | --- | --- |
| c4 | pinned | a replacement, source kind `assistant` | `the record is gone or marked outdated; finding again`, `only a record marked `inferred` is left; no result` | 1 |
| c4u | pinned | a replacement, source kind `user` | the same | 1 |
| c5 | pinned | another fact of the project with the word, source kind `assistant` | the same | 1 |
| t4 | tip | a replacement, source kind `user` | the same | 1 |
| t6 | tip | behind `workspace delete-memory`, a record written anew | the same | 1 |
| t8c | tip | alice's own record saved; under no name a record of the workspace holds the word | the same | 1 |
| t8c | tip | the same, under `--principal bob` | the same | 1 |

In row t4 I then started the same task with the same directory, query and gateway and a state file that did not stand yet:

    [t4.second] stderr: resumed_task: the record is gone or marked outdated; finding again
    [t4.second] stderr: resumed_task: only a record marked `inferred` is left; no result
    [t4.second] exit=1
    [t4.fresh-first] stderr: resumed_task: half way; the state is in `/data/tsw/tmp/h375.Hpt5ex/state/t4-fresh.json`
    {"key":"mem_4fac5010bfc894689796b04184ec7689","query":"t4charlie","revision":1,"source":"memory"}
    [t4.fresh-second] stdout: {"content":{"category":"FACT","rationale":"","summary":"the tide table t4charlie is printed on Friday"},"key":"mem_4fac5010bfc894689796b04184ec7689","label":"inferred","revision":1,"source":"memory","told":"content"}

**The counts.** 7 of 7 second starts that found a matching record behind `missing` took none and ended with status 1; 1 of 1 fresh start took that very record and printed it with its label. So a task that remembers what it used is worse off than one that forgot: the next act that works is to delete the state file, and the line does not name it. On a store that the README's road wrote, the fallback "it finds again by the saved query" has no case in which it prints a result: every seeded record is `inferred` on both builds, whatever its source kind.

**The sentences.**

- The example's header, lines 10 to 11 and 17 to 18 of `crates/portable-conformance/examples/resumed_task.rs`: the first start "reads the first result with no label or, where each has one, the first"; the second, behind `missing` and behind `outdated`, "takes the first result with no label". The two rules differ, and the header gives no reason.
- The contract's client rule on a saved pair: "If it still needs the current fact, it may send a Find with the saved query. It reads any replacement it means to use and follows the caller's action for any label on the content it receives." The caller's action for `inferred`: "Use it as a claim: show the caution with it, and check what it says before an act rests on it." Neither says to take none.
- The contract on what a build serves, lines 1657 to 1659: "A memory that an integration commits, one whose writer is the user among them, has the label `inferred` from its write on, so a client of this build meets a label on nearly every such memory." So the rule "no label or nothing" leaves out nearly every memory that an integration committed, and takes what capture approved as the user's own statement.
- The behaviour is meant and held: `crates/daemon/tests/portable_build/resumed.rs` lines 89 to 91 ("once the record is retired the task finds one that matches and takes none ... A task that takes the first result prints that record") and line 142; `crates/daemon/tests/portable_gateway/resumed.rs`, `behind_outdated_and_missing_the_task_finds_again_and_takes_an_unmarked_record`. I do not say the tests are wrong. The repository's own walk of typed statements passes here, since capture's approved statements have no label (my run of `packages/e2e-tests/scripts/typed-walk.ts` at the tip: "used by the host's task, resumed and told `changed`" in every cell that states its reading; the result table has it).

**What it means for the statement.** The example is the published pattern of "the host fetches the current revision when needed". Behind a retired pointer, "the current revision" is a record under another key, and the pattern fetches it only where that record is one of the few that carry no label. For a host whose memory is written by an agent's tool or by a seeding of its own, the resumed task ends without a fact though one stands, where the same host with no state gets it.

**What I would change, one of two.** (a) The line: `only a record marked `inferred` is left; no result` gains what a person does next, as "; a start with no state file takes it", and the header says in one sentence why the resumed half is stricter than the first. No behaviour changes. (b) The resumed half takes, where every result has a label, the first that is not `outdated`, as the first half does, and prints its label, which "a host shows with the content": about 8 lines in `Gateway::resumed`, and the two tests above turn. I would take (a) unless the lead wants the example to follow the contract's row for `inferred`.

**Limits.** Seeded records alone (one label, `inferred`); one run a row; no record marked `outdated` or `disputed` was made by hand.
