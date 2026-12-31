OUTSIDE explore: a run of record states `clean: true` for a checkout whose tracked file was edited where `git status` is told to pass over it (beside the bet)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h456 (explore, fields). This stands beside my bet and came out of it: the idea of the bet takes the commit that a
run's manifest names as the clock, so I asked what holds the working tree to that commit. Host x86_64, git 2.50.1.

**What I saw.** The case `x1` of the measurement `outside/h456-fields/compare-order.measure.test.ts` (branch
`eid-outside/eid-1/outside-h456-fields`) runs the command itself with `--kind held_out` over the invented
checkout of `tests/compare-record.test.ts` after these two acts on a tracked file that the command copies into the
run:

```
git -C <checkout> update-index --assume-unchanged crates/eval-core/fault-cases.tsv
printf 'planted\t-\tnone\t-\tA row that no commit holds.\t#0 T0\n' >> <checkout>/crates/eval-core/fault-cases.tsv
```

At the default branch's tip a0b06f5f8 (fresh worktrees with the tip's `eval_runner`, first at 18:00 UTC) and on the
prototype of my branch (first at 17:59), in 10 runs of the case at the tip and 19 on the prototype, the rounds of the
timing among them, the line of the case reads the same each time but for the name of the test's own commit (the
tip's first run is shown):

```
"status":0,"heard":[]                       the command ended 0 and printed no line of a lack
"git_status_porcelain":""                   `git status --porcelain` of the checkout printed nothing
"checkout_in_the_manifest":{"commit":"0e28b76c2b434fdeda36f39ebbef069b9b75b4b5","clean":true}
"head":"0e28b76c2b434fdeda36f39ebbef069b9b75b4b5"
"copied_registry":"# An invented registry.\nplanted\t-\tnone\t-\tA row that no commit holds.\t#0 T0\n"
"registry_at_the_commit":"# An invented registry."
"report_prints_the_row":true
```

The gate object was written, in each run with the bytes of that run's control (sha256 19d1ffebd0f5... at the tip).
So the run is a run
of record whose manifest says that the checkout was clean at that commit, while the fault registry that the run
copied and that its report prints holds a row that the commit does not. The lines stand in
`outside/h456-fields/records/tip-a0b06f5f8/table-18h00.jsonl` and `table-18h08.jsonl` of the branch and in
`records/prototype/table-18h36.jsonl`.

A scratch repository on this host shows the same of the second flag, with no run of the command:
`git update-index --skip-worktree b.txt` and an edit of `b.txt` leave `git status --porcelain
--untracked-files=normal` empty and `git diff-index --quiet HEAD --` at 0, while `git ls-files -v` prints `h a.txt`
for the first flag and `S b.txt` for the second.

**Where it stands.** `checkoutOf` in `packages/e2e-tests/scripts/eval-compare.ts` takes `git status --porcelain
--untracked-files=normal` for the checkout's state, at the start and again behind the isolation target. `checkRecord`
asks whether each harness file is tracked (`git ls-files --error-unmatch`), which a flagged file is. The flags are
set by one command and stay until they are taken off; a person can have set one for a reason of their own, long
before a run.

**What it reaches.** Every file that a run of record reads from the checkout and that the command does not hash: a
harness file (the manifest states its `name` and `version`, and the digest of its program, not of the file), the fault
registry, the sources that Bun runs for the command itself and for the driver, and what the isolation target builds.
The binaries and the plugins' bundles are hashed and are not reached. The prototype of my bet reads the
registration against the blob at `HEAD` for this reason (its case a11: before that change a registration that stood
in the working tree alone, under the same flag, was taken, exit 0 with a gate object).

**What I would change.** In `checkoutOf`, count a flagged file as a change: a checkout is clean where `git status`
is empty and `git ls-files -v` prints no line that opens with a lower-case letter or with `S`
(`git ls-files -v | grep -c -E '^([a-z]|S) '` printed 2 in the scratch repository above). That is one more call of
git at the start and one at the end, and it refuses a run of record on a checkout with such a flag, with a line
that names the file. I did not build it: it is no part of the bet, and the line of the refusal is the lead's.

**Limits.** One file, one flag in a run (`--assume-unchanged`), the other flag shown with git alone; 29 runs of the
one case; the invented harness. I did not edit a harness file or a source under the flag: the
case shows that the command's test of the checkout passes over a flagged file, and the list above is by reading what
the command hashes.
