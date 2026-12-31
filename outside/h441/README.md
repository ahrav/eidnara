# Outside seat h441 (use, usability): "the build the README gives me"

The rig and the records of one walk for the source's statement O3.3. The README's Install section sends a person to
the newest release, `eidnara-2026.12.29`, while the page they read is the default branch's, whose paragraph on
`retention.transient_tools` describes the default branch. The seat installed the release by the README's steps, wrote
the list as the page says, ran each sentence of the paragraph in Pi and in OpenCode on the release and on the default
branch, then took the README's update from the release to the default branch and its way back, over the data roots
that the earlier build had filled. This directory is evidence of an outside seat and lands nowhere. The branch holds no
change of the product.

## What was run

- The builds, through one build tree and one install directory: the release `eidnara-2026.12.29` (`64398ec5b`),
  origin/main `a90cd67be2` (31 December 2026), and for one row the release before, `eidnara-2026.12.28.4`
  (`a932e6fb7f`). Each was built as the README's Install block says (`rig/build.sh`) and installed from its five
  tarballs; a move from one build to another followed the README's update steps. `run/tarballs-rel.sha256` and
  `run/tarballs-tip.sha256` hold the tarballs' sums.
- Host: x86_64 Linux, 96 cores. Pi 1.10.0, OpenCode 1.19.6, Node.js 24.24.0, Bun 1.3.14.
- The model: `rig/peer.ts`, the scripted Bedrock peer of seats h276 and h415. A line `CALL <tool> <json>` of the
  person's message is answered with that call; a result is answered with "The tool printed this: ..." once the person
  has written `ECHO-RESULT`; a line `THEN <tool> <json>` is the call that the model makes in its answer to the first
  result of that turn. The summarizer and the capture get the repository's own scripted answers. No request left the
  machine.
- Four persons, each with a home, a configuration directory, a data root and a temporary directory of its own
  (`rig/penv.sh`, `qenv.sh`, `oenv.sh`, `renv.sh`): `p` and `q` are Pi (RPC mode), `o` and `r` OpenCode (`opencode
  serve`). `p` and `o` ran the cases of table 1 on a clean data root each; `q` and `r` kept their data roots through
  the update and the way back.

## How a case is made

`rig/batch441.sh PERSON CASE...` runs `rig/case2.sh` (seat h415's) for each case: it stops the person's daemon, clears
the data root, writes the person's own file, runs `eidnara doctor`, drives one day through the real harness
(`rig/pi-drive*.ts`, `rig/oc-drive*.ts`), asks the doctor and the daemon's status again, and writes
`run/<build>/<person><case>.scan`: the notices, and for each of three words (`zq<person><case>b`, `...f`, `...r`) the
files under the data root that hold it, the rows by table and column (`rig/rows.ts`) and the requests that the
scripted model received with it, by caller (`rig/peerscan.ts`). A case's first letter names the build (`r` the
release, `t` the default branch, `s` the release before); its second the day: `a` the plain day with the shell
listed, `0` the same with no list, `b` and `c` the day with two searches, `w` and `v` a memory and a note written
inside the answer, `q` OpenCode's question tool listed, `u` a list that is no array, `k` a key that the default
branch's schema holds and the release's does not, `x` the day before the update. A trailing `2` is a second run.
`rig/sum.sh` prints one line a case. The scripts hold this run's scratch directory at their heads; the OpenCode
drivers stood in `packages/e2e-tests/h415/` of the build tree so that they find the OpenCode SDK.

## The records

- `run/sums-release.txt`, `run/sums-tip.txt`: one line a case of table 1.
- `run/release/`, `run/tip/`, `run/older/`: of each case the person's file (`.userfile`), the steps (`.json`), the
  session as the driver saw it (`.out`), the scan, the doctor before and behind the day, the daemon's status and logs.
- `run/update/`, `run/update2/`: the two updates from the release to the default branch: what each step printed
  (`upd-*`, `upd2-*`), the scans before and behind each session, the sessions, Pi's `/eidnara-forget` and OpenCode's
  delete.
- `run/wayback/`: the way back to the release: the steps' output, the session on the default branch, the same session
  gone on with on the release, the scans.
- `run/schema-as-served.json`: what the address of the `$schema` line served at 13:26:55 UTC.
- `run/prb.events.jsonl`, `run/ptb.events.jsonl`: Pi's own events of the day with two searches on the two builds.
- `run/peer-requests.tar.xz`: every request that the scripted model received, by phase.
- `requests/`: the bet, the findings, the two tables and the result note as they stood at the seat's end, with the
  lead's answers where one came.
- `run/published/`, `run/sums-published.txt`: the core cases on the five packages of the release's own page
  (`run/SHA256SUMS`, checked with `sha256sum -c`); `run/release-page-body.md` and `run/release-page-head.json` are that
  page as GitHub's API gave it at 14:17 UTC, `run/the-checks-of-this-release.md` the table attached to it, and
  `run/release-12283-page-body.md` the page that it sends an updating person to.
- `run/older/`: the release before, `eidnara-2026.12.28.4`, with the list in the person's file.
- `run/schema-at-tag-as-served.json`: what the tag's own address of the schema serves.
- `run/prototype/`: the checks of the branch's first commit and the four persons' files behind the prototype's build.

## The prototype

The branch's first commit, `6e4fbe555a`, has setup and doctor write the address of the schema at the release's tag
where the build was made from one (`packages/cli/src/lib/schema-url.ts`). `requests/OUTSIDE-use-prototype-schema-line-by-build.md`
says what it does, how it was run and what it leaves open.

## The last half hour, on a second scratch directory

- `run/published2/`, `run/tip2/`, `run/sums-last-answer.txt`: a session that ends with an answer, on the release's own
  packages and on the default branch with and without a list (`rig/steps441/last.*.json`; table 1, part 2).
- `run/wayback2/`: the way back behind a fold on the default branch, on the release's own packages
  (`rig/steps441/wbf-*.json`; table 2, part 3).
- `run/peer-requests-2.tar.xz`: the requests that the scripted model received in these runs.
