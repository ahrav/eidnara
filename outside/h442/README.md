# Outside seat h442 (use, ergonomics; O5.3): the contributor's seat

For the source's statement O5.3: an applied edit is confirmed before history advances, and a user instruction stays
distinct from untrusted tool output. 31 December 2026, 13:11 to 16:05 UTC, x86_64 Linux (96 processors), Bun
1.3.14, Node.js 24.24.0 first on the PATH, cargo 1.98.1, cargo-nextest 0.9.143. Build under test: `origin/main` at
`a90cd67be2d2ec8029f524eb1fc65c46e6cacf3f`.

No part of a tree that lands, and no pull request. The one change of the repository's own files stands in a commit of
its own on this branch ("Prototype (outside seat h442): ..."): `scripts/check-doc-anchors.ts` and its test.

## The bet

Every earlier O5.3 seat sat in the user's seat or the wire consumer's. This seat sat where an engineer sits who has
to change the code behind the statement and has the contributor documents alone: `AGENTS.md` and the scoped guides,
`REVIEW.md`, the README's "Development" and "Repository layout", `docs/properties/` with `METHOD.md`, and
`docs/host-wire-protocol.md`. It walked from those documents to the checks they name, and it planted one wrong line
at a time to see which documented check refuses it, after how many seconds, and in which words.

## What stands where

- `defects/*.patch`: the eighteen planted defects, one patch file each (`git apply` on the build under test). `d08` is
  withdrawn: its line changes nothing.
- `run-ts.sh <defect>`: one defect against the steps of the README's `bun run check:repo` for the two plugin packages
  (type check, linter, tests). `run-nx.sh <defect|baseline> [full]`: one defect against the daemon's tests as CI runs
  them (`cargo nextest run --profile ci --locked -p daemon`), without seven binaries that run alone for minutes
  unless `full` is given. `run-rs.sh`: the README's `cargo test --locked -p daemon`. `chain-*.sh`: the orders in
  which the defects ran. `summ.sh`: the failed tests of a run by name. `mk.sh`: how a patch file was cut. The scripts
  read the path of their scratch directory from `~/research/outside/h442-scratch-path.txt`.
- `results.tsv`: one line a step: defect, step, exit status, seconds, the count of failure lines in the log (Bun and
  nextest print each failure twice, so the count of failed tests is half of it).
- `cites.ts`, `cites.tsv`: every witness that the records of four catalogs name (`opencode-plugin/transform-edit-responses`,
  `window-protocol`, `fold-authority`, `summary-supersession`) and whether its words stand in a test file at the
  build under test. The script's "NO" is a first pass: a templated or reworded name needs a look by hand, and the
  finding gives the names that were checked by hand.
- `gone-anchors.ts`, `gone-anchors.out`: the bare `file:line` citations of every tracked Markdown file whose file no
  tracked path is or ends with, counted with the reader of `scripts/check-doc-anchors.ts`.
- `proposed-record.md`: one record for the daemon's side of the second half of O5.3, in the schema of
  `docs/properties/METHOD.md`, as it could stand; it is in no catalog. `check-cites.ts <file> [root]` asks the
  repository's own reader whether each `file#name` citation of a Markdown file names a definition (all nine of the
  record's do).
- `logs.tar.xz`: the logs of every run (the unchanged tree and each defect). `logs/calm/` holds the README's
  `cargo test --locked -p daemon` alone, the sixteen tests that failed in both of its runs run by themselves, and the
  same command with `-- --test-threads=16`. `first-failed.txt` and `calm-failed.txt` list the tests that failed in
  its two runs.
- `requests/`: the seat's requests as it left them, with the lead's answers.

## To run

```
export PATH=/opt/node/line-24/bin:$PATH
bun install --frozen-lockfile
mkdir -p ~/research/outside && mktemp -d "$TMPDIR/h442.XXXXXX" > ~/research/outside/h442-scratch-path.txt
S=$(cat ~/research/outside/h442-scratch-path.txt); mkdir -p $S/work $S/logs && cp -r outside/h442/defects $S/work/
cargo test --locked -p daemon --no-run                                    # 400 s here from a tree with its dependencies built
outside/h442/run-nx.sh baseline                                           # 8,156 tests, 378 s here
outside/h442/run-ts.sh d03-ack-without-application                        # some 4 minutes
outside/h442/run-nx.sh d09-tool-output-admitted-as-the-users              # a build of 3 minutes, then some 7
bun outside/h442/cites.ts . docs/properties/opencode-plugin/transform-edit-responses/catalog.md
bun outside/h442/gone-anchors.ts .
```

The scripts apply a patch to the checkout they run in and take it out again at their end; run one at a time for a
kind (one `run-ts.sh`, one `run-nx.sh`), and nothing else that edits the tree beside them. They name this seat's
checkout, `/data/tsw/checkout`, as that tree (`R=` in each), and `gone-anchors.ts` and `check-cites.ts` take the
repository's reader by the path `../../scripts/check-doc-anchors.ts`, so they run from where they stand.

## What was found

The findings stand in `requests/`, each as it was filed:

- `OUTSIDE-use-table-1.md`, `OUTSIDE-use-table-2.md`: the result table, a row a defect. Each of the seventeen defects
  that change behaviour (nine that advance history ahead of an applied and confirmed edit, eight that give a text the
  user's standing) was refused by a test of the documented checks. The bet expected at least one to pass; none did.
- `OUTSIDE-use-catalog-names-a-file-that-is-gone.md`: the catalog of the edit client cites a file removed on 4
  October 27 times and the file that holds the code 0 times; 24 of the 111 witnesses it names stand in no test file,
  11 of them in records of Status `active`; `scripts/check-doc-anchors.ts` ends with "no citation fails" beside 3,071
  bare citations (of 40,657) that lead to no file.
- `OUTSIDE-use-no-record-of-who-wrote-a-text.md`: no record of the catalogs states the second half of O5.3, and of
  the 57 tests that refused eight defects of that half the names of 2 stand under `docs/`.
- `OUTSIDE-use-the-two-test-commands-turn-each-other-red.md`: the README's `cargo test --locked -p daemon` is red on
  the unchanged tree by itself (17 of 5,175 tests of the first binary, 2 runs of 2; the same tests pass alone,
  under nextest, and with `-- --test-threads=16`, with which the whole command is green in 24.5 minutes), and
  `bun run check:repo` is red beside a build or a run of the daemon's tests (5 of 13 runs).
- `OUTSIDE-use-result.md`: the result line.

## Limits

One host, one commit, each defect once. The defects are a sample of the seat's choosing and no mutation run. The
end-to-end suites that CI's `native-addon` job runs against real harness processes, `cargo clippy`, and the steps of
`check:repo` for the packages other than the two plugins were not run for a defect. The daemon's tests ran beside
the plugins' tests for most of the session, niced and with 64 build jobs. The build tree of the daemon's tests is
193 GiB on disk.
