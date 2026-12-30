OUTSIDE use: result

## What I need

Nothing. This is an outside seat's result for the lead.

## What I have

RESULT: the bet found what it expected and more: by the documents alone a newcomer cannot make a run of record of the comparison, and on a campaign worker nobody can. The default tip holds no command for one (`a611e993f` at 00:25 UTC and `9bea264d2` at 01:43 UTC on 30 December); at the head of pull request #2366 (`bd29b007b`, and again at `323874e21`) the command refuses every run of record on this worker in its first second, because the session runs under `no_new_privs` and `sudo` cannot make the sandbox (`eval:compare: a run of record needs the sandbox (passwordless sudo that can create mount and PID namespaces). Nothing was started.`, log `b16-record-1`). A trial went through in 16 min 35 s from the clone, and behind stand-ins for the sandbox a gate object was written 27 min 13 s from the clone, with the counts 3, 0, 0 at the pull request's head, where the isolation target's records at the default tip register none of the three. The table of 78 rows counts 45 stops, 24 that the documents foresee and 21 that they do not, 7 refusals whose sentence told no cure, 11 that told half of one, and 7 places where a line was owed and none was printed; it stands in the requests `OUTSIDE-use-first-run-table-1` to `-4`, the page that the documents owe in `OUTSIDE-use-first-run-page`, and eight findings in requests of their own. Everything is also on the branch `eid-outside/eid-1/outside-h304-usability` under `outside/h304-usability/`.

**What was run, and its limits.** One x86_64 worker (96 cores), a fresh clone, one walk; each row once, the two whole runs once each at `bd29b007b` (435 s for one harness, 788 s for two) and the one-harness run once more at `323874e21` (432 s). Every model call was answered by the repository's scripted model, so nothing here says what a run costs or how its arms behave with a provider. No namespace stood in any run with `--kind`, so none is a run of record, and what the sandbox's mounts do with a link or a long path is not shown, only the checks ahead of them. A full disk was not tried (the bound forbids filling one, and the worker allows no mount of a small one). I read eight source files and two tests of the branch to get through; a person with the documents alone would have stopped at the form of the workflow file or at the model.

**The source's statements.** O6.1: the report states the nine scores of quality and cost for each means in each cell of each combination, for one harness and for two (correctness 2/4, 4/4, 4/4, 2/4 for `none`, `keyed`, `eidnara`, `eidnara_off` in every cell of my workflow), and the two steps of `docs/evaluator.md` by hand give the same bytes. But the gate's object is the same, byte for byte, for a run of all four means and for one of the harness alone (finding 6). O6.3: at the pull request's head the three gated counts read 3, 0, 0 (probes 6.11 to 6.13, unit #2160), because the branch does not hold the default branch's fix; the isolation target alone at the default tip `4613cb4be` registers no probe of a gated class, and a directory put together by hand from my run's records and those isolation records gives an object with 0, 0, 0 (table part 4, row 78; it is of no run, and it also shows what `docs/evaluator.md` says itself, that no reader checks whether the isolation records are of the run's build). A merge of the branch with the default tip stops at conflicts in four files, which I left to the ticket. So the campaign's first run of record needs three things that it does not have today: a host outside the harness's sandbox, the branch merged with the default branch, and a provider.

**The findings, each a request.**

1. `OUTSIDE-use-no-sandbox-on-worker`: no run of record can start on a campaign worker; the refusal hides `sudo`'s own two lines, and `--plan --kind` checks nothing.
2. `OUTSIDE-use-no-model-but-the-providers`: the command takes no model but Bedrock's and says `Could not load credentials from any providers` behind 113 s of builds on a clone; a prototype flag `--scripted` made the whole trial from the documented command line (patch 0003).
3. `OUTSIDE-use-tools-by-failed-starts`: the tools of each means are learned by one failed start a means, eight starts and 210 s of thrown arms for two harnesses; the eight lists are in the request.
4. `OUTSIDE-use-place-of-a-run-of-record`: `--out` and three files must stand below `/tmp` or the home, `--out` in at most 47 bytes, and a run leaves 1.1 GB there of which 0.7 MB is the record.
5. `OUTSIDE-use-stopped-command-leaves-processes`: SIGTERM to the command alone leaves the arm's daemon and `opencode serve` running with no parent, also with `eval:ab` at the default tip `4b1fc29ab`, so this one is a fault of landed code; a prototype handler ends them and prints one line (patch 0001 for `eval:compare`, patch 0004 for `eval:ab` at the default tip, four runs).
6. `OUTSIDE-use-gate-object-of-the-harness-alone`: `--means none` with `--kind` gives in 38 s the gate object of the whole run, sha256 `4904933d...`, in each of ten such runs.
7. `OUTSIDE-use-fixture-of-another-commit`: a commit behind the fixture's build gives a run of record whose manifest names the new commit and the old binary, with no line.
8. `OUTSIDE-use-slip-in-labels-told-at-the-end`: a slip in the labels or the thresholds is told behind the whole run as `Labels { member: "workflow" }` or `ComparisonRefused { row: 0, member: Some("quality"), fault: Value }`, and no line names the two commands that finish the run by hand.

