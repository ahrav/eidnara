# Decisions

The maintainer's log of choices that a reader of the code or the pull requests cannot recover on their own. Each
entry states the choice, its state, the reason, and where the evidence is. Newest entries are at the end. An entry
is a log line and not review evidence. The State line is updated whenever the entry's state changes: a measurement
finishes, the change lands or is dropped, or a later entry supersedes it; the choice, reason, and evidence stay as
written. A figure cited to a report under `w2/` is held by that report alone. The reports are outside the
repository, under `/local/home/ahrav/scratch/w2/` on the evaluation host.

## 2026-12-04

### D1. Merge the left-out element (#1257) and the standing marks (#1258)

- State: merged. `main` at 6c88a300a has the tree of the branch `eval/w14` (739306f6a).
- Choice: merge both with merge commits, #1257 first.
- Evidence, from the bodies of #1257 and #1258 except where a report is named. The held-out numbers are of the
  build before review
  (e3a130817 on 10b8780d7): on 54 projects and 2,659 probes, the share of standing statements, open work, and named
  documents handled correctly rose from 76.0 to 80.1 at the default budget, a paired difference of +4.0 points (95%
  interval +2.2 to +5.9), and from 65.0 to 76.6 at a 1,350-token budget. The merged head was measured on the four
  smallest projects only and matched that build inside the spread. The 42 guards that apply pass in their
  registered reading, on stores the base build fed, which hold no marks. On two feeds of the candidate's own, three
  rule-following cells and one replaced-rule cell fall under their bounds, and the base build fails the same cells
  on the same stores. Cached cost per turn was 1.03 to 1.06 times the base on the held-out side (`w2/lp/REPORT.md`,
  part g).
- Known at merge, accepted: a mark is never revised; a replaced statement keeps its mark; changed statements
  measured -4.1 points with an interval that includes zero (-9.6 to +2.0); the judging runs by default with the
  session's model.
- The `Kilo Code Review` check stayed queued without a result on both pull requests from 2026-12-02 to the merge.
  The body of #1258 records it; the body of #1257 does not, and both were merged before `REVIEW.md` asked for that
  record in the pull request.

### D2. No configuration switch for the judging

- State: in force.
- Choice: the judging keeps running under the capture consent (`memory.auto_capture`), with no key of its own.
- Reason: on the held-out feed it averaged 0.95 calls and about 0.002 USD per fed session (`w2/lp/REPORT.md`, part
  g), in the background. Rows that hold no mark are ordered as before the marks. No measurement shows a case where
  a user needs the marks off while capture stays on, and REVIEW.md asks reviewers to challenge speculative
  configuration. A key is added when such a case appears.

### D3. A refused judging request is asked again in halves

- State: pending on branch `memory/judging-split-refused`.
- Choice: when the provider refuses a judging call (a Pi run that the provider ended without an answer, or an
  OpenCode run answered with status 400, 413, or 422) and the call's session was deleted, the run asks about the
  call's rows again in halves, for at most 12 parts. The valid marks of each reply are one commit. A reply with
  no valid mark or a failed commit ends the halving, and the marks of earlier parts stay.
- Reason: a provider content filter refuses a whole request of up to 40 statements for one of them. On the held-out
  feed 890 of 3,293 judging calls ended that way (`w2/lp/REPORT.md`, part h). A refused call leaves its rows in the
  daemon's asked set, and a batch's call passes over the rows that set holds.
- Alternatives considered: one call per statement costs 40 calls for one refused statement among 40, where halving
  costs about 12. Recording a mark for a refused statement was rejected because the failure class does not prove a
  content refusal.

### D4. Incident cases use the npm cache of the parent's HOME

- State: pending in #1259.
- Choice: `buildCaseEnv` sets an isolated incident case's `npm_config_cache` to the default cache directory of the
  parent's `HOME`.
- Reason: OpenCode installs its plugin package and peers at start through npm's cache under `HOME`. A case runs with
  a relocated `HOME`, so each case downloaded the packages again. The two green wrappers took 12 to 21 seconds in CI
  through 2026-11-30 and 171 to 240 seconds after, against a 240-second limit, and the `native addon package` job
  failed on about every second run. With the cache set, a wrapper took 19 seconds on the maintainer's host.

### D5. The capture readings (#1252, #1253, #1256) and the session review (#1251) wait for a combined measurement

- State: measuring. The branch `eval/w15-wip` (dda98651a) holds `main` with the three capture pull requests merged
  in. The session review is in no combined build yet.
- Choice: neither stack merges until it is measured on a build that also holds D1's changes.
- Reason: the readings raise standing statements delivered from 44% to 70% on their loop set and from 53% to 77%
  held out (build 3f3996ae4, which holds #1252, #1253, #1256, and #1255), and they breach five guards. The most
  serious is rules followed in long histories: 0.65 and 0.63 against 0.69 and 0.71, two runs per arm, on build
  d0e9ba76d without #1255 (`w2/cap/REPORT.md`, sections 1 and 6). That breach appears where the block is at its budget, which is what
  D1's marks act on.
- The long-history guard is read from three feeds per arm. Two earlier sessions measured `main` at 0.58 to 0.62 on
  one feed and at 0.69 and 0.71 on another, so a difference of 0.06 between two feeds decides nothing.

### D6. Project records live in `docs/` and are exempt from the review gate

- State: lands with the pull request that adds this file.
- Choice: `docs/DECISIONS.md`, `docs/SPEND.md`, and `docs/ROADMAP.md` are tracked. `REVIEW.md` and
  `scripts/check-gate-record.ts` exempt a pull request that changes only them. The same change makes the script
  gate `REVIEW.md` and every `AGENTS.md`, as `REVIEW.md` already required.
- Reason: the owner asked for these records to stay current during autonomous runs. A record entry is a log line.
  A claim a merge relies on is stated in the gated pull request that lands the change.

### D7. Sub-agents review, the maintaining session implements

- State: in force.
- Choice: the review panel of REVIEW.md runs as sub-agents for every gated change. Code and documents are written by
  the maintaining session itself.
- Reason: REVIEW.md requires fresh-context reviewers. No instruction asks for delegated implementation.

### D8. The build's ONNX Runtime archive comes from the project's own release

- State: pending on branch `release/host-input-mirror`. The release `host-inputs-1` exists.
- Choice: `release/production-inputs.lock.json` names a byte-identical copy of the ONNX Runtime v1.24.2 linux-x64
  archive, published as an asset of this repository, under the SHA-256 and size the lock already held.
- Reason: the upstream release URL answered 404 on 2026-12-04, so `bun run inputs:fetch` failed with an empty input
  cache. CI passed only because its cache held the archive. The archive is MIT licensed and carries its notices.

### D9. Pi keeps running without the daemon's guidance text in this MVP

- State: in force.
- Choice: the Pi plugin is left as measured. Only OpenCode fetches the guidance text.
- Reason: every public measurement of Pi with Eidnara was made without that text. Adding about 2,000 tokens of
  instructions to each Pi session is a behavior change with no measurement behind it. It is listed in the roadmap
  as an experiment whose probes can run on stores that are already fed.

### D10. Distribution is by tarballs built from the repository

- State: in force.
- Choice: the packages are not published to the npm registry in this MVP. `bun run smoke:tarballs` is the install
  check, and the README on branch `docs/readme` documents the build and the tarballs.
- Reason: no npm account or organisation for the `@eidnara` scope exists on the maintainer's host, and creating one
  needs the owner. The long-horizon comparison installs from a pinned commit.
