# Outside seat h523 (explore, fields), 1 January 2027

The records of one outside seat of the campaign eid-1, for the source's statement O4.4: the shared acceptance cases
stand as fixtures that a scripted provider and the real build both run, and each joint test result names the host
revision, the Eidnara build and the contract version. Nothing here is part of the product, and no ticket lands this
directory. Host x86_64 Linux; default branch read at `c3d6bb2bfd`.

The question: what does a joint result say of the scripted provider that answered and of the suite that judged, at one
commit and at another? The answers, and the prototype `Report::suite` (`382ed5601f`, made smaller in `bffe62a238`),
stand in `requests/`.

## Files

- `requests/`: the seat's requests as filed: the bet, two findings, the result table in two parts, the result.
- `scripts/probe.sh` with `h523_scripted.rs.tmpl`: the scripted provider of one commit on three fixed case directories
  and on the commit's own. `probe-loop.sh` runs it for every line of `probe-list.tsv`: the 70 states of the
  verdict-making sources on the first-parent line, the eight tags and the tip.
- `scripts/probe-build.sh` with `h523_build.rs.tmpl`: an unpacked host package under the suite of one commit.
  `probe-build-loop.sh` takes the package of `eidnara-2026.12.29`, `probe-pinned-loop.sh` the pinned build of
  release 1.
- `scripts/probe-dev.sh` with `h523_dev.rs.tmpl`: the checkout's own build, behind the launcher of the daemon crate's
  lane, under the suite of one commit. `probe-dev-loop.sh` runs the labels it is given.
- `scripts/probe-through.sh` with `h523_through.rs.tmpl`: the scripted provider of one commit behind a client that is
  a program. `probe-answers.sh` puts a recorder in that place, which hands every line on and keeps it.
- `scripts/probe-launch.sh` with `h523_launch.rs.tmpl` and `pinned-behind-the-client.sh.as-run`: the pinned build of
  release 1 with the release's example client in its gateway's place, under the suite of one commit.
- `scripts/history.sh`: for each first-parent commit the trees of the sources and of the case directories, the
  `case_set` digests and the digest that `Report::suite` would hold. `analyze*.sh` make the tables.
- `tables/whole.tsv`, `each.tsv`, `each-differing.tsv`: the scripted provider, directory by directory and file by
  file. `history.tsv`: the first-parent line. `pinned.tsv`, `build.tsv`, `dev.tsv`, `dev-repeat.tsv`: the three real
  builds under the suites. `through.tsv`: a host program between. `launch.tsv`: the pinned build behind a host's
  client. `answers.tsv`: the digest of the answer lines of
  each state's scripted provider on release 1's files, two runs a state. `prototype-cost.tsv`,
  `shared-case-files.tsv`, `releases.tsv`.
- `answers/`: the sorted answer lines on both sides of the one change since the release (#1832).
- `bind-answers/`: what the pinned build, the package of `eidnara-2026.12.29` and the tip's build answer to the Bind of
  the contract's own example.
- `second/`: a crate outside the workspace that takes both crates by path, as run, and what its report named.
- `pairs/`: the six reports of the three pairs that name the same things and differ in a verdict.
- `pairs-with-the-member/`: two of the pairs made again with `Report::suite` compiled into the crates of each commit.
- `joint-tip/`: the records that the tests of `crates/daemon/tests/portable_build/outside_h523.rs` wrote at
  `c21aabec7d`, which the requests cite: each directory's report on the scripted provider and on a real build, one
  joint record a directory, and `compared.tsv`, which says for each file whether the two providers answered alike.
- `joint-head/`: the same records written again at `bffe62a238`, where the prototype is the member alone; the figures
  are the same and the digest of the suite is that commit's.

## To run it again

The scripts take their scratch directory from `~/research/outside/scratch-path` and write under
`~/research/outside/`. Each needs the checkout at `/data/tsw/checkout`, Rust 1.98, `jq`, and for the real builds an
x86-64 Linux with glibc. One caution that cost this seat a run: cargo keys a path package by its path under the
workspace and takes a source for fresh by its time, so a second commit's crates in the same place are not rebuilt
unless they are touched; the scripts touch them, clean the two packages and check a label that each runner prints.

```bash
H523_OUT=$HOME/research/outside/joint-tip H523_HOST=h523-host \
  cargo test --locked -p daemon --test portable_build h523_ -- --nocapture
```