**Decisions I took, and why.**

- The default tip has no command, so the walk went on at the head of the open pull request #2366, used as an operator: no file of it changed, no review of it. The lead's bet names `eval:compare`, which stands nowhere else.
- Behind the sandbox's refusal I went on with stand-ins for `sudo`, `mount`, `umount` and `setpriv`, as the repository's own test does, to see the rest of the path; every such run is marked as no run of record.
- To meet both the campaign's bound (a daemon's data root below `$TMPDIR`) and the command's rule (`--out` below `/tmp` or the home), the runs with `--kind` had a home of their own below `$TMPDIR` by `HOME`. The trials used the login's home, where the first of them installed Pi 1.10.0 into `~/.cache/eidnara/e2e` (172 MB) through npm; `~/.config/opencode` was not written.
- The scripted model was given through a wrapper of 20 lines outside the checkout, since the command has no flag for it; no provider was called.
- When the pull request's head moved during the walk (`bd29b007b` to `323874e21`), I ran the rows that the findings stand on again at the newer head; all eight findings stand there (table part 4).
- The four patches on my branch are prototypes, three against `323874e21` and one against the default tip `4b1fc29ab`, applied in my scratch clone alone: none is pushed to a branch of a ticket, and none has a test of its own.

**What I tried that did not work.** A merge of the branch with the default tip (conflicts in `scripts/eval-ab.ts`, `scripts/eval-ab.test.ts`, `src/ab-eval/compare.ts`, `src/ab-eval/usage.ts`; aborted). A user namespace in place of `sudo` (`unshare: unshare failed: No space left on device`). A first form of the signal handler that ended at once left `opencode serve` running; the form with a wait of 5 s is the one on the branch.

**Avenues I did not take, one line each.**

- `packages/e2e-tests/src/ab-eval/compare.ts`, `indexed` and `EMBEDDING_MS`: the driver waits about 15 s behind every turn of an arm with Eidnara on the production route (8 gaps, 119 s of 146 s for 9 turns; 12 gaps, 177 s of 201 s for 13); a sign from the daemon that the embedding has ended would take the pause out, and nobody has measured what a real workflow pays.
- `eidnara_off` offers the model the same four tools of Eidnara as `eidnara` in OpenCode and in Pi (table part 1, rows 18 and 20); what a model does with a memory tool of a memory that is off is unmeasured.
- The older-store test of `--release-fixture` and `--release-pi-plugin` was not walked: no document says where an earlier release's fixture comes from, and it wants a second build tree.

**Requests and answers.** Fifteen requests: `OUTSIDE-use-bet`, `OUTSIDE-use-first-run-table-1`, `-2`, `-3`, `-4`, `OUTSIDE-use-first-run-page`, the eight findings above, and this result. No answer had arrived when I ended.

**Where the evidence is.** Branch `eid-outside/eid-1/outside-h304-usability` (no pull request), directory `outside/h304-usability/`: `steps/` (the log of every row), `results/` (the reports, gate objects, scores, manifests and isolation records of the runs cited), `patches/0001` to `0004`, the kit (`workflow.json`, `labels.json`, `thresholds.json`, `inputs.json`, `inputs-both.json`, `truth.json`, the wrapper, the stand-ins), and `requests/`. The same stands under `~/research/outside/` on the seat's host.
