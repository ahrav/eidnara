# Decisions

The maintainer's log of choices that a reader of the code or the pull requests cannot recover on their own. Each entry
states the choice, its state, the reason, and where the evidence is. Newest entries are at the end. An entry is a log
line and not review evidence. The State line is updated whenever the entry's state changes: a measurement finishes, the
change lands or is dropped, or a later entry supersedes it; the choice, reason, and evidence stay as written. A figure
that names one of the project's own evaluations is held by that evaluation's report alone, which is not in the
repository.

## 2026-12-04

### D1. Merge the left-out element (#1257) and the standing marks (#1258)

- State: merged. `main` at 6c88a300a has the tree of the branch `eval/w14` (739306f6a).
- Choice: merge both with merge commits, #1257 first.
- Evidence, from the bodies of #1257 and #1258 except where a report is named. The held-out numbers are of the build
  before review (e3a130817 on 10b8780d7): on 54 projects and 2,659 probes, the share of standing statements, open work,
  and named documents handled correctly rose from 76.0 to 80.1 at the default budget, a paired difference of +4.0
  points (95% interval +2.2 to +5.9), and from 65.0 to 76.6 at a 1,350-token budget. The merged head was measured on
  the four smallest projects only and matched that build inside the spread. The 42 guards that apply pass in their
  registered reading, on stores the base build fed, which hold no marks. On two feeds of the candidate's own, three
  rule-following cells and one replaced-rule cell fall under their bounds, and the base build fails the same cells on
  the same stores. Cached cost per turn was 1.03 to 1.06 times the base on the held-out side (the long-project
  evaluation of 2026-12-04).
- Known at merge, accepted: a mark is never revised; a replaced statement keeps its mark; changed statements
  measured -4.1 points with an interval that includes zero (-9.6 to +2.0); the judging runs by default with the
  session's model.
- The `Kilo Code Review` check stayed queued without a result on both pull requests from 2026-12-02 to the merge.
  The body of #1258 records it; the body of #1257 does not, and both were merged before `REVIEW.md` asked for that
  record in the pull request.

### D2. No configuration switch for the judging

- State: in force. Since 28 December 2026 the judging asks only where a project's lasting memories take more than three
  quarters of the smallest block of its open sessions. The marks decide only which memories a block leaves out, and in
  four readings of the standing check no block left one out: the fullest held 2,256 of 4,000 tokens.
- Choice: the judging keeps running under the capture consent (`memory.auto_capture`), with no key of its own.
- Reason: on the held-out feed it averaged 0.95 calls and about 0.002 USD per fed session (the long-project evaluation
  of 2026-12-04), in the background. Rows that hold no mark are ordered as before the marks. No measurement shows a
  case where a user needs the marks off while capture stays on, and REVIEW.md asks reviewers to challenge speculative
  configuration. A key is added when such a case appears.

### D3. A refused judging request is asked again in halves

- State: merged in #1260. Run end to end on one public project with the Pi harness and Bedrock: a refused batch of two
  statements was asked again in two calls, and both statements were marked (the MVP's evaluation of 2026-12-04).
- Choice: when the provider refuses a judging call and the call's session was deleted, the run asks about the
  call's rows again in halves, for at most 12 parts. A refused call is a model run the host classes, under the
  model's scope, as a context overflow, or as permanent with the text of a Pi provider stop or of an OpenCode
  provider status 400, 413, or 422. The valid marks of each reply are one commit, and the marks
  of earlier parts stay when the halving ends early. `docs/host-wire-protocol.md` lists every way the halving ends.
- Reason: a provider content filter refuses a whole request of up to 40 statements for one of them. On the held-out
  feed 890 of 3,293 judging calls ended that way (the long-project evaluation of 2026-12-04). A refused call leaves its
  rows in the daemon's asked set, and a batch's call passes over the rows that set holds.
- Alternatives considered: one call per statement costs 40 calls for one refused statement among 40, where halving
  costs about 12. Recording a mark for a refused statement was rejected because the failure class does not prove a
  content refusal.

### D4. Incident cases use the npm cache of the parent's HOME

- State: merged in #1259. In its CI run the two wrappers took 15.6 and 13.9 seconds.
- Choice: `buildCaseEnv` sets an isolated incident case's `npm_config_cache` to the default cache directory of the
  parent's `HOME`.
- Reason: OpenCode installs its plugin package and peers at start through npm's cache under `HOME`. A case runs with
  a relocated `HOME`, so each case downloaded the packages again. The two green wrappers took 12 to 21 seconds in CI
  through 2026-11-30 and 171 to 240 seconds after, against a 240-second limit, and the `native addon package` job
  failed on about every second run. With the cache set, a wrapper took 19 seconds on the maintainer's host.

### D5. The capture readings (#1252, #1253, #1256) and the session review (#1251) wait for a combined measurement

- State: the readings are measured and decided in D11; the session review is decided in D12.
- Choice: neither stack merges until it is measured on a build that also holds D1's changes.
- Reason: the readings raise standing statements delivered from 44% to 70% on their loop set and from 53% to 77% held
  out (build 3f3996ae4, which holds #1252, #1253, #1256, and #1255), and they breach five guards. The most serious is
  rules followed in long histories: 0.65 and 0.63 against 0.69 and 0.71, two runs per arm, on build d0e9ba76d without
  #1255 (the capture evaluation of 2026-12-03). That breach appears where the block is at its budget, which is what
  D1's marks act on.
- The long-history guard is read from three feeds per arm. Two earlier sessions measured `main` at 0.58 to 0.62 in
  three probe samples of one feed (the long-project evaluation of 2026-12-04) and at 0.69 and 0.71 in two separately
  fed runs (the capture evaluation of 2026-12-03), so a difference of 0.06 between two feeds decides nothing. The five
  breaches were measured across several builds of that evaluation.

### D6. Project records live in `docs/` and are exempt from the review gate

- State: merged in #1261.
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

- State: merged in #1262. The release `host-inputs-1` holds the archive, and the repository's immutable-releases
  setting is on, so the asset cannot be replaced. A weekly workflow checks every locked source.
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
  check, and the README documents the build and the tarballs under "Install". From `eidnara-2026.12.29` on, each
  release's page holds the five packages.
- Reason: no npm account or organisation for the `@eidnara` scope exists on the maintainer's host, and creating one
  needs the owner. The long-horizon comparison installs from a pinned commit.

### D11. The capture readings stay off, and their stack stays out of `main` for the MVP

- State: in force for the readings, which stay off by default. The stack itself is on `main`: #1252, #1253, and
  #1256 were merged on 2026-12-06 with `memory.statement_reading.enabled` and `.changes` false. The branch
  `eval/w15r` keeps the earlier stack: `main` with #1252, #1253, and #1256 merged in. The
  measurement below ran on its earlier head dda98651a.
- Choice: `memory.statement_reading` is not merged for the MVP. The three pull requests stay open as the record of
  the work, and the long-horizon comparison may run the branch as an exploratory arm.
- Rule, written before the result was read: the readings could default to on only if the mean share of rules followed
  in long histories with them on was no more than 0.03 under the mean with them off, over three feeds per arm of the
  combined build. This is the condition that failed.
- Result (the MVP's evaluation of 2026-12-04): with the readings off, 0.727, 0.773, and 0.714 of 154 typed instructions
  were followed (mean 0.738); with them on, 0.669, 0.643, and 0.675 (mean 0.662). Every feed with the readings on is
  under every feed with them off. Both arms ran with the marks of D1. The share of instructions in the block is 0.82,
  0.82, 0.83 with the readings off and 0.81, 0.81, 0.80 with them on; the share followed among those in the block is
  0.81, 0.83, 0.77 against 0.75, 0.75, 0.79. A run with the readings on stores about 95 more delivered rows.
- A review round over the combined stack confirmed 12 high findings in the readings' join, link, and lead code. They
  are the entry list for the next capture loop, with the measured alternative that showed the extractor the read spans
  as a hint (the capture evaluation of 2026-12-03, n=19).
- Evaluator D was not run for this decision: its frozen-code check refuses the harness patches the combined build
  needs, and the rule had already failed.

### D12. The session review (#1251) waits until after the MVP

- State: closed. #1251 was merged on 2026-12-06 with the session review off by default.
- Choice: #1251 stays open and is not merged for the MVP.
- Reason: the reviewer is off by default, so the MVP's default configuration does not depend on it. Its gate record
  does not cover its head, five commits follow its last review round, and its own report has statements in force lost
  at 11 against a bound of 1. It is a candidate for the changed-statement work in the roadmap.

### D13. The evaluation pins are `eval/w15` and `eval/w15r`

- State: in force.
- Choice: the long-horizon comparison runs the branch `eval/w15`, which is `main` at the MVP. The branch `eval/w15r` is
  `main` with the capture readings stack merged in, and runs as an exploratory arm with
  `memory.statement_reading.enabled` and `memory.statement_reading.changes` set to true. A handoff note outside the
  repository names both heads, their configuration keys, their model calls, and their limits.
- Reason: `main` holds every change that passed its guards. The readings raise standing statements delivered and
  failed the rule of D11, so the comparison can show their effect on real work without making them the default.

### D14. A test that fails under CI load is fixed when it fails a pull request

- State: in force. The first case is #1264.
- Choice: when a test unrelated to a pull request fails its CI run on a timing assumption, the maintaining session
  fixes the test in its own pull request and reruns the failed job on the blocked one.
- Reason: the roadmap's MVP condition asks for pull-request jobs that pass without reruns. Two such failures
  appeared on #1260: `a_cancelled_submission_keeps_its_reservation_until_its_work_finishes` (a fixed 200 ms wait,
  fixed in #1264) and one end-to-end case that timed out reading the connection file, which is recorded in the
  roadmap's maintenance debts.

### D15. A research campaign delivers its landed work while it runs

- State: in force from 2026-12-09 to 2026-12-28, when the owner closed the campaign (D131). D17 turns off the numbered
  block's default.
- Choice: the campaign rsw-mem1 (a lead agent and ten helper agents on one workstation, from 2026-12-06 to
  2026-12-13, extended by the owner on 2026-12-11) lands each change on its own branch through the repository's
  checks, a scan for evaluation content, and a review round. Each landed product change reaches `main` as a pull
  request during the run. Its body records the review rounds with their outcomes, the evidence as it stands
  (development sets and their replicates), and the stated limits. Held-out grades follow in later pull requests, and
  a grade that shows harm leads to a revert. The first delivery is #1266: pasted-text capture with its default off,
  and the numbered memory block and compact capture references on by default.
- Reason: the owner asked on 2026-12-08 for the campaign's work to reach this repository while the run goes on.

### D16. Pasted-text storage stays off by default, and setup asks

- State: in force, with its choice changed on 2026-12-25. Until then the default was to turn on once every doubt in
  reading the user's configuration reads as off.
- Choice: `memory.pasted_text.enabled` defaults to false, and no change is planned that turns it on. `eidnara setup`
  asks about it once, where a summarizer is configured. It says first what is kept, where, for how long and how to
  stop, and Enter means no. A yes is written as `true` and a no as `false` into the user's own file.
- Reason: a pasted block keeps the user's text word for word, so it needs a yes. With the default off a literal `true`
  alone turns it on, and every doubt in reading the file reads as off. With the default on, an opt-out would be read as
  absent in four cases (#1266, stated limits): an unreadable or self-linked file, an absence cached before a later read
  error, a capture switch of the wrong type, and a nested key written as a reference. Two attempts at a reader for them
  are recorded below.
- Evidence, 2026-12-09: the campaign's grader compared the key on against off on four of its smaller evaluation
  sets, three replicates each, and every difference fell within run-to-run variation. Instructions followed read
  0.670 on against 0.678 off on one set and 0.582 against 0.587 on another; false admissions, delivered
  statements, and cost per session differed by no more than that variation. The long-project sets were left
  ungraded for disk time, so the key has no reading over long sessions. The default stays off on both grounds.
- Evidence, 2026-12-11: the grader then read the key on against off on a held-out long-project set, three
  replicates each over 185 paired items. The key on answered 0.874 against 0.708 at the default context budget and
  0.877 against 0.694 at a reduced budget, a gain in every replicate; delivered statements and cost differed by no
  more than run-to-run variation. This is the largest held-out gain the campaign measured. The default stays off by
  this entry's reason.
- Evidence, 2026-12-12: the grader read the key on against off on a second held-out long-project set, three
  replicates, the third measured with the evaluator's bounded terminal capture retry. The key on answered 0.809
  against 0.665 at the default context budget and 0.785 against 0.631 at a reduced budget, a gain in every replicate;
  the first two replicates alone, on the evaluator's original path, give the same call on every row. Delivered
  statements read within run-to-run variation. With the key on, capture rejected its model's output for a missing
  source message 1.6 to 2.0 times per 1,000 capture calls, against 0.4 to 1.3 for the reference build and 1.0 to 1.5
  with the key off; every source it omitted was an assistant message.
- Attempt, 2026-12-12: a port of the campaign's strict reader to `main`, with the key's default on, took five review
  rounds and found high-severity findings in each, 18 in all; 13 sit in how a daemon shared by several clients
  answers each client's opt-out, and 5 in consent reads, publication waits and an upgrade's handling of older plans.
  The default stays off.
- Attempt, 2026-12-14 (#1291): the strict reader again, with the daemon answering each queueing request on its own
  read and on the client's own reading of the key, which can only restrict, and the default on. Three review rounds
  ran on it. The first confirmed one critical and four high-severity findings; the second confirmed two critical and
  sixteen high, eleven of them in a purge of stored blocks on an explicit opt-out, which was withdrawn; the third
  confirmed six high, four on lines the change adds. The four: an array written at a daemon-only setting hides a
  misplaced opt-out from both readers; the plugin derives its two spellings of one base from two environment reads;
  a doubled slash before a parent segment skips a dangling link in the plugin's walk; the plugin's reader has no
  nesting limit. The pull request closed under its rule fixed before that round. The default stays off. The
  findings of every round fall in three classes: an opt-out the schema walk does not see, the folded and written
  spellings of one base, and drift between the Rust and TypeScript readers.

### D17. The numbered memory block's default is off until a form shows no loss

- State: in force from 2026-12-10, in #1279.
- Choice: `NUMBERED_BLOCK` is false on `main`, so the `<project-memory>` block of every session opens each line that
  stands for a stored object with its object id. The numbered form stays in the code behind the constant, and the
  tests that build a binding of either form keep both. This turns off the numbered default that D15 records for #1266.
- Reason: the numbered block's default is off on the held-out grade's loss on the held-out documents set, until a form
  shows no loss. Each build was read in three replicates against the reference build, whose share of instructions
  followed on the held-out documents set is 0.587. The numbered block on, with compact capture references off, read
  0.559, under the reference in every replicate. The same build with the constant off read 0.581, within run-to-run
  variation. The numbered block on with compact capture references on read 0.566, also a loss. `main` after this
  change runs the numbered block off with compact capture references on, and that combination has no reading on these
  sets. #1279 lists the rows of that evaluation.
- Cost: the block's gain on the held-out rules set leaves with it. Against the reference build's 0.678, the numbered
  block read 0.703 without compact capture references and 0.701 with them, gains in every replicate and about 0.024 on
  average; the build with the numbered block and compact capture references both off read 0.669.

### D18. The campaign's graded final and what it measures

- State: in force from 2026-12-11.
- Choice: the campaign's credited final is its tree 7f06f66a8, graded against the reference build on its largest
  held-out long-project set, three replicates. That tree runs pasted-text storage on, the numbered block on and
  compact capture references on. `main` ships the first two off (D16, D17), so the final measures the campaign's
  best configuration and not the shipped one; a reading of the shipped defaults on the campaign's tree follows in a
  later record.
- Evidence: against the reference build, the final answered 0.813 against 0.666 at the default context budget and
  0.802 against 0.636 at a reduced budget, gains in every replicate; delivered statements read 0.810 against 0.811
  at the default budget, within run-to-run variation, and 0.791 against 0.772 at the reduced budget, a gain in every
  replicate; cost per session read 0.892 and 0.887 of the reference's, cheaper in every replicate. A separate grade
  of compact capture references on their own head, on the two smaller held-out capture sets, read capture cost at
  0.823 and 0.857 of the reference's, a gain in every replicate.
- Evidence, 2026-12-13: the grader read the campaign's tree with the shipped defaults (pasted-text storage off, the
  numbered block off, compact capture references on, the documents listing on) against the reference build on the
  four smaller held-out sets, three replicates each. Instructions followed read 0.736 against 0.587 on the held-out
  documents set, a gain in every replicate, and 0.678 against 0.678 on the held-out rules set. On the two held-out
  capture sets, delivered statements, false admissions and calls per turn read within run-to-run variation, and cost
  read 0.819 and 0.845 of the reference's, a gain in every replicate. No row read a loss.
- Limits: the campaign measured on Pi 0.80.2, while `main` requires Pi 1.8 (#1270). The grader's sign test was
  corrected on 2026-12-11 to stay finite past 1,023 discordant items; every earlier grade read the same value under
  both forms.

### D19. The project-documents listing stays on by default

- State: in force from 2026-12-12.
- Choice: `main` keeps the `CHANGED_DOCS` element of #1274 on, so the `<project-memory>` block lists up to three
  governed markdown files committed after the project began.
- Evidence, 2026-12-12: the campaign's grader read the listing on its own head against the reference build and
  against the campaign's tree just before it, on four smaller held-out sets, three replicates each. On the held-out
  documents set the listing followed 0.726 against the reference's 0.587, a gain in every replicate, and the tree
  before it read 0.560, so the listing carries 0.166 of instructions followed there. On the held-out rules set it
  followed 0.697 against 0.678 and followed stale statements at 0.052 against 0.064, both within run-to-run
  variation. On the two held-out capture sets, delivered statements, false admissions and calls per turn read within
  run-to-run variation, and cost read 0.824 and 0.851 of the reference's, a gain the tree before it shares.
- Limits: against the tree before it, which read 0.703 and 0.036 on the held-out rules set, the listing moves stale
  statements followed from 0.036 to 0.052; against the reference that row reads within run-to-run variation. The
  grade ran on Pi 0.80.2 (D18).

### D20. The outside run's capture candidate stays off `main` until its guard loss has a named cause

- State: in force from 2026-12-17.
- Choice: `main` takes none of the four changes of the outside run's hill-climb candidate: the colon and lead-in
  scope of capture, the scope of lists, quotations and reported words, the untouched sentences of a corrected joined
  statement, and a person's preference served only in that person's sessions. The queued branches that carry reworked
  forms of them wait with it.
- Evidence, 2026-12-17: the campaign's grader read the candidate, ported onto the shipped tree, against that tree's
  stored held-out results, paired item by item, under the rule fixed before the grade: no loss on any guard row or on
  instructions followed or answered. On the 54-project long held-out set, delivered statements under the pressure
  budget read a loss in every replicate (plus 386, minus 495, p 0.00027). On the held-out rules set, instructions
  followed read 0.657 against 0.678, a loss on the items both arms scored (p 0.0017). On the held-out capture set,
  delivered statements read 0.588 against 0.546, a gain in every replicate (p 0.0003).
- Next: the loss's cause is sought on development sets alone. Reproducing it there needs about 870 discordant pairs
  at its size, and the largest development set with a pressure budget yields about 12 a replicate, so the next read
  compares the served blocks of the two arms probe by probe. A repair passes when that mechanism's count falls and
  the capture gain holds, and then takes one held-out look with a margin fixed before it.
- Evidence, 2026-12-21, development data alone: a replay of 960 sessions and 117 items through Pi 1.10.0 at the
  default and the pressure budget names the mechanism. The candidate's colon scope admits about 2,200 to 2,700 more
  lasting rows over 940 sessions, and the block trim serves lasting rows ahead of the work in progress, so at the
  pressure budget the candidate served 23 to 30 percent fewer work rows than the base (1,381 and 1,251 against 1,802
  and 1,799) from about equal eligible work. The long set's probes include open work, so these dropped rows are the
  development witness of its loss; that link is untested on a held-out item. A repair that serves the rows only the
  colon scope admits after the work section read 3,600 work rows at pressure against the base's 3,601 and kept the
  capture cells. Its one held-out look, with its margin fixed first, was not taken: its pressure units are a form of
  the candidate's climb start that a classifier stopped on 2026-12-17, and that stop stands. The candidate and the
  repair stay off `main`; the rules set's loss at the default budget has no named cause.
- Evidence, 2026-12-25: in the outside run of 2026-12-24 most rules that #1526 does not explain stop at the colon scope of
  capture: at most 104 of the net loss of 743 followed rules with Opus 5.5. A page on a form of that scope with the repair
  was written and closed without code, since the held-out look that this decision asks for cannot be taken. What it
  leaves aside, by a count on the outside run of 2026-12-12 with Opus 5.5: of 806 rules that were not followed there, 196
  had a colon earlier in their paragraph as the only bar, and 315 stood behind a line that ends in a colon.

### D21. The first-request route (#1298) waits for a narrowed design

- State: in force from 2026-12-17.
- Choice: #1298 stays a draft. The next attempt starts from a written design of the smallest mechanism that gives a
  session's first request a warm route, which states what a later route on the session may assume about an earlier
  one, what proves it, and what the client reports for a write whose outcome it cannot know. A reader on another
  model family reads the design before code.
- Evidence, 2026-12-17: the review round at `07c7186ae` confirmed 17 high findings on added lines, all in the route
  retirement added after the round at `0badcf7e4`, which had confirmed 10.

### D22. A config file refusal reaches the user through the log and a host display surface

- State: in force from 2026-12-19 for unknown-key refusals. D23 replaces the prompt-writer path that the last
  sentence of its reason describes for the OpenCode daemon start notices and config warnings.
- Choice: when an Eidnara config file holds an unknown key, the OpenCode server writes the refusal to the Eidnara
  log at error level and returns no hooks, and the OpenCode TUI entry shows it in a host dialog from its own read
  of the file. Pi shows it with `ctx.ui.notify` from the refused factory run's own `session_start` handler, or as
  one stderr line for the process's first factory run in print or JSON mode. Neither host gets a
  session message for it.
- Reason: `sendIgnoredMessage` in `packages/opencode-plugin/src/hooks/context/send-session-notification.ts` calls
  `session.prompt` or `session.promptAsync` with `noReply` when no TUI toast sink is connected. On OpenCode 1.19.6
  both endpoints run revert cleanup before they honor `noReply`, so an automatic notice there can commit an undo the
  user has pending. Pi's `pendingStartNotices` queue is module-wide and every enabled instance drains it, so a
  config refusal queued there would show in another instance's session. The daemon start notices and config
  warnings still go through the prompt writer; that path is a separate change.
- Evidence: the review round of 2026-12-19 on `fix/unknown-config-key-leaves-eidnara-off`, findings C29 and C31.

### D23. OpenCode startup notices are TUI toasts and log lines

- State: in force from 2026-12-19.
- Choice: the OpenCode server writes each config warning to the Eidnara log at warn level and each announced daemon
  start refusal at error level, and it writes neither to a session. The OpenCode TUI entry shows the warnings of its
  own config load as one warning toast when its `app` slot first mounts, so the server sends no config warning
  toast. Where the user configuration turns Eidnara off the TUI shows none (2026-12-25), as Pi does: they concern
  nothing that runs, and the log and doctor give them. When an Eidnara TUI sink is registered, the server sends a start refusal as a live warning toast that no
  hello backlog replays. When none is registered, the process holds the latest refusal and the RPC server of any of its
  instances hands it to the next authenticated TUI hello once; a managed start that succeeds first, the answer to a
  route, or the disposal of the last instance drops it. A sent toast is a delivery attempt, and the TUI shows it when it
  arrives. OpenCode Desktop and headless hosts get the log lines alone.
- Reason: the D22 reason. An automatic `noReply` prompt can commit an undo the user has pending, and a global entry
  in the notification queue replays to every session scope that has not acknowledged it, so a retained startup
  toast would show again in later TUIs after the daemon recovered. The cost is that a host with no Eidnara TUI has
  no in-session copy of either notice.
- Scope: these two OpenCode notices. D22 covers unknown-key refusals and D41 what a command answers. Pi and the forced
  conflict and fold authority warnings keep their session writes.
  Pi writes its config warnings to the log, and shows the one that says that the configuration is refused with
  `ctx.ui.notify` from the `session_start` handler of the runtime that loaded it, for the D22 reason (2026-12-24).
  Both loaders put that warning first, since the toast and doctor list a few warnings alone.
  A Pi with Eidnara turned off registers no handler and shows none. The warning says what a refusal does to a new session
  and to one that Eidnara already folds, and promises nothing of the host's own compaction: setup turns OpenCode's off,
  and a session keeps the authority that it has (OQ-3 of the fold-authority catalog).
- Evidence: #1311, and the review round of 2026-12-19 on `fix/startup-notices-stay-out-of-the-session`, findings C1,
  C4, C5, and C9.

### D24. The portable memory interface campaign: its first deliverable and three starting rulings

- State: in force from 2026-12-19.
- Choice: the portable memory interface campaign, whose pull requests use the branch prefix `eid/eid-1/`, first
  delivers a release that publishes a versioned public contract, shared fixtures, a reference client, conformance
  tests, and a pinned build that installs. Through it a caller binds behind a trusted gateway and finds and reads
  existing memory; retrieval is read-only first. Three rulings hold from the campaign's start. (a) The first
  release's pinned build targets the one supported platform. (b) Storage keeps its single baseline through the
  first increment. (c) The ten ignored timing probes that no check runs and that nothing names leave by #1322; the
  seven timing probes that #1322 lists as cited by a property record stay.
- Reason: (a) the release manifest lists one supported platform; (b) every existing project keeps its identity and
  its memories; (c) a property record that cites such a test names it, so removing the test would change its
  record.
- Evidence: the parent specification #1321 for the first deliverable; `release/host-release.json` for (a);
  `crates/storage/AGENTS.md` for (b); the records under `docs/properties/` and #1322 for (c).

### D25. A capture commit checks each new statement against the project's stored statements by text

- State: in force from 2026-12-21 on the branch `fix/capture-commit-checks-content-and-time`; it lands with that pull
  request. A replacement from a capture job held back past a newer statement of the same fact is out of this decision.
  Where the target is stored as the user's statement and a capture queue of the project still holds the row of its
  message, the acceptance asks which of the two messages the user typed later, by the time that the harness gave each
  where the daemon holds both, they are of two sessions and of different seconds, and no clock was set back between
  them; an edit of the rule's message that arrived behind the other statement keeps the rule the later one, and by their
  order of arrival in every other case, and takes no replacement of a later statement. Where the two statements share a
  content word, the earlier one
  is kept for explicit search alone, and the list says that it was typed before the rule while that rule stands; where
  they share none, the earlier one is stored as any other. Where the queue holds no such row (its rows are pruned and
  swept), the time in the rule's record decides where it has one and no other row shows a clock set back, and the
  ordinary replacement checks apply in every other case. A waiting plan that names such a rule under `typed_before`
  is refused by an earlier build, as one with `beside` is (D81). Points (b) and (c) read as they were changed on
  2026-12-22. Since the change of
  2026-12-30 (#2200) the lookup drops the lead of an agent's report or a relayed text for every row that is not
  approved, so the rule on the lead holds for a match with an approved row, and the exception for a reason in prose
  holds behind a lead as well.
- Choice: (a) The key is `statement_text`, the key the freeze-time copy link already uses: the stored text
  without its `User stated: `, `Relayed text: ` or `Assistant reported: ` label, edge whitespace, and closing marks
  (those of D31 (d)), with case and inner whitespace kept. The delivery-class rule (`native::matches_delivery_class`)
  of that link applies to every match, and the lead rule (`is_same_statement`) to every match but one: an agent's
  report or a relayed text asks a row that explicit search does not serve as approved with no lead. (b) A checked
  statement is a memory
  that names no `replaces` or `also_replaces` and holds no pasted block; one that names a `duplicate_of` row is
  checked once the duplicate rule writes it beside that row. Before the writer is taken, one scan of the
  project's statement records, retired ones included, picks out by its stored text each record of a key, with
  no cap on rows or bytes, and reads of those records in batches, as the committed tip serves them, map each key to the
  memories they name. The scan runs on the interruptible reader for at most one second (`STATEMENT_SCAN`) of
  the publication's five, and one lookup reads at most 1,024 matched records (`MATCHED_RECORDS`). For a plan
  that holds an agent's report or a relayed text a second scan, under the same scope, reads the memories in the words of
  those reports, in what the first leaves of the second and of the 1,024. Where it is cut, the lookup of the user's own
  statement is not. Inside the commit, a store that holds a later commit is scanned over the commits
  since alone, and the matched records are read at the commit's predecessor; a store of another incarnation
  fails the publication, which is tried again: the writer guard keeps every commit and restore out until the plan
  writes, so the commit acts on the records of its own snapshot. Inside the commit, before the plan writes,
  each such memory is followed through the rows that superseded it, at most 16. A live approved row of the
  statement's class makes the statement write nothing, and each contest the statement names, other than one of
  that row, is recorded with that row as the observation, as a duplicate's stored row is. Else a live row of
  its class whose own disposition is `rejected` or `quarantined` makes the statement a row of its own, admitted without
  approval and given the `explicit_reject` event, so it holds the disposition `rejected` and the visibility
  `review_only`; the row records its contests in neither its rationale nor the rows it names, and the commit logs one
  line naming that row as a memory that was taken out, whichever of the two marks it has. (c) A lookup that cannot
  finish is no proof of absence. A lookup that its time limit, the bound on records or that of 16 rows ends would end
  there again, so the plan is not kept for another try: with no approved match and none that was taken out among the
  records it did reach, the statement is stored for explicit search alone, labeled and with no statement record, the row
  records its contests in neither its
  rationale nor the rows it names, as a rejected one does, the commit logs one line naming it, and the job completes. A
  wait for a reader or for the writer, or a scan, that the publication's own deadline ends fails the publication, and
  the plan is kept. A lookup that met a damaged or unusual row is the other case: a record whose memory id does not
  decode, a live row with no served row or no decision row, a capture row whose rationale does not decode, or an
  admission the Kernel refuses to read. With no approved match found and none that was taken out,
  such a statement is written as it was before this check, and the commit logs one line naming it. A row's reason in
  prose, which a revision by the agent's memory tool left in builds without that tool's refusal to rewrite what capture recorded (ticket #2316), is no such row for an agent's report or a relayed text
  that asks with no lead, unless the reason, white space ahead of it aside, opens with `{` and does not decode as a
  record.
- Reason: a statement record holds the text and the memory id of every approved capture statement, and a user's
  rejection of the memory leaves the record visible, so one read finds both the copies two sessions race to write and
  the statements the user rejected. The rejected state is the state the user's rejection gave the same words, so the
  restatement stays out of every block and keeps its row. A contest puts the contesting memory's words beside the
  statement it names in every block, so the words the user rejected leave the statements they name as they are.
- Known limits: "taken out" is said here of a memory with the mark `rejected` or `quarantined`, as the store holds it,
  whoever had the right to set it. A row that the commit which wrote it stored `rejected`, as capture stores a repeat,
  is none unless it is quarantined. The check covers a memory that holds a visible statement record; for an agent's
  report or a relayed text it also covers a labeled row that was taken out, by its text. A memory whose statement record
  was itself rejected has none. A `review_only` row is hidden on explicit search too. A user who states such a rule
  again in the same words, in the same delivery class and under the same lead, gets such a row, and is told so once, in
  the session where the message was said (changed on 2026-12-24).
  The commit names the memory that was taken out; the daemon holds it in memory for that session, 64 at most over all
  sessions, and the answer that ends the session's next drain carries it, whichever session's drain did the work.
  OpenCode tells it by a toast of 30 seconds that waits until a terminal shows the session. It comes by itself, so it
  writes no row, which would commit a waiting undo (D22), and opens no dialog, which would take the keys from a user who
  types; since a toast goes away, `/eidnara-memory-mark` leads its list with the last two until the session or the
  server ends. A lost answer, a daemon that stops, a deleted session, and a session that ends no later drain leave the
  daemon's log line alone. The repeat does not lift the mark by itself: text that was rejected as pasted could come back
  by being pasted again. No event of the Kernel's admission table returns the memory itself to `active`, and a
  correction of its lineage is refused. The way back is two steps: `/eidnara-memory-mark mark_stale <object_id>` moves
  the memory to `stale` while the approval of its own statement record is valid, and the same words stated after that
  are approved as a row of their own. The id is that of the memory that was taken out, which no block and no search
  shows and the notice and that log line name; the mark on a repeat, which holds no approval, is denied. Where two
  approved copies of the same words were taken out, each holds them back until it is marked. A match found only at
  commit settles no contest: an unlinked repeat of a contested statement writes nothing and the contest stays. A session
  review looks up the sentence that it would write in the same way, inside its commit, whatever it does with it: words
  that this lookup finds taken out replace, contest, retire and end nothing, and neither do words whose lookup met a
  damaged row or did not reach its end. An earlier message's change of that statement is written in their place. A
  quotation that capture stores as the correction of another memory is not looked up, so a correction in the words of a
  rule that was taken out is approved. A memory with the disposition `contradicted` holds nothing back: the agent's
  memory tool can record that one where its `dispute` action is allowed, and the user's later statement is newer than
  its evidence. A project whose records take longer than the scan's second gets each new statement of the user on
  explicit search alone, until a scan fits: the statement stated again then is approved as a row of its own. Where
  contests and corrections replaced the row of a statement more than 16 times, no later repeat of it is approved: the
  user can have rejected the row that stands now. That row is served as it was, and each repeat is for explicit search
  alone. Until 2026-12-27 such a repeat was approved. The scan
  takes the time it is given on the host it runs on, so a slow disk can end one that a faster one would finish. On an
  x86-64 server that held the store in memory, a release build read 300,000 records of some 470 bytes in 0.26 seconds at
  the most, so a second reaches about a million there; a store that comes from the disk was not measured. The log lines
  are best effort: a plan whose receipt is stored replays it before anything is read, and logs none.
- Evidence: the tests `a_statement_committed_after_the_plan_was_frozen_is_stored_once`,
  `a_statement_the_user_rejected_is_stored_rejected_when_stated_again`,
  `a_restatement_of_a_stale_memory_or_one_of_another_class_is_approved`,
  `a_quarantined_statement_stays_out_when_stated_again_and_a_contradicted_one_does_not`,
  `a_statement_beside_an_unapproved_row_takes_the_stored_statement_checks`,
  `a_statement_record_behind_a_full_read_of_newer_ones_is_found`,
  `a_rejected_statement_among_many_records_of_its_text_is_found`,
  `a_statement_with_more_records_of_its_text_than_a_lookup_reads_is_not_approved`,
  `a_record_that_lands_behind_the_first_snapshot_counts_once`,
  `a_statement_whose_record_scan_is_cut_is_stored_for_search_alone`,
  `a_reader_the_statement_read_does_not_get_fails_the_publication`,
  `a_committed_plan_replays_without_reading_the_statement_records`,
  `a_statement_behind_more_than_sixteen_rewrites_is_stored_for_search_alone`,
  `a_statement_that_contests_another_takes_the_stored_statement_checks`,
  `a_stored_statement_whose_rationale_does_not_decode_leaves_its_repeat_unchecked`,
  `a_statement_recorded_between_the_record_read_and_the_commit_is_found` and
  `a_statement_rejected_between_the_record_read_and_the_commit_stays_rejected` and
  `a_review_takes_a_sentence_whose_record_scan_is_cut_for_a_rejected_one` in `crates/daemon/src/memory_capture.rs`,
  `a_plan_whose_record_scan_is_cut_completes_and_the_next_plan_runs`,
  `a_statement_whose_record_scan_is_cut_reaches_no_block_through_its_contest`,
  `a_rejected_rule_stated_again_is_told_once_where_it_was_said`,
  `a_repeat_committed_by_a_later_drain_is_told_where_it_was_said`,
  `a_rejected_rule_marked_stale_is_delivered_when_the_user_states_it_again` and
  `a_rejected_rule_whose_statement_record_is_rejected_too_stays_rejected` in
  `crates/daemon/src/memory_auto_delivery_tests.rs`, and `a_change_named_on_two_rows_of_one_text_changes_both` and
  `a_session_review_brings_no_rejected_rule_back` in `crates/daemon/src/memory_reviewer_switch_tests.rs`. CI runs them;
  this host compiled nothing.

### D29. An agent's drop of a user's text is refused

- State: in force from the pull request that lands this entry.
- Choice: `eidnara_reduce` takes no text of a user's message out of the model's view. A request to do so applies
  nothing. The next full pass that Eidnara folds, with the message in its window, takes the request out of the queue
  when it commits. A pass under the harness's own compaction, or one that waits for a pending rewrite, serves the
  message and leaves the request where it is. The rule covers all text of a message that is not the assistant's, so a
  pasted log and a file OpenCode attaches as text stay too. The preparation of a fold does not count a refused request
  as room to be won. The guidance no longer calls a large pasted block fair to mark, and asks the agent not to mark an
  answer the user gave to a question tool.
- Reason: a tag names a whole text block, and a paste often shares its block with the user's own instruction. In a
  development set of 534 user turns, 16 have 40 lines or more; in 8 of those a paste stands beside the user's request,
  and in 6 of the 8 no fence or tag marks all of it. A cut of the marked part alone would have to refuse in most of
  these turns, and a fence can hold what the user wrote. What a tool read or ran can mostly be had again from the tool.
  The transcript keeps the user's words, and the model, which no longer sees them, would have to ask for them.
- Known limits: the refusal is about an agent's request alone. The strip of host reminders, which goes by their
  spelling and is on by default, terse text compression where it is on, and a drop seeded through state sync can still
  change the text a user's message is served with. A text of the user of which that strip leaves nothing is served as
  `[dropped]`, so that its message keeps its turn; one that an earlier build has stored as empty stays empty. An answer
  the user gave to the host's question tool is a tool result. An agent's drop of it is refused, as the drop of the
  user's text is; the selection by age and at an emergency can still take it, although only the user could give it
  again. A drop an earlier version froze
  stays dropped until a fold. The tool's answer says that user text is not eligible and does not name the tags it
  covers, since a tag row holds one kind for both sides' text. The reminders' count of tokens still to reduce
  includes tagged text of the user and of the assistant, so a large paste can bring a reminder of room that cannot be
  won.
- Evidence: the tests `an_agent_drop_of_user_text_is_refused_and_leaves_the_queue`,
  `absent_target_pending_row_survives_subset_pass`,
  `a_users_turn_keeps_its_place_and_its_picture_where_an_earlier_release_dropped_its_text` and
  `a_held_remainder_rides_a_fresh_drop_of_assistant_text_and_no_refused_one` in `crates/daemon/src/transform.rs`, and
  `late_drops_of_user_text_do_not_put_a_fold_off` in `crates/daemon/src/lib.rs`.

### D30. A line that OpenCode wrote in the user's place stays in the request

- State: in force with the pull request that adds this entry.
- Choice: the daemon still leaves a user message whose parts are all synthetic out of its own messages, and puts it back
  into the answer when that is encoded for OpenCode: once, as the request holds it, before the message that follows it,
  and only while the answer holds that message.
- Reason: where Eidnara folds, "The following tool was executed by the user" was missing, and the model read a command
  that the user had run as its own. With OpenCode's background subagents, an experiment of 1.19, the missing message is
  the subagent's result.
- Rejected: to take such messages into the daemon's own. The mark `synthetic` is also how the daemon knows the messages
  that it wrote itself, and the numbering of every window that holds one would move. And to count the lines where a fold
  is planned, which an earlier form of this change did: it took a kind of block, a member of the kept request and a second
  index for some words in most sessions. Context pressure counts them, since it is the harness's count of the request.
- Known limits: the summarizer does not see the lines, so behind a fold the history can say that a command ran and not
  that the user ran it. A line ahead of the part of the session that the plugin sends does not come back.
- Evidence: `the_line_that_says_the_user_ran_a_command_stays_in_the_answer` in `crates/daemon/src/lib.rs`, and
  `a_line_goes_back_before_the_message_that_follows_it`, `a_line_at_the_end_keeps_its_place_once_a_message_follows_it`,
  `a_line_finds_a_message_by_the_id_the_decoder_gives_it` and `a_message_that_is_no_line_of_the_host_stays_out` in
  `crates/daemon/src/codec/opencode.rs`.

### D31. A Japanese or Chinese paragraph is one statement, and so is one in which a sentence opens with code

- State: in force from 2026-12-24.
- Choice: (a) Where a sentence is written without spaces, the statement is the paragraph. A quotation that holds or
  borders `。`, `｡`, `！`, or `？`, or beside which its paragraph holds a Japanese or Chinese letter, is widened to the
  whole paragraph and approved as that, when the paragraph is one of plain prose (D61), as for any statement of the
  user, holds no line that is one tag element, fits one memory and asks nothing; otherwise it stays for search. It stays
  there too when the paragraph holds a passage in quotation marks that no one quotation of the user's holds whole, since
  nobody has judged whose words those are. Facts of several categories quoted from one such paragraph, in part or whole,
  are stored as one memory. (b) A sentence that opens with a closed inline code span is approved as its whole paragraph
  too, when its own words outside every span say something of that code, and under the same rule for quoted passages.
  The word behind an option can be its value and says nothing. In a whole paragraph a question mark inside a span asks
  nothing. The sentence before a span ends as it did: at a lowercase letter, in code too, it stays open. (c) `か`, `吗`,
  or `嗎` at a statement's end, behind closing emphasis too, makes it a question, since a full stop closes a question in
  these scripts. (d) `.`, `!`, `。`, `｡`, and `！` close a statement in every comparison of stored texts, D25's among
  them, with the whitespace before them, and two quotations of one sentence with and without that mark are one memory.
- Reason: A rule that a user states in Japanese or Chinese beside another sentence, or one such as
  "`main` is protected, never push to it.", was stored for explicit search alone, and no later session was given it.
  Nothing in the form of Japanese or Chinese text tells whether the next sentence limits the one before it, and the
  capital letter that parts two English sentences opens an exception as well, as in "(Emergency fixes only.)". So what
  this decision approves beyond the older rule is always a whole paragraph, and in other text the older rule's sentences
  are as they were.
- What the paragraph costs and saves: a word of thanks, a question that closes on `か。`, or a remark of any other kind is
  stored and delivered with the rule, at a few tokens a session, and a rule beside a question mark or in a paragraph of
  more than 2,048 bytes is not delivered. A rule that is said again beside another sentence is stored again with that
  sentence, and settles no contest; said alone it is a repeat, as in other text. In return this rule approves nothing
  without the exception its paragraph holds, whatever word, mark, or bracket the exception opens with.
- Rejected: to split at `。` and hold a rule open where the next sentence opens with one of a list of words, such as
  `ただし` or `但`. Exceptions opened with words outside the list, behind a quotation mark, or in a bracket, and those rules
  were approved without them; the list's short entries refused rules of their own, such as `只在CI中运行测试。`. Also to approve
  a sentence that opens with code alone, which left a capitalized exception behind it. Also to approve a polite question
  such as "Could you always run the tests?": no rule of form tells it from a real one; the statement reading, off by
  default, can.
- Known limits: words of somebody else that stand in the paragraph without quotation marks come along with the rule. A
  rule is not approved beside a name in quotation marks that only another sentence holds, unless the extractor quotes
  that one as well. One word behind an option, as in "`git push` --force forbidden", is read as its value, and a word
  behind a command without an option, as in "`cargo test` api", as a word about it. A sentence behind `？` or `.` and a
  space, in a paragraph that holds a question mark and Japanese or Chinese text beside it, stays for search; it was
  approved before. An English paragraph with one Japanese word beside the quotation is read the same way, and Korean,
  which writes spaces, as other text is. A sentence cut from a paragraph that is one statement replaces and ends
  nothing: a correction does so when it is quoted as its whole paragraph. Cut out, one that the change reviewer finds
  contests the rule. One that the extractor quotes contests it only where the sentence edges of other text hold around
  it, a space in front of it for one, or where the statement reading, off by default, took it to stand alone; else it
  stays for search and names no rule. A question that closes on another particle, such as `かな` or `呢`, is approved, as
  before, and a statement that ends in one of the three, such as `静か。`, is not. Two facts of different categories, each
  quoted from a sentence that opens with code in one English paragraph, both stay for search. A correction written with
  no spaces counts as one word where statements are matched by their words, so it can miss the rule it corrects.
- Evidence: `where_sentences_have_no_space_between_them_the_paragraph_is_the_statement`,
  `a_paragraph_without_spaces_that_asks_or_is_too_long_approves_no_part_of_it`,
  `a_paragraph_without_spaces_is_judged_by_itself_and_not_over_an_element`, and
  `a_sentence_that_opens_with_a_code_span_is_a_statement_with_its_paragraph` in `crates/daemon/src/memory_capture.rs`,
  `a_quotation_brings_no_quoted_passage_along_that_nobody_judged` there, and
  `a_rule_in_japanese_and_one_that_opens_with_code_are_recorded_as_the_users_statement`,
  `one_paragraph_without_spaces_under_two_categories_is_one_memory`, and
  `one_sentence_quoted_with_and_without_its_closing_mark_is_one_memory` in
  `crates/daemon/src/memory_auto_delivery_tests.rs`.
- Counted on 2026-12-26: of 534 user messages, 2 hold Japanese or Chinese text and 1 has a paragraph that opens with
  code. None is of the three kinds that lose an approval: a paragraph without spaces that asks or is too long, a
  statement that closes on か, 吗 or 嗎, and a paragraph whose first sentence does not describe the code that it opens
  with. Of the 54 rules in the 37 messages of the roadmap's count, 27 stand in the memory block of the project's next
  session with this change and without it, with the same message for each. That count holds no session with other keys
  (D51) and no project near the size at which a look at the records is cut short (D25), so for these two it says that
  nobody else loses a rule, and not how many such a session or project has.

### D34. The line of an OpenCode command that runs in a subagent is offered once, at the submit

- State: in force with the pull request that adds this entry.
- Choice: where such a command has typed arguments, and no text part that another plugin added carries them, the
  plugin's `command.execute.before` hook offers `/<name> <arguments>` to memory capture at once, as the user's words,
  under an id made for that call of the hook. Two equal commands are two messages, and a request that the transport
  repeats carries the same id. The plugin keeps no copy for a second try, and OpenCode's message stays as it is. No
  citation waits for a message of that id. Whoever can post to the user's OpenCode server speaks as the user, for a
  command as for a prompt; README says so.
- Changed by the pull request that adds this line: what is offered is the words typed behind the command's name, with
  the name only where section 7.9 of the host wire protocol keeps the whole line. The rest of this entry stands.
- Reason: OpenCode stores the command as one `subtask` part, which takes no metadata, and the subagent's own session is
  not captured, so a rule typed there reached no memory. The hook holds the arguments apart from the command's text
  ahead of the message; OpenCode gives it no message id, also where the caller has named one. OpenCode's
  `command.executed` event holds them too, but it comes once the prompt has returned, never for a prompt that fails, it
  names the message that the prompt returned, and nothing in it says that the command ran in a subagent. No event says
  who posted.
- Rejected: to add the line to the message as an ignored text part. OpenCode would then title a session that opens with
  `/review main` from its own tool sentence, show the line in the terminal, and put it back into the prompt at an undo.
  Also rejected: to keep the line in the plugin until the message is known, which has to pair the two and loses or
  repeats lines at a restart, a refusal, and a reused id; and to pass the line to the next hook on the part itself,
  which holds only while OpenCode copies the part's unknown members.
- Known limits: the line is offered once. The log says that it is lost where it is proven that the daemon has nothing
  of it: a full queue or another project's session that refuses it whole, a daemon whose own configuration has capture
  off, a call that the transport reports as not sent, a deletion of the session or a close of the plugin, as at a
  reload, before the line was sent, and a submission after that close began. A close first waits up to three seconds
  for the daemon to take what the user has typed, a prompt as well as such a line. OpenCode 1.19.6 disposes its
  instances one behind the other and its terminal ends the process five seconds into a quit, so the closes of a quit
  share the three seconds of the first. The process can also end during that wait, as by a second Ctrl-C, so the log
  says at its start how many such lines are on their way, of all instances, and of each one later whether the daemon
  took it. An OpenCode that a signal ends, such as `opencode serve` at a SIGTERM, closes no plugin, and then
  nothing is logged. In every other case the log says that the line is not confirmed, since the daemon may hold all or
  part of it: an answer that did not come, a daemon that could not be reached, a call in the transport that a deletion
  or the time limit ended, sent or not, a store that failed, a refusal that names fragments the daemon had queued, and
  any ending behind a first request of a line above 32 KiB that the daemon took. A refusal and a missing answer also ask
  for the capture warning, which shows once until a drain of the project ends with no work left. The log names an error
  by its kind, code, or class and never by its message, so it holds no word of the line. The id names no stored message,
  so an undo of the message cannot lead to the line, and a session review, which reads stored messages, never reads it.
  Where the hook is called twice for one command, or two copies of the plugin are loaded, the same words are offered
  twice; whether they leave one statement or two is D25's check of the text, the lead, and the delivery class. A script
  that posts a command into a subagent's session before OpenCode has named it as one speaks as the user. A plugin behind
  this one that rewrites the command's parts can cause a second offer, by a text part that it adds, or a lost line, by
  the text part that it removes.
- Evidence: OpenCode's `SessionPrompt.command` and `createUserMessage`, read on 22 December 2026 in the bundle of 1.19.0
  and in the source of 1.19.6; a run of `opencode serve` 1.19.6 on 23 December 2026, in which a plugin heard its
  `dispose` hook at a reload, no hook at a SIGTERM, and the disposal event at neither; the tests under
  `a command that runs in a subagent` in
  `packages/opencode-plugin/src/hooks/context/hook.test.ts`. No development data holds such a command, so how often a
  user meets the case is not measured.

### D35. A typed answer to OpenCode's question tool and a line comment are captured from the host's record

- State: in force from 2026-12-24.
- Choice: an answer the user typed into OpenCode's `question` tool, and the comment they wrote on a line in its app, are
  offered to memory as messages of the user, each under an id made from its part's. An answer counts when the part is
  the tool's completed call and its output is exactly what OpenCode writes for the answers it records; a chosen option
  counts as the agent's words. The entry is the answer or the comment alone, with no question, option, path or line. The
  plugin offers an answer as the call completes, where it waits for the session's name as a prompt does (D40), and again
  from the transcript, read back to the question whose answer the daemon did not take, or whole where there are several;
  the daemon's source capture publishes the same text under the same id, so that a memory cites it and a review dates it
  by the reply. Both take what is at most 48 hours old. No release before this one took these texts for the user's, so
  without that bound the update itself would do so with all that stands in the window of an old session that goes on, and
  a session review would send it to its model. The comparison shows that the stored answers and the text the agent read agree. It proves no author:
  OpenCode's store, the user's plugins and the clients of their server are trusted here, as they are for a prompt and
  its flags.
- Reason: OpenCode returns the answer as a tool's output and the comment in a synthetic part, and capture leaves both
  kinds out, so "vitest, always" typed as an answer reached memory only where the agent repeated it, as the agent's
  report.
- Rejected: to offer the question beside the answer. It is the agent's text, and it reaches the extractor together with
  the answer only within one batch. Also rejected: to read the answers out of the output, which a question that holds
  the same marks can imitate; the output is compared and never parsed.
- Known limits: an answer that needs its question to make sense, such as "always", is judged without it, as a reply
  typed at the prompt is. An answer whose output the host cut offers nothing. The text a user writes when they reject a
  permission in a subagent reaches no event and stays out. An answer that the daemon refuses is offered again when the
  turn ends, as a prompt is, so what is typed in between reaches the daemon ahead of it. In a session that never comes
  to rest again after a refused offer, the answer waits until the session comes to rest in a later process, within 48
  hours. The summarizer's lift evidence reads neither: a constraint that the user lifts only in a typed answer or in a
  line comment stays in the folded history.
- Evidence: the shared cases in `packages/opencode-plugin/src/shared/__fixtures__/opencode-question-answers.json`, which
  both readers answer alike and four of which were recorded from OpenCode 1.19.6 (its 2.5.0 writes the same sentence, by
  a read of the binary); `answers to OpenCode's question tool` in
  `packages/opencode-plugin/src/hooks/context/hook.test.ts`; and
  `an_answer_and_a_line_comment_are_cited_by_the_ids_the_plugin_offers` and
  `an_answer_and_a_line_comment_of_more_than_48_hours_ago_are_not_retained` in
  `crates/daemon/src/source_capture_tests.rs`.
  No development data holds a question or a line comment, so what this adds to memory is not measured.

### D38. A configuration file that gives no object turns memory off

- State: in force from the pull request that lands this entry.
- Choice: a user or project file that is there and gives no JSON object turns `memory.enabled` and
  `memory.auto_promote` off for every route that binds before it reads. An object that the daemon admitted from an
  earlier version stands in for the file, with the switches as that object had them, but not for the file at a
  checkout's root above the route's root. From that file a route below takes the no of `memory.enabled` and of
  `memory.auto_capture` alone. A load that found no file stands in for nothing. It holds for every way to give none:
  text that does not parse, bytes that are no UTF-8, a file over the limit, one that cannot be opened, a project's link,
  which the daemon does not follow, and a link without a target, at the file or at a directory above it. The daemon asks
  nothing of what a project's link leads to, which can be a disk that does not answer, and an `eidnara.json` beside it
  that turns memory off counts. The daemon warns of it. A path at which nothing stands is no file, and memory stays on,
  but for the user's file under a configuration home whose path holds U+FFFD or whose path goes up with `..` from a
  directory that is not there: the daemon and the plugins read none there, which counts as a file that gives no object
  (#2077).
  Capture goes further, also in a session that is open. Ahead of each batch of messages that it stores or hands to a
  harness and each answer that it keeps, the daemon asks the user's own file anew whether `enabled`, `memory.enabled`,
  `memory.auto_promote` and `memory.auto_capture` hold. It reads that file alone, and no earlier version stands in: a
  file that gives no object says no, and so does one that holds one of the four as anything but `true`, rejected or not.
  A file with a key at its top, in its `memory` or in its `history_summarizer` that the plugins do not know says no more
  than one that gives no object: `"memory.auto_capture": false`, as our own texts write the name, is a no that nobody
  would hear otherwise. The plugins refuse such a file for each session that starts then, and an open one is not told. A
  file that does not answer within two seconds is a no. A hand-in of messages asks up to three times: the look takes the
  switch's mark from the store, which a write that waits for SQLite's lock can keep for five seconds, and a harness that
  has ended hands nothing in again. Workers ask, and so does a pass that would begin a summary; no
  other transform waits for it. An offer of the harness and its call for a batch do. The answer to these two says where
  its no comes from a file that gives no object, and the harness tells the user: a typing error is nobody's wish, and
  what is said meanwhile is lost to memory. The same look says which models may read, so no version of the file that
  names a model lends it to another one that says yes. The queue is one for the sessions of a project, so a session that
  was opened with a provider that the user has taken out since would send it what the others leave there. Ahead of each
  batch the daemon leaves such a model out of the chain, and out of the statement reading, and it asks once more behind
  the record of the dispatch. A name holds for what the user wrote it for: a model that stands for the statement reading
  alone gets no extraction and no judging. A statement reading that the user turns off while a session is open is asked of
  nobody from then on. Its model counted as one that was taken out before, and the summarizer's first model was asked in
  its place. The judging of stored statements (D2) runs in the daemon for some minutes
  behind an empty queue. It asks for the consent and for its model ahead of each request, and for the consent ahead of
  the marks it keeps.
  A new summary of a session that Eidnara folds goes by the same look, and none is made while that file gives no object,
  does not answer in time, holds such an unknown key or one in its `compaction`, or holds `history_summarizer.disable`
  as anything but `false` or `compaction.enabled` as anything but `true`, rejected or not.
  `"history_summarizer.disable": true` at the top and `enabled: false` in the block are what somebody writes who means
  it. The price is that another slip, such as `modle`, lets summaries and memory rest until it is mended; the status and
  a notice say so. An earlier version stood in for a rejected file there, so whoever wrote `disable` beside a mistake
  went on to have the session sent and to pay for it. A request that does not fit its window waits for no such summary,
  and a later one that finds the file right begins it. The session keeps the summaries that it has: with them gone for a
  misspelled key, a long one would stand over the model's limit at once.
  What is said while capture is off by the user's file is not read later either. The file is one, so there is one answer
  and one time for every session, each fork and each session that begins later. The daemon's store holds it as one mark,
  in a row of its own, so a restart knows it and an earlier release reads the store as before. A no is seen at a time of
  the clock. The first yes behind it settles from when on capture reads: from the last change of the file or of a link
  on the way to it, 20 ms later than its stamp, since a file system stamps by a clock that stands behind, and a second
  more where it keeps whole seconds alone. Where that stamp is no later than the last no, another file came into the
  place at a time that nobody knows, and the look's own time counts. So it does where the path of the configuration home
  goes up with `..`: the return of the directory from which it goes up leaves no
  stamp. So it does where `eidnara.jsonc` held the no and an
  `eidnara.json` says yes by now: nobody reads the second beside the first, so it can bear any time, and nothing tells
  when the first was taken away. The mark keeps which of the two it was. No writer of memory takes a message that was
  said earlier or that names no time: capture, the failed commands, the named files, and the session review, which sends
  none to its model either. A look without an answer is neither. It takes nothing and leaves nothing behind it: the
  harness offers its messages again, and a slow disk costs nobody one, unless the file was changed behind it. A file
  that takes two seconds or longer to read gives no answer either and moves no mark; a look that began late can still
  move it when its asker has gone. The looks run one at a time and are taken in in that order, under one lock, and a yes
  counts once the store holds what it settled. Where the store fails, the answer says so, and not that the user turned
  capture off. A pass of a session that was opened with capture off has the file looked at, since the plugin of such a
  session offers nothing. A look that found a no does for all of them for a minute; behind a yes the next pass can be
  the only one that meets a short no. The passes have one such look under way at a time, so a disk that hangs holds one
  thread and not one for each pass. A mark in each session was tried and is gone: a session without one behind a
  restart, a fork and a link that was put back let messages through, and each new session lost its first message behind
  a no of long ago. The mark has no end: Pi offers a reply for as long as it is in the context window.
- Reason: someone who writes `"enabled": false` and loses a brace got the defaults, and memory was on: her messages
  were queued, and what was stored before was put into the next session. A mistaken off costs statements that can be
  said again. Memory that has gone into a prompt cannot be taken back. A tool that keeps settings in a repository puts
  a link in the place of the file or of its directory. While that repository is not there, the link says that there are
  settings, and nobody can say which.
- Known limits: a file broken over another key means no memory either, until it is repaired. `review.accept` asks
  nothing of the switch and writes on such a route as on any other. `kernel.commit` of a route opened with another
  harness than `cli` is refused there (section 7.12 of `docs/host-wire-protocol.md`), so a plugin that takes memory for
  on there, beside a file that the daemon cannot read, stores nothing through its memory tool. A client that opens its
  route with `cli` still commits there, and the daemon checks nothing but that claim. A no of a project's file
  leaves no mark, so capture can read what was said under it once it is out. The review of whole sessions sends none of
  that project's messages while the no stands, and takes each session that it meets then for read.
  A plugin reads `enabled` as it starts, so an open session goes on with its folds and its
  tools behind `"enabled": false`, and capture stops there. A harness that starts with it tells the daemon nothing; the
  first yes behind it reads from the file's last change on, also where no no was seen, so what was said in that time is
  not read. A file that was removed bears no stamp, and what was said under it can be read where no look met the no.
  Source capture has a switch of its own and keeps no such mark: turned on in a session, it retains what the window
  still holds. An answer that began while capture was off counts as said then. A message in Pi is of the time of its
  `input` event, since Pi stamps it only behind a compaction and the handlers of other extensions. Where the stamp comes
  within a second of the event it counts in the place of it, so that not every prompt gets a record in Pi's session
  file, and a prompt that is sent less than a second ahead of capture coming on can be read. One that Pi's terminal
  holds back during a compaction has its event when that is over, and one that the plugin can lay to no event keeps Pi's
  stamp, so either can be read though it was typed while capture was off. Once capture was seen off, a turn whose first
  message another extension changes on its way to the model, or that came with no input that the plugin can lay to it,
  records no named file: nothing sure says when it was typed. A no that Eidnara has not seen, as a switch that went off
  and on again between two messages or one in a file that did not answer, leaves no mark: the change that ended it
  counts alone, and not for a message that gives no time. A no that the store did not take is lost if the daemon ends
  ahead of the next look. The mark's time is that of the last change ahead of the first yes. Each later change of the
  file, of whatever key, passes over what was said ahead of it and was not yet taken in. Where the clock is set back,
  what is said until it has caught up is passed over, and a message from the time that capture was off can be read where
  it bears a later time than the last look. A directory or a disk that is put in the place of another tells of no
  change, nor does a link that another link leads through, so a file in it that is newer than the last no counts from
  its own time. A session asks none of the models that the file names anew, so one whose own models are all taken out
  leaves the queue to the next session. The folds and the reviews ask the configuration anew for each run. A run that is
  under way ends with the models that it began with, and where the file is refused the document that was accepted last
  stands for them, with its providers, until the file is put right. What is typed in OpenCode for `/eidnara-aug`, or as
  a command that runs in a subagent, counts from when OpenCode hands the command over, once its own preparation and the
  hooks of earlier plugins are over, and any other command from its message, which OpenCode makes behind that. A line
  that was typed just ahead of capture coming on can so be read.
- Evidence: `a_file_that_gives_no_object_turns_memory_off_unless_an_earlier_object_stands_in`,
  `a_file_below_a_directory_link_to_nothing_turns_memory_off_until_it_is_back`,
  `a_no_at_the_root_of_a_checkout_holds_for_a_project_below_it`,
  `the_nearest_entry_of_git_ends_the_reach_of_a_no_above_it` and
  `a_project_file_that_is_a_link_turns_memory_off` in `crates/daemon/src/config.rs`, and
  `a_project_file_that_gives_no_object_keeps_stored_memory_out_of_the_prompt` in
  `crates/daemon/tests/transform_canonical_memory.rs`; for capture `consent_to_capture_is_what_the_users_file_says_now`,
  `the_models_of_capture_are_those_the_users_file_names_now`
  and `consent_to_capture_dates_from_the_last_change_on_the_way_to_the_users_file` in `crates/daemon/src/config.rs`,
  `crates/daemon/src/capture_consent_tests.rs`, `a_command_that_failed_while_capture_was_off_leaves_no_record` in
  `crates/daemon/src/memory_auto_delivery_tests.rs`, `a_file_that_was_named_while_capture_was_off_is_not_recorded` in
  `crates/daemon/src/named_files_tests.rs` and `a_message_said_while_capture_was_off_replaces_no_statement` in
  `crates/daemon/src/memory_reviewer_switch_tests.rs`, and for the last change of the file
  `nothing_said_ahead_of_the_files_change_is_read` and `what_the_floor_does_not_touch` in
  `crates/daemon/src/memory_capture/switch.rs`.

### D40. Capture offers no stored message of an OpenCode session before OpenCode has named it

- State: in force with the pull request that adds this entry.
- Choice: for memory capture an OpenCode session is a subagent's, the user's own, or not named yet. It is named by
  OpenCode's record of it: the answer to the plugin's read, `session.created`, or `session.updated`, which OpenCode
  sends behind every prompt and command it stores. A missing parent names the user's own session only in a whole record
  of that session, and an answer or an event that carries another session's record names neither. The record that names
  a parent first also decides, by its title, whether the session is one of the plugin's own workers; a title that is
  changed later does not. No stored message of a session that is not named is offered. A prompt waits for the name with
  its text in hand, ten seconds from its submit at most, and each offer of a session waits behind the one before it, or
  a correction would reach the daemon ahead of what it corrects. Once the session is named as the user's own, what waits
  goes out in the order it was typed; once a parent is named, it is dropped. A checkpoint, at the end of a turn or at a
  compaction, waits for the name as long, and then for the offers of its session that still run; no offer waits for a
  checkpoint. It reads the transcript up to the first message that is in hand, whose own offer follows with the whole
  text, since the store can hold a message without all of its parts, or not yet. While one is in hand, the plugin keeps
  its place in the transcript, so one that the daemon then refuses is read again. What has waited its time is let go:
  the plugin keeps its place in the transcript, and the next checkpoint of the named session offers it from there. No
  message older than the session itself is offered. The one exception is the typed line of a subtask command (D34),
  which no transcript holds: it asks for no name and waits only for what was typed ahead of it, unless the session is
  known to be a subagent's. A parent that OpenCode names in any of these records counts for the task list, the injected
  memory, the source capture and the sidebar too. A log line says that a checkpoint found no name.
- Reason: the plugin took a session for the user's own unless it had learned of a parent. After a restart it learns that
  by a read, which it tries twice, so where both failed an agent's prompt, such as "Always return JSON", was stored as
  the user's rule. A rule nobody stated does harm in every later session; a late one costs a turn. A fork of a
  subagent's session has no parent and holds copies of the agent's prompts under the role `user`, with their old times
  and no mark, so its own creation time is what tells them from what the user types there.
- Rejected: to offer the prompt at the end of the turn and to trust that the event has come by then, since an event can
  be late, missing or of another shape. To let a prompt go at once and to remember that the transcript has it: a
  checkpoint then has to prove from the transcript that it offered every prompt that waits, and one that is stored late,
  or ahead of its parts, is passed for good. To read a missing parent out of any record, since a partial one leaves it
  out as well. To state the case as a limit in README. To bound the text in hand: a prompt beyond the bound has the
  store alone, which can lack its parts when a checkpoint reads it. To let a checkpoint stand in the line: a subtask
  command's line would wait for it.
- Known limits: order is kept for what waits in hand, not for what was let go. A prompt that was let go is offered at
  the next checkpoint, and one that is typed before that checkpoint has read the store overtakes it, and the turn's
  answer as well; so does one behind a restart, since what waits in hand ends with the process and stays in OpenCode's
  store alone. A prompt whose hook OpenCode calls in the same instant as it tells of the end of a turn can go ahead of
  that turn's answer, and no text is lost by it. A prompt is let go where no record of the session came for ten seconds,
  as behind two failed reads. What waits in hand has no bound of its own, neither for a name nor, once the session has
  one, for the offers ahead of it. In a session without a name the end of a turn waits up to ten seconds before the
  plugin's own notices show; no other session and no request to a model waits for it, since OpenCode does not await the
  plugin's event handler. The messages of a session that OpenCode never names are not captured, and neither is one that
  was let go and is more than 48 hours old when the checkpoint reads it. A fork of the user's own session does not offer
  the copies either, so one that the first session never offered is not captured. A copy is told by its time alone: a
  prompt that is stored in the milliseconds in which a fork is being made, or that a clock set back dates later than the
  fork, is offered from the fork as well, and an agent's prompt then counts as the user's. Behind a clock that is set
  back after the session was created, an answer, or a prompt that the daemon refused at its submit, is dated ahead of
  the session and is not offered from the store. An agent that sends its prompt into an existing session without a
  parent still speaks as the user. An event that comes behind a deletion which the plugin has forgotten, one ahead of
  its last 1,000, can name the deleted session again. A read that a deletion overtakes installs nothing. Its caller, the
  sidebar for one, gets the directory that a newer read has installed, else the one it answered, else, where it failed,
  the plugin's fallback; a live tool call is refused while the deletion is remembered. Until the plugin learns of a
  parent, the task list, the injected memory and the source capture take a subagent's session for the user's, and what
  they sent by then stays. How often two reads fail is not known.
- Evidence: OpenCode 1.19.6's `SessionPrompt.prompt`, `Session.touch`, `Session.patch` and `Session.fork`, read in its
  source on 22 December 2026, the last by the reviewers of the change; a run of 1.19.6 on 23 December 2026, in which a
  plugin held its handler of `session.idle` for ten seconds, and OpenCode answered a prompt of that session and one of
  another session within 100 milliseconds of the handler's start; the tests under `a session that OpenCode has not named
  yet` in `packages/opencode-plugin/src/hooks/context/hook.test.ts`.

### D41. Eidnara's commands in OpenCode answer in the response to their request, as a failed request

- State: in force from 2026-12-22 for `/eidnara-memory-mark` and, with a later pull request, for every command.
  OpenCode's part was read in its source at 1.19.6. The Bedrock end-to-end case holds three points of it on that
  version: the status, the media type, and that an undone turn can still be restored behind an answer.
- Choice: the plugin ends a command by throwing a response that OpenCode sends as it is: status 400 with the answer as
  plain text, for a success and a refusal alike, whichever client asked. It writes no row in the session. A terminal
  with Eidnara's TUI plugin that shows the session shows the reply besides: in a dialog, or in a toast for up to 200
  characters and five lines, where `toast_duration_ms` is not 0. A reply has been shown when a terminal acknowledges
  it, and at no other time. The terminal does that when it opens the dialog or draws the toast. Where its own toasts
  are muted it opens a dialog instead, and where it cannot read the details that its status dialog draws, a dialog
  with the text of the reply. While its route is another session or a dialog is open it shows nothing and acknowledges
  nothing, and it asks for the reply again when that is over. Until then every reply waits in memory, of one command
  in one session the newest alone. The answer of a status that the daemon is not up yet is the exception: it is true at
  its time alone, so it is dropped after the second and a half below. After a second and a half without an
  acknowledgement, and at once where no terminal of ours is connected, OpenCode's own toast says that the command was answered, under its heading, and quotes
  nothing. The heading names the outcome; that of a
  status or a memory list says only whether it could be read. The wait is there because a terminal looks once a second
  which session it shows, so the first command of a new session comes ahead of the hello that names the session. A
  terminal of an older protocol cannot acknowledge a reply by its id, so for that one the socket that took the reply
  counts. The deletion of the session, a cap of 25 and the end of the server drop what waits; what the cap drops gets
  its toast first. A session that was deleted meanwhile gets an empty 204, and so does a `/eidnara-aug` whose prompt
  was sent, since the turn that it starts is what the user asked for. Its prompt was not sent where no call was made
  or `promptAsync` was answered with a client error, which OpenCode gives ahead of taking it. After any other failure
  it is not confirmed, since a user who sends it again can run the turn twice. Of both OpenCode's toast tells at once
  and in every case, also behind an acknowledgement: another terminal of the session can have given that, while the
  one that asked has cleared its input. The toast points to the prompt history and quotes nothing. Since ticket
  #2388 this does not hold for a prompt that the user took back: the user asked for that, so its answer has the ordinary
  toast alone, where no terminal shows it. A prompt that is
  sent takes back the reply that gave the same prompt back before.
- Reason: OpenCode gives a command hook no way to return a result. A row of the session goes through its prompt,
  which makes an undo that still waits final and discards the undone messages. The request does not say which client
  sent it, and a client other than the terminal shows the text of a failed command and nothing of an empty success, so
  a terminal that shows the same session is no reason to leave the text out.
- Cost: the status says nothing of the command. `opencode run` prints the answer behind `Error:`, or in the `error`
  field of one JSON line with `--format json`, and exits with 1 also after a success, so a script reads the text. The
  terminal ignores the response. The answers are no longer part of the conversation. The text stays out of the error's
  message and stack, which OpenCode puts into its exported traces; an exporter of response bodies still holds it.
- Scope: what a command answers. The prompt that `/eidnara-aug` sends for the user is a message of the session. The
  warnings of a conflicting plugin and of the fold authority keep their session writes (D23), and a status that the
  user asks for no longer raises the second one: the sidebar's poll does.
- Evidence: the review rounds of these changes, and the tests of
  `packages/opencode-plugin/src/hooks/context/command-handler.test.ts`.

### D44. A new scanner build finds all that the build before found, and gives capture jobs ids of its own

- State: in force from 2026-12-23 with the first of two pull requests on what the scanner reads.
- Choice: (a) A token of a vendor begins and ends at any byte that no name goes on with, and at the escapes of
  serialized text, of a URL and of a terminal (`token_start`, `token_end`). The corpus names the bytes instead. The 65
  rules that know a token by its shape and have an edge are searched for twice, by the corpus's own pattern and
  between those edges. (b) `scan_earlier` makes the scan of the build before, down to the limits it stops at. It
  serves to recognize what that build stored: a capture job by its id, an artifact by its digest. The row of an
  artifact names the scanner that wrote it, and only a row that names none is taken for one of that build. (c) The id
  of a capture job stays a digest of redacted text. Its domain is new, and an enqueue looks up the id that the build
  before gave the source ahead of its own. (d) A rule that knows a secret token by the token's own shape does not ask
  for the corpus's list of words that clear a finding. A keyword that the corpus asks for is still asked for: the rules
  for the access tokens of Facebook and Airtable want the vendor's name nearby. (e) A value that reads as a name, by
  words and numbers between hyphens, is left alone by the rules that this build adds, and wherever only the wider edges
  of (a) end it and no part of it has more than 20 characters. Where a corpus rule ends it by itself, the words around
  it are asked for. The rules for Google's and GitLab's tokens also leave a label of a URL's host, of 63 characters at
  most and with no `@` behind it in the authority, and a long value of words that capitals join with an extension
  behind it. (f) A match of the rule for Square's tokens that only the wider edges make is left alone inside a run of
  base64 that goes on for 256 characters or more on either side. A token of any other rule is reported there.
- Reason: (a) Each list of marks was short of one: a comma, an underscore of italics, a tag, the letter of a
  serialized line break. In 91,421 files, 1.2 GB of code, documents and development conversations, the 65 patterns
  match the same 97 times with either edges. A token that holds a full stop can end, by the wider edge, inside the
  next one, so the search goes on inside each token and not at its end. (b) A retry of the same bytes was refused or
  stored twice where the new rules redact more of them. (c) A digest of the raw text beside the redacted row would
  confirm a guess at a short password. With one domain for both builds, an edit was taken for a replay of a row this
  build had written, and dropped. (d) `our test token is ...` holds a real token as often as not. (e) A redaction in
  stored text cannot be undone. No label of a host name has the 64 characters that Google's rule asks of an unknown
  body, but one can begin as Google's tokens do. The first two parts of a Stripe key are its beginning, so a body in
  one case would make a name of it; the names that the tests keep have parts of 18 and 13 letters. (f) The bytes of a
  program spell `EAAA`, the beginning of a Square token. In the base64 of 20 programs and libraries of a Linux host,
  30 MB, each on one line, the pattern with the wider edges matched 402 times, 97 of them above the entropy floor of
  the rule, and the corpus's pattern never. None of the 402 is left with a run of 64 characters, and none with one of
  256. The path of a URL can hold 64 such characters on both sides of a token, as two digests do, and no path with 256
  is known here. Of the 64 other rules one matched, Facebook's, twice and below its floor. What is left alone is
  stored, so the condition is as narrow as the count.
- Known limits: a source that the build before queued keeps its text until its job ends. The scan of one build before
  is known, not of two. After a return to the build before, a message that is offered again is queued once more, since
  that build does not know the new ids. An artifact that the build before stored is refused when it is offered again,
  where the scan of this build stops at a limit. A row of the build before, of a source or of an artifact, also
  answers for an edit that differs only in what that build redacted. A bare host name whose label begins as a Google
  token does, and a file name whose words hold digits, are taken for a token. The forms of Google's and GitLab's
  tokens that no corpus rule shows are from general knowledge: the beginnings `a0A`, `A0A` and `b0A`, the version in a
  routable token, `glrtr-` and `glwt-`. An artifact of the build before that is offered again is scanned as that build
  did with the writer of the store held: up to 64 MiB of it (`MAX_PAYLOAD_BYTES`), while every other write of the store
  waits. How long that takes was not measured. These tokens stay in the text: a Stripe key with a body of 20 letters or
  fewer in one case where only a wider edge ends it, a Google token with a body in one case ahead of a full stop and a
  letter, and a token behind a terminal color that is longer than the overlap of two windows
  (`WINDOW_OVERLAP_BYTES`). A long file name without an extension is redacted.
- Evidence: `the_earlier_rule_set_is_the_one_the_build_before_recorded` and
  `this_build_finds_all_that_the_build_before_found` in `crates/secret-scanner/src/rules/monotonicity.rs`,
  `a_match_inside_a_run_of_base64_is_left_alone`, `a_stripe_key_in_a_single_case_is_no_name` and
  `a_google_token_too_long_for_a_host_or_with_no_extension_is_reported_whole` in
  `crates/secret-scanner/tests/rule_canaries.rs`,
  `a_source_the_build_before_queued_is_a_replay_of_its_job` and `an_edit_is_no_replay_of_a_row_this_build_wrote` in
  `crates/memory-store/src/memory_capture.rs`, `a_payload_the_build_before_committed_is_replayed_under_its_digest`,
  `a_replay_of_the_build_before_is_answered_behind_the_record_of_the_tip` and
  `a_receipt_that_names_evidence_of_another_commit_replays_no_ingest` in `crates/kernel/tests/kernel_cas.rs`.

### D45. A fragment of a captured message is scanned with the text beside it and alone

- State: in force from 2026-12-23 with the second of two pull requests on what the scanner reads.
- Choice: (a) A captured message over 16 KiB is stored in fragments. Each comes with up to 64 KiB of the message on
  each side, in the members `lead` and `tail` of `memory.capture`; the daemon scans the three together and stores the
  fragment alone (`redact_durable_fragment`). (b) What a scan of the fragment alone finds is withheld as well. (c) A
  candidate over the scanner's match limit withholds the fragments it reaches into and no other. It ends where its
  value ends. A word and a quoted section, whose reader stops at the limit, count to the end of their line; the lines of
  a private key are told by one grammar ahead of the limit and behind it.
  (d) An entry with a `lead` or a `tail` has the id of a fragment. (e) The memo of the Pi checkpoint keys a fragment by
  a digest of its whole message. (f) A `tail` at its bound is taken for one that was cut. A named value in quotes that
  is still open at its end, and over the match limit by then, is a candidate as in (c) that goes on to that end.
  (g) The job of a fragment that comes with the text beside it has an id of a domain of its own, and the id that a
  build which scans it alone gives it is looked up as well.
- Reason: (a) A token cut in two is not known by its shape any more, and both halves were stored. A message is not sent
  whole because a request body holds 1 MiB, and one entry of a request is one job. (b) The text beside a fragment can
  move the search past what is found without it, so no byte is stored now that was withheld before. (c) One long string
  in quotes, such as a pasted JSON value, replaced up to seven fragments of ordinary text. (d) The daemon tells a part
  from a whole message by its id alone, and reads the words of a whole message as the user's own statement. (e) An edit
  beside a fragment changes what is stored of it. (f) The rules for a value in quotes ask for the closing one. Where it
  stood more than 64 KiB behind a fragment, no rule found the value, and its beginning was stored. (g) A release with
  part 1 and without this change stored such halves. Without the lookup a fragment of it that is offered again would be
  queued and read by the model twice; in one domain the lookup would take a fragment for the row that this build wrote
  ahead of an edit beside it.
- Known limits: a credential that runs on for more than 64 KiB behind the header or the name that shows it is not seen in
  the fragments past that, and one in an unbroken row of candidates that begins ahead of the 64 KiB can be missed. Both
  were stored before as well, the first from the first cut on. Only a scan of the whole message would end them, and the
  daemon does not hold a client's message whole. A row stored before an edit stays as it is. The two lookups make the
  scan of version 11 (D44) and the scan of a fragment alone by the rules of this build. Where a release between the two
  left a form in a source that this build masks, neither finds its job, and the source can be queued for extraction once
  more behind the update, each part of a message by itself. A statement that repeats an approved memory word for word
  writes nothing beside it. A scan of a third build in each lookup is not worth that.
- Evidence: `a_cut_leaves_no_part_of_a_credential_in_either_fragment`,
  `an_overlong_candidate_beside_a_fragment_leaves_it_as_it_is`,
  `an_overlong_candidate_whose_end_is_not_read_leaves_the_lines_behind_it`,
  `a_sentence_directly_behind_an_overlong_value_that_was_read_to_its_end_stays`,
  `a_value_whose_quote_is_open_where_the_text_is_cut_is_withheld` and
  `a_fragment_withholds_what_a_scan_of_it_alone_finds` in `crates/context-core/tests/redaction_policy.rs`,
  `a_fragment_the_release_before_queued_is_a_replay_of_its_job` and
  `a_fragment_whose_neighbour_completes_a_token_is_a_new_job` in `crates/memory-store/src/memory_capture.rs`, and
  `a_transform_checkpoint_offers_a_fragment_again_when_the_text_beside_it_changed` and
  `a_captured_fragment_is_scanned_with_the_text_beside_it` in `crates/daemon/src/lib.rs`.

### D47. The group's write bit passes on the installed package, and on a directory above in the user's private group

- State: in force with the pull request that adds this entry.
- Choice: two checks let the group's write bit pass. The plugin takes a payload package whose files the group may write.
  The host, the plugin and the lease store take a directory above their own whose group is the user's private one: the
  group's id is the primary group of the process and equals the user's id, and the user is neither root nor the id
  65534, which Linux shows for every id that a user namespace does not map. The host and the lease store also ask the
  directory that they have opened for an access list (`system.posix_acl_access`), and hold one that carries a list to
  the rule without the exception: the group bits of its mode are the mask of the list, and another account can have an
  entry of its own. A directory without the attribute has no list, nor has one on a file system that keeps none, and
  every other error counts as a list. The write bit of others is refused in both places, and so is every other
  permission bit that the package's manifest does not name. The numbers alone let the bit pass, and never the spelling
  of a path. A directory named `eidnara` or `.eidnara-coordination` and what lies below it are held to the rule without
  the exception, since Eidnara makes those with no such bit; so are the file system's root, the directory that holds a
  connection file, the one that holds leases, and each directory that the host walks to by a relative path, which does
  not name what lies above it.
- Reason: a umask of 002 leaves that bit on each file that npm unpacks and on each directory that a program makes,
  `~/.local/share` among them. Such a user followed the README and got no daemon, and the advice to install again led to
  the same refusal. Each of the installed payload files is hashed where it is used: the launcher as it is staged, the
  addon against the package's manifest immediately before it is loaded, and every file as the daemon copies it. The copy
  has a mode of its own. A hash shows that a file is the one that the manifest beside it names, and not where the two
  came from. The check of the modes did not show it either: it looked at no manifest and at no directory above, and the
  plugin's own JavaScript lies in the same tree with the same bits and runs first. The exception for a directory opens
  no new way in. A user with that umask gives the group the write bit on every file, `~/.bashrc` and what lies in
  `~/.local/bin` among them, so whoever an administrator adds to the private group has the account already. Ubuntu gives
  a user with a private group that umask by default.
- Rejected: `umask 022` in the README and in each notice, which leaves whoever installs otherwise without a daemon and
  does nothing for the directories above the store. Debian's OpenSSH reads the user database and takes a group-writable
  file only where the group has no other member. Node has no call for a group's members, so the plugin could not hold
  the same rule as the host. The exception for the data root alone: the store and the lease are given a path and know no
  root, a root read out of the spelling proves nothing, and whoever is kept out by that bound is the same user in the
  same group.
- Known limits: an account that an administrator adds to the user's private group can rename the directories above the
  store, and the rule does not see it. The plugin has no call that reads an access list. It takes a directory that
  carries one, puts its launcher below it, and the host decides in the end. A list of another kind, such as NFSv4 keeps,
  is asked for by neither. A directory that the user named `eidnara`, a home of that name among them, and all below it
  get no exception, since the name alone is read and only ever as a reason to be strict. Where a link gives a directory
  that Eidnara made another name, the exception holds below that name. The walk to the AWS files keeps the rule without
  the exception, so a group-writable `~/.aws` is refused as before. So does the walk of the links to the data root:
  where `~/.local` has the bit and `~/.local/share` is a link, the root is refused until the bit is off `~/.local`. The
  host and the clients share one table of cases for links, and no case in it depends on the account.
- Evidence: `/etc/login.defs` and `pam_umask` in the packages `login` and `libpam-runtime` of Ubuntu 22.04 and 24.04,
  read on 23 December 2026: a login whose user id equals its group id, whose name is the group's and who is not root
  gets 002 in place of 022, and `adduser` makes such a group. npm 11.21.3 lays a file that was packed as 0644 as 0664
  under umask 002, run on the same day; pacote's `lib/fetcher.js` in npm 11.19.1, which leaves the mode to the umask;
  `secure_permissions` in Debian's `user-group-modes.patch`, read on the same day;
  `crates/host-runtime/tests/fixtures/ancestor-vectors.json`, whose rows the host and the plugin both run; the install
  of `scripts/smoke-tarball-install.ts` under both umasks.

### D48. The daemon's children take the proxy and the certificates that the user's harness was started with

- State: in force with the pull request that adds this entry.
- Choice: the plugin reads `HTTPS_PROXY`, `HTTP_PROXY`, `ALL_PROXY` and `NO_PROXY`, in both cases, and
  `NODE_EXTRA_CA_CERTS` from the environment its process was started with, `/proc/self/environ`, and for Pi `httpProxy`
  of the user's own settings, by Pi's rule that the environment goes first. They go to the daemon beside the
  credentials, on standard input, as a closed set, and from it to two children: the harness that makes a model call and
  the AWS helper. A daemon that starts takes the certificates of the user's file, and nothing else of it, and writes
  them to a private file with a name of its own, which its children are told. It writes only once it holds the instance:
  a daemon that a killed launcher left behind can still begin, and neither may change what the other's children trust.
  Then it removes the files of earlier daemons, and one that cannot be removed is told to no child. `TZ`, by which the
  daemon tells the date, comes from the same start: as a name of a zone, without a leading colon and without the
  directory of the zone files. Any other path is left out, and the daemon goes by the zone of the machine then. The
  user's file is read with a limit of two seconds, since a network drive that hangs can hold a read for good: the
  certificates are left out then as from a file that cannot be read, until the daemon stops. The copy is written behind
  the selection, which a start cannot do without, and waits for no disk. What does not fit is left out, named with a
  fixed reason, and stops no start; settings for which the 64 KiB of a start envelope leave no room stay out together,
  by name where the names fit. `host.status`, the doctors and the notices tell names and reasons and never a value. A
  session that joins is told once where one side has a proxy or certificate setting and the other has none, or where
  a rejected setting needs its attention. The notice says what can follow, not the route of a call, and directs the user
  to `eidnara daemon doctor`. A start that is refused, or finds the memory store closed, has a notice of its own,
  and this one waits for a later start.
- Reason: the daemon started with none of them, so behind a company proxy the harness answered while no history was
  folded and no statement sorted.
- Why the environment of the start and not `process.env`: the daemon outlives the harness and serves every project, so
  what a project or another plugin sets later must not become every project's proxy or certificate. Why a copy: with the
  path alone, a later change of the file would change whom the daemon trusts. Why no part of the credential claim:
  another proxy may still work, and a claim would refuse the call.
- Rejected: to hand on `NODE_TLS_REJECT_UNAUTHORIZED`, which turns the check of certificates off, so that a key goes to
  whoever answers, and `NODE_OPTIONS`, which loads code. And to compare the values themselves: the daemon tells none,
  and hashes of both sides would need one form of them in two languages.
- Known limits: a computer that leaves the network with the proxy keeps the setting until the daemon stops. Children
  receive the daemon's start settings rather than the joining session's. Which calls use a proxy depends on the
  client and its bypass list. With only `ALL_PROXY` or `all_proxy`, Pi's own Bedrock and Codex calls use it, but
  its other model calls do not; set `HTTPS_PROXY` for them. A proxy that opens the traffic by a certificate of its
  own can read the calls that use it. Two different proxies are not told apart, and the notice does not ask whether
  the session folds at all. Pi's settings are looked for from the home that Pi was
  started with, in the directory that `--agent-dir` or `PI_CODING_AGENT_DIR` names, and one that is no absolute path is
  not followed. They are read once, as Pi loads the plugin: what an extension that Pi loads ahead of it has written into
  the variable counts, and a slow file system holds Pi up for that read. A certificate that rustls does not take as a
  trust anchor is left out of the copy without a word, because the AWS helper's client would end its process on it.
  `eidnara daemon restart` takes these settings from its terminal, without the proxy of Pi's settings, so it can drop
  a proxy setting that the daemon had. It says so but does not refuse the restart: a user whose proxy stands in Pi's
  settings alone could then never restart. A call without the proxy can fail where the network needs it. The AWS
  helper takes a proxy for HTTPS alone and none with a scheme other than `http` and `https`. The memory reviewer's own
  sender, which runs only under a deployment owner's activation record, dials directly. The keys themselves are still
  read from `process.env`. A subagent of Pi is started with a copy of its parent's `process.env`, so a daemon that it
  starts takes these settings from its parent, which hands on those of its own start in a variable of the subagent's
  environment. The runner sets that variable for each subagent. Where it is missing, somebody started the entry by hand
  and there is no parent, so it goes by its own start: with nothing handed on, the daemon would send every project's
  Bedrock calls past the user's gateway. A variable that cannot be read brings none of the settings, and the plugin's
  log says so.
- Evidence: `the_helper_goes_through_the_users_proxy_under_the_users_certificates` in
  `crates/daemon/tests/aws_credential_helper.rs`, `a_child_with_an_api_key_gets_the_users_network_settings` and
  `profile_rows_reach_each_child_alone_and_rotate_through_one_owner` in
  `crates/host-runtime/tests/model_execution_subprocess.rs`, and the tests of
  `crates/daemon/src/bin/eidnara_host/network.rs`, `crates/host-runtime/src/model_execution/network.rs`,
  `packages/opencode-plugin/src/shared/host-lifecycle/network-settings.ts`, its neighbour `native-launcher.ts` and
  `packages/opencode-plugin/src/shared/network-report.ts`.

### D51. A session with other keys than the daemon's keeps its passes and memory, and leaves no text to a call under another key

- State: in force with the pull request that adds this entry, by the owner's decision of 2026-12-24.
- Choice: a start that joins a running daemon is admitted whatever API keys or AWS source its session has, and the
  daemon keeps its own. The start brings the harness of its session only where the session shows each API key and the
  AWS profile that the daemon was started with. Static AWS keys are renewed, so neither a join nor a restart compares
  them, and a restart starts the daemon with those of its caller. The host compares the claims that each route carries.
  Where a provider that the configuration asks has another credential on the route, the daemon binds the route as if the
  user had turned capture, source capture and the reviewer off for that session alone. It can still list the
  contradiction candidates of the project, which sends nothing to a model. While the summarizer chain names no model,
  each provider counts: what is captured waits for the model that the user names later. Where the host has no credential
  for it, the first one that an accepted session of the harness shows stands in its place until the daemon ends: a
  session that shows the same keeps all three, and one with another loses them. No daemon can tell a credential from the
  one before its start, so of what waited then such a session gets its own messages alone, whose whole conversation the
  harness sends under the credential that is there. A daemon with a key gives out what waits as before. A fold is
  refused at its model call for the provider whose credential differs, as before, and a fold by another provider goes
  on. The calls of a review that a session's configuration switches on, and of the scheduled classifier, run under the
  claims of a session that is not marked as having other keys; one that shows no key counts as before. A review job that
  the owner recorded uses the credentials that the daemon was started with.
- Reason: a second terminal with another profile or one key more is an ordinary thing, and it had nothing of Eidnara.
  But the queue of messages to learn from is kept by project and harness, and the harness that takes one from it sends
  it under its own key. So such a session may neither leave text there nor take any. The same consents stand in front of
  the named files, the failed commands and the sources that a review reads, so one place answers for all of them. Where
  the daemon has no key, as one that the user started without it, their harness still has one and makes the calls
  of capture with it. To take capture away there cost them every memory.
- Rejected: an identity on each queued message, which would let such a session be learned from. It needs a store column
  and a key that outlives the daemon. The store has no migration: one column more makes each store that is there refuse
  to open.
- Not taken, two stricter forms. To count each API key that differs from the start, whether a model asks for it or not:
  a user who sets a key for each project folder would then learn nothing in all projects but one, for a key that Eidnara
  never uses. And to keep with each message which keys differed: a new stored form for a rare change of the
  configuration, and it is about two accounts of one user.
- Known limits: a session that shows no key of its own, one that is signed in through its harness for instance, is not
  told apart. Neither is one with a key of a provider other than Anthropic, Gemini, OpenAI and Bedrock, since no claim
  is made for it: two sessions with two such keys share what waits. The first credential counts for the harness in all
  projects, since the host does not know which directories are one project: a user with a key for each project, and a
  daemon without one, has memories in the project that came first. Under a daemon without a key, a message that waited
  at its start is learned from only when its own session is opened again, and expires with its seven days else. Messages
  that wait in the queue when the user changes their key go out under the new one. The keys are compared when a session
  opens, for the models named then. So what was kept until the configuration names a model of another provider, or turns
  the review on, can go to it under the key of any session of the project. A memory that such a session creates by its
  tool is the project's, and a review may read it, unless the session names a person and the call leaves `forProject`
  out, when it is that person's. The rule goes by the keys that a session has while it is open: resumed with the
  daemon's keys, it offers its earlier messages again and they are learned from, as the harness then sends the
  conversation under those keys itself.
- Evidence: `a_session_with_other_keys_gives_no_text_to_a_model_and_takes_none` in
  `crates/daemon/src/memory_auto_delivery_tests.rs`, and there
  `a_session_with_other_keys_leaves_nothing_for_a_model_that_is_named_later` and
  `what_waited_at_the_start_of_a_daemon_without_a_key_goes_to_its_own_session`,
  `a_host_without_a_credential_tells_two_claims_of_one_harness_apart` and `a_refused_route_sets_no_first_claim` in
  `crates/host-runtime/tests/model_execution_protocol.rs`, `a_session_with_other_keys_publishes_no_source` in
  `crates/daemon/src/source_capture_tests.rs`, `credential_snapshot_must_match_before_backend_spawn` in
  `crates/host-runtime/tests/model_execution_protocol.rs` for the model call itself,
  `other_keys_count_for_each_provider_that_a_configuration_asks` in `crates/daemon/src/config.rs`, and the joins with
  other keys in `crates/daemon/tests/lifecycle_cli.rs`.

### D52. The daemon serves sixteen connections, and its ceiling counts what could become resident

- State: in force with the pull request that adds this entry.
- Choice: `MAX_RING_COMMITTED_BYTES` is 3,136 MiB in place of 1 GiB, so the daemon admits 16 connections in place of 5,
  and has one more for its own runs. The blocks of a connection stay as they are, and so does what the wire promises.
- Reason: each harness process holds one connection until it ends, so the sixth terminal ran without Eidnara. The old
  number was no choice about users. It divided 1 GiB by the 191,668,296 bytes that one connection could fill, and 70 of
  every 100 of those bytes are two blocks of 64 MiB that an ordinary session does not touch.
- What stands behind it: a page of the shared memory is real once it is touched. In the count of 2026-12-24, with the
  built daemon and plugin, one connection mapped 192 MB and held 0.4 MB after a hundred passes, and sixteen held 1.8 MB
  after twenty passes each.
- Cost: sixteen processes and the daemon's own connection could fill 3,258,361,032 bytes, if each had sent and received
  a body of 64 MiB and filled every smaller class beside it. Pages are not given back while a connection lasts, so a
  large pass stays with it.
- Not raised with it: the budgets that all connections share for requests on their way in, for parsing them, and for
  answers on their way out. Several large answers at a time wait for each other, as before. How long a request or an
  answer waits for its bytes does grow with the connections, since each other one can hold them for two seconds before
  it is closed: 62 seconds in place of 30, two for each of sixteen others, the daemon's own among them, and the 30 that a
  frame's own peer has. Behind fifteen stalled terminals a healthy one could reach the 30 seconds and lose its
  connection. One shared budget does grow with the number of connections, the one in which errors and other short final
  answers are encoded: from 8,136,320 to 27,663,488 bytes. It is a limit, and no memory is taken for it at the start.
- Not raised at all: the daemon takes sixteen passes at a time, four that run and twelve that wait, and refuses the next
  one at once. It writes the use records of four passes at a time, and the named files of four. A fifth writer drops its
  record, and no request waits for either.
- One terminal more: the daemon waits a second for a place that another connection gives back, since a start check dials
  and closes right ahead of the connection that stays. Then it tells the terminal in one setup message that each is
  taken, and the notice there says that Eidnara already serves sixteen terminals, in place of a failed authentication. A
  daemon command takes a connection for its time too, so beside sixteen open terminals `eidnara daemon stop` answers
  `connections_full` until one of them is closed.
- The daemon's own runs: a summary, the judging of block order, the reviewer and the classifier reach a model through a
  connection of the daemon to itself. Each had one for its time, out of the sixteen, so with sixteen terminals open no
  session was folded. A rule to keep fifteen open is one that nobody reads in time. They share one connection now, each
  with routes of its own on it, and the host keeps a place for it beside the sixteen, with its memory: a terminal that
  has ended can hold the memory of its connection a while longer, and another one must not get that of the daemon in its
  stead. The host knows its own client by the nonce of its hello, which only its own process can have put down, so the
  wire has no word for it. It costs 191,668,296 bytes on the ceiling while a run goes on. A fault of that connection
  ends each run that is on it, where it ended one. A run whose first send had no answer sends the same bytes once more,
  over a fresh connection before. While another run is on the connection it gets the same one now, and can meet the same
  stall. It then ends with the outcome unknown, as a first send that is not repeated does. A run that gets no connection
  within two seconds, since another one dials it or closes it, fails as one that has sent nothing.
- Open files: a connection holds fourteen descriptors in the daemon and twenty while it is set up, so sixteen take up to
  320. At its start the daemon raises its own soft limit to the 864 that it needs with everything else, as far as the
  hard limit lets it. Where that is too low it still admits sixteen, and its log and `eidnara doctor` give both numbers.
- Evidence: `sixteen_connections_serve_side_by_side_and_one_more_is_refused` in
  `crates/host-runtime/tests/shm_failure_modes.rs`,
  `production_profile_affords_sixteen_connections_under_the_byte_ceiling` in
  `crates/host-runtime/src/ring_transport.rs`,
  `a_client_behind_a_row_of_still_ones_waits_past_the_frame_deadline_and_is_served` in
  `crates/host-runtime/tests/dispatch.rs`, `a_connection_takes_no_more_files_than_the_daemon_counts_for_it` in
  `crates/daemon/tests/portable_gateway_ended.rs`, and
  `a_start_raises_a_low_limit_on_open_files_and_says_where_it_may_not` in `crates/daemon/tests/lifecycle_cli.rs`. For
  one terminal more, `stop_says_that_each_connection_of_the_daemon_is_taken` and
  `start_and_restart_say_that_each_connection_of_the_daemon_is_taken` in
  `crates/daemon/tests/lifecycle_status_query.rs`. For the daemon's own runs,
  `the_daemons_runs_share_one_connection_beside_those_of_sixteen_clients` there, the three tests in
  `crates/daemon/src/history_summarizer_producer/host_tests.rs`, and
  `no_other_client_takes_the_room_of_the_hosts_own_process` in `crates/host-runtime/src/ring_transport.rs`.

### D60. The daemon loads the embedding model at the first need of the search index, not at each start

- State: measured 2026-12-24 on one x86-64 machine, with a warm page cache and three starts of each side. Behind its
  first served pass the daemon of a standard installation holds 61.4 MB of private memory, and 761.1 MB with the model
  loaded at the start. The first pass is served after 1,247 ms and 1,241 ms. An installation without the model's files
  holds 60.7 MB and serves its first pass after 446 ms.
- Choice: a configured lane starts `idle`, which is healthy. The search index's owner asks for it behind both
  admission records, and a client asks by opening the module's route. A search never asks. A healthy model is not
  unloaded when nothing needs it any more; a fault that disables the lane lets go of it until the next start.
- Reason: a standard installation holds no admission records, so nobody there searches by meaning. The daemon still
  loaded a model of about 600 MB behind each start and held it for its life.
- Not changed at the time: a start still hashed every file of its generation, the model's too, in both processes.
  D109 supersedes that part for a Linux start with a matching check. A projection that is disabled while its records
  stay installed still loads the model.
- Cost: an index's owner waits for the load from the first slice on instead of from the start. `idle` can be shown for
  one health interval, 30 seconds, after a load has begun. The tarball smoke installs the records of the test-only
  generator, since a stock installation no longer proves that the shipped ONNX Runtime works on the machine.
- Evidence: two readings of the source, and the tests `a_slice_asks_for_the_model_only_behind_both_admission_records`,
  `a_configured_lane_is_idle_and_healthy_until_a_bind_asks_for_it`, and
  `a_prose_request_is_not_embedded_where_no_family_is_selected`.

### D61. Each plain paragraph of a user's message is judged by itself

- State: in force from 2026-12-25. It takes back the rule of #1526, on `main` since 2026-12-22, by which a sentence was
  the user's own statement only where the whole message was one block of text.
- Choice: a quotation is the user's statement, and can replace or contest a stored one, where the message has an id of
  its own, the extractor names the user as the speaker, and the words stand in a paragraph of plain prose, as section 7.9
  of `docs/host-wire-protocol.md` defines one. The session review asks for the paragraph and the speaker, and not for the
  id. Another block in the message takes nothing from a paragraph that an empty line sets apart. A list item, a quoted
  line, a heading and what a fence, a tag block or a line that is one tag element holds change and contest nothing,
  whoever is read as their speaker, at the parse, at the publication and in the session review. Words with no copy in
  text that the user wrote, such as a sentence of a file that Pi joined, are stored as `Relayed text:` whatever speaker
  the extractor named: their place does not say whose they are. One exception stays as it was: with the
  statement readings on, a message of one block, such as a list alone, has the standing that a reading gives its words.
  A quoted line has none there either.
- Reason: people write a task, leave a line empty and state a rule. Under #1526 no rule of such a message reached a later
  session, and no log line showed it. In a set of real users' messages that the campaign develops on, 37 messages hold
  54 statements that the set's labels call lasting rules; a second reader calls 15 of them so. 10 of the 37 hold more than
  one block, and with them 21 of the statements. 34 of the 54 stand in a plain paragraph, and 10 of these 34 in a message
  of several blocks. An outside run counted how many of a project's rules the
  agent followed: 71 percent with the build of 2026-12-11 and 45 percent with one that held the rule of #1526. By
  the stores and requests of both runs, this rule explains 643 of the net loss of 743 followed rules with Opus 5.5, and
  all 703 with GPT-6.2 Sol.
- Cost: prose that a user pastes without a fence, and that the extractor takes for the user's own words, is stored and
  delivered as the user's statement, and it can replace a rule the user typed. In the recorded replies to one pasted
  issue seven models did so in 10 of 10 runs each. A cure for it has to leave the user's own paragraphs alone.
- Known limits: rows stored while #1526 held stay on search and are not approved anew; the same rule stated in a new
  message is delivered. The adapters send a message over 16 KiB in fragments, and a fragment gives no standing. The
  session review reads such a message whole and can take a rule from a plain paragraph of the 6 KiB that it shows the
  model. What stands above a paragraph can take its standing all the same: a line of the user's that ends in a colon, a
  backtick of the user's that nothing closes, a fence or a tag line that nothing closes, and a line that cannot be read.
  Behind the last two the user's own words are stored as relayed text as well. A further paragraph of a list item, indented under it by less
  than four columns, counts as plain. It is the user's own text, and it counted before #1526 as well. A fence line closes
  a fence unless it stands four columns or more further in than the opening line. Markdown counts from the text of the
  list item instead, so a line between the two is read otherwise here. None of the 37 messages holds a fence.
- Evidence: the tests `a_correction_in_a_paragraph_of_its_own_replaces_the_rule_whatever_stands_beside_it`,
  `a_rule_typed_behind_a_task_and_an_empty_line_is_delivered_and_corrects_an_older_one`,
  `a_sentence_in_a_paragraph_of_its_own_replaces_the_statement_through_the_session_review`,
  `words_that_stand_only_in_text_the_user_did_not_type_are_served_as_relayed_text`, and
  `a_stored_plan_keeps_the_links_of_plain_paragraphs_alone`. The cost is two ignored tests of
  `crates/daemon/src/memory_auto_delivery_tests.rs` that say what should hold.

### D62. Eidnara asks no model for a temperature

- State: in force from 2026-12-24. It replaces the retry of a refused temperature.
- Choice: the summarizer, the memory classifier, the judging and the memory reviewer send the output-token bound and no
  sampling value. The `session.send` generation object has no `temperature`, and a request that names one is refused as
  any unknown field is. `history_summarizer.temperature` stays an accepted key without effect, since the block refuses
  unknown keys whole, and a configuration that holds this one would lose its summarizer.
  `context_researcher.temperature` is the user's choice for an OpenCode agent and still reaches it. In OpenCode a call
  can carry one all the same: for some models, such as Gemini and Kimi, OpenCode sets its own where nobody names any. It
  does so in the user's session as well, so the daemon's calls get the same one and it is left.
- Reason: ten current models on Bedrock were asked with a temperature of 0.1 on 24 December 2026, five Claude and five
  GPT and Grok models. All ten refused the request, in three wordings, and all ten answered it without the value. A
  user of such a model had each first call refused, or no folds at all where the wording was not known.
- Cost: a model outside those ten that takes a temperature was asked at 0.1, or at 0 by the reviewer, and now decodes
  at its provider's default. Nobody has measured folds or sorting on such a model either way. A memory classifier run
  that began before the upgrade and is asked again after it ends with a conflict, because the request digest is of
  version 4: one scheduled run of a project at the most.
- Evidence: the runs behind the figures of D2, D3 and D5 used Opus 5.5, one of the ten, so the
  answers they count were given without a temperature. Anthropic's and OpenAI's own endpoints were not asked.

### D67. The daemon's Pi reaches Bedrock by the address and the HTTP version that the user's harness was started with

- State: in force with the pull request that adds this entry.
- Choice: the plugin settles one address by the order of the AWS SDK in Pi: `AWS_ENDPOINT_URL_BEDROCK_RUNTIME`, then
  `AWS_ENDPOINT_URL`, and none where `AWS_IGNORE_CONFIGURED_ENDPOINT_URLS` is `true`. It reads them from the environment
  its process was started with, `/proc/self/environ`, and `AWS_BEDROCK_FORCE_HTTP1` beside them. Both go to the daemon
  with the credentials, on standard input, and from it to a Pi child that calls Bedrock. The status and the doctors show
  scheme, host and port of the address. For a Pi session whose environment names another host the daemon makes no
  Bedrock call (D89). For one that names none it goes on, to its own address: the user gave it that one, so no text goes
  where the user has named nothing, and a Pi that is started without the shell's variables keeps its summaries. Each is
  told once: the former by the notice about its route (D89), which says what the session goes without, and the latter in
  the notice of D48, with both hosts.
- Reason: a Pi child starts with an empty environment, so for a user with a gateway the harness called the gateway and
  the daemon sent their history to the public address. Pi speaks HTTP/2 to Bedrock unless `AWS_BEDROCK_FORCE_HTTP1` is
  `1`, so without that one a gateway of HTTP/1.1 alone would still fail for the daemon.
- Why the environment of the start and not `process.env`: the daemon serves every project, and what a project or
  another plugin sets later must not decide where every project's text goes. Why an address that Pi cannot use is handed
  on: the call then fails as their own does, while leaving it out would send their text to the public address unasked. Why
  no more than the host is shown: a user part, a path and a query can each hold a key. Why `eidnara daemon restart`
  changes nothing where the daemon has an address that its terminal does not name: it takes that terminal's
  environment, and would send their text to the public address with a success for an answer. An address that
  the status cannot show can be another than the terminal's, so it stays too. A daemon without an address has none to
  lose and is restarted.
- Not for OpenCode: its Bedrock client asks none of these variables. That was read in the program of OpenCode
  1.19.0, not in a run.
- Known limits: `endpoint_url` and `services` in the AWS config file, which the SDK in Pi asks last, are not read.
  With keys in the environment such a user has to set a variable; with `AWS_PROFILE` the admission of the profile
  refuses both options and the daemon does not start. A `baseUrl` for Bedrock in Pi's `models.json` that no variable
  names is an address that the daemon does not use (D89). The status does not tell the HTTP version or the path, so the
  claim, the notice, a doctor and a restart do not see that these differ. The notice does not ask whether a Bedrock
  model folds the session.
- Evidence: Pi 1.10.0's `dist/bundle/chunks/bedrock-converse-stream.js`, whose digest the closure manifest pins;
  `the_users_bedrock_settings_reach_a_pi_child_that_calls_bedrock_alone` in
  `crates/host-runtime/tests/model_execution_subprocess.rs`,
  `a_start_takes_the_users_bedrock_address_and_a_join_keeps_it` in `crates/daemon/tests/lifecycle_cli.rs`, and the
  tests of `packages/opencode-plugin/src/shared/bedrock.ts` and its neighbour `network-report.ts`.

### D70. Pi reads what the last session left when a session opens, and no request waits for it

- State: in force from 2026-12-25; ticket #1680 (pull request #1783, 2026-12-26) replaced its count of nine dispatches
  by nine recorded failures.
- Choice: a quarter of a second behind the opening of a session, and once more at two and a half seconds, Pi claims the
  capture queue of the project, where a summarizer model is configured. The second claim is for a batch that the last
  session handed back, which the daemon holds for a second or two. Nothing waits for the answer. The calls that claim a
  batch and bring its answer have a lane of their own in the module transport of both harnesses, so no other call of the
  session queues behind one. The offer of messages has a third lane, since the daemon asks the user's configuration file
  ahead of it and waits up to two seconds: neither the next prompt nor a claim queues behind that. A lease whose
  claiming route is gone goes to the next claim of its queue that gets work and does not run out its 180 seconds first.
  A claim that gets none leaves it, so a harness that comes back can still answer.
- Reason: the model call of a capture runs in Pi, so the end of Pi cancels it, and the next session asked again only
  beside its first request. In 14 projects with 17 labelled statements in the last message ahead of the end, the first
  request of the next session held none of the 17 on three builds. The product keeps 8 of the 17 once they are read
  (6 on the build of 2026-12-24), so 8 is what an earlier reading can bring, and not 17.
- Not taken: a wait at the first request. With Haiku one extraction takes 14.5 seconds in the median and 22.9 at the
  90th percentile, over 4,186 jobs of a replay, from the arrival of the call to the settled row. Opus 5.5 answered in
  about 4.3 seconds, the median of 25 bench results. A wait that a user would bear ends ahead of the answer. Also not
  taken: a block that is made anew once where Pi folds. It changes text ahead of signed thinking, which a provider can
  refuse.
- Known limits: it helps a user who types longer than one extraction takes. A message that is sent sooner, and `pi -p`,
  go out without the statement. Where a Pi lost its route with a batch out and is still there, the claim of another Pi
  has the same text read a second time. A batch that was handed back three times or more waits longer than the second
  claim does. A session that ends while the model call of its opening runs has spent that call. An extraction counts as
  one of the nine dispatches of each message in its batch, and behind the ninth a failure of the model or of its output
  drops the text, which the end of a session alone never does. Ticket #1680 replaced this count: a source is abandoned
  at its ninth recorded failure of the model or of its output, and a dispatch that ends another way counts toward none
  of the nine. One that got no answer moves its messages to the next model, and behind the third they rest six hours, as
  behind a recorded failure, since the same request can get no answer ever. Where no other message was answered since,
  an outage can be the reason: such a rest begins at half an hour, and another's answer ends it. A batch that was given
  out rests first, for a second and twice as long each time, up to 128. Where `memory.statement_reading` is on, a
  reading counts as one of the two that a message gets, and behind the second it is extracted without one; the daemon
  forgets this count when it ends. The daemon takes no count back on `cancelled`, since a claim and a cancel in turn
  would then never rest. A Pi that ends without a word costs the same, and sooner than behind the 180 seconds. A claim
  also publishes what an earlier answer left unpublished, and a request that does not wait for it goes out without that,
  so such a statement can come one turn later. OpenCode asks as a session opens too since ticket #2134, once for each:
  as it creates the session, as a terminal names one that is opened again, or at the first prompt of an `opencode run`
  of its own that goes on with one. OpenCode asks once, so a batch that still rests then, a second behind its first
  return and twice as long behind each further one, waits for the next opening or the end of a turn.
- Evidence: the tests `a_lease_whose_route_is_gone_is_free_for_the_next_claim_of_its_queue`,
  `a_claim_that_gets_no_work_leaves_the_lease_of_a_harness_that_is_gone`,
  `an_answer_that_meets_a_claim_is_stored_once_that_claim_got_nothing`,
  `a_lease_stays_where_another_route_ends_and_while_its_answer_is_stored` and
  `an_answer_is_taken_behind_the_close_of_the_route_that_claimed_its_batch` in `crates/daemon/src/lib.rs`, and "behind
  a session's opening tries the queue at both opening deadlines under a summarizer model" and "sends the first prompt's
  pass while the daemon holds the opening's claim" in `packages/pi-plugin/src/index-session-release.test.ts`,
  and those under `an_opening_schedules_a_drain_that_no_request_awaits` in
  `packages/opencode-plugin/src/hooks/context/hook.test.ts`.

### D72. `/eidnara-recomp` is off until the request that has to hold the session decides about it

- State: in force with the pull request that adds this entry, until the change that the title names.
- Choice: the command stays in the list of both harnesses. It answers that it is off, whatever the session, and asks
  the daemon nothing. The daemon keeps `session.recomp` as it is.
- Reason: the command removes every summary of the session, which then goes out as messages. Before D78 the plugin sent
  the newest 400 blocks of a longer session at most, so what stood ahead of those was then in no summary and in no
  request. Since D78 no message is lost by it, but a session that goes out whole can be longer than the model's context:
  the provider then refuses each request until the summarizer has caught up, one run for some 400 blocks.
- Rejected: to ask first whether one request can hold the session. The plugin takes that size by another measure than
  the request's own, and a pass that is under way keeps the old summaries in use. Each can be mended, for a command
  that then works in sessions so short that they need no summary.
- Cost: the summaries of a session cannot be written anew. A new session starts without them.
- Evidence: the tests "says that /eidnara-recomp is off, whatever the session and the arguments, and asks the daemon
  nothing" in `packages/opencode-plugin/src/hooks/context/command-handler.test.ts` and "keeps the summaries of a Pi
  session behind /eidnara-recomp, which is off" in `packages/e2e-tests/tests/pi-rust-folding.test.ts`.

### D77. The store masks a passphrase, a passcode and a database's `pwd`

- State: in force with the pull request that adds this entry. Since version 15 of the scanner (#1704) a generated value
  behind the colon of these names is also read ahead of more text, as the known limits say.
- Choice: six rules more in the scanner's overlay, and no change to one that stands there. They read `passphrase`,
  `passcode` and `passwd` behind `=`, behind a colon at the end of a line, as an option, in quotes and as digits, and
  `pwd` as the last word of a longer name (`DB_PWD`) and as a property of a connection string (`;Pwd=`).
- Reason: the scanner knew no such name, so `GPG_PASSPHRASE=…` in a message was stored as typed and could come back in
  a later session. A word more in the key gate would have changed the old rules and their preselection. The rules are
  new instead, so `scan_earlier` leaves them out and still makes the scan of version 11 (D44). The version of the
  scanner rises with them: it stands beside each stored text and in the approval of a memory reviewer, and one version
  would else name two sets of rules. `PWD` alone is the working directory of a shell and stays. So does a value that
  begins as a path does.
- Rule for each place that gives stored text out: a stored field is masked whole, by itself, ahead of every cut, count,
  comparison and join. A cut can take away the quote or the name that tells a secret, a count or a comparison tells what
  a mark hides, and a mark that is set first can hide a larger secret around it. The limits of bytes that a read has are
  the exception: they end it ahead of the mask and go by the stored length, so a longer secret can keep an older row out
  of a read. Two texts that differ in a secret look alike when they are masked. So a text with a mark in it is neither a
  place nor a key: which claim is live and which item is open is asked of the stored texts, and a correction whose span
  holds a mark goes to the line behind its row. Where fields are put out as one text, a secret can reach over the joint:
  `served_parts` judges the whole as it is stored and sets the marks behind that, and a finished block is scanned once
  more. A field whose own scan fails is shown as one placeholder and is not searched, and it takes no other field with
  it, but for a summary that `eidnara_search` looks through: the name of a secret can stand at the end of such a field,
  so the whole summary is no hit. Where the scan of the whole fails, all the parts in that join are left out of the
  search and of the hint. The body
  of a hint holds a memory's text and its short form one behind the other, and both can be the same text. The scan of
  the finished hint can then take the end of the one and the start of the other for a secret and set a mark there.
- Known limits: what is stored already stays so in the store. The running build masks it wherever it gives it out,
  by one module (`crates/daemon/src/served_text.rs`): in a page of `kernel.read`, in what `eidnara_search` finds, in
  the notes that `eidnara_note` reads, in the answer that it or `session.wrapup` gives again to a command that is
  sent twice, in the page of history segments of `session.status`, in the note that an evaluator claims,
  in the hint of the automatic search, in each block and to-do list that a session holds, and in the
  prompts that quote stored text: the summarizer's, that of the capture, that of the call that sorts statements, and
  that of the memory classifier. So behind such an upgrade a block with an old secret in it changes once, and the
  provider reads the request anew from there. These still give what is stored: a message that an older build queued,
  which goes to the extractor; the compiled check and the manifest of a note that an evaluator claims, since their
  hash holds for these bytes; the error text of a failed summary, which is no text of the user; and a hint that an
  older build cut between the name of a secret and the secret. A block of a session whose scan fails is given out as one
  placeholder for the whole of it, and a to-do list with a placeholder in the place of each of its strings whose scan
  fails, each as the store keeps it. What a harness has written into its own files stays there, such as a block in a
  session file of Pi. A page
  of `kernel.read` for a query tests the masked text and ranks by it, so within its limits of stored bytes its rows,
  their order, its length and its end say nothing about a masked secret. It scans each decision ahead of the test,
  whatever the query, and remembers what it found, so a guess that is right takes the walk no longer than one that is
  wrong. The first page behind a start pays for these scans. In a rationale that is a JSON object each string is scanned
  by itself, and the value of a member once more behind its name, since `{"passcode": 4321}` tells its secret by the
  name alone; a mask there is a string. An element of an array has no name ahead of it, there or in the scan of a
  commit, so `{"passcode": [4321]}` stays.
  `eidnara_search` looks through the masked text of each row, so its hits, their order and its end say nothing about a
  masked secret, and a word of a placeholder is found. The search for the automatic hint, and the list of memories that
  the capture offers to its model, match, rank and cut by the masked text of each candidate too, so among the rows that
  their reads bring a hidden word neither wins a place nor takes one. The words of a placeholder count for nothing in
  that search, in the one by words over a session's summaries, and where the capture judges whether two statements speak
  of one thing: each hides a password, and that relates them in nothing. The first search of a session behind a start
  scans all its rows.
  A message or an artifact that the build with version 13 stored with such a value in it is not recognized when it is
  offered again, since `scan_earlier` makes the scan of version 11. The message can be read once more (D45), and a
  retry of the artifact can be refused. One whose text both versions store alike is still found. A passphrase of several plain words with no quotes behind a colon stays,
  as a password does there: `passphrase: ask Bob for it` has the same form. One in quotes stays behind an option
  (`--passphrase 'gentle winter morning'`) and behind the colon of a name that ends in `pwd`
  (`db_pwd: 'gentle winter morning'`), since letters alone are taken for a stand-in there. Of a value with no quotes
  and a blank in it behind `;Pwd=`, the first word alone is masked, and of one in several pieces, quoted or not, a part
  can stay. Digits in a list stay, as in `passcode: [314159, 271828]`. So does a value behind `pwd` alone. In a
  sentence a value with no quotes around it stays too, and behind `_pwd` also one in quotes, but for two kinds: 4
  digits or more, which stay behind `_pwd` alone, and since version 15 a word that holds a run of 12 or more letters,
  digits, `_`, `+`, `/` and `=` with both cases and a digit in it. Such a word stays where a gate of the overlay
  spares it: with no quotes around it a comma, a semicolon or a closing bracket behind it or a symbol such as `*` or
  `@` ahead of it, and in any form a URL, a reference, a word such as `example` in it, or a path that begins
  with `./`, `../` or `~/`, or with `/` where it ends in a short lower-case extension. Behind `_pwd` a quote of the
  other kind in the quotes spares it too. Of such a
  word the part behind the first quote after that run stays, and with two double quotes ahead of the run the word
  stays whole. So does the value of such a key in a JSON object that is stored as an object, whose keys `context-core`
  judges by its own words. A literal in code that a user pastes is masked, such as `passphrase: 'top secret'` in a
  sample.
- Rejected: a rule for a value that stands alone on the line below its name, as in `Your new password:` with the
  password below. It masked 21 of 24 planted ones and nothing in 5,011 recorded outputs. But each of its three forms
  also took an ordinary name: `color100blue` below `Design token:`, `builduser42` below `Users without a new
  password:`, and `inputPassword1` below `Password:` in a list of form fields. The two lines alone do not tell such a
  name from a password, so that value stays as it was typed. A rule would have to read the text around them.
- Rejected: rules for a value in quotes behind `..._pass`, or behind `pass` below a user's name, and for the cookie of a
  session. The same 5,011 outputs lost nothing by them, and two readers found ordinary code that did: in
  `"&db_pass=" + given + "&"` what stands between two strings reads as a value in quotes, and a closing tag behind a
  cookie as a part of it. A pattern does not tell the inside of a string from its outside, which a reader of the language
  would. Such lines stand in `crates/context-core/src/redaction/ordinary_code.txt`, against which a new rule is held
  first. So the value of a line such as `pass: ...` and the cookie of a session are stored as they were typed.
- Evidence: `a_passphrase_a_passcode_and_a_pwd_are_redacted` in
  `crates/context-core/src/redaction/credential_form_tests.rs`. In 2.2 GB of source code, 1,692 lines hold one of the
  names; the new patterns take 10 values in quotes there, all samples or test data, and the numbers of tokenizer
  tables.

### D78. A message that the model had before stays in the request, or under a summary

- State: in force from 2026-12-25. It takes back the cold import of a long session from its newest messages.
- Choice: the bound is "a message that the model had before is in the request behind it, or under a summary." The
  message that the user typed last is in the request as well where a summary covers it, unless it is a command or a
  template sent at a terminal, or in Pi the prompt of a run without a terminal, is longer than the part that the
  summarizer keeps, or holds a tool's result, or is followed by a message of the user's that holds a file or a picture
  and no text, or stands ahead of the window and its text, as it is now, is not stored whole with its tags. So the
  window of a session starts at its first message, or at the last summary's end, and never at a message that a plugin
  picks. It ends at the daemon's cap of 800 blocks, and what stands behind it goes out as the harness made it. Each
  fold moves the next window on, until one reaches the newest message. The message that a summary ends on does not count
  towards the cap, and one that reaches the cap alone is summarized alone. Where that one is longer than what a run of
  the summarizer is given, it stays in the request until the provider's count has reached 95 percent of the model's hard
  limit, the measure of the note below. The window of a subagent's session goes to its
  newest message at once, since the daemon folds no such session. A request whose window ends early says so
  (`suffix_follows`, section 7.10.3 of `docs/host-wire-protocol.md`), and the daemon then takes neither the window's
  last message for the newest one nor an absent message for gone. Where a pass would have to know whether a message is
  gone, the daemon changes nothing and asks for the array to its end. A summary tells of the messages as they were when
  it was made. Where one of them is edited under its id before the summary is in use, the summary goes and
  the messages stay, so the model reads the new text. It is the same with what an earlier pass had made of the part of a
  message that is edited, be it dropped, shortened or cleaned: that goes, and a later pass decides about the new text. A
  tool's output that was dropped with its call stays out with it, whatever it is edited to. Under a summary that is in
  use an edit is not seen. The message that the summary ends on is an exception where it is the one typed last. It is in
  use from the first answer of the daemon that holds it, also where that answer was
  lost on its way and no request had it. The newest answer of a turn is compared once with what an earlier pass had
  taken as settled, and an edit behind that is not seen either. The plugin measures a window on from the size of the
  last one, and anew where a message of that one was edited. A run of the summarizer that fails takes nothing out of the
  request of OpenCode or Pi either: the window stands still and the next run starts at the same message.
  There is one exception, which is older than this decision and stays. Where eight runs that begin at the same message
  have failed, with one chain of models and one budget configured, a later run calls no model and publishes a note:
  "Messages 5-9 were not summarized". It waits until the provider's count has reached 95 percent of the model's hard
  limit, the same measure that the scheduler has. The plugin's own count of D79 reaches the daemon only where it is
  above the limit, so one between 95 and 100 percent brings no note. Where no count is known, neither with this request
  nor stored from an earlier one, the note comes with the run behind the eighth failure. Until the note, the messages
  stay in the request, and one more run about every quarter of an hour tries them again. The note calls no model, so the
  pause behind the last failure does not hold it up. The runs share their first message and not their end. From the
  fourth failure on each one halves the budget of tokens that the next part is built under, and the note is built under
  the smallest. So it stands for the first of the messages that were tried, which can be all of them where the first is
  a long one, and the rest goes to the summarizer next. Its end can move so that no tool call is parted from its result.
  A run counts where it brought no usable summary or where its text was too long for the model. One that the provider's
  content filter ended, by a word that is known for one, would be paid and ended again with the same text. It counts for
  one as well, and for the fourth at least, so the budget of the next part is halved at once and the note can come
  behind five such runs. So does one that ended on a provider's error that can be about the content of the request,
  which goes to no further model in that firing, and counts as a known stop does, and a request over the 512 KiB that
  the host takes, which goes to no model. A part that is shorter than the halved budget goes out whole again. An
  outage, a key and the
  name of a model do not count. With Pi and with the pinned OpenCode no other rejection by the provider does either,
  since the daemon cannot tell a rejected text from a fault of the account. A wrapup in OpenCode or Pi writes no such
  note: it asks the model again once the minute behind the last failure is over. Without the note a part that no model
  can summarize would end all folding of the session.
  A model's try whose end has no cause that the daemon knows by name is not counted on the part, and it can have been
  paid in full, as where the answer came and the cleanup behind it failed. So the wait behind a run with such a try
  grows instead, whichever model of the chain it was: a minute behind each of the first three failures in a row, then
  two, four and eight, and fifteen at the most. A run counts once, however many models it asked. A summary ends it,
  another chain of models does, and a request at 95 percent of the hard limit waits the minute alone. What the provider
  or the host has said by name, as an outage, a key or a model that it does not know, keeps the minute. A provider that
  breaks off without a word for half an hour can cost up to a quarter of an hour of waiting behind its end.
- What an edit does to the summaries: a summary stands for its messages by their numbers, and an undo, a deleted
  message or a compaction by the harness moves the messages under them. So a request that shows the messages which a
  summary stands for is asked whether they are still those. Where the last of them is not under its number, or where
  one that no run can have read is among them, that summary and each later one is removed in the same request, and the
  model gets the messages themselves until a run has summarized them again. OpenCode's own summary request is not
  asked, since OpenCode leaves its newest messages out of it: the plugin sends the daemon nothing for it, and OpenCode's
  messages stay as OpenCode cut them. Before, the daemon left such a summary in use for one more request, and a repeat
  of the request, a crash or a run under way could go on from it, so a message that came in was in no request and under
  no summary.
- Reason: with no summary to start from and more than 400 blocks, the plugins sent the newest 400 and published the
  answer over the whole conversation. The daemon numbered the first of them 1, so nothing before it was in a request or
  could ever come under a summary. On main at `0c6d8440d` a session of 500 messages lost the first 101 when Eidnara met
  it for the first time, the first 105 behind an edit of its first prompt and a return in Pi, and as many behind a
  start with compaction off and one with it on; a session that grew past 400 blocks lost its first message, which is
  most often the task. No notice said so. The upload that the old rule bounded is bounded by the cap as well.
- Not taken: to serve the messages before the window untouched and number the session from the window's first message,
  as they would never come under a summary, and Pi's eviction would write a summary that does not hold them in their
  place. To number older messages later, which needs numbers before 1 or a second set of summaries in the store. To let
  the plugins infer in five places that a window ends early, where one member of the request says it once.
- Cost: a session of 2,000 blocks takes at least four runs of the summarizer until the window reaches its end, and the
  provider reads about three times the session's tokens anew on the way, since each fold changes the request's
  beginning. By arithmetic, with blocks of equal size: not measured.
- Known limits: a session that was cut before this change and holds a summary stays cut, since its first summary begins
  behind the gap. A session that no model answers for keeps every message and reaches the end of the model's window,
  where the provider refuses the request, and so does one whose text the provider rejects for another reason than its
  length; before, the front of its window was left out and nothing said so. A run reads no message in parts. Of one that
  is longer than what a run is given it reads the beginning, and the summary stands for the whole message, so the model
  never sees the rest again. A message that fills its window alone comes to that at 95 percent of the limit, and until
  then nothing behind it is summarized either. One that fits, but that no model finished within its time in four runs,
  is asked for no more until then, since each run is paid. A long one that others follow in its window comes to it with
  the first run, as before. While the window ends early there is no
  search hint, no reminder to drop tool output and no `/eidnara-wrapup`. The bound says nothing of what the harness
  itself leaves out, or of the oldest summaries, which the history budget still drops. The history then begins with a
  line that names their messages, "Messages 1-330 have no summary here", since an agent that does not know that
  something is missing does not look for it. The note over a part that no model could summarize goes early, and its
  messages are named in that line from then on. Since #1739 the daemon keeps the summary of OpenCode's own compaction
  where it is the first or second message of the window. That of an older one stands further back and is still left
  out. Where a user edited an early prompt, worked on and went back, the request behind the return could begin a run
  before the summaries of the other branch were removed. They then stayed, and the prompts that stood under their
  numbers were lost. No request begins such a run any more, and the next one removes its summary where an earlier build
  has stored it. A session that has sent that next request already stays as it is until the user goes back ahead of
  that summary, since the daemon cannot tell it from a sound one: its newest summary ends on a message that the harness
  holds. Pi's plugin can, since it has the whole branch: an older summary ends on an entry of another one. It says so
  once for each such loss, behind an applied pass that began at the newest summary's end, and names the prompt where
  the branches part. It does not mend it, since everything behind that prompt would go out as messages at once.
- Evidence: the tests "meets a long OpenCode session for the first time and tells every message of it" and those beside
  it in `packages/e2e-tests/tests/pi-rust-folding.test.ts`,
  `a_window_that_a_suffix_follows_is_not_taken_for_the_whole_array` and
  `a_revert_removes_a_summary_that_was_published_behind_the_undone_segments` in
  `crates/daemon/src/transform/window_admission.rs`, `an_edit_of_an_early_prompt_and_a_return_lose_no_prompt` in
  `crates/daemon/tests/fold_faults.rs`, and
  `a_message_edited_under_a_fold_that_no_request_has_held_stays_in_the_request` in `crates/daemon/src/transform.rs`.
  For what an edit of the array does, the table of `crates/daemon/src/transform/fold_cells.rs`, which holds each state
  of the stored summaries against each kind of request.
  `crates/daemon/src/transform/latest_words.rs` holds the rule on the message typed last.

### D79. A request that would pass the model's limit waits for a running summary

- State: in force from 2026-12-25, for OpenCode and Pi while Eidnara folds.
- Choice: ahead of a request the plugin takes the provider's own count of the latest one that the same model has
  answered to the end, also where later ones were stopped or refused, and adds or takes off the text by which the two
  differ, at 3.5 bytes a token. It counts what would go out: where what Eidnara puts in is too large to be sent, that is
  the harness's own array, and one that fits waits for nothing. Where the count passes the model's limit and no run of
  the summarizer is alive, the plugin gives it to the daemon as the usage and asks once more. By that the daemon does
  what it does at 95 percent: it drops old tool output and begins a run. The run leaves out the newest answer of a turn
  that is under way: the daemon keeps no identity of it, but for one that holds something withheld, and refuses a summary that was made of a message without one.
  While a run is alive the plugin waits for its end, and looks once a second by
  `session.status`, which begins no pass. The pass that waits keeps its answer. Where the run has ended, one pass more
  is sent, and the request goes out with what that one brings. Where that is still over the limit and has moved the
  fold, the next run is asked for and waited for as well, since a run takes 8,000 to 50,000 tokens and a long branch
  can hold more. Where the time runs out first, or the daemon does not say whether the run is alive, the kept answer
  goes out, and no pass begins while the run can be alive. All of it together takes 90 seconds at most, the last five of
  them for that last pass. The plugin says so on the screen and in
  the log ahead of the wait, and once more when it ended without a summary that makes enough room. The end of the turn,
  by Escape or otherwise, ends the wait and the pass behind it, and nothing is published then. A pass that does not
  wait ends with the turn too: in Pi at the stop, since Pi goes back to its prompt behind the pass, and in OpenCode
  where the next prompt comes ahead of its answer and needs its place. The word to the daemon on delivered notes ends
  with the turn as well. At the end of a run Pi waits for the capture, up to 15 seconds where the daemon is slow. From
  the moment the run is stopped it waits three seconds at most, and the capture goes on by itself. As it quits it waits
  three seconds at most, for all that the daemon still has to answer together, and a start of the daemon goes on by
  itself. A quit in the middle of an answer stops the run first, and both waits together take the three seconds. Where
  that start is the first under its data root and still copies the daemon's files, the quit waits up to three seconds
  more, and in a terminal one, since Pi ends its process five seconds behind a lost terminal.
  OpenCode's report of the end of a turn names the session alone, so it counts for a
  prompt only where OpenCode has reported that prompt's message ahead of it. Without a run there is no wait. A request
  waits once, not once for each try, and where the time ran out no request waits again until a fold has moved the
  window. The daemon keeps the same rule for its own wait of three seconds at a full window: the request that starts a
  summary run or first meets it waits, and no later request of the session waits for that run; a new run is waited for
  once again. Where the wait for an earlier run has used up the three seconds, a request that then starts a run does not
  wait for it, and the next request does. Where the daemon has
  named a fold of the session and the two requests cannot be compared, the text of the whole request counts, by the
  measure of D84. That is so behind a return to another branch, where the summaries that an edit took away are gone and
  the messages stand in the request themselves, all of them where no summary is left, and behind a start.
- Reason: people install Eidnara when a session is full. The first summary takes a call of a model, and until it is
  there the next step can pass the limit. OpenCode's own compaction is off then, so the turn ended in the provider's
  error. The harness's own compaction at that point is one call of a model too, and the user waits for it.
- Not taken: to ask by the pass itself while a run is alive. Each pass reads the whole window and takes the place of
  the one before it, and the run of a wrapup then loses its summary. To leave the oldest messages out until
  they are summarized, with a sentence about it. They hold the task and the user's first rules, and the agent would
  work on without them for that time. The plugin's estimate of the whole request as the measure: it reads a session
  well before its limit as past it. A wait where the provider has already taken more than the limit that Eidnara knows,
  since that limit is then not the one that counts.
- One rule for each run: a summary is stored under the fences of the store, be its run one that a pass of this process
  began or one that a later pass took up. The latter had a fence of its own, which refused it as soon as another pass
  had begun, so a paid summary could be lost, and it held on one road of two. If the moment has to be closed one day,
  it is closed at the commit of the pass and for both. A run lives in the daemon's process and ends with it. Behind a
  restart the daemon begins it once more, a minute after it has seen that it is gone, and that call is paid again.
  `packages/e2e-tests/tests/summary-behind-a-lost-answer.test.ts` holds both.
- Cost: a user can wait up to 90 seconds, and by a wrong count for nothing. Sixteen calls, of two models and over
  37,000 or 90,000 tokens, took 11 to 34 seconds each, on one day and with no queue ahead of them. A summary can be
  stored while a pass is under way that has one of its messages edited. That pass takes the summary away ahead of its
  first use, and what was taken from it stays: its facts, and the job that it gave the memory reviewer. A summary that
  is stored a moment ahead of such a pass has the same effects.
- Known limits: where the two requests cannot be compared and the session has no summary, nothing is counted, as where
  the harness has compacted it or another model gave the latest answer. The same holds behind a start where an edit had
  taken every summary away before, since the daemon names none then. By the text alone a request between 100 and some
  107 percent of the limit goes out, and one of code up to some 147. For a first request behind a start in a session
  without a summary, what Eidnara puts in is not counted, since the request before it can have held the same. An
  answered request that went out without the daemon's answer is taken like one from before a start. A run that takes
  longer or fails leaves a request that the provider can refuse. Text of another density than 3.5 bytes a token moves
  the count, by the difference alone. The wait ends where OpenCode reports the session idle, which it does at once when
  a turn is stopped (seen with 1.19.6).
- Evidence: the tests under "a request that would pass the model's limit" in
  `packages/opencode-plugin/src/hooks/context/transform-session-client.test.ts`.

### D81. A rule that the extractor calls a repeat in other words is stored beside the one it names

- State: in force with the pull request that adds this entry.
- Choice: a user's whole statement repeats an approved one only word for word. Where the extractor names an approved
  statement of other words as the copy, the new one is stored and delivered beside it. Two cases write nothing, as
  before: the new statement ends with its task, or a message of the same batch that still waits replaces or retires the
  named one. Widening a quotation or joining it with others does not drop the row the extractor matched. The final text
  can name a word-for-word copy of its own delivery class; without one, the original targets still decide whether a
  correction keeps it out. Where only a part was matched, or
  a reading independently names the statement, the final quotation keeps its own lifetime. A link on a part
  does not change the lifetime rule for a different quotation of the same source.
- Reason: a wrong repeat was the one link that made the user's words vanish. "Never deploy before a public holiday.",
  taken for a repeat of "Never deploy on Fridays.", stood nowhere, and no log line said so.
- Cost: a rule that the user says again in other words can stand in the block twice. In the development capture copy 2
  of 54 standing statements are such near repeats.
- Known limits: how often a model names a wrong repeat is not known, since no released record holds it. Which of the two
  the user said later is not asked. A message that waited in the queue is read behind a newer rule, and where it says an
  older one in other words and the model calls it a repeat, it is stored beside the newer one. A correction that is
  still in the queue when its batch is settled keeps such a statement out, also where its own commit
  fails later.
  A daemon older than this rule cannot read a frozen plan that holds the list `beside`. It tries such a job again and
  gives it up at the ninth try, with the message in it.
- Evidence: `another_sentence_named_as_a_repeat_of_an_approved_statement_is_stored`,
  `a_repeat_that_names_the_wrong_rule_is_not_stored_again`,
  `an_old_value_restated_beside_its_correction_is_not_stored`,
  `a_correction_that_left_the_queue_keeps_no_other_statement_out`,
  `an_old_value_in_any_form_is_not_stored_beside_a_correction_that_waits` and
  `a_sentence_beside_a_rule_that_moved_while_its_answer_was_out_is_judged_again` in
  `crates/daemon/src/memory_auto_delivery_tests.rs`.

### D82. The project documents give way where the session's first message cannot be scanned with them

- State: in force from 2026-12-25.
- Choice: the daemon asks of the session's first message (m0), as it composes it, what the store will ask: its length,
  the scan of the whole in one piece, and the length behind the masks. Where m0 fails that and passes without the
  project documents, the text of all of them is replaced by one line that says that they were left out, why, and what
  brings them back, and the daemon's log names the session and the kind of the failure. Where the scan cannot finish
  without them either, one placeholder stands for the whole message, from the first pass on. Where it is too long
  without them too, the pass fails as before.
- Reason: the store redacts m0 as one text and replaces all of it where the scan gives up, as it does on a match of more
  than 32 KiB. So one long quoted value in one document took the history, the profile and every approved statement from
  the agent, for as long as the file held it. A message over 512 KiB is refused, and the pass fails. What is served
  without the documents is, byte for byte, what the same session has where `project_docs.files` names no file, behind
  one more line.
- Rejected: to lay the failure to the section in which it stood. The scan can say where a match begins that it could not
  finish and not where it ends, so a match can run from a document into the history, and a scan of each section by
  itself misses that.
- A value that is short enough for the scan, and whose closing quotation mark is missing in the document, ran on as well,
  to the first mark of the history or of the memories, and its mask took the summaries ahead of that mark along. Such a
  mask ends with the documents now, and the missing mark is set behind it. It costs one more scan where there is one.
- Known limits: a reader of the change holds that a second scan that passes proves nothing on the first one, since the
  documents may have been one end of the match; the choice was made with that known. Every document goes, also those
  without the value. A covered system message, a profile or a history that cannot be scanned by itself still costs the
  whole message, and D85 says what goes out then. The block of what is new since the last fold (m1) is not cut in this
  way. The user gets no notice; the line stands in the prompt, where the agent reads it. A mask that begins behind the
  documents, in a covered system message or in a summary, still runs over the end of its section, and so does one from a
  document into the next.
- Evidence: `a_secret_of_the_history_stays_masked_beside_a_document_that_cannot_be_scanned` and
  `a_document_that_cannot_be_scanned_costs_no_other_section_of_m0` in `crates/daemon/src/transform.rs`, and the tests of
  `scannable_m0` in `crates/daemon/src/m0_compose.rs`.

### D83. A subagent of a session that Eidnara folds starts with the memory block, and with nothing else of that message

- State: in force with the pull request that adds this entry.
- Choice: where Eidnara folds, a session of OpenCode's that has a parent gets the `<project-memory>` block as the first
  message of its first request, chosen for its project under `memory.injection_budget_tokens` as for any new session.
  The project documents, the profile and a history do not stand beside it. The block is chosen once, and again where a
  rule of it was withdrawn: a correction, a stale mark or a rejection. The next request then has the block of that
  moment, with the rules that were added since, or none where nothing is left. A rule that is only added changes
  nothing, and a session that had no block to take at its start gets none later. Turning memory or its delivery off
  takes the block out, and it does not come back.
  A rule that a read lacks was withdrawn only where that read reached each rule. In a project with more rules than one
  read may hold, a subagent would lose some at random otherwise, and nothing else brings one back to it.
  The block is stored with its project. A request of the same session under another project gets that project's block in
  its place, or none. A session that the plugin first took for the user's own loses all that it was served as such, and
  its folds: its next request begins anew, with the block and every message. Until then nothing of that time goes out
  again in place of an answer that fails, and a pass that waits while OpenCode names the parent is given up: OpenCode's
  own messages go out in both cases.
  Where OpenCode summarizes the session, that request has OpenCode's own messages, without the block: another model can
  write the summary, and what it takes over stays in the session for good.
- Reason: the agent hands work to a subagent whose prompt holds what the agent wrote into the task. A user had stated
  "never edit an applied migration", and the subagent that was sent to change the schema did not see it, unless the
  agent had thought of repeating it. Without a summarizer, where OpenCode folds by itself, the same subagent had the
  rule.
- Rejected: to leave the two kinds of folding different and say so in README, since the user loses work by it without
  noticing. To give the block at a later request as well: it would change the head of a prompt that the provider has
  cached, and a subagent is short. To keep a withdrawn rule for that same reason: a user who takes a rule back expects
  the next request to follow, and README says that it does.
- Cost: up to the budget of the block, 4,000 tokens by default, in each subagent's prompt.
- Known limits: a rule that the user states in the message that sets the agent to work can still be waiting for its
  extraction when the subagent starts. A session that the plugin does not know as a subagent's yet is served as the
  user's own (D40), until it is known.
  Where the store cannot be read, a request shows no withdrawal, so the block stays until the next one that reads it.
  Nor does one whose read was cut short, so in a project with more memories than one read may hold (8,192, or 8 MiB) an
  open subagent can keep a rule that was withdrawn. So can one whose list of rules was too large to store beside its
  block.
  Where the store cannot be read at the first request, the session has no block for good. The answer names the reason.
  As in a session of the user's own, a notice follows only for a store that this build cannot use or that could not be
  opened or read. A subagent that starts while the store is still opening goes without the block, and no notice says so.
  Where no answer of the daemon can be used, what the session was last served as a subagent's can go out again, until an
  answer can be used. It can hold a rule that was withdrawn since, also by the very pass whose answer was lost.
  How often a subagent acts against a stated rule is not counted.
- Evidence: `a_folding_subagent_starts_with_what_its_parent_stored`,
  `an_open_subagent_loses_a_statement_that_the_user_withdrew` and
  `an_open_subagent_keeps_a_rule_that_a_capped_read_did_not_reach` in `crates/daemon/src/memory_auto_delivery_tests.rs`,
  `a_read_that_cuts_the_files_alone_short_disproves_a_withdrawn_statement` in `crates/daemon/src/named_files_tests.rs`,
  `a_subagents_first_pass_stores_an_inventory_past_the_core_bound_oversized` in
  `crates/daemon/src/transform/memory_epoch.rs`, and `a_folding_subagent_takes_the_memory_block_once_at_its_start`,
  `a_folding_subagent_without_a_block_at_its_start_gets_none_later`,
  `a_folding_subagent_loses_its_block_once_memory_is_switched_off`,
  `a_folding_subagents_block_loses_a_line_that_was_withdrawn`,
  `a_folding_subagents_block_stands_where_a_named_file_left_the_list`,
  `a_folding_subagent_is_served_no_block_of_another_project`,
  `a_subagents_block_without_an_inventory_is_replaced_and_its_reductions_stay` and
  `a_session_known_late_as_a_subagents_keeps_nothing_of_its_own_head` in `crates/daemon/src/transform.rs`, "leaves
  OpenCode its own messages for the summary of a subagent's session", "gives a subagent nothing of what it was served as
  the user's own session", "leaves a request as OpenCode made it where the parent is named while its pass waits" and
  "asks OpenCode again whose session it is where a thousand others came behind it" in
  `packages/opencode-plugin/src/hooks/context/hook.test.ts`, and with OpenCode, the plugin and the daemon "has the
  project's rule ahead of its task, and OpenCode's summary of its session does not" in
  `packages/e2e-tests/tests/rust-native-delivery.test.ts`. In that last one Eidnara folds, so of a summary where
  OpenCode folds it says nothing.

### D84. A request that is too long without the daemon waits for the daemon

- State: in force from 2026-12-26, for OpenCode and Pi while Eidnara folds.
- Choice: where a pass fails and the harness's own array would go out, the plugin asks two things. Can the daemon still
  answer? It can where the connection is lost, nobody takes up a new one, a call ran out of time, or the daemon is
  busy, on its way up or still opening its store. A look for the store or for the release that saw nothing says no more
  than that. And is the array longer than the model takes? Where both hold, the pass is made again once a second, for
  90 seconds at most, with a notice ahead of the wait and one where it was in vain. It ends at once where the start of
  the daemon fails for a reason that stays until somebody acts, as another release or a refused data directory, and the
  notice says that. A daemon whose places are all taken is not waited for either, though one can come free: the notice
  says to close a terminal. A wait for a summary (D79) that follows in the same request has what is left of the 90
  seconds, and a request that has waited for a summary does not wait for the daemon. The end of the turn ends the wait,
  as in D79. After a wait in vain no request of the session waits until a pass was applied. While a request waits, the
  look for the boundary has the five seconds of a call and not the shorter time that a pass has otherwise, and each try
  asks for the daemon without waiting out the time between two tries of the transport. That time does not grow by these
  tries. A pass that was sent and got no answer can have been done all the same, and the daemon can follow a run of the
  summarizer since. The next try sends its pass all the same and does not wait for that run: its summary is stored by the
  fences of the store, also behind a later pass. That of a wrapup is not, and every pass ends it, the lost one as well as
  the next: the daemon stops that run and gives its place to the next one. The second pass begins no other run for the
  same messages. A session whose folds the daemon leaves to another binding does not wait.
- Beside it: a request that is left whole and is not known to be too long goes out at once. At the second one in a row of
  a session that has a summary, a notice says so, once in a session. While the daemon is not up, or where it gave no
  answer, the notice about the project's memory takes its place, at the first one. The reasons are a daemon that is
  gone, a look that fails, a limit of bytes, a store that cannot be read. One such request is the price of a daemon that
  starts anew. A
  repeated one is a fault that only the log told of. A request that is told of otherwise, as too long or behind a wait,
  begins the row anew, and so does one in which the harness's own row tells the history. Nothing is said where no answer
  of the daemon to this process has named the summary, or the last one said that it does not know the boundary, and
  where a pass is refused ahead of the client, as beside another one of the same session.
- The measure: the text of the array alone, at five bytes a token, against the whole window of the model. The system
  prompt, the tools, thinking, signatures and the data of pictures and files do not count, and a run of one blank or
  sign counts as one. Where the provider has counted the request before this one, that count stands in place of what
  the two share. A wrong yes costs a user a minute and a half, a wrong no what it cost before, so it says yes late:
  with text alone from about 107 percent of the limit on for English prose, and from about 147 percent on for code. Two
  encodings, one of Claude and `o200k_base`, were run over samples of this repository of up to 1.2 MB. With runs
  counted as one, the piece of 64 KiB with the most bytes a token had at most 4.7 in prose, code, tables and logs, and
  6.2 in one sample of JSON. The encoding of the newest models of Claude is not public. A request whose count the daemon
  was given (D79), and whose pass is lost then, waits by that count: at 3.5 bytes a token for the text since the last
  answer, against what the model takes beside its answer. The array of the harness is the longer one wherever anything
  is folded, so what the count says of the request it says of the array too. Where nothing is folded the two differ by
  the memory block, and such a request can wait once without need.
- Reason: with the daemon gone for one request, a session with summaries sent 903 messages at 123 percent of the window
  in OpenCode and 625 at 124 percent in Pi, where Pi had dropped none of them. The provider refuses that, and the turn
  ends in its error.
- Not taken: to wait for each request that gets no answer. One that fits loses the summaries for one turn, and a user
  who has stopped the daemon would wait at every prompt. To wait where the start is refused for a reason that has a
  remedy, or where the store does not open, since no waiting mends that. To send what the daemon answered last on
  another branch, as it can hold what the user has taken back.
- Known limits: a session of code between 100 and some 147 percent goes out and is refused, unless the provider's count
  shows it. Japanese and Chinese have about three bytes a token, so there the measure says no more often. The log has
  the notices for a run without a screen.
- Evidence: the tests under "a request that the daemon does not answer" in
  `packages/opencode-plugin/src/hooks/context/transform-session-client.test.ts`, and "over a slow or a lost daemon" in
  `packages/e2e-tests/tests/whole-history.test.ts`.

### D85. A history that cannot be read is no answer, unless the conversation is too long to go out whole

- State: in force from 2026-12-26, for OpenCode and Pi while Eidnara folds.
- Choice: where an answer of the daemon covers messages, the plugin looks at the two texts that tell them (m0 and m1).
  It declines the pass where one of them is the store's placeholder, has that in the place of each of its summaries, or
  has its summaries begin and not end, as behind a mask that ran on. The request goes out with the harness's own
  messages. In OpenCode what went out last stands in their place, with the new messages behind it, where the end of the
  summaries has not moved since. At the second request in a row with the whole conversation the notice of D84 comes. A
  summary call of the harness is always declined, since the harness keeps what comes of it.
- Where the harness's own messages are too long: Pi compacts by itself behind a declined pass, with the last summaries
  that could be read or with a model. OpenCode does not while Eidnara folds, and each prompt of the session would end in
  the provider's error. So there the daemon's answer goes out as it is. The plugin chooses between the three in the pass
  that has the answer, so that none is made twice. That is so where the measure of D84 says it, where the model has
  refused the latest request for its length, or where a request over the limit made room (D79) and the answer that was
  counted had a fold. Without a fold what Eidnara puts ahead can alone bring the count over the limit, so the harness's
  own messages are measured. It stays so until a history can be read, the conversation has fewer messages than it had
  then, another model is asked, or a larger limit is known. Then the whole is judged anew. What went out so is not sent
  again for a summary call.
- The notice comes with the first such request, again behind each start of OpenCode, since the session stays in that
  state, again where a later fold has taken more messages from the model, and again behind a request that had everything
  in it. In a terminal that shows the session it names the prompt from which on the model has the messages, and what
  helps. Where none shows it, the other terminals read that it is so of a conversation, with no word of the prompt, and
  the first one that shows it later is told all.
- Where the placeholder stands for all of m1, the notes in it did not go out. The daemon is told nothing of them, so it
  gives them again when it next renders m1.
- Reason: the model got one word in the place of all that was said, and nobody was told. While the whole conversation
  fits, nothing has to be missing. Where it does not, a session that can no longer be used is worse than one that goes
  on and says what it lacks.
- Rejected: to scan the sections one by one, for the reason in D82. To leave a session that is too long to the
  provider's error in OpenCode.
- Known limits: a mask that begins and ends among the summaries, or that begins ahead of them, can take some of them and
  leave the end of the block. Then the rest goes out as it is, and nobody is told. An edit that makes a message shorter
  in its place is not noticed: shorter is a conversation with fewer messages. A conversation between 100 and some 147
  percent of the window can be refused once before the answer without the history goes out. OpenCode's own `/compact` of a
  session that is too long can be refused as well. The placeholder says nothing to the model of what it stands for.
  While passes are declined, notes, hints and the memory
  stay out, and the daemon renders the history anew at its next fold alone. A placeholder without a history, as where
  Eidnara does not fold, goes out as before: no message is missing there. How often a store has such a history was not
  counted.
- Evidence: the tests under "an answer with a placeholder in the place of the history", and "goes out without the
  history where no scan could read the summary that it made room by", in
  `packages/opencode-plugin/src/hooks/context/transform-session-client.test.ts`, those of
  `packages/opencode-plugin/src/hooks/context/history-blocks.test.ts`, "leaves Pi its own turns" in
  `packages/pi-plugin/src/transform/pi-transform.test.ts` and "sends its own messages for a history that no scan could
  read" in `packages/opencode-plugin/src/hooks/context/hook.test.ts`.

### D86. The summarizer sees the start of a command, and no more

- State: in force from 2026-12-26.
- Choice: the line of a tool result that the summarizer reads shows the command of a shell call without a description,
  up to its first 140 characters, unless the call is part of a transient answer. A call that stands on a message
  without its result shows none.
- Reason: Pi's shell calls have no description, and those recorded from OpenCode 1.19.0 have none either. The
  summarizer read "TC: bash" and the output, so a summary could say what was built, deployed or started only where the
  output or the agent's own words said it. Pi's own compaction shows its summarizer the whole call.
- What it costs: a chunk holds fewer calls, so a session of many commands is summarized in more calls of the
  summarizer. Counted over 33 Pi sessions of an agent that works on this repository, some 18,900 shell calls, half of
  them longer than 381 characters, with a model of the chunk builder at a budget of 32,000 tokens, three bytes taken
  for a token. A command ends at its first `<<`, which stood ahead of the cut in 2,764 of them. The last column leaves
  out 1,359 calls that have no second word:

  | Shown of a command | Chunks | Calls whose text holds the program and one more word of the command |
  | --- | --- | --- |
  | nothing | 105 | 2.9 % |
  | the first 60 characters | 115 | 78.5 % |
  | the first 100 | 123 | 85.1 % |
  | the first 140 | 128 | 87.9 % |
  | the first 200 | 139 | 89.3 % |

  With the text of heredocs the first 140 had 131 chunks and 91.5 %. A second agent's sessions, 11,176 calls, gave 3.1 %
  for nothing. With shorter commands the cost is lower. Whoever finds the calls too many turns the one number in
  `extract_command`.
- A prompt that is over its budget with commands and addresses is rendered without them. This is for one message, or one
  call with its result, that is alone too long, since a chunk ends ahead of anything else that does not fit. None of the
  16,944 that were counted was near it.
- Rejected: the end of a command beside its start. The last 60 characters behind the first 140 gave 140 chunks in place
  of 129, for half a point. At equal length the start alone shows as many of the steps of a command.
- A command is shown up to its first `<<`. The text of a heredoc can be a secret that has no name and no form, and the
  scan does not find it there. In the part of a command that is shown, a secret without a name or a known form is shown.
  A web address with a `<<` in its word, or right ahead of a heredoc, is judged with it, so it ends the text itself.
- A command ends at its first web address that is not plain. So do a description, a file path, a pattern, a query and a
  symbol. Plain is a host or a variable of the shell, with a port or without one, a path of letters, digits and
  `/ . _ ~ + -`, and behind these the signs that close something. A quote right ahead of the address has to close in it,
  and no other one stands ahead of it but around an earlier address: which quotes are open is for a shell to say, and a
  count of them is wrong where one stands inside of another, in a comment or behind a backslash. A login, a query and a
  fragment can be a key, and the scan for secrets does not know one there. The text ends with the scheme of that address
  and `…`, and nothing behind it is shown: the rest of a command is lost behind a signed link, and behind any address
  that follows a quoted word, as in `curl -H "..." https://...`. Of the commands that were counted two had an address at
  all, and both ended at it, behind their first 140 characters.
- What that does not hold: an address without `http://` or `https://`, or with its slashes escaped, is shown as it
  stands. Of an address inside `${NAME:-...}` that holds a blank, what stands behind the blank is shown.
- Rejected: to name the signs that end an address, and take all others for plain. Each reading of such a list found one
  more sign, or one more place of a quote, that still showed a part of a key. To leave the query out and go on behind
  it: where an address ends is for a shell to say, and code that read its quotes still showed keys in made commands.
- Of the page of a fetch the scheme, the host, the port and the path are shown, the path up to its first sign that is
  not one of those above. The scan reads the whole address, and where it finds something in the part that would be
  shown, the path is left out. Behind an address of whose path a part is not shown stands `…`, since `/release` in the
  place of `/release%20notes.pdf` would read as another page. A page that only its query names loses that name without a
  sign; its text stands in the output. Where an `@` stands anywhere in the address, as it is or as `%40`, also encoded
  again, nothing is shown, since a login can be cut so that it reads as a host and a port. A page with an `@` in its path
  loses its line by that, and so does one whose address is longer than the 512 KiB that a scan reads.
- Where a command has continued lines and the scan finds anything in it as it was typed, the command is not shown. It is
  scanned with its lines joined for the marks, and where a value that only the end of its line gives away stands in that
  text is not known. 77 of the commands that were counted have a continued line. The shown text ends with `…` at the
  first line that a shell may not join: one with a single quote anywhere ahead of it, one in a comment, and one that ends
  in a carriage return. `sed 's/,/\` and `/g'` on the next line would else read as a command that did not run.
- Known limits: the table says what a summary can name, and not what a model does name. It holds no OpenCode session.
  What an edit or a write changed is not shown, only its path. A call that no result ever answers, as where the session
  was broken off, shows no command at all. A summary that an earlier build wrote stays without the commands.
- Evidence: `a_shell_call_shows_its_command_beside_its_outcome` and `a_command_redacts_before_it_is_cut` in
  `crates/daemon/src/history_summarizer_chunk.rs`. The scripts that counted lie outside the repository.

### D87. A subagent hears of `eidnara_reduce` where its rules leave it the tool

- State: in force from 2026-12-26, with the choice for the user's own session added on 2027-01-01 (ticket #2501).
- Choice: for a subagent of OpenCode the plugin reads the rules of its agent and then those of its session, once, in the
  first request that it sees of it under that agent, and takes the last rule that matches the tool, with OpenCode's
  wildcards. The answer stands for the session while it goes on under that agent, and a request that names no agent
  keeps it. OpenCode can take the session up under another agent, and then the answer goes and the rules are read again.
  The plugin remembers the answers of a thousand sessions, and reads again for one that it has let go of. The guidance
  in the system prompt and the tags of the messages go by it. Where the read fails, neither says a word of the tool in
  that request, and the next request reads again.
- Where OpenCode names the parent while the guidance is being fetched, that request has no guidance: what was asked for
  a session of the user's own is not for a subagent.
- The user's own session stays as it was: the tools map of its first prompt decides, for good. Where OpenCode's own
  configuration takes the tool from every agent, the tool counts as absent in every session of the user's own from its
  first prompt on, unless that prompt's own `tools` allow it. One agent whose own entry allows the tool again keeps
  every session of the user's own as it was (ticket #2501). The daemon stores the rows of such a session's texts all
  the same and renders no tag of them, so that the message typed last is carried behind a summary, a large image stays
  and old reasoning is cleared by the age of its tag, as with the tool; a message whose texts tell of a secret only
  together stores no text there and is not carried. The same holds for a session of the user's own
  whose first prompt took the tool by its own `tools`. A session that gets the agent's drops alone stores no row.
- Reason: OpenCode leaves a tool out of a subagent's requests by the rules of its agent, as for `explore`, and no tools
  map shows it. The guidance told such a subagent to call a tool that it did not have. OpenCode's configuration is the
  switch that its user has for a tool, and the plugin's `config` hook is handed it; one agent that allows the tool
  keeps every session as it was, since a session can go on under another agent and a tool that is offered with no tags
  is worse than tags with no tool.
- Rejected: to follow the rules while a session is open, for the user's own session too. That took a time limit, an
  answer kept over a failed read, and a comparison of prompts, and the review found five faults in them, for rules that
  seldom change under an open session.
- Known limits: a rule that changes in an open subagent does not count there while its agent stays the same. The hook
  for the system prompt knows no agent, so where the pass of the first request under another agent ends ahead of the
  read, its guidance still goes by the agent before. A user's own session in which an earlier prompt turned the tool
  off, and a later one says nothing of it, can be told of the tool. The guidance names the other tools of Eidnara to a
  subagent also where it has none of them. Where OpenCode's configuration takes the tool away, a session that an SDK
  caller creates with a permission of its own that allows the tool, and a session whose later prompt names the tool in
  its own `tools`, are offered the tool with no tags. A subagent keeps the answer that was first read for it under its
  agent, also where OpenCode starts another instance of the plugin in the same process. Where one agent's own entry
  allows the tool again, the user's sessions under the other agents keep their tags with no tool. Where the plugin
  finds no database file of OpenCode, as with `OPENCODE_DB=:memory:`, it cannot read a first prompt and takes the tool
  as present, also where the configuration takes it away. Two texts of a message that tell of a secret only with
  nothing between them, as a name that is cut in two, store their text in a session without the tool as with it. Where
  a pass stored a text whose secret is open at its end, and a later pass adds a second text of the same message that
  ends it, the end stays in clear; so does a text that comes behind one that could not be scanned.
- Evidence: "a subagent hears of the reduce tool only where its agent and its session leave it, by one read" and "a
  subagent that goes on under another agent hears of the reduce tool by the rules of that one" in
  `packages/opencode-plugin/src/index-two-directories.test.ts`, and the tests under "eidnara_reduce for a subagent" in
  `packages/opencode-plugin/src/hooks/context/eidnara-reduce-availability.test.ts`. For the user's own session: "each
  instance goes by the configuration that OpenCode builds its agents from, as it stands at the first request" in
  `index-two-directories.test.ts`, the tests under "eidnara_reduce under the configuration that OpenCode hands the
  plugin" in `eidnara-reduce-availability.test.ts`, and "is summarized with neither the reduce tool nor a tag where
  OpenCode's configuration turns the tool off" in `packages/e2e-tests/tests/standing-rules-opencode.test.ts`. For the
  rows: `opencode_carries_the_words_where_its_configuration_took_the_tool` in
  `crates/daemon/src/transform/latest_words.rs` and `an_answered_image_stays_in_opencode_without_the_tool_as_with_it`
  in `crates/daemon/src/transform.rs`.

### D88. What another plugin writes into the first prompt goes out in each request, and is no user's words to Eidnara

- State: in force with the pull request that adds this entry, for OpenCode.
- Choice: a pass reads the user's first message without the parts that another plugin added to it, and puts them into
  what it publishes. OpenCode's array stays as it is until then, so a pass that gives nothing leaves it whole, with what
  was changed in it meanwhile. The request has the parts with the same bytes and at the same place as without Eidnara:
  those ahead of the prompt are the first of all, ahead of what Eidnara puts there, and those behind it stay behind it,
  or behind the summary that stands for it. Their bytes count for the limit of the model, and a pass during which they
  change gives nothing.
- What is told for an added part: it shares its id with another part of the message, and OpenCode's database has other
  data under that id. Exactly one of the parts with that id must have the stored data. A digest of that is kept for the
  session, of the parts that the prompt has now, for a read that fails: a request whose first prompt a summary covers
  would lose the text otherwise. In every other case the message stays as it is, for the daemon as well: where the user
  has just edited the prompt, where a part has no id, where an added part stands between two of OpenCode's, and where a
  part could be read by the host's code alone. The user's own words that passed for a plugin's would be worse than what
  was before.
- Reason: OpenCode hands its messages to each plugin in turn ahead of every request, and does not store what one adds.
  Superpowers puts its instructions ahead of the first part of the first prompt, as a copy of that part with another
  text. The first summary stood for the prompt with everything in it, so from then on no request had these instructions,
  and nobody was told. The summarizer read them as the user's words.
- Rejected: to put Eidnara first in the user's list of plugins. The other plugin then writes into the message that
  Eidnara puts ahead, but the list is the user's, and other plugins can lean on its order. To say it in README alone:
  nobody looks there for why another plugin has stopped working. To take a part without an id for an added one:
  OpenCode's types give each part an id, but that is no proof that it has not made this one.
- Cost: a look at the ids of one message in each request, and with such a plugin a read of one row of OpenCode's
  database by its key and a digest of each part that shares the id.
- Known limits: a plugin that gives its part no id or one of its own is not noticed, and one that writes into another
  message is not looked for. Their text goes into the summary with the message, as before. Pi hands its messages to each
  extension in the same way, and there nothing is told apart. A summary that OpenCode makes by itself reads such a text
  as part of the prompt. Where a read fails and no earlier one is remembered, as behind OpenCode's start, a request
  behind a summary goes out without the text.
- Evidence: the tests of `packages/opencode-plugin/src/hooks/context/added-parts.test.ts`, those under "a text that
  another plugin puts into the first prompt" in
  `packages/opencode-plugin/src/hooks/context/rust-mode-transform.test.ts`, and with OpenCode, both plugins and the
  daemon in both orders `packages/e2e-tests/tests/opencode-another-plugin.test.ts`.

### D95. What a turn leaves behind goes with it when the user takes it back

- State: in force with the pull request that adds this entry.
- Choice: a thing that a turn writes and that a later request can hold carries the message that it came from, and an
  undo asks each for it. The to-do list of a session keeps the id of the message that wrote it, its number, the prompt
  of its turn, the message ahead of that prompt and the prompt of the next turn. What stands around it is kept by a
  short digest of each id, since these are only compared and the session's row has a bound. Where a pass over the whole
  array finds that message gone and no fold over its number, it asks whether the user took the turn back. An undo cuts
  the end of the array off, from a prompt on. So the newest message that the last pass saw is gone, both prompts are,
  and what is left of the old array ends right ahead of the turn, with a new prompt behind it. Where the undo went back
  further, the message ahead of the turn is gone too, and the first one of the array still stands. Behind an undo of the
  very first turn the array is the next prompt alone. Then the list goes, and the call that shows it to the agent.
  Behind a fold it stays, since that is what it is kept for.
- Why not by the missing message alone, or by a cut end alone: a compaction of the host takes the beginning of the
  array, and a context edit takes something between, also in the same moment in which the user undoes a later turn.
  Nobody took the list back then. It stays, and it forgets its message, so that no undo behind that takes it either.
- Reason: the list was kept by session alone. The agent then read the plan of the undone turn as a call of its own,
  still open, behind a prompt that asks for something else.
- What goes with a turn beside it: its summaries with what was read from them, a summary that is being written, and the
  marks, hints and nudges, which hang on its blocks. What stays: a statement that capture read out of it, as README
  says; files and failed commands, which are facts of the project; a reduction that its agent made of an older
  output, since the cached beginning would break, which is told to nobody; and a note of the agent's own.
- A note stays and says that the user has taken its turn back, in whichever session it comes up, since who undoes a turn
  often asks for the same again. It names the newest message that the daemon knew when it was written. Behind an undo, a
  note whose message is gone and stood behind the last one that the undo left gets the word in the place of that
  message. The order is that in which the passes stored the messages, so a message that a fold or an edit took earlier
  gives it to none. Where a pass over the whole array of the session's own conversation shows no undo and no fold stands
  ahead of it, in a session that Eidnara folds, a note whose message is gone forgets it, and no undo behind that gives it
  the word. It is not said where the user goes back to the middle of the turn and the prompt stands, nor of a note that
  the undone turn only rewrote. A note that is rewritten behind the undo loses the word.
- Why a statement stays: a rule that the user said in two sessions is stored once, and nothing says where else it was
  said. Taken back with the first message it would be gone without a word, while one that stays is seen in the list and
  can be marked. OpenCode 1.19.6 reports a removed message in two cases: where the user sends a prompt behind an undo,
  and where a client deletes one message. The undo itself, a compaction, a fork, a retry, a stop and the deletion of a
  session report none.
- Known limits: where nobody can tell, the list stays. It stays where the user goes back to the middle of its turn, as
  Pi's tree allows, where no pass has seen its message yet, since a hook can come late and does not say of which turn it
  is, where it names no message, and in a session that says that it was switched, whose array can be another
  conversation's. A hook that names its call behind the undo brings the list back. A reset of the session's folds drops
  the list, as before, and the call that shows an older list than the undone one keeps no record of its own turn. In two
  cases it is taken without an undo: where a context edit hides the list's whole turn and all behind it, which looks the
  same, or, beside an undo of a later turn, the whole turn with the message ahead of it and the next prompt. A list that
  the undone one had replaced does not come back, unless its call still stands in the array. Where the undone turn had
  written the same list again, the call that shows it goes with it, though a folded turn had written it first.
- Evidence: `a_to_do_list_goes_with_the_turn_that_the_user_takes_back`,
  `a_to_do_list_goes_where_its_own_turn_was_taken_back_alone`,
  `a_to_do_list_is_owned_by_the_newest_call_that_wrote_it`,
  `a_to_do_list_that_no_pass_has_placed_stays_behind_an_undo_of_a_later_turn`,
  `a_to_do_list_stays_where_the_session_says_that_it_was_switched`,
  `a_to_do_pair_behind_the_summaries_goes_with_its_own_turn_alone`, `a_note_says_that_the_user_took_its_turn_back` and
  `a_to_do_list_stays_behind_the_fold_of_its_call` in `crates/daemon/src/transform.rs`, and
  `a_to_do_list_stays_behind_a_compaction_of_pi_s_own` in `crates/daemon/src/pi_native_serving_tests.rs`.

### D89. The daemon makes no call for a session whose harness sends that provider's calls elsewhere

- State: in force with the pull request that adds this entry.
- Choice: for Anthropic, OpenAI, Google and Bedrock the plugin asks its harness where it sends the calls. Where that
  is not a host of the provider's own, the session claims the provider by 64 zeros in place of its credential, also
  where it has none. No HMAC gives that value, so it is no credential's, and the daemon, which calls the provider
  itself, answers `differs` to it whether it has a key or not. It never takes it for the first claim of a harness (D51).
  Such a refusal ends the chain of models, for a summary, for the sorting of statements and for the memory classifier,
  which no harness calls yet. So does each other refusal for a credential, as where the daemon has none: an update must
  send nobody's text to a place where it did not go before, without an act of the user, and to be told is no act. Whoever
  wants the next model of the list puts it first. The host's answer to a route names no provider that both sides have no
  key for, so the plugin tells it from what the route claimed, for the first model's provider: a user who is signed in
  inside OpenCode shows no key, and would wonder why nothing is summarized. The notice has it once for each daemon and
  list of models, and the status by the same look, ahead of the first try too. The status is read long after the route
  was opened, and the daemon goes by the user's file at once. So it says that for as long as the file is the one that the
  plugin read, and not at a daemon that the user has named, whose file is another.
  So the session counts as one with another key: no summary by that provider, nothing of what is typed in the queue of
  messages to learn from, nothing taken from that queue, and no source for a review. The memory tool, the notes and the
  search go on. Which models count is asked anew, at each message, of the user's file: a session is held once a model of
  such a provider is named there, and taken again once none is. A notice says which address it is, what is missing and
  what helps, and the status says the same in the place of the last try's failure. `eidnara doctor` cannot ask the
  harness, so it names a moved address as a possible cause and points to that status. In OpenCode both, and the notice
  of another key, say to type `/compact` when the conversation is too long for the model. The notice at the first
  request that is refused as too long, and `/eidnara-flush` behind it, say so too in the place of "send a short one":
  there Eidnara makes no room.
- Where the address comes from: in OpenCode from `config.providers()` for the instance's directory, which has what
  every configuration of the user, a project or a plugin set. OpenCode 1.19.6 goes by the first that is named:
  `baseURL`, for Bedrock `endpoint`, the address of the model in its list, and `ANTHROPIC_BASE_URL` or
  `OPENAI_BASE_URL`, which its client asks and that answer does not show. The variables are read at each call, since a
  plugin can set one behind the answer. A provider that a variable moved once stays moved, as OpenCode keeps the client
  that it has made. In Pi from the `baseUrl` of the models in its registry, its classifiers among them, which has what
  `models.json` and the extensions set, and from the model that the session holds, which keeps its address when the
  registry is read anew. The models that the daemon can be asked for decide: the summarizer chain, the reader of
  statements and the reviewer. Where the harness has all of these that are of one provider, their addresses alone count,
  since both harnesses get their lists from the network, and a new model on a host that nobody knows yet is nothing that
  the user moved. Where none of a provider is named, or the harness lacks one, each of its models counts. So it is while
  no summarizer model is named, where the reviewer derives its small model from the other one, at a daemon that
  `host.connection_file` names, which reads a file of its own, and once the user's file is another one than as the
  harness started, since the daemon goes by its models at once (above). One model that counts and has another address
  moves its provider. So does one that OpenCode calls by another client library than the provider's own, as
  `@ai-sdk/gateway` for Anthropic, where no address is named: the library brings one that nobody here knows. A `region`
  for Bedrock in OpenCode's configuration other than that of the environment is another address too, since the daemon
  calls the latter. Pi's list names one region for Bedrock and its client passes over it, so no region is compared
  there. A variable that names Bedrock's address where Pi started, or in its environment as it is now, since an
  extension can set one, counts where the daemon does not call that host, which the plugin asks the daemon itself once
  (D67). A daemon that has not told it yet counts as one that does not, and so does one whose address cannot be shown,
  with an `@` behind the host: a session at the same gateway goes without the daemon's Bedrock calls then too.
  `AWS_USE_FIPS_ENDPOINT` at `true` counts as the FIPS host. The public address of the session's own region, written out
  in that variable, is the public one; the FIPS host or another region's is another address. A `baseUrl` in
  `models.json` that is the same as the variable's goes by that answer. A model of Pi's under `google-antigravity`
  counts for Google, whom the daemon calls for it, and each host of `googleapis.com` is its own.
- The provider's own address, written out, is no other one: https, one of its hosts, no port and no login. OpenCode's
  list has Bedrock addresses with `${AWS_REGION}` in them, which are the provider's as well. Bedrock's FIPS hosts are
  others: the daemon does not call them.
- While the harness has not answered, each of the four counts as called elsewhere. The first call of an instance waits
  two seconds for the answer. OpenCode is asked again with each call behind that, and an answer counts however late it
  comes. A route is opened with what is known as it is opened, and one that the answer overtakes is closed ahead of its
  first use. Meanwhile the status says what the session goes without, and there is no notice. A process that names no
  harness counts as one that has not answered, so an entry that forgets it does not send text past a gateway.
- The daemon has not told its address for Bedrock where it stands still for two seconds, or where it is so young that it
  has not measured its model calls yet. A start check waits for that, so only a daemon that `host.connection_file` names
  is met so young. The session claims Bedrock as moved then and gets no notice: a user whose addresses agree would read
  that they do not. The status says that the daemon has not told, where a try to summarize has failed. The daemon is asked
  again at the next call, and at each further try of a bind.
- A plugin instance asks for its own transport, whatever directory a session has, since its harness makes the calls.
  The transports of the memory tools serve every instance of a process and name the root of the repository. They go by
  the instance whose own transport had the session last. Until one had it they go by every instance that works at the
  root or below it, and a provider that one of them moved counts as moved. The daemon lends the keys of a session to a
  review by its newest route, so a claim that is wider than the session's own would end the reviews there.
- Reason: who has a gateway has it so that no text goes past it. The daemon's children read neither harness's
  configuration, so summaries and the sorting of statements went to the provider's public address, with the user's own
  key.
- Rejected: to claim the key and the address together, as the first form of this did. A daemon without a key took that
  for the first claim of the harness, kept the session's text and turned the sessions with the key alone away. To leave
  the claim of such a provider out: the daemon refuses the summaries then as well, but a session without a claim still
  leaves its text in the queue, where the harness of another session takes it. To follow the address: it needs the
  address, its headers and its key in the daemon, for each project by itself, and is a piece of its own.
- Cost: a session behind a gateway saves no memories by itself, although the harness reads its messages through the
  gateway. The statements that came of it would be sorted by the daemon. Where `eidnara setup` turned OpenCode's own
  compaction off, only `/compact` compacts such a session until the user names another model, or none and runs setup
  again. A model of a provider that the session calls at its own address makes its summaries, and that provider gets
  the session's text there, beside the gateway. So each text names no model first, and says of the other way who gets
  the text. That way is to name only such models: one behind the gateway ends the chain where it is the first, and keeps
  memories away in any place.
- Known limits: a first model behind a gateway, or without a key at the daemon, leaves the session without summaries
  though the second could give them.
  One provider behind a gateway keeps the session's text out of the queue, also where one ahead of it in the chain makes
  the summaries. Messages that an earlier version queued, or that were queued before the user named a model of such a
  provider, stay in the queue, and another session of the project can send them. Work of capture or of the classifier
  that is handed out when the address changes was claimed for the one that stood, and goes on; the next is asked for
  anew. The sources of a review, and whose keys it runs under, go by the models at the opening of the session. While no
  summarizer model is named, nobody knows which provider will read what waits (D51). So any provider that is called
  elsewhere keeps the session's messages out of the queue, also one that nobody uses. No notice says so: the status says
  that nothing is learned until a model is named. Once one of another provider is named, a session that goes on is read
  from that change of the file on, and at most its last 48 hours. Where `models.json` cannot be read, Pi itself calls
  the providers' own addresses and says so, and Eidnara goes by that. Of Bedrock's address by a variable the host alone
  is compared, since the daemon tells no more of its own. Not seen are a plugin of OpenCode's that puts its own `fetch`
  in the place of the provider's, `endpoint_url` and `use_fips_endpoint` in the AWS config file, a client library in the
  place of the provider's own that passes over the address that is named, an extension of Pi's that makes the calls
  itself, an address that Pi gets with a sign-in, and a gateway that only the name server or the network knows.
- Tests: the harnesses of the end-to-end tests call the tests' own peers, so the test host takes the zeros for a
  credential like another, unless `EIDNARA_FIXTURE_MOVED_CLAIMS_DIFFER` is `1`.
- Evidence: measured with OpenCode 1.19.6 against a listener: which settings and variables move its calls, and what
  `config.providers()` answers. For a user with keys who changed nothing it answers one library with no address for each
  provider, its own, by the catalog of the program and by that from the network on 2026-12-27; Bedrock's models of
  `@ai-sdk/amazon-bedrock/mantle` carry the provider's address. With a sign-in in place of a key it was not measured. A
  test turns red once the release pins another OpenCode, and the comment of `OPENCODE_CLIENTS` says how the list is
  measured anew. The tests of `packages/opencode-plugin/src/shared/provider-address.test.ts`, "claims what the instance
  calls elsewhere, and opens anew once that is another provider" in
  `packages/opencode-plugin/src/hooks/context/module-transport.test.ts`,
  `a_host_without_a_credential_tells_two_claims_of_one_harness_apart` and
  `credential_snapshot_must_match_before_backend_spawn` in `crates/host-runtime/tests/model_execution_protocol.rs`, and
  with Pi "keeps nothing of a session that calls the model's provider elsewhere, also not as a first one" in
  `packages/e2e-tests/tests/typed-capture-pi.test.ts`.

### D128. The daemon uses the environment's key also where the harness is signed in otherwise

- State: in force since pull request #2122. It adds to D89.
- Choice: a key or a sign-in that is stored in OpenCode, or named in its configuration, does not end the daemon's calls
  of that provider. The address decides alone, as D89 has it. The daemon goes by the key of the environment, for Bedrock
  by `AWS_PROFILE` or the AWS keys. README says that these calls send the session's text to the provider under that key.
- Reason: README asks a user who is signed in inside a harness to set such a key, since the daemon cannot use the
  harness's sign-in. The first form of #2020 took summaries and memory from everybody who had followed that. The key is
  the user's own act, and the provider is the one that the session calls already.
- Rejected: to compare the stored sign-in with the key and refuse where they differ. A subscription and a key always
  differ, so it refuses each user whom README sends there.
- Known limit: which AWS identity a session uses is not compared either. Where a profile stands beside keys, a bearer
  token or a stored sign-in, the harness and the daemon can use two AWS accounts. README names the order of each.
- Evidence: `packages/e2e-tests/tests/stored-credential-opencode.test.ts` and
  `packages/opencode-plugin/src/shared/provider-address.test.ts`.

### D129. Behind a refusal of the start that stays, OpenCode's agent gets no rule of the project from before

- State: in force with pull request #2295, for ticket #2132. It narrows the known limit of D83 on what a subagent was
  last served.
- Choice: where the daemon's start is refused, or its memory store does not open, for a reason that stays until somebody
  acts, the form that OpenCode's plugin sends again goes out without the `<project-memory>` block and with its
  summaries. A failure that passes keeps the block, so no session loses its rules for a short outage. Pi sends its own
  messages in both cases, as before.
- Reason: in a session left open across an update the start is refused for as long as the session lives. An outside run
  had a retired rule followed in 5 of 5 turns there, and Pi sent no block in 3 of 3.
- The first message that the daemon puts ahead holds a history, with the memory right behind it. So the form goes out
  only where what is left of that message ends with the history's closing tag, or is a placeholder as a whole. Where a
  mask of a secret has taken the end of the history or a tag of the memory along, and in a subagent of a session that
  Eidnara folds, whose first message holds the memory alone, the harness's own messages go out.
- Known limits: each failed request decides this for itself. One that fails for another reason in between, or that is
  declined on its own size before the daemon is asked, has the block again. A daemon that `host.connection_file` names
  is not started by the harness, so a closed store of it is no refused start, and the block stays. It stays as well
  where a start is refused for a credential over 16 KiB, since no word of `answersLater` stands for that. A folding
  subagent that meets the refusal midway sends its old tool output again and can pass the model's limit. The first
  request behind the refusal has another first message than the one before it, so the provider's cache of the
  conversation is written once more then, and once more when the daemon serves again.
- Evidence: `a_refusal_that_stays_serves_the_last_form_without_the_memory_block` in
  `packages/opencode-plugin/src/hooks/context/rust-mode-transform.test.ts`.

### D98. The store keeps no second copy of what was said

- State: in force from 2026-12-27.
- Choice: a publication stores its summaries alone. It used to store the text that they stand for beside them, redacted
  and compressed, up to 8 MiB for a session.
- Reason: nothing of the product reads that text, and the harness has its own transcript. Each rule for secrets had to
  hold for the copy as well. And it lost summaries: where one message is longer than the 512 KiB of a stored field, as a
  log that was pasted whole, the store refused the summary once the model had answered, and each new try was paid and
  refused again.
- What stays in the schema: the table `chunk_transcripts` with its triggers and its sums. Without it the baseline
  would be another one, and an earlier release would refuse the store. The row of a publication that waits keeps the
  member for the text, always empty, since an earlier release cannot read the row without it.
- What an earlier release stored goes without being asked, also where no new summary is made: the daemon's own pass
  over its stores, which runs every 30 seconds, and after 5 while it has work, deletes eight of those texts, of whatever
  session. Nobody was asked either when they were stored, no one can reach them, and Pi tells Eidnara of no deleted
  session, so its users could not be rid of them but with everything. By rows and not by sessions, since the store zeroes
  what it frees and a session can have 8 MiB. A session that goes on under another key takes none along. Where a
  publication from before the update still waits, its text goes when that publication ends.
- Rejected: to delete with each publication. The store has one connection, and a request can wait for the summary that
  is just being published. To keep the text for a search in all that was said: such a search needs an index and bounds
  of its own, and the copy had neither: over its 8 MiB it lost the oldest.
- Evidence: `handler_reattach_stores_the_summary_and_no_text_of_its_messages` in `crates/daemon/src/lib.rs`,
  `a_pass_deletes_some_of_the_texts_that_an_earlier_release_stored` in
  `crates/daemon/src/memory_reviewer/lifecycle.rs`,
  `the_texts_that_an_earlier_release_stored_go_eight_at_a_time_and_with_no_publication` and
  `a_retained_publication_can_be_read_by_an_earlier_release_and_be_one_of_its_own` in `crates/memory-store/src/lib.rs`,
  and `audit_lineage` in `crates/eval-core/src/qualification.rs`, which the qualification campaign asks.

### D105. A first start that is late finishes its copy

- State: in force from 2026-12-27.
- Choice: a start is answered for after a minute, as before, and its launcher goes on for up to ten. It copies the
  daemon's files, checks them and makes them the current ones, and the next start finds them. A quarter of a second
  ahead of the answer the plugin tells the launcher by `SIGUSR1`. The launcher asks for that ahead of the spawn, while
  it waits, and last of all ahead of its own answer, and ends the daemon that it has spawned. One that it had let stand
  just before is told in that quarter of a second. Behind the answer a daemon may still run for as long as one write to
  the disk takes and the time that it is given to stop. Then none stands. Another session can join it meanwhile. What
  that one has asked is cut off with it, as by any stop, and its next request starts a daemon.
- Reason: the launcher was killed at the minute, and a copy that is cut off is removed by the next start, which begins
  from nothing. So on a disk that takes less than some 14 MB each second no start ever came to its end, and a second
  harness made it worse: it waited for the lock and then began the copy anew with what was left of its own minute.
- Who waits for a start hears why there is no daemon: the plugin's log and the text of `eidnara daemon` say that a copy
  is not finished. The notice in the harness says it from the third start on that ran out of its time in one process, as
  for any such start, and never where a start was refused because another one is at work (`lifecycle_busy`, `starting`).
  So a single slow first start shows no notice. That is the start's own notice; what a session lacks while the daemon
  is not up is told at the session's first request without the project's memory, at a checkpoint that failed, and where
  a status is asked for. The texts go by a copy that lies there, and one that was cut off does
  too, so they do not say that a start is at work.
- A look at the daemon says that, by `starting`. The writer of a copy holds a lock on the directory of the copies until
  its files are the current ones, and the look asks that lock. It read `stopped` before, with a start at work in the
  directories that README lets a user delete once the daemon is stopped.
- A launcher that hangs keeps the lock for ten minutes in place of one. It ends itself then, also where the harness has
  ended, and the plugin kills one that a signal has stopped.
- A start has a session of its own. In that of the harness, a closed terminal ended the copy, and Ctrl+Z held the
  launcher with its lock. So Ctrl+C ends the command that waits and not the start. A `stop` and a `restart` end with
  their caller as before.
- Rejected: to keep the files of a copy that was cut off. The model's weights are most of it in one file, so whole files
  would move the bound from 14 to 10 MB each second, and a part of a file has to be read and hashed again before
  anything can be added to it. To start the daemon behind the answer: whoever was told that none started could meet one
  later. To let the launcher ask its own clock alone: its minute begins behind the plugin's, by more where the disk is
  slow. To read the end of the plugin's pipe as the answer: a harness that ends early closes it too, and its start is to
  bring the daemon for the next one.
- Known limits: a `restart` is cut off at its minute as before, since it can have stopped a daemon. After a late copy
  the daemon comes with the next message, or at once where another start waits for the lock. A
  launcher that is still in that write when its ten minutes end leaves the daemon standing, and so does one that is held
  for longer than a quarter of a second between its last question and its answer. A service manager or a container that
  ends every process of a login ends a start as well.
- Evidence: `a child that may run late is answered for at the deadline, goes on, and is killed at its own time` and
  `a late start goes on when the terminal of its harness is closed` in
  `packages/opencode-plugin/src/shared/host-lifecycle/native-launcher.test.ts`, and
  `a_look_reads_starting_while_a_start_copies_the_files` and `a_start_that_hangs_ends_itself` in
  `crates/daemon/tests/lifecycle_cli.rs`, `a_start_that_was_answered_for_leaves_the_files_and_no_daemon` in
  `crates/daemon/tests/lifecycle_status_query.rs`, and `a_staging_is_live_only_while_it_is_written` in
  `crates/host-runtime/src/generation.rs`.

### D99. Version 2 of the portable contract was stated one landing ahead of its cases, once

`AGENTS.md` asks that a change to the names, literals or shapes of `docs/portable-contract.md` lands in one PR with
the contract crate and the case files. Version 2 (`reach`) broke that rule once. #1845 landed the document's sentences
and the crate's types. The suite's `reach` step, the provider of both versions and version 2's cases landed in the
next landing, #1887. A reviewer's finding on #1845 named the breach, and it was right. Two panels of three judges read
it; in each, two judges held that #1845 may land so and one held that it may not, for the missing cases alone. Taking
the two as one landing meant staging six finished pull requests anew, so the order was ruled: #1845 first, #1887
directly behind it, and no release cut between.

What held between the two landings: no build bound version 2, since the served versions were version 1 alone and the
gateway refused a `reach` line as the contract says of such a build; release 1 kept its manifest, its cases and its
pinned build byte for byte; no tag stands on a commit between the two.

What #1887 does about it: version 2's cases stand in `crates/portable-conformance/fixtures-version-2`, which the crate
names by `fixtures_version_2_dir()`; `AGENTS.md` names where each version's cases stand and keeps "in one PR" for
every later change; the contract says, in the section on the default branch's build, that its gateway serves version 1
alone. Since the gateway serves version 2, that section says that the build's served versions are 1 and 2.

What binds from here: each release that holds version 2's words holds its cases, and the release that first serves
version 2 names those cases in its manifest, or the ruling ahead of its tag says why not. This is one recorded
exception and no precedent. The entry on the product's tags below gives that ruling for them, behind the five tags that
serve versions 1 and 2 already.

### D100. A gateway serves Find and Read as two tools by a mode of its own, written by hand

- State: in force from 2026-12-26, in a build from source; its words on how many tools the mode lists, and on a tool
  that writes waiting for the contract's writes, have given way to D138 since #2680. The pinned build of release 1 lacks
  the mode.
- Choice: `eidnara-host gateway --tools '<bind>'` binds once from its launch and serves `memory_find` and `memory_read`
  over standard input and output. It speaks one revision of the Model Context Protocol, `2025-11-25`, and answers an
  `initialize` with that one whatever a client offers. Its methods are `initialize`, `ping`, `tools/list` and
  `tools/call`; any other, `server/discover` of the revision after it among them, gets the error for an unknown method at
  once.
- Reason for the revision: it has the `initialize` handshake, by which a server answers an offer it does not serve with
  one it does. A client that also speaks the later revision asks `server/discover` first and falls back at the error. A
  second revision is added when a harness is seen that needs it.
- By hand, over the `serde_json` that the workspace has: the mode's module has some 500 lines, about 400 of them code, the
  listing among them, and adds no package. Against it stood the crate `rmcp` 3.17.0 without its default features, with
  `server` and `transport-io`, on Linux: 70,257 lines of source, about 56,000 of them code, 14 dependencies that it
  always requires and 3 that `server` adds. With it `Cargo.lock` gains 8 names that it lacks, `rmcp` among them, and
  second versions of names that it has, such as `jiff`. The mode needs four methods of the protocol. It also needs a
  call's `arguments` as the text that the caller wrote, so that the contract's decoder judges a number and a repeated
  member as it does on a plain gateway's line.
- What tool access alone gets in this release: retrieval. A harness that can only call tools finds and reads memories of
  the one workspace its launch binds. Explicit memory, a tool that writes, waits for the writes of the contract. No tool
  binds, names a workspace or seeds.
- The result's form: a client may hand its model one form of a result alone, the text blocks or `structuredContent`, so
  each holds the answer whole with the sentence on the next step and the labels' lines. They stand as one member more,
  `next_steps`, in `structuredContent` and in the first block's JSON alike, and as blocks of their own. To leave
  `structuredContent` out was shorter; it stays, since a released page promises it as the same JSON as the first block,
  and a client that reads it alone would lose the answer.
- Known limits: the default of `--deadline-ms`, 5,000, is a working value. The two tools are no boundary against a
  harness that also runs commands as the daemon's user. The launch stands in the process's arguments, so another local
  user can read the workspace, the principal, the session and the directory from the process list, unless the host hides
  one user's processes from another. The handle, the daemon's key and the memory's text are not there. A server whose
  daemon is gone stays up until a Find or a Read asks something of the daemon. It answers that one `unavailable` and
  ends, and the harness has to start it again. A call that needs nothing of the daemon, such as a Find with no term or a
  refused one, does not show the loss.
- Evidence: `crates/daemon/tests/portable_gateway/tools.rs`, and the tool calls of `scripted.rs` beside it; the case
  files through the mode, 36 of the 49, 8 of them not served by any build of release 1, in
  `crates/daemon/tests/portable_build.rs`; and the servers that a signal ended in
  `crates/daemon/tests/portable_gateway_ended.rs`.

### D101. A memory switch in another spelling turns memory off at the daemon

- State: in force from the pull request that lands this entry.
- Choice: the daemon reads as `memory.enabled` set to `false` a value that is `false` or no boolean under `enabled` at
  the top level, under `memory.enabled` written as one key there, and under `enabled` inside `memory`. The names are
  compared without letter case, and `enabled` with or without its last letter. The user's file does so for every route
  opened afterwards, a project's file for that project. A `true` under another spelling sets nothing, but a top-level
  `memory` in other letters that holds anything but an object, `true` among them, turns memory off in the same way. A
  top-level `memory.auto_promote` that is `false` turns promotion off, and in a project's file a `memory.auto_capture`
  turns capture off so. Every other key at the top level or inside `memory` that the schema does not hold gets a warning
  and changes nothing, but in the user's own file it turns capture and new summaries off (D38). A file that is refused
  for another of its settings keeps its own no to memory, to promotion and to capture. A Bind behind any of them is
  bound and not refused.
- Reason: a mistaken off costs statements that can be said again, and memory that has gone out cannot be taken back
  (D38).
- Not taken: a warning alone. The file `{ "memory": { "enable": false } }` would stay served to every gateway, behind a
  log line that nobody has a reason to open. Every unknown key inside `memory` as off: a daemon with that rule that
  reads a newer product's file would lose memory at the first new key. A refused Bind: it would tell a host of the
  user's switch.
- Bound on the schema: a revision that has this rule names no other key that the rule would read as the switch or as the
  block `memory`, and a test named under Evidence fails where `assets/eidnara.schema.json` holds one. Such a key would
  turn memory off in each older build that has the rule.
- Known limits: `enabeld`, `memory_enabled` and any other spelling do not turn memory off. A plugin runs on a
  user's `enabled` that is no boolean and on a project's `enabled` that is not `true`, while the daemon withholds
  memory. The pinned build of the portable contract's release 1 follows `memory.enabled` alone.
- Evidence: `a_switch_in_another_spelling_turns_memory_off_and_never_on`,
  `the_other_keys_that_the_schema_does_not_hold_are_named_and_change_no_more_than_the_rule_says`,
  `the_products_switch_turns_memory_off_for_the_projects_its_file_covers_and_nothing_on`,
  `a_refused_file_keeps_an_opt_out_in_another_spelling`, `a_refused_file_keeps_its_no_to_promotion_and_to_capture`,
  `a_projects_auto_capture_as_one_key_turns_capture_off`,
  `a_key_that_names_the_memory_switch_and_is_not_it_is_warned_of` and, for the bound on the schema,
  `the_schema_holds_no_other_key_that_the_rule_reads_as_a_memory_switch` in `crates/daemon/src/config.rs`;
  `the_record_is_what_the_loader_reads_of_every_state` there, over `memory-switch-cases.json`; and
  `a_mapped_bind_serves_nothing_of_a_project_once_the_user_turns_the_product_off`,
  `a_mapped_bind_serves_nothing_of_a_project_whose_own_config_turns_the_product_off`,
  `a_mapped_bind_serves_nothing_of_a_project_once_the_user_writes_the_switch_as_enabled_in_other_letters` and, for the
  daemon's log, `the_daemons_log_names_the_key_that_turned_a_routes_memory_off` in
  `crates/daemon/tests/portable_gateway/memory_off.rs`.

### D102. A project's file defines no command

- State: in force from the pull request that lands this entry.
- Choice: `command` is read from the user's own file alone, in both plugins. The sanitizer that both loaders share takes
  the key out of a project's `.eidnara/eidnara.jsonc` with a warning, whatever its form, so a project's entry reaches
  neither OpenCode's commands nor the merge with the user's file. Eidnara's own commands keep their templates.
- Reason: OpenCode runs the shell lines of a command's template as the user, and an entry takes the place of a command
  of the same name. Since a session in a subdirectory goes by the file at the checkout's root, a file that the user did
  not write reached that session on three roads. A directory that the user owns and another user of the machine can
  write: the other makes `.git` and `.eidnara/eidnara.jsonc` there, and the look at the root's owner passes. A host
  with no `process.getuid`: the root is taken with no look. A directory made behind a clone, below a root that another
  wrote: no project file was read there before.
- Not taken: the key left in the project tier behind the look at the root's owner, which closes none of the three. The
  key taken out for a session below the root alone: a session at the root of a clone would still take it.
- Known limits: OpenCode itself reads the `command` entries of a checkout root's `opencode.json` and
  `.opencode/command/`, and runs the files of its `.opencode/plugin/`, for a session started below that root (seen with
  OpenCode 1.19.6). This record changes nothing of that. Commands that a team shared through the project's file go
  into each user's own file.
- Evidence: the review thread https://github.com/ahrav/eidnara/pull/1913#discussion_r5066592570;
  `a project's file defines no command, at a checkout's root and in a session's own directory, and the user's command
  stays` in `packages/opencode-plugin/src/config/index.test.ts` and `a command of the project config is none, so the
  host gets ours alone` in `packages/opencode-plugin/src/index-rpc-project-gate.test.ts`, each of which fails with the
  key left in; and the cases of `project memory switches` in the first file and in
  `packages/pi-plugin/src/config/index.test.ts` that hold a project's `command` of a wrong form.

### D109. A stopped Linux start can reuse a full generation check

- Choice: keep an advisory record of a completed full check beside the generation, keyed by the manifest digest
  and the directory's device and inode. An ordinary Linux start with a matching record checks every file's shape
  but defers only the two embedding asset hashes to first use. Restarts and misses still hash all files in both
  processes. No record authorizes a file to execute or load without verification. A rejection retires only the
  record, so a later full check can reject the same damage or repair it from an intact source if nothing protects
  the generation.
- Reason: the weights and runtime library dominate repeated reads at startup; older releases reject unlisted files
  in the generation itself, so the record is a sidecar they need not read.
- Evidence: ten paired stopped starts on one quiet x86-64 host, `74acda15f` against `c09df50c6`, with the two staged
  files' page residency checked before each start. The cold median went from 4.09 s to 0.53 s; the warm median
  went from 1.35 s to 0.53 s, with no slower warm start in those pairs.
- Cost: the first load still pays for the checks; a cold stamped start no longer warms those files for it.
  Same-size asset damage can now be reported at first use instead of at start. `idle` and a passing generation
  check do not promise that either deferred file was read on that start. The wire rule is in
  `docs/host-wire-protocol.md`, Section 7.6.


### D108. A message that waits in another project is kept for 30 days and not for seven

- State: in force with the pull request that adds this entry.
- Choice: an enqueue drops what waits unread in its own project and harness after seven days, and what waits anywhere
  else after 30. In its own queue the seven days hold only once a harness has asked that queue for work for an hour,
  with no day between two asks.
- Reason: the seven days were made for a queue that nobody can read, where no model is set or none answers. The drop ran
  over all projects, and only a session of the message's own project and harness is given it to read. So the last
  message of a project that the user left for a week was lost by their work in another one, though a model was there and
  had never been asked. A timer that runs `pi -p` each hour did the same while nobody was at the machine.
- The hour: a harness hands in the user's message first and asks for work behind it. Without the hour the first message
  in a project that the user comes back to drops what the same turn would have read. Since D70 and ticket #2134 the
  opening of a session asks first, so the hour can begin ahead of that message.
- The 30 days are those for which the store keeps the identity of a message that was read or dropped. A text that nobody
  asks for lies in the user's own store for longer by it. README says both numbers and names the command that drops it.
- Known limits: the asks are kept in the memory of the daemon, so behind each start the hour begins anew. No notice comes
  ahead of the 30 days. The number of losses goes by D134.
- Evidence: `work_in_one_project_leaves_what_waits_in_another_for_thirty_days` and the two tests behind it in
  `crates/memory-store/src/memory_capture.rs`.

### D114. A notice of OpenCode's that comes once waits until the one before it has had its time

- State: in force with the pull request that adds this entry.
- Choice: a notice that comes once goes through `inTurn` (`packages/opencode-plugin/src/shared/notice-turn.ts`). It
  waits until the notice before it has had its time, and one that OpenCode or a terminal did not take counts as untold.
  Each has to say how it knows whether the very thing that it tells still holds, and is asked at its turn, as are its
  words where they can change: a user who reads that nothing is kept, while capture is on again, takes their words for
  safe. An answer of the daemon that says nothing of a condition ends none. That messages were not read or offered is
  true until a later checkpoint of that session has them, also where the daemon's queue is empty. Where the model lacks
  more of a session's history than an earlier notice says that still waits, the later one alone is told. One that says
  where text goes, or that nothing is kept, goes ahead of the others that wait. There is one queue for the process,
  since a notice without a session reaches every terminal of it, whichever directory it is about. A plugin's instance
  that ends takes its own notices out of it, untold. A run draws no toast, and a server none while no terminal is
  connected to it: that of `opencode serve` or `web`, an editor's or the desktop's. So there the word that capture came on
  again, and the one on a settings file that cannot be read, stay untold, with one line in the log, and what the daemon
  answers a call of capture goes to the log alone.
- What does not wait: the answer to a command, the word on a request that waits for a summary, the word on a request
  that the provider refused as too long, and a daemon that did not start, also at the hello of the first terminal. Each
  is about what the user does at that moment, or replaces an earlier word of its kind. Nor does the count of messages
  that capture gave up on (D134): an instance that ends would take it along. It takes the place of the notice that
  stands, as before this entry. The next notice in the queue leaves each of them its time, and so does the short word on
  a rule stated again, which goes to all terminals where that of the session does not answer.
- Reason: OpenCode's terminal shows one notice at a time, and a newer one takes the place of the one before it with no
  word to the sender. Several of Eidnara's can come within the first seconds of a session, and it noted each as told. In
  a model with two notices within ten seconds and OpenCode open for ten minutes on the mean, 49 percent of them stood
  for the twelve seconds that a reader needs, and 98 percent do in turn; with five it was 19 and is 91. With OpenCode
  open for 30 seconds on the mean two notices go from 30 to 50 percent, and most of the others come at the next start.
  The queues of the model are made, so the numbers say which rule is better and not how often a user meets it.
- Rejected: twelve seconds in place of twenty while another one waits. It loses more of them than it brings forward.
- Known limits: Eidnara asks nothing anew at a notice's turn and goes by the daemon's latest answer. A file that was
  mended with no request behind it is still said to be broken. OpenCode does not say whether anybody saw a notice, and
  `opencode run` draws none, so one can count as told that nobody read. A notice that does not wait still takes the
  place of one that stands, and so do OpenCode's own errors and the notices of another process, which nobody tells
  Eidnara of. A warning about the configuration that the terminal's own plugin shows at its start, and the warnings that
  go into a session where no terminal takes them, know nothing of the queue. The fifth of five notices comes after 80
  seconds. The daemon says once as well, to a call with a user and to one without, that a rule was stated again that the
  user had taken out of memory. That notice waits, and where its instance ends meanwhile, the log alone has it. Pi
  writes each warning below the one before it, so it has no queue.
- Evidence: `packages/opencode-plugin/src/shared/notice-turn.test.ts`, and the tests of the turns in
  `packages/opencode-plugin/src/hooks/context/hook.test.ts` and
  `packages/opencode-plugin/src/index-startup-notices.test.ts`.

### D115. While the daemon is not up, the plugins say so by what a failed call says of it

- State: in force with the pull request that adds this entry. It adds to D41, D84 and D105. Since #2344 its limit of one
  notice a session holds no longer: an outage is told anew once the end of the one before it was told.
- Choice: *not up* is a failed call that the transport reads as `starting`, or as `absent` where no route of the
  session stands. Pi's footer, OpenCode's toast, a notice on the first request without the project's memory, one on the
  first that has it again, and `/eidnara-status` go by that. Neither plugin keeps a state of the daemon's start. A call
  that the daemon had and that was lost behind it says nothing of a start, since the daemon can hold what was sent. A
  pass that got no answer, also one lost so, has notices of its own: on the request, and on the first that is served.
- In OpenCode a request that has the daemon's last output once more is told so where that output holds the memory of
  then, and as one without the memory where it holds none.
- A status asked for where the session has no route waits two seconds, a working value, and says in OpenCode by a toast
  that the daemon is still starting. A dialog there took the message that the user typed meanwhile.
- Once a drain of memory capture has its answer, Pi's footer says "unconfirmed" and no longer that the daemon starts: it
  is up then, and the checkpoint that failed is still not accepted.
- In OpenCode the two notices wait for their turn (D114). Each is told while the session's latest request has ended as
  the one it tells of: a first one that still waits is dropped once the daemon has answered a request of the session,
  and the second comes only behind a first that was shown. Where none of Eidnara's terminals that show the session
  takes one of these words, OpenCode's own toast has it, which every terminal draws.
- Reason: in a first start that was held, a status answered after 15 seconds as a dialog, and a message typed a minute in
  went into it. With the change the status came after 2.1 seconds and the message reached the provider. One run each.
- Rejected: a new reader of the start's state in the transport. The client says whether a route of the session stands,
  and the error says the rest. To say that typed text is handed in later: a timer makes the checkpoint again for 30
  minutes behind the latest failure at the most, a route that the daemon answers makes it again whenever that happens
  but for one minute behind such a round that left a session waiting, and a close makes it once more. The toast
  promises nothing of it.
- Known limits: "still starting" is also said where nothing starts a daemon, as for one that `host.connection_file`
  names and that was stopped, and of one that refuses a session without a route as busy. The first status of a session
  beside a daemon that needs more than two seconds is not waited for. Where toasts are turned off, a terminal that has
  the status's answer and is slow to handle it can still open its dialog late: the frame carries no deadline. The toast
  on capture is worded from the failure that began the outage and from whether the session has a route at the toast's
  turn. So a toast that waits can name a start that has ended; and where the failure said only that nothing answered
  and a route stands by its turn, it has the general words and not those of a start. Where a start is refused for a
  reason that stays, the daemon's last output goes out without the memory, and none of these words says so beside the
  one on that start. A notice can be missed; `/eidnara-status` and the doctor say the same at any time.
- Evidence: `packages/opencode-plugin/src/hooks/context/hook.test.ts` and `command-handler.test.ts` beside it,
  `packages/pi-plugin/src/daemon-still-starting.test.ts`, and the two runs in the pull request.

### D117. A fact of the summary that the next run reads again is left to that run

- State: in force with the pull request that adds this entry.
- Choice: the facts beside a summary are judged as one set first, as before. Of a set that passes, one that cites a
  message behind the last history_segment that stays is left out alone. A run outside of an emergency leaves the last
  history_segment to the next one where it ends close to the end of the chunk, and that run reads its messages again.
- One that cites a message on each side of that end does not wait: it is lost, since no run reads both once more. Of
  the 41 facts that are left out in the known answers below none does so.
- Reason: such a fact took all others of the answer along, and those cite messages that no run reads once more. Of 268
  known answers the reader takes 233, and 55 of these have facts and such a last history_segment. 19 lost all their
  facts by it, 144 facts, of which 112 cite nothing of it. That is counted by a port of the rules, with the number of a
  citation taken for the one of its message.
- A citation that names no message, or a place that its message has not, refuses the set as before, also in a fact that
  is left out.
- Who gains: the facts go to the memory reviewer, and only where the owner of a project has recorded an authority for
  its memories. An ordinary installation sees nothing of this.
- Evidence: `a_fact_that_cites_behind_the_kept_segment_is_left_out_by_itself` in
  `crates/daemon/src/history_summarizer_citations_golden.rs`.

### D123. A model reads a space where a tool has printed a control character

- State: in force with the pull request that adds this entry.
- Choice: each ASCII control character but a tab and the ends of a line is one space in the text of a session's summary,
  in the count that decides whether a summary is due, and in both requests of a memory review. A terminal acts on them,
  and a model gets nothing from them. One byte takes the place of one, so no citation moves.
- Known limits: a summary that the daemon has asked for when an update stops it is checked behind the update against the
  text with the spaces. A fact of it that cites such a character, or that stands at the cut of a full request, can be
  left out, once. The summary stays.
- Evidence: `a_control_character_of_native_text_is_a_space_in_the_chunk` in
  `crates/daemon/src/history_summarizer_chunk.rs`, `the_count_of_a_chunk_reads_the_text_that_the_chunk_shows` in
  `crates/daemon/src/lib.rs` and `both_stages_of_a_review_read_a_control_character_as_a_space` in
  `crates/daemon/src/memory_reviewer_switch_tests.rs`.

### D116. An older message loses whole reminders of the harness and of plugins, and nothing else

- State: in force with the pull request that adds this entry.
- Choice: ahead of the newest messages, twice as many as `protected_tags` says and so 40 by default, the daemon takes
  each whole `<system-reminder>` out, for the session's own model. It does so where a request's beginning is written
  anew, while Eidnara folds, and in no subagent's session. Every other request repeats the cuts that stand. Its opening
  tag begins a line and its closing tag ends one. No other text of a plugin goes. In doubt nothing is cut: a reminder
  costs tokens, and a word of the user that is missing can be a rule.
- What leaves a doubt, so that the whole text stays: a code fence, a line that opens like another tag, or a first line
  in square brackets, since the text can hold a paste or a file; tags of reminders that do not come in plain pairs; and
  a text of which the store would keep something else than was cut, as one with a secret in it, or one that is too long.
  What an editor attached is not looked at.
- What was before: a reminder, a directive and six known notices were cut wherever they stood. "Why do I see [EDIT
  ERROR - IMMEDIATE ACTION REQUIRED] here? From now on use tabs." was sent as "Why do I see" from then on.
- A cut is stored and stays as it was made. So the provider's cache holds, and a word that an earlier build cut does not
  come back in that session. Where a message is edited, the cut of the edited text goes, and the pass that sees the edit
  makes no new one in the message.
- Rejected: to cut the directives and notices of plugins by their first words. Two forms were written, and reviews found
  the user's words cut in both: such a text has no end of its own, so nothing tells it from what the user typed below.
  To make the old cuts anew behind a new head: a review found four faults in that.
- How often: no marker stands in 534 texts that people typed. With one laid into each of them by ten forms, a word of
  the user went in 2,671 of 5,340 by the rule of before and in none by this one. That count was made outside of the
  repository, by a copy of the two rules in TypeScript, and no test here repeats it.
- Known limits: a user of a plugin that posts directives and notices pays for them until a summary takes their messages.
  What stands between the two tags of a reminder that the user pasted bare goes with them. A harness can wrap what its
  user types while the agent works into a whole reminder, and that goes too, as it did by the rule of before. By their
  public sources Claude Code does so, which asks Eidnara for tools alone, and OpenCode did until June 2026; its release
  1.19.6 does not. Before a harness that wraps gets folds, this rule has to be looked at anew.
- The plugin takes the same blocks out of what it hands in for memory. The two read some texts that nobody types in two
  ways: a closing tag spelled with a long s, which the daemon alone takes for one, a marker inside of a reminder that
  stands within a line, and a notice that is no directive with such a reminder in it.
- Evidence: `an_older_message_loses_a_whole_reminder_and_nothing_else` and `a_notice_ends_where_the_plugin_ends_it` in
  `crates/daemon/src/chunk_text.rs`; `a_cut_is_made_once_and_only_where_the_store_keeps_it_whole`,
  `a_row_of_opencodes_differs_by_the_reminder_alone` and
  `an_edited_text_is_cut_anew_behind_the_pass_that_sees_the_edit` in `crates/daemon/src/transform.rs`;
  `handler_emergency_rerun_serves_an_edited_message_as_it_is` in `crates/daemon/src/lib.rs`.

### D110. Setup fetches the Pi that Eidnara summarizes with, and its publishers are looked at each day

- State: in force from the pull request that lands this entry.
- Choice: where a file of a user's Pi or of its Node.js is not one of a pinned release, `eidnara setup` fetches both
  for the daemon by the user's yes. `release/pi-runner/` holds a `package.json` and a `package-lock.json` that name each
  package by its version and its SHA-512 in npm's registry, and the user's own npm lays them with one `npm ci` in a
  directory of its own. Setup compares each file with the manifest of the release ahead of giving the directory its
  name. A Pi session names its own Pi to the daemon at a start where that one fits, else that directory, and the daemon
  copies each file only by its digest. No package of Eidnara holds the two, and nothing but setup fetches them.
- Reason: Pi brought a release every 3.9 days on average from 1.0.0 to 1.10.0, so a pin of the user's own Pi is out of
  date within days. Before this, whoever had another Pi and no copy from before had no history folded.
- A session knows its own Pi by the releases alone, and those do not show that a file of it is another one, as in a
  Node.js that a distribution built. The daemon refuses such a Pi, and what was fetched for just that case would never
  be named. So setup, which has looked at each file, notes beside what it fetches which Pi that was, with the first file
  that is another one and what the release has in its place. A session on that very Pi under that very Node.js names
  what was fetched for as long as that file is another one. Once the user has mended it, his own Pi goes first again,
  and the next setup takes the note away. To name what was fetched ahead of every Pi was a first form: one damaged file
  in it would have taken the summaries from somebody whose own Pi works.
- Which Pi a session names is decided in one function of the plugin, in
  `packages/opencode-plugin/src/shared/runner-offer.ts`, and setup and doctor ask that same one. The plugin's log says
  once in a process which one it was, and why the user's own was passed over.
- Not taken: the two inside a package of Eidnara. Pi's bundle holds a sign-in client whose terms have other programs
  bring their own, 121 packages would need their notices, and what is on npm cannot be taken back.
- Not taken: a fetch of our own by `npm pack`, with an unpacking behind it and a hand-over by the launcher. It took some
  1,200 lines more, a launcher that ran ahead of the question, and a search for a Node.js where the registry has none.
- The lock has no `resolved`, since npm asks the registry of an address there and not always the user's own. Node.js
  comes as npm's `node-linux-x64` and not as the archive of nodejs.org: one registry, one proxy and one set of
  certificates serve both. Its program is the file of nodejs.org byte for byte. 61 MB of that package are headers that
  nobody reads; npm has no way to leave a part of an archive out, so the question of setup states the whole.
- The duty that comes with it: once a day somebody looks at the security page of nodejs.org for the release line that
  is pinned, and at Pi's changelog. A fix that a summary's call can meet is out in a release of Eidnara within seven
  days, counted from the publisher's date, and the page of that release names it. The maintaining
  session looks (`AGENTS.md`, Ownership).
- That release takes the affected ones out of the lock and does not only add a new one. The daemon runs no copy that
  the lock does not name, and goes on with one that it does name. Each digest covers Pi and Node.js together, so a fix
  of Node.js retires every copy of Pi.
- Known limits: x64 Linux alone. The fix reaches a user who installs that release and runs setup again. Until then
  a daemon of that release folds no history of their Pi sessions and sorts none of their memories, unless their own Pi
  is the new pair, and the session says so. A registry that repacks a package is refused. A launcher that is a script of
  the user's own does not show which Pi it runs. Setup can note nothing for that one, and setup and doctor take it that
  a session names what was fetched. The plugin's log has what it named.
- Evidence: Pi's changelog, for the pace of its releases. For the copies,
  `a_start_takes_any_pinned_copy_of_the_harness_that_is_whole` in `crates/daemon/src/bin/eidnara_host/serve.rs`;
  for the fetch, `packages/cli/src/lib/pi-runner.test.ts`; for what a session names, "what setup fetched" in
  `packages/opencode-plugin/src/hooks/context/module-transport.test.ts`.

### D124. A notice that comes by itself has 75 words at most, and one cause gives one notice

- State: in force with the pull request that adds this entry.
- Choice: where nothing is wrong, no notice comes by itself. Where something is, each cause has one notice, and none
  has more than 75 words. A text that is longer loses its less important sentences, by a rank that each has, and says
  that Eidnara's log has the rest. The log has all of it. What stays is the first cause and what the user can do
  against it. Of several ways the first one stays, so that is one that sends no text past a gateway: for Bedrock in Pi
  the variable that leads the daemon through it, which keeps the summaries, and else to go without a summarizer.
- Once a sentence finds no room, none that is less important is shown, however short it is. Else a user behind a gateway
  could read of the way past it alone, since that one is shorter than the way through it. The first cause and the steps
  against it always have room, which a test holds over the texts of both plugins.
- Where the daemon of before an update still runs, the notice names one step, to stop it, which serves each update. The
  log, the statuses and the daemon's own commands say when a restart does.
- Two causes stand in one notice where both fit with their steps. Where they do not, the second one waits and has a
  notice of its own behind the first.
- A daemon without a copy of the harness, whose calls would lack the key as well, is one notice with both steps. A user
  who read of the copy alone would start again and only then read of the key.
- Reason: OpenCode shows a notice for twenty seconds, which is some 75 words at four words a second. Of 177 texts that
  the two plugins made in a count of their cases, 62 were longer, the longest with 138 words.
- What it leaves alone: a dialog, which stays until it is answered; the answer to a command; OpenCode's list of
  settings that Eidnara passes over, which names up to five; and the list of the rejected memories that a user has
  stated again, which has an id for each, since the command that brings one back takes it.
- Known limits: a path or a model's name counts as one word, whatever its length. A daemon's reason for a failure is
  not cut. A key that turns out to be missing behind the notice on the copy is told at the next start. A log that
  `EIDNARA_LOG_LEVEL` turns off, or keeps for errors alone, does not have what a notice leaves out.
- Evidence: `packages/opencode-plugin/src/shared/notice-limit.test.ts`, which makes each notice in its cases for both
  harnesses, `packages/opencode-plugin/src/index-startup-notices.test.ts`, and
  `packages/pi-plugin/src/index-home-directory-notice.test.ts`.

### D131. What the campaign rsw-mem1 shipped, and what it left behind

- State: in force. The owner closed the campaign on 2026-12-28 at 23:14Z.
- Shipped is what stands on `main` and in the seven releases from `contract-release-1` to the one cut from a932e6fb7. Each
  change has its review rounds and its limits in its own pull request.
- Not shipped is a stack of 94 commits that lay ready for the eighth release. Its Rust suite and its end to end
  run had not ended, and half of its reviews had. Nothing of it counts as a result. In it are: a check of the folder
  behind the opened route ahead of a delete; a store that is kept where a shell says `NODE_ENV=test`; fewer words lost
  beside a section sign; a fetch of the daemon's own Pi by setup; a delete of one Pi session's data; a session read for
  memory that ended without the daemon; a rule that comes back to its own session behind a summary; the daemon's model
  calls in the status; pictures counted by their pixels; and one act that marks all memories of a project.
- Tried and left: summaries that stay behind a compaction by the harness. Neither harness says for certain what its user
  took back, and what was taken back must not stay to be found.
- Choice: the pieces go on as ordinary changes of this repository, one by one, each with a run of its own. The first are
  those that cure a fault that users of the last release have.
- What the campaign measured about memory stays in its own records, apart from what was shipped.

### D132. A rule comes back to its own session with the summary that takes its message

- State: in force with the pull request that adds this entry.
- Choice: a session's block leaves out what was captured from its own messages. Where Eidnara composes m0 behind a
  summary, it asks the Kernel once which lasting statements of this session come from a message that does not stand in
  the window behind the message that the summary ends on. Those have a line in the block. The pass knows the answer at
  that moment and at no other: the end of the summaries that go into this very m0 is in hand, and so are the messages
  that go out behind it.
- Reason: every other session of the project was shown the rule, and the one in which it was said was not. There it
  was gone with its message, unless the summary happened to repeat it. And the summarizer is asked to leave standing
  rules out of a summary.
- Beside m0 the store keeps the ids of these statements. Each later pass reads those and no other. One that was
  withdrawn, or corrected, changes the block in that very pass, as any other line does. A pass of a session with none
  in its block asks nothing.
- Their room: a quarter of the block's budget at most, inside it. The budget is a bound that somebody chose. Work in
  progress gives way first and then the last statements, which is the order in which a full block pays for any new
  line. A line that finds no room is passed over, so a shorter one behind it can stay.
- They join where m0 is shorter than 256 KiB with them, half of what the store keeps in one text. A copy of the session
  scans m0 with all that stands beside it, escaped as JSON. From there on the pass goes as for a session without such
  statements, so a summary that can stand behind the m0 of before does, and the request is served.
- Only what is to last comes back. A block heads open work as work from earlier sessions, and the agent would begin
  anew what this session has done.
- A statement that is stored behind the summary of its message comes with the next one, since each summary asks for
  all that is not sent.
- The walk tests no visibility, so what it finds is read by pieces of 64 ids until 64 statements that a block may hold
  are in hand. A session records much that is for the search alone, and with one piece a rule fell out of the block once
  64 of those were newer.
- Where the walk fails, the statements that stood are read by their ids and judged by the messages that are sent, for
  250 ms more at most. Where that fails too, or the reads of what the walk found, the block keeps what stood there. A
  failed look at the ids at the head of a pass does not prove that a statement still stands, so the pass goes as with
  any read of the memory that fails: m0 has no memory in it for that request, and has it again with the next that can
  read. Where such a pass composes m0 behind a summary and that question succeeds, the block has them at once.
- Rejected: to read these statements at the head of the pass, with the common read. That was built, and it came back
  from review more than once. The end of the summary and the messages that are sent are not known there, so the read
  had to guess which statements would join, keep room for both guesses and carry both through a wait for a summary.
  Most of the findings were places where the guess and the answer did not agree.
- Rejected: to hide a rule whose message the user undid. Undo changes the conversation, and the memory of the project
  keeps the rule and shows it to every other session. README says what ends it.
- Cost: a summary that takes the message of such a rule writes m0 into the cache once more. All summaries are then
  rendered in the history's budget, as at each composition of m0. So an old one can be shortened, or go out for the line
  that tells of it, one or a few summaries sooner than the pressure of m1 would have done it. The question walks the
  decisions of the project's scope, newest first, 8,192 of them, and takes 250 ms at most with the reads behind it. The
  walk's own statement took 5 to 8 ms at the median over 4,000 decisions, in SQLite alone and on an ARM host. No
  measurement in the daemon exists.
- An earlier release that goes on with such a store reads no own statement. Its first pass in a session that Eidnara
  folds sees another revision than the stored one, and composes m0 without them.
- Behind a compaction by the harness itself (`/compact` in OpenCode, or where Pi compacts by itself) Eidnara's
  summaries of the session are deleted, and a rule whose message went with it is in neither place until Eidnara's next
  summary. With `compaction.enabled` set to `false` it stays out of its own session. A session that has no summary yet
  asks nothing either, so a rule that the user has just undone there does not come into the block.
- Known limits: a statement stands for a whole message alone. One from an answer to a question, a comment on a line,
  the line of a command that runs in a subagent or a piece of a long text stays out of its own session. Of rules that find no room in the
  quarter no line says that a search finds more. Their lines carry no day where the block lists a file. A walk that
  does not come to an end in its time finds nothing new, at each composition of that project. A return to a branch
  above the same summary can send a message again whose rule stands in the block, until the next composition. A pass
  that a lineage check defers replays the block as it is stored, with these lines as with all others.
- Known limit, for every statement of the project: a pass goes by one read of the memory. What is erased, retired or
  corrected while it works, up to some three seconds in an emergency, can go out with that request. The next one is
  without it.
- Evidence: `a_sessions_own_statements_come_into_the_block_with_the_fold_that_takes_their_messages`,
  `a_statement_is_left_out_until_a_fold_finds_its_message_gone`,
  `a_rule_that_was_corrected_in_its_session_comes_back_in_its_new_words_alone`,
  `more_own_statements_than_a_quarter_of_the_budget_bring_the_newest_and_move_nothing_later`,
  `an_own_statement_keeps_its_line_behind_many_that_are_for_the_search_alone`,
  `a_look_that_fails_goes_on_with_the_own_statements_that_stood`,
  `the_reads_behind_a_look_for_own_statements_end_by_its_time`,
  `an_own_statement_that_the_store_has_no_room_for_fails_no_fold`,
  `a_summary_behind_a_long_m0_goes_the_way_it_goes_without_an_own_statement` and
  `work_in_progress_and_the_parts_of_a_message_stay_out_of_their_own_session` in
  `crates/daemon/src/pi_native_serving_tests.rs`;
  `a_failed_question_for_own_statements_keeps_what_stood_and_a_failed_look_at_those_withholds_the_read` in
  `crates/daemon/src/transform.rs`; `a_sessions_own_statements_take_the_place_of_work_and_then_of_the_last_statements`
  in `crates/daemon/src/canonical_memory.rs`; `an_emergency_pass_records_the_set_that_its_answer_has_and_no_other` and
  `an_emergency_pass_whose_rerun_has_no_block_records_none` in
  `crates/daemon/src/use_outcome_writer_tests.rs`.
- Changed by the pull request that adds this line: the ids of statements that had a line and have since been replaced,
  marked stale, disputed or taken out stay beside m0 too, up to the bound of the block's section that tells of them, and
  a pass asks what became of those. Two sentences of this entry change with it: a later pass reads the kept ids and asks
  for the head of each changed one, and a pass of a session with none in its block asks nothing only where it keeps no
  changed id either.

### D133. Pi's plugin notes where a session's file is, and what is stored goes on a typed yes once it is gone

- State: in force with the pull request that adds this entry.
- Choice: at the end of a turn the plugin notes the session's id, the project and the path of Pi's file, as Pi has it
  and behind its links, and the name that the session goes by, where it has one, in one small file for each such place.
  `/eidnara-forget` shows the sessions of the project whose file is gone from each noted place, and sends
  `session.delete` for one of them behind a typed yes. A session that goes by a name passes over what another name noted
  in this project where its own name noted the same session too, and is shown no such session where it did not; a note
  with no name counts for everybody.
- Reason: Pi removes the file of a deleted session and tells no extension. The daemon cannot make the list: it knows no
  file of Pi's. And an id that is missing from one directory says nothing, since Pi has a directory for each folder that
  it was started in, and `--session-dir` and `--session` name others.
- What is deleted does not come back, so a session that can still be in use is not offered. That is one with a place that
  cannot be looked at, with a note that cannot be read, or with a place in another project: the daemon deletes most rows by
  the id alone. An id that begins with `ses` or `gw-` is neither noted nor offered, since Pi takes any id by
  `--session-id`, and those of OpenCode (`packages/schema/src/session-id.ts` of 1.19.6, line 5) and of the gateway
  (`crates/portable-gateway/src/identity.rs#internal_session`) begin so.
- Where the user's configuration names the daemon, the command deletes nothing: data folders that share a daemon do not
  see each other's notes. A list that they share was turned down, since it would be one more store to keep whole. Nor
  does it where the run could not read the user's file, since it cannot know whose sessions to show.
- The call waits for its lane, for the daemon and for its route behind the yes. So the transport asks the command in the
  moment ahead of each send whether the files are still gone and the notes are the same. A no sends nothing.
- Never by itself: a file that was moved, and one on a disk that is not mounted, look like one that was deleted, and each
  question says so.
- A claim would hand what waits of such a session to a model before the command can be typed. So with a screen and no
  named daemon, what claims first in an opening, its timer, a prompt, a run or a compaction, looks first. Behind an
  untold one it says so and claims nothing, and nothing is read until a prompt has come behind that notice; that prompt
  marks the sessions told of, for the name it goes by, where a summarizer model is named. A run that an extension starts
  with a message of its own (type `custom`) is no prompt; one from `pi.sendUserMessage` counts. A yes takes that
  name's mark with the notes, and so does an opening or a turn's end of a session that has its file again (#1324, the
  cases of a session that was deleted in Pi in `packages/pi-plugin/src/index-session-release.test.ts`).
- Rejected: to note a deletion that the daemon did not take and to send it again later, as OpenCode's. Nobody looks by
  then, and the session can be back in use. The user sits at the command, so he hears whether it is confirmed, and can run
  it again.
- Known limits: a session that was deleted ahead of the release with this has no note, and the command says so. One with
  `--no-session` never had a file, and its text stays. A note does not say which daemon had the session. The notes have
  no bound of their own. A Pi that has the
  session open goes on with it, and its next request stores the session anew: README says what the user does then.
- Evidence: `packages/pi-plugin/src/commands/eidnara-forget.test.ts`,
  `a_session_whose_file_pi_removed_is_deleted_by_the_command_and_by_nothing_else` in
  `packages/pi-plugin/src/turn-end.test.ts`, "a deletion asks its caller in the moment ahead of each send" in
  `packages/opencode-plugin/src/hooks/context/module-transport.test.ts`, and the release check
  `packages/e2e-tests/release-checks/deleted-in-pi.ts`.

### D134. What capture gave up on stands in the status for a week, and two answers carry it

- State: in force with the pull request that adds this entry. It adds to D108 and D114.
- Choice: the daemon keeps one count of the messages that it gave up on, with the times of the first and the last. The
  status of every client names it for seven days behind the last loss and the last answer that carried it to a user. Two
  answers that a user sees carry it, a day apart at least, and one answer that only a log sees.
- Reason: the daemon forgot the count with the first answer that carried it. Where the terminal closed just then, or
  OpenCode refused the toast, the user heard nothing. In a web page, the desktop or an editor no toast comes, so the log
  of the plugin alone had it.
- The second answer is for the terminal that closed at the first. A process that has shown the count passes the second
  one over, by the count and the time of the last loss. So a user with one open terminal reads the notice once, and one
  who opens a new terminal each day twice at most.
- Rejected: to keep the count until a client says that a user saw it. That was built. No client knows it: a socket that
  took a frame, a toast call that ran out of time and a status that a dialog reads anew all counted as seen. Two
  terminals, a late word and one that comes twice each needed a rule of their own.
- Rejected: an interval in each plugin process in place of the daemon's. A script that runs `pi -p` each hour would print
  one loss at each run.
- Cost: the status names for some days what the user has read. The text has the days of the first and the last loss, so a
  new loss shows.
- Known limits: the count is one for all projects, harnesses and principals of the account. The daemon that starts next
  reads the count and its times from the rows of the queue that were given up in the last seven days. It does not know
  which answers carried it, so its status alone names that count, and it cannot say how many waited for their own session
  or elsewhere. An older loss falls away at that start, also one that no user was told of. The rows of a session that
  the user deletes leave that count.
- Evidence: `what_was_given_up_is_kept_for_a_week_once_a_user_was_told_of_it` in
  `crates/memory-store/src/memory_capture.rs`, and the tests of "gave up on" and of "a loss" in
  `packages/opencode-plugin/src/shared/memory-capture-native.test.ts`,
  `packages/opencode-plugin/src/hooks/context/hook.test.ts` and
  `packages/pi-plugin/src/index-session-release.test.ts`.

### D125. Eight failed tries in a row at a session's summary are told once, whatever the cause was

- State: in force with the pull request that adds this entry.
- Choice: where eight runs of the summarizer for a session in a row gave no summary, the terminal says so once in that
  session, with `/eidnara-status` for the cause and what helps. One rule stands for all causes, also for one that
  nobody has a name for yet.
- How long *once* holds: for as long as the plugin's process holds that it told. OpenCode's holds it for the last 1,000
  such sessions. Pi begins a new runtime at a reload, a resume and a switch, so a session that is opened again is told
  again while the row lasts. The daemon has the count, and no plugin tells it what a user has read.
- Where: in OpenCode the terminals that show the session, or else the others by words that name no session as theirs. A
  server without a terminal of Eidnara's plugin leaves it untold, since OpenCode takes a toast there also where nobody
  is. A notice that waits for its turn is dropped once the daemon says that the row has ended.
- Why eight: where a failure counts for the part, a run differs from the one before it, by other examples from the
  third on and by a shorter part from the fifth on, so a user has nothing to do yet. Behind the eighth nothing new is
  tried. With a minute between two tries the eighth comes some eight minutes behind the first, and where the cause has
  no name some half an hour, by the waits of D78. A shorter failure of a provider stays untold.
- What counts: a run, however many models of the chain it asked. The store's list of the last eight firings has an entry
  for each model, so with two models it can show no more than four runs. The count is therefore a number of its own in
  the record that such a run leaves. An earlier release reads past it, and a row that such a release wrote counts from
  nothing.
- What does not end the row: the note that takes the place of a part. It is no summary, and with a content filter it
  comes behind five runs, so the user would hear nothing while one part after another leaves the request.
- What it leaves out: a daemon without the key or without a copy of the harness, which the terminal has told of by
  then, and a run that gave way to an edit of the session or to a restart of the daemon.
- Known limits: a provider that is down can bring this notice and the one on memory that is not read, since each is
  another loss. A request that is full before the eighth try and waits says so by a notice of its own.
- Evidence: `a_session_keeps_failing_behind_eight_runs_that_failed_in_a_row` in
  `crates/daemon/src/history_summarizer.rs`, `a_pass_says_whether_the_session_keeps_failing_as_it_answers` in
  `crates/daemon/src/lib.rs`, and the tests of "keep failing" in
  `packages/opencode-plugin/src/hooks/context/hook.test.ts` and
  `packages/pi-plugin/src/transform/pi-delivery.test.ts`.

### D135. What the portable memory interface campaign decided behind its first release, as of its cycle 83

- State: in force. Written on 2026-12-31 for the close of the campaign's cycle 83 on 2026-12-30, with `main` at
  48b334984. The campaign runs on; the next entry of this kind is D136, which takes the place of the sentence on a
  message that capture refuses (#2560).
- Choice, beyond D24:
  - **Version 2 grows beside version 1.** A build of `main` serves both. The pinned build and each case file that
    release 1 published keep their bytes; the release's file has gained its `install` member and entries for cases
    that the pinned build does not serve.
    Most of what only a build of `main` serves stands in a section of its own in the contract; Bind and Deployment hold
    further differences from the pinned build.
  - **What was captured under a person's name is found and read under that name alone,** and through the gateway by a
    version 2 binding of that name: a version 1 binding is served none of it. What was captured with no name set
    belongs to the project, and any of its sessions, named or not, can be given it. A message that capture refuses,
    because its session is captured under another name or under none, can still be captured under that one later
    (#2560, open at this close). An operator's export of the workspace can hold both; what an export leaves out stands
    in the README.
  - **A host's own records stay the host's.** On `main`, outside the gateway's tool mode, Eidnara ranks what the host
    sends with a question and keeps none of it.
    For a source that may be pointed at and not kept, the contract has it hold a pointer with what the host permits, and
    has the host show a reader no result of it before the host's own fetch of the record has passed for that reader.
  - **What a user lists as not to be kept is taken out ahead of a store and of a summarizer's request,** and is not
    cleaned up behind. The README names what this version still keeps of it.
  - **Whether a feature earns its place as a default is to be decided by a comparison** with the harness alone and with
    a plain lookup, whose thresholds are set ahead of the first run that counts. No such run stands at this close: the
    defaults of today were set without one.
- Reason: each is a choice between two forms that the code would both allow. Of the second, for what was captured under
  a name, and of the third and fourth, the one that is taken would rather leave out a memory that somebody could have
  used than show one to a reader that it is not for. The first is taken so that a client written against release 1
  goes on unchanged. The fifth is taken so that a default rests on a measured benefit and not on a belief.
- What was tried and dropped: a run of the comparison that was started on 2026-12-31 was ended and is no run of record,
  since its arm for Pi could take a failed attempt for a turn's answer. The cure is a change of that program, and the
  run is made anew behind it.
- Evidence: `docs/portable-contract.md`; the parent specifications #1324 and #2032, and beside them #1622 (identity and
  isolation), #2021 (retention classes), #2433 (a source that keeps a pointer) and #2027 (the comparison), each
  open at this close; the isolation target `crates/daemon/tests/portable_isolation/`; the tests
  `a_block_marks_the_lines_that_are_kept_for_its_own_reader_and_no_others` and
  `a_wrapup_shows_the_summarizer_no_text_of_a_listed_tool` of the daemon; `docs/evaluator.md`; #2568 for a first change
  of that arm, behind which it still took the first end of a turn.

### D136. What the portable memory interface campaign decided between its cycle 83 and its cycle 104

- State: in force. Written on 2026-12-31 for the close of the campaign's cycle 104 on the same day, with `main` at
  decead2c2. The campaign runs on. Its words on a summary's run behind a session that somebody left are narrowed since
  #1324: the run goes on for 120 seconds behind the close of the session's last route and is cancelled then, where no
  route of the session stands, and the next pass begins it again. 120 seconds lie above the 90 seconds that a request of
  a harness waits for the daemon at most, and a call with nobody there then holds a provider for two minutes and no
  longer for the eleven of the run's own limit. How soon a harness that was started again, or whose connection was
  lost, asks the daemon again was not measured.
- Choice, beyond D24 and D135:
  - **The tree keeps no test whose only result is a time that it prints,** unless a check runs it or a record names it.
    By D24 ten timing probes left and seven stay, each named by a record under `docs/properties/`; four more
    measurements left with #2552. An ignored test that reads a clock and ends in a verdict, on the time or on what the
    product did, is no such test and stays. Among these,
    `crates/kernel/tests/kernel_backup.rs#threshold_size_restore_rto` asserts a bound on the time that the restore of a
    store of 1 GiB or more takes, and
    `crates/daemon/src/lib.rs#a_lookup_held_on_a_second_project_keeps_the_store_from_no_other_caller` that every other
    caller is served within eight seconds beside a lookup that is held, and the four ignored tests of
    `crates/daemon/tests/portable_gateway_hung_project.rs` hold another workspace's Find or Bind to a bound of time
    while one project does not answer. The ignored tests of `crates/daemon/tests/fold_faults.rs` drive a fault for
    minutes, and several print the seconds that a run took: each asserts what the product did, that no typed message and
    no answer of the model is lost or that the session ends as the fault asks.
    `crates/daemon/tests/fold_faults.rs#a_model_child_that_never_answers` also asserts that the run ends within 800
    seconds. `passes_under_answers_of_no_text` of that file and `replay_module_request_dump` of
    `crates/daemon/src/lib.rs` left with #1324: no check ran the first or gave the second its directory, nothing but
    this entry named them, and the first asserted only what `an_answer_of_no_text` beside it asserts, the second nothing.
  - **What a person types under one name, in a session that is captured under another name or under none, is captured
    under neither while the record of its refusal stands,** also once the earlier name is set again. The record holds
    none of the text; it stands for at least 30 days, and a delete of the session can take it earlier. While it stands,
    no capture queue of the project takes the same message of that session again. A message is the same by its text as
    capture stores it, so an edit outside a masked secret is a new message to capture. A fragment that still waits for
    its class leaves no record.
  - **A project's own file can take the project out of the memory review and can never put it in.** Of the two files
    only the user's turns the review of stored memories on; a review of a set of facts waits for the record of the one
    who runs the daemon and for neither file. A project's no is a pause: a session review that is under way goes on, and
    what is said behind the no, in a session that keeps its text, can be reviewed once the no is taken out.
  - **A newer plan supersedes the plan that it names, as a corrected rule does,** where the Kernel accepts the newer
    plan's approval. A further plan that it names is retired with no successor only where it is of the first one's
    category and holds at least half of that one's content words, and stays live where either is missing. A remark that
    the work is finished, and a newer plan whose approval the Kernel refuses, end the older plan instead, which then
    stays in explicit search as ended.
  - **An approval that cites evidence supports nothing once a project that its scope names has given the same bytes a
    sensitivity above `normal`.** The scope names a project by an exact value or as one of a set; a scope that covers
    its projects by a range is not asked, and the approval stands, unless the cited evidence row takes the
    sensitivity itself, as the project's own does. The sensitivity is asked when a memory is served or admitted, and
    the ingest that raised it writes nothing on the approval. What any other project gives the bytes changes nothing,
    unless the cited row is that project's own, the store cannot tell whose that project's row is, or a repeated ingest
    finds a secret in the stored bytes. Whether a provider may be sent the bytes is a second part of their class, and
    this rule does not ask it.
  - **A delete of a session cancels the model's run on its summary where this process holds that run, and leaving the
    session does not.** For a run that this process began, the delete waits for its end for a bounded time and goes on
    without it; where the runner gives no answer, the log says so. A run that an earlier process began is cancelled
    without a wait where this process follows it again and its runner has connected, and is not cancelled where no route
    has taken it up again. Escape, closing the session and quitting the harness end the wait alone.
- Reason: a test with no verdict fails on no defect, and nobody reads its figure. A capture under the earlier name would
  keep one person's words as another's, so capture leaves the refused message out instead. A project's file comes with a
  checkout that others can write, so it may narrow what the user allowed and not widen it. An older plan that read as
  ended stood in search beside the newer plan of the same work. The class of the bytes can change again, so it is asked
  at each reading; a mark written on the approval would have to be taken back. The summary of a session that somebody
  left serves its next opening, and that of a deleted session would be stored nowhere.
- What D135 names as the cure of the comparison's arm for Pi is on `main` with #2595: the arm records the last end of a
  run ahead of Pi's word that the run has settled, and no longer the first.
- Evidence, by choice. The clock: #1322, #2552 and the tests named. The refused message (#2560), with Section 7.9 of
  `docs/host-wire-protocol.md`:
  `crates/daemon/src/principal_capture_tests.rs#what_was_refused_for_its_name_is_not_captured_once_the_earlier_name_is_back`
  and `crates/memory-store/src/memory_capture.rs#an_edit_of_a_refused_message_holds_no_typed_time`. The review (#2206):
  `crates/daemon/src/memory_reviewer_switch_tests.rs#a_projects_no_keeps_that_project_alone_out_of_a_pass`,
  `crates/daemon/src/memory_reviewer_switch_tests.rs#a_session_review_that_is_under_way_goes_on_behind_a_projects_no`,
  `crates/daemon/src/memory_reviewer_switch_tests.rs#the_switched_pass_leaves_a_fact_set_job_for_the_owners_record` and
  `crates/daemon/src/config.rs#the_users_file_alone_turns_the_review_on_with_its_model_and_evidence_consents`. The plan
  (#2325): `crates/daemon/src/memory_auto_delivery_tests.rs#a_newer_plan_retires_a_further_plan_it_names`,
  `crates/daemon/src/memory_auto_delivery_tests.rs#a_newer_plan_whose_approval_is_denied_ends_the_plans_it_names` and, for
  the half, `crates/daemon/src/memory_capture.rs#a_further_target_without_spaces_is_retired_at_half_of_the_rules_pairs`. The
  approval (#2606): `crates/kernel/tests/kernel_admission.rs#an_approval_over_evidence_tightened_since_grants_nothing`.
  The summary's run (#2143): `crates/daemon/src/lib.rs#a_session_delete_cancels_the_run_of_a_start_under_way`,
  `crates/daemon/src/lib.rs#a_withdrawn_pass_ends_no_run_that_it_began` and
  `crates/daemon/src/lib.rs#a_route_that_closes_without_a_delete_ends_no_run`.

### D137. The product's releases that bind version 2 of the portable contract name none of its cases, since they are no contract releases

- State: in force for what a contract release is and names. Since 2027-01-02 D147 supersedes it where it calls version 2 a
  draft whose text can change between two product releases.
- Choice: a contract release is a tag that publishes a version of the portable contract with its manifest, of which
  `contract-release-1` is the only one. A product release, a tag `eidnara-<date>`, is none. It may bind version 2, which
  is a draft by name until a contract release publishes it, and its manifest names the pinned build of release 1 and that
  build's versions alone.
- Reason: the text and the cases of a draft can change between two product releases, so a manifest that named them could
  name another version 2 at each.
- What binds from here: the contract release that publishes version 2 names its cases and a build that binds it.
- Evidence: the release check.

### D138. What the portable memory interface campaign decided between the closes of its cycle 104 and its cycle 93

- State: in force. Written on 2027-01-01 for the close of the campaign's cycle 93 on the same day, the newest of the
  four that closed since D136: 75, 81, 111 and 93, in this order. `main` stood at f140f2182. The campaign runs on; its
  words on a `retire` that names no order have given way to D140 since #2721.
  Since #2665 a method that answers or writes by what it read of its route's session asks again and reads anew
  wherever the store's count of first marks and first rows moved. On a route that names a person it does so also
  where this process holds that person's mark on the route's own root. On a route that names nobody its first read
  stands where this process holds the session proven on that root and no delete of any session has begun or ended
  since that read's turn began. The comparison's report, which the text below announces, is published since 2027-01-01 as
  the release page `evaluation-2027.01.02`: https://github.com/ahrav/eidnara/releases/tag/evaluation-2027.01.02.
- Choice, beyond D24, D135 and D136:
  - **The history fold stays on by default (`compaction.enabled`).** Eidnara folds only where a summarizer model is
    named. A trial of 2027-01-01 ran Eidnara at this repository's commit bd91e9231324 with the fold off, in Pi 1.10.0,
    on the two projects, fresh and aged, of the comparison of 2026-12-31, with memory on and with memory off: 42
    tasks an arm, one run each. Right answers with the fold on and with it off: fresh with memory 39 and 39, aged with
    memory 39 and 39, fresh without memory 28 and 27, aged without memory 27 and 27. The one answer more came from Pi's
    own session file, so the fold has no measured gain in answers. It has one in input tokens. The history's requests
    held 19.0, 13.2, 19.4 and 18.5 percent fewer with the fold than with Pi's own compaction in its place, in the same
    order of arms. The 42 tasks themselves are dearer with the fold on: they took 360,847, 208,554, 895,741 and 851,849
    input tokens more, in the same order. With these tasks and Eidnara's own calls counted in, each arm still took 6.2
    to 9.1 million input tokens fewer. The history's figure is an estimate by the bytes of the requests, and the share
    that a provider's cache serves is not counted, so it is no figure of money. Not measured: OpenCode, another model,
    and a history shorter than the window.
  - **What a host hands in through `capture` goes into the daemon's one capture queue, and the host runs the model that
    reads it.** The gateway keeps no queue of its own, and the work that it gives out names no model. The daemon starts
    no model run on account of such a host, also where the user has named a summarizer model.
  - **Of a reference that a host took back, the store keeps the order and a digest of the key for as long as the store
    stands,** and overwrites the key and the fields. A later hand-in at that order or under it is answered `missing`,
    and one above it is taken. The receipt of a hand-in holds a digest of its own operation key, which is new for each
    send, and none of the reference. A `retire` names no order, so one that is sent again, or lands late, behind a newer
    hand-in of the same revision takes that one out (#2662, open at this close). Where a page of a Find meets a
    reference whose fields were overwritten since the state that the Find reads, the source reports `partial` and not
    `complete`.
  - **The tool that writes, `memory_write`, is listed only under a launch whose binding takes a `write` of `memory`.**
    Under any other launch the list holds the two tools that find and read, and the name is an unknown tool. D100's
    words on how many tools the mode lists, and on a tool that writes waiting for the contract's writes, give way to
    this choice.
  - **A person's mark on a session holds in every folder.** A session holds a mark for each person in whose name a call
    made its stored state or a pass of it was accepted; an accepted pass that leaves no stored state of the session
    writes no mark. A route that names a person is refused a session that has marks, none of them that person's, also
    from another folder and with the session's own messages in the request. Before #2653 only the marks of the route's
    own folder counted. For two persons as for two projects under one session id, a method that acts on the session of
    its route asks once more whose it is, ahead of its first write or of giving its answer. It does so where the store
    has opened since its question or the store's count of first marks and first rows has moved, and also, with the count
    as it was, where this process holds lineage of the session on another root. It does not where this process holds the
    session proven on the route's own root and, for a route that names a person, holds that person's mark there. What
    comes between the question of a pass and its commit stays open (#2582, open at this close).
  - **The erase of one memory says `done` only where that call emptied the logs of both stores,** the one that holds the
    memories and the one that holds the sessions, and `pending` where one of them is held. Where the store of the
    sessions is not open, nothing is asked of its log. Before #2671 that log was not asked, and the contract named it as
    a place that an erase does not reach. So an erase beside a reader of it, which was `done`, is `pending` now, and the
    same command again settles it once the log is free. The wait for that log ends after five seconds or at the
    request's deadline, whichever comes first.
  - **In OpenCode 1.19.6 the memory tool puts each write to the user's `permission` rules under its own name, with the
    action as the pattern.** Eidnara has no setting of its own for it. Ahead of the question, `tools.ts` checks the
    action, the shape of the write, the project and the call's id, so a `create` with no content in the category
    `ARCHITECTURE` is refused and nobody is asked. Behind it stand the checks of `execute.ts`, those of the memories' ids
    and of what the store holds under them among these, and the daemon's, so an `archive` with no `objectId` is asked for
    first and then refused.
- Reason: the fold's gain is in tokens alone. Off by default was rejected. It would save the calls that write the
  summaries, 4 to 8 percent of what the fold saves over the history with memory on and 5 percent with memory off, and
  also what the fold adds to the 42 tasks. Together these are about 8, 11, 14 and 14 percent of that saving, in the
  order of arms of the first choice, and the rest would be given away. One queue has one set of rules for a lease, for
  what is handed in twice and for whose words a statement is, and the host's run stands under the host's own accounting,
  deadline and cancellation. Without the order of a reference that was taken back, a hand-in that comes late would count
  as a first one and bring back the pointer to a deleted record; an end after some time would take nothing out of the
  file, since the store's table of objects takes no delete. Once the fields are overwritten, nothing tells whether they
  held a word of the query. A harness that is shown a tool that writes will call it, so the tool is not listed with
  `denied` as its answer. The messages in a request show that the caller holds the conversation, and not that this
  person may read what another person's summaries hold. The other form for two calls that meet was a check inside each
  transaction that makes a session's row; it leaves each call that only reads open. Whoever reads `done` expects the
  words to be gone; the wait for a held log has an end since the store's other callers wait behind it. The pattern is
  the action so that a person can allow writes and still be asked ahead of an `archive`; the checks of the ids and of
  the store stand in `execute.ts` for OpenCode and Pi alike, with no copy of them ahead of the question.
- The first run of the comparison that D135 asks for took place on 2026-12-31, in Pi 1.10.0. Its report follows.
- Evidence, by choice. The fold: the trial's figures stand in the comparison's report, which is to be published with the
  release page `evaluation-2027.01.02` on 2027-01-02; for the default,
  `crates/daemon/src/config.rs#compaction_enabled_defaults_true_and_is_user_tier_only`. The capture (#2167):
  `crates/daemon/tests/portable_gateway/leases.rs#a_capture_through_the_contract_starts_no_model_run_of_the_daemons` and
  `crates/daemon/tests/portable_gateway/leases.rs#an_exchange_through_the_contract_leaves_the_records_of_one_on_a_plugins_route`.
  The reference (#2443):
  `crates/daemon/tests/portable_build/host_references.rs#behind_a_retire_and_behind_a_delete_no_key_and_no_field_stands`,
  `crates/daemon/tests/portable_gateway/host_references.rs#a_hand_in_is_told_by_its_order_and_leaves_a_digest_of_its_operation_key_alone`
  and
  `crates/daemon/tests/portable_gateway/host_references.rs#a_find_over_several_pages_reports_what_changed_beneath_it`.
  The tool (#2080):
  `crates/daemon/tests/portable_gateway/tool_writes.rs#the_tool_is_offered_only_where_the_launchs_binding_takes_a_write`.
  The mark (#2563) and the second question (#2528), with Section 7.2 of `docs/host-wire-protocol.md`:
  `crates/daemon/src/lib.rs#a_persons_mark_holds_at_every_root`,
  `crates/daemon/src/question_and_act_tests.rs#an_act_is_refused_where_another_projects_first_row_stands_behind_its_question`,
  `crates/daemon/src/question_and_act_tests.rs#an_act_is_refused_where_a_pass_that_commits_nothing_stands_behind_its_question`
  and `crates/memory-store/src/lib.rs#the_count_moves_where_a_first_mark_is_written`. The erase (#2506):
  `crates/daemon/tests/workspace_lifecycle/memory_log.rs#behind_done_neither_stores_log_holds_a_typed_and_served_rule`,
  `crates/daemon/tests/workspace_lifecycle/memory_log.rs#a_memory_store_log_that_is_held_is_pending_and_the_repeat_settles_it`,
  `crates/daemon/tests/workspace_lifecycle/memory_log.rs#an_erase_waits_for_a_pass_over_the_memory_store_within_a_bound`
  and `crates/daemon/src/kernel_routes/erase.rs#an_erase_with_no_memory_store_open_asks_nothing_of_its_log`. The
  permission rule (#2632): the tests of "under a permission rule of OpenCode" in
  `packages/opencode-plugin/src/tools/eidnara-memory/tools.test.ts`, and
  `packages/e2e-tests/tests/permission-rule-opencode.test.ts`.

### D140. What the portable memory interface campaign decided since the close of its cycle 93

- State: in force. Written on 2027-01-01 for the close of the campaign's cycle 116 on the same day, the newest of the
  three that closed since D138: 92, 113 and 116, in the order in which their last pull requests were merged (#2697,
  #2676, #2723). `main` stood at 6925c2742. The campaign runs on; its words on a rejected approach that is stored each
  time with no look have given way to D143 since #2780, and since #2782 a note of an earlier build, which stays the
  project's, is listed in the sessions that name nobody alone. Three entries were brought up to date by their own
  pull requests and are not repeated here: D10 by #2713, on where the install is described; D78 by #2661, on a
  provider's error that can be about the content of a request; and D133 by #2715 and #2741, on a session that was
  deleted in Pi.
- Choice, beyond D24, D135, D136 and D138, each with its reason and its evidence:
  - **A memory that is imported under another workspace or project takes its key from the workspace that receives it
    and from its old id, and from nothing else (#2723).** The key is `mem_` or `dec_` and 32 digits of a digest over
    those two, so the same file read in again there finds what it stored. Under the workspace that the file was
    written from, which its first line names since then, the keys stay. A data root holds a key once, in whatever
    workspace: with the file's own keys, the receiving data root's own workspace of the old id was refused each name
    of the file. The file's version stays 1 and a file without the name is refused, since no release holds the
    export. A key that a host kept from before does not name the record there. Evidence:
    `crates/daemon/tests/workspace_lifecycle/import.rs#an_import_under_another_id_gives_each_memory_a_key_of_that_workspace`
    and
    `crates/daemon/tests/workspace_lifecycle/import.rs#the_memories_that_a_captured_one_names_are_named_by_their_new_keys`.
  - **In OpenCode, an extraction whose answer holds the error `MessageAbortedError` is reported as `cancelled`, by
    that name alone (#2731).** The answer has to be of the leased model and provider, with content or without. Such
    an end was `model_failed` before, and no model caused it; `cancelled` spends none of a message's nine failures.
    An abort that OpenCode records with no error, as one ahead of the assistant's message or between two tries at a
    provider, stays `model_failed`: an answer with no error names no cause. Behind such an error the researcher of
    `/eidnara-aug` asks no further model of its list: in a run, OpenCode had carried out a cancel and the next model
    was asked behind it. Evidence: "submits no failure for three aborts by OpenCode, and then the message's answer"
    in `packages/opencode-plugin/src/hooks/context/memory-capture-native.test.ts`, "asks no further model of the
    list where OpenCode ended the researcher's session by its own cancel" in
    `packages/opencode-plugin/src/features/context/context-researcher/agent.test.ts`, and
    `crates/daemon/tests/capture_model_faults.rs#cancelled_and_unreported_calls_spend_none_of_a_typed_statements_nine`.
  - **A name that is written and not in force is told, and nothing is refused (#2676).** Where a `principal` stands in
    a file in which Eidnara reads no name, and no name is in force, or where the name in force is a token that nothing
    replaced, both loaders put one sentence first among their warnings. Until then a person was told nothing of it at
    a session's start. What she states is still kept for the project, or under the token's text, and each person
    keeps what stands under her name. No warning shows a name out of a file that is not read, and a symbolic link at
    such a file is not followed, since what it leads to can be on a disk that does not answer. Where the load of
    the person's own file failed, the fault's lines stand alone. An `eidnara.json` beside an `eidnara.jsonc` is named
    by a line of the same lists and stays unread (#2708). Evidence:
    `a_name_not_in_force_is_the_first_warning_for_each_place_in_both_loaders` and
    `an_unread_json_beside_a_jsonc_is_named_once_ahead_of_five_keys_written_twice` in
    `packages/pi-plugin/src/config/index.test.ts`, and `a_name_not_in_force_is_a_warning_of_the_doctor` in
    `packages/cli/src/commands/doctor-pi.test.ts` and in `packages/cli/src/commands/doctor-opencode.test.ts`.
  - **A `retire` of a host's reference is judged by its `order` alone, and it moves no order (#2721).** It takes out
    a reference that was handed in at or below its order, at any revision, and leaves one that was handed in above
    it, which it answers with `changed`. Judged by the revision, as until then, a `retire` that was sent again or
    landed late behind a newer hand-in of the same revision took that one out, which D138 left open as #2662. No
    `retire` raises the last order that the store knows for a key, and no answer names an order, since the change
    was to add no word and no member to an answer: a host whose count fell back goes above every order that it can
    have sent. Evidence:
    `crates/daemon/tests/portable_gateway/host_references.rs#a_retire_sent_again_behind_a_newer_hand_in_takes_nothing_out`,
    `crates/daemon/tests/workspace_lifecycle/references.rs#each_operation_is_answered_by_what_stands` and the case
    file `crates/portable-conformance/fixtures-version-2/reference-order.json`.
  - **A memory that the agent stores again in the same words stays one (#2720).** Ahead of a `create`, the plugins'
    shared executor looks for a served memory of the tool with the same category and the same text once white space
    is folded, that reaches everyone whom the new one would reach and is marked neither stale nor disputed. Where one
    stands, no commit is sent, and the answer is `already stored` with that memory's id and its stored reason. A
    create that a model asks for again in a later turn carries a new call id, so no receipt answers it, and it stored
    the words a second time. The reason is not compared. Where the look could not compare, the memory is stored and
    the answer says so, and a rejected approach is stored each time with no look. A memory whose words hold a value
    that Eidnara masks is stored again at each new call. Evidence: the tests of "a create asked again under another
    call id" in `packages/opencode-plugin/src/tools/eidnara-memory/execute.test.ts`.
  - **The note of a file that a named person's message named follows the person (#2732).** It stands in her scope,
    with her name as its author, and a later session of hers alone lists the file. It was written for the whole
    project with no author, so the next session of another person was given her file as one that a message of the
    user named. A session that a route of another person has served records no file, since nobody can say there
    whose a message is. No stored row moves: a note of an earlier build stays the project's. By the count that #2732
    reports, over 37 recorded messages, a made-up file was listed to another person, and to a session that names
    nobody, in 37 cases without the change and in none with it, and to the same person in 37 either way. Evidence:
    `crates/daemon/src/named_files_tests.rs#a_file_that_a_named_person_named_is_listed_in_her_sessions_alone` and
    `crates/daemon/src/named_files_tests.rs#a_session_that_a_named_person_used_records_nothing_for_the_project`.
  - **A run's report says what its zero of retention rests on (#2722).** It names the isolation probes that looked
    for what an act leaves behind, 22 of them, says for each of four places, answers, rows, files and the client,
    how many of them looked there, and says which of them a sentence of the contract settles. The places of each
    single probe stand in its case's record (`retention_looks`). The report gives two numbers of disclosures, those
    by a sentence of the contract and those that depart from it, so that a zero never stands alone. A fault that
    either daemon's record of a case holds counts: before, the build's `same` stood over the fixture daemon's
    `registered`, and the fault was dropped unsaid. A failed isolation target leaves no gate object. Evidence:
    `crates/eval-core/tests/compare_report.rs#the_report_says_which_probes_the_fixture_ran_and_which_looked_and_where`,
    `crates/eval-core/tests/compare_report.rs#a_fault_that_either_record_of_a_case_holds_counts` and
    `crates/daemon/tests/portable_isolation/harness.rs#each_look_is_a_probe_of_its_case`.
  - **Two tests of time left the tree (#2733).** `passes_under_answers_of_no_text` and `replay_module_request_dump`
    stood in it by their names in D136 alone: no check ran the first or gave the second its directory. The first
    asserted only what `crates/daemon/tests/fold_faults.rs#an_answer_of_no_text` beside it asserts, and the second
    nothing. D136 says so in the sentence that named them. No test now drives passes of a model child that answers
    with no text behind the note; the first did so only where a setting was raised, and asserted nothing more there.
  - **A host's own deadline on its model is `failed`, and not `cancelled` (#2706).** A `result` hands back `output`
    or, in its place, the `outcome` `refused`, `cancelled` or `failed`; the build stores nothing for any of the three
    and answers `taken`. A `cancelled` piece comes back whole, so a host whose model is too slow for it would be
    given the same piece without end. Of the three, a `refused` behind an extraction alone counts toward the nine
    failures at which a part is given up. An `offer` with a part whose `source` has another class than `durable` is
    refused whole with `unsupported_use`, from the binding and the source's name alone and with no call of the
    daemon. Evidence:
    `crates/daemon/tests/portable_gateway/leases.rs#an_outcome_stores_nothing_and_its_parts_are_leased_again`,
    `crates/daemon/tests/portable_gateway/leases.rs#a_part_is_given_up_at_the_ninth_refusal_and_no_other_outcome_counts`
    and `crates/daemon/tests/portable_gateway/captures.rs#the_source_of_a_part_is_decided_with_no_call`.
  - **An OpenCode session in a folder of a checkout goes by the checkout, unless Eidnara holds something for the
    folder (#2497).** OpenCode asks the daemon, ahead of a session's first call, whether the folder is in use: whether
    a live memory, a captured message, a conditional note or a note of that session stands under the folder's own
    key. A folder whose own settings file turns memory or capture off, or cannot be read, counts as in use with no
    question to the daemon: OpenCode reads that file from the disk. In a folder in use the block,
    capture and the list go on by the folder, and nothing moves: a move would show a folder's rules to every session
    of the checkout, and one call is no proof that the person agreed to it. Without an answer the session has no
    root. A guess for the folder's key would keep a fresh folder apart for good, and one for the checkout would
    strand what a used folder holds. Evidence: `packages/e2e-tests/tests/folder-use-opencode.test.ts`, and the tests
    of "the question of its folder that a session's message and a poll of its status share" in
    `packages/opencode-plugin/src/hooks/context/session-directory.test.ts`.
  - **In Pi, a script's output is a listed tool's result by the record of the script's calls (#2714).** The model
    calls `codemode`, the script calls the tool, and the result stands under the name `codemode`, which alone the
    daemon compared: a list in the form that the README gives left a server's text in stored rows and in the requests
    to the summarizing model. The result is transient now where a name in its `nestedCalls` matches the list and, on
    a route that lists any tool, where that record is not complete or cannot be read. Such an output is left out
    whole. By #2714, Pi 1.10.0 marks a record as not complete for a call whose arguments are over 8 KiB, among other
    causes, so on such a route the output of a script with such a call is left out too. Evidence:
    `crates/daemon/src/transient_tests.rs#a_listed_tool_behind_a_script_is_stored_in_no_row` and
    `crates/daemon/src/transient_tests.rs#a_script_whose_record_is_not_whole_is_kept_under_an_empty_list_alone`.
  - **In OpenCode, an `UnknownError` on an answer with no content is the provider's, and the queue's order changed
    with it (#2726).** OpenCode gives that name to a network's sign-in page, a host with no route and a name that
    does not resolve. Each ended `model_failed`, and the ninth such end gave the message up; they end
    `provider_unavailable` now, which counts toward none of the nine. With content on the answer the error stays the
    model's, unless its text is an error event that the provider sent inside a stream. A message that never gets an
    answer could then keep a younger one from a try of its own, so of two messages that each rested more than twice
    the one tried longest ago is handed out first. Evidence:
    `crates/daemon/src/memory_auto_delivery_tests.rs#of_two_messages_behind_the_others_the_one_tried_longest_ago_leads`
    and `crates/daemon/src/memory_auto_delivery_tests.rs#a_message_that_no_model_answers_rests_and_is_never_given_up`.
  - **An OpenCode plugin that is loaded and switched off notes a deleted session, and does nothing else (#2727).** It
    starts no daemon, opens no connection and reads no note; the standing code sends the note once OpenCode runs with
    Eidnara on again over the same data, ahead of any drain of its project. Before, nobody heard the deletion: at the
    next start with Eidnara on, a sentence of the deleted session that still waited became a memory, and no command
    reached it. For the default store no note is written where no sign of that store stands, so a machine on which
    Eidnara has stored nothing gets no directory from a plugin that is off. Evidence: the cases of "a session deleted
    in OpenCode while the plugin is off" in `packages/opencode-plugin/src/index-deleted-while-off.test.ts`, and
    `packages/e2e-tests/tests/deleted-while-off-opencode.test.ts`.
  - **A run of Pi's model child is one request at the provider, and the daemon's two memory reviews wait out a
    refused send themselves (#2549, #2661).** While a provider refused, one summary run of the child was up to twelve
    requests, and the status counted it as one call. Pi's own retry and the further attempts of its Bedrock client
    are off for every run that the daemon makes through Pi. Behind a send that the host classed as transient, or a
    lost connection, the review of a memory waits five and then ten seconds, and the review of a session sends the
    same request up to three times in one attempt, each inside the deadline that the refused send had. Each send
    asks the gate again, so a consent that is withdrawn in the wait holds the text back. Evidence:
    `crates/host-runtime/tests/model_execution_subprocess.rs#pi_argv_privacy_contract`,
    `crates/daemon/src/refused_review_tests.rs#a_memory_review_waits_out_two_refusals_in_either_stage` and
    `crates/daemon/src/refused_review_tests.rs#a_further_send_asks_the_gate_and_stands_inside_the_first_ones_deadline`.

### D142. A feature that acts unasked is on by default only where a measurement shows its benefit

- State: in force from the day it lands.
- Choice: in a new installation `memory.auto_search.enabled` (the search hint beside a message), `temporal_awareness`
  (time markers between messages and dates on the headings of the summaries), and `todowrite.enabled` (Pi's to-do tool)
  are `false` where no file names them. `todowrite.overlay`, the list above the editor, stays `true` and has an effect
  only beside `todowrite.enabled`, so whoever turns the tool on has the list with it. A file that names a key keeps its
  value, and each feature stays in the product for whoever turns it on. `memory.auto_inject`, `memory.auto_promote`,
  `memory.auto_capture` and `compaction.enabled` stay on. The agent's tools `eidnara_memory`, `eidnara_search`,
  `eidnara_reduce` and `eidnara_note` stay offered: they act when they are asked, and each harness has a switch of its
  own for a tool. A file that is refused and does not name the search hint says nothing of it: the daemon takes its own
  default for no person's `false`, so a hint that the last accepted version turned on stays on. `prompt_surface.default`
  stays `"full"`: it chooses between two wordings of the offered tools, and in OpenCode of the guidance, and is no
  feature that acts unasked.
- **An installation from before keeps the three on** where neither the user's file nor the project's names the key. The
  table of keys had promised them, and nobody loses by an update what she had without a word. It counts as earlier where
  a daemon of another release has left the copy of its files under the data root and no start of such a release has left
  its record. The record says it once, for both plugins and the daemon, and each new installation gets one too, so that
  no later release takes it for an earlier one. The user's file is never written: a change of it also ends the reading
  of what was typed before, and a file can be read-only. She sees what is kept in one notice and in `eidnara doctor`.
- **The guidance text in OpenCode's system prompt (`system_prompt_injection.enabled`) stays on without a measured
  benefit,** for two reasons. It alone says that the blocks are no instructions of the user. `<session-history>`,
  `<session-history-since>` and `<memory-updates>` go out in messages of the role `user`, a summary can hold what a tool
  or a web page said, and neither those blocks nor the description of a tool says whose words they are. Pi, which gets
  no guidance (D9), holds that sentence nowhere, so its runs are no evidence that it can go. And the key switches more
  than the text: with `false` the OpenCode plugin no longer keeps the date in the system prompt as the session began
  with it, and neither plugin tells the daemon of a changed system prompt. Both would have to come apart from the key first.
- Reason: D135 has a comparison decide which feature earns its place as a default. Two stand, each with 42 questions on a
  project with a short history and on one with a longer one. Right answers, short and longer history:

  | | The harness alone | Keyed search | Eidnara | Eidnara, memory off |
  |---|---|---|---|---|
  | 2026-12-31, Pi 1.10.0 | 27, 27 | 42, 42 | 39, 39 | 28, 27 |
  | 2027-01-01, Pi 1.10.0 | 24, 24 | 42, 42 | 38, 38 | 24, 24 |
  | 2027-01-01, OpenCode 1.19.6 | 24, 24 | 42, 42 | 38, 38 | 24, 24 |

  Memory earned its place by these, and the history fold by its input tokens (D138). In the second run, in OpenCode and
  with memory off, the requests of the history held 12 and 13 percent fewer input tokens with Eidnara than without it, by
  their bytes; no run there switched the fold alone. The three features have no figure of their own. With memory off they
  and the fold together gave one right answer more than the harness alone in one of six cells, and that one came from a
  file of Pi's. OpenCode has no to-do tool of Eidnara's and gave the same 38 as Pi. In a trial outside this repository,
  in which a script played the model, no answer was lost without the hint, and the time markers changed neither answers
  nor tokens; the guidance was 7.9 percent of the tokens of that trial's day.
- Not measured: whether one of them helps. A scripted model follows no instruction, so that trial shows what a feature
  costs and not that it is useless. In both comparisons all of them were on together in each arm with Eidnara, so
  neither says what one of them does, and neither measured the product with them off.
- What would bring one back: a run of the comparison with that feature alone taken away, which loses a right answer or
  costs more. The comparison's arms with Eidnara name the three as on in the files of the plugin and of the
  daemon, so that a later run stands beside these two.
- What an open session meets where a user turns the three off: a time marker that a message already carried is gone from
  the next request, so the provider's cache is read up to the first of them and written anew behind it, once. The dates
  on the headings go when the summary is next built anew. A hint that a message already carries stays while the session
  has `eidnara_reduce`. In Pi the tool `todowrite` leaves the list of tools, which stands ahead of everything in a
  request. The list that was written stays in the session's file.
- Evidence: the report on both comparisons, on the release page `evaluation-2027.01.02`; for the defaults in the daemon
  and in both plugins, the rows of `packages/opencode-plugin/src/config/__fixtures__/memory-switch-cases.json`, and "has
  no list where the settings do not turn it on, and the stored one with its overlay once they do" in
  `packages/pi-plugin/src/tools/todo-view-pi.test.ts`; for a refused file that says nothing of the hint,
  `crates/daemon/src/config.rs#a_refused_file_keeps_its_no_to_promotion_and_to_capture`; for a daemon and a plugin that
  read different files,
  `crates/daemon/src/lib.rs#the_hint_goes_by_the_plugins_file_and_the_time_markers_by_the_daemons`; for an
  installation from before, `packages/opencode-plugin/src/config/kept-defaults.test.ts` and
  `crates/daemon/src/config.rs#an_earlier_installation_keeps_what_no_file_names`; for the sentence that the guidance
  alone holds, `crates/daemon/assets/guidance_no_reduce.txt`.

### D143. What the portable memory interface campaign decided since the close of its cycle 116

- State: in force. Written on 2027-01-02 for the close of the campaign's cycle 112 on the same day, the newest of the
  six that closed since D140: 85, 87, 115, 89, 97 and 112, in the order in which their last pull requests were merged
  (#2759, #2769, #2740, #2781, #2789, #2770). `main` stood at a5dcd7c42. The campaign runs on. Four entries were
  brought up to date by their own pull requests and are not repeated here: D29 by #2739, on an answer to the host's
  question tool; D87 by #2746, on the switch of OpenCode's own configuration for `eidnara_reduce`; D136 by #2786, on a
  summary's run behind a session that somebody left; and D138 by #2740 and #2789, on a method's second question and on
  the comparison's published report.
- Choice, beyond D24, D135, D136, D138 and D140, each with its reason and its evidence:
  - **What a pass withheld stays withheld in its session, whatever the list of transient tools names later (#2664).**
    Before, once the list named no tool any more, the next pass kept, summarized and captured a result that an earlier
    one had withheld. One mark in the session's stored state says that a pass has withheld something, so a session that
    withheld nothing stores nothing more. What was withheld for want of a readable list alone has a mark of its own and
    is taken up again behind the repair, where the repaired list does not name its tool. The output of a `!` line in Pi,
    a file given with a message and an answer typed into OpenCode's `question` go by the list alone, and a fork does not
    know its first session's mark. Evidence:
    `crates/daemon/src/transient_tests.rs#what_a_pass_has_withheld_stays_withheld_whatever_the_list_names` and
    `crates/daemon/src/transient_tests.rs#what_an_unreadable_list_withheld_comes_back_behind_the_repair`.
  - **While a tool is listed, a summary that Pi or OpenCode made itself is withheld whole, also where no listed tool ran
    (#2781).** The same holds where the list cannot be read and in a session that has withheld something. Such a summary
    can repeat a listed result in any words, and nothing tells whether it does, so its text is not searched. The model
    still gets it. Once Eidnara has folded past it, Eidnara's own history holds none of its content, and that takes in
    the summary of Eidnara's own history with which a Pi fork can open. Evidence:
    `crates/daemon/src/transient_tests.rs#a_harnesss_own_summary_is_stored_in_no_row_while_a_tool_is_listed`.
  - **A file that a person gives with her message counts as a result of `read` (#2770).** In Pi nothing but the text
    shows the file, and nothing in it tells which of two closing lines ends it. The first one counts: what stands behind
    such a line within the file is then kept, where the last one could take words that she typed. For the same reason a
    message that she types in Pi's form is read as a given file. Evidence:
    `crates/daemon/src/transient_tests.rs#a_file_that_the_person_gave_is_kept_by_its_name_and_its_size_alone` and
    `crates/daemon/src/codec/pi.rs#the_place_of_given_files_ends_ahead_of_what_was_typed`.
  - **Of the holds on a captured message, a memory review's alone keeps it past its 30 days (#2758).** The search index
    and a backup need the file alone, and the collector keeps that while either names it. The index takes a new hold at
    each start of the daemon, so with its hold counted a message that no memory cites did not end. Evidence:
    `crates/daemon/tests/workspace_lifecycle/evidence.rs#a_message_past_its_30_days_ends_under_the_hold_of_a_search_projection`
    and `crates/kernel/src/local_file.rs#a_capture_that_a_review_holds_after_its_selection_is_kept_by_the_sweep`.
  - **A text that was overwritten while a reader held the log of the Kernel's store is taken out by a later maintenance
    pass of the daemon, once no reader holds the log (#2768, #2796).** Before, no pass tried again, and the text stood
    there until something else emptied the log, as the same erase sent again did. A checkpoint copies the log into the
    store's file without reading it, so a pass tries none where it ended ahead of the try, or where its walk over the
    artifacts failed or counted one that failed. A fault that repeats there at each pass keeps the passes from taking
    the text for as long as it lasts. A copy in a gap of the store's file outlasts them all. Of the two logs that an
    erase asks (D138) this is the Kernel's. Since #2804 a later pass empties the other, the Memory Store's, as well
    (D145). Evidence:
    `crates/daemon/tests/workspace_lifecycle/references.rs#a_maintenance_pass_behind_the_reader_leaves_no_word_of_an_erased_memory`
    and
    `crates/daemon/tests/workspace_lifecycle/references.rs#a_pass_whose_artifact_walk_fails_leaves_the_truncation_owed`.
  - **A Find tests no text of a decision that its own newest admission hides on every surface, though a word that no
    such decision holds then takes longer (#2769).** Its time had told whether a hidden record holds a word of the
    query. It still tells how many there are: by the figures of #2769, taken on one host, 5,000 quarantined records
    added 3.1 ms to a Find for a word that none of them holds and 35.7 ms for one that they hold, and add 16.9 and 17.2
    ms now. Evidence:
    `crates/kernel/tests/kernel_matching.rs#a_decision_its_own_admission_hides_everywhere_counts_toward_the_bounds_and_is_not_tested`.
  - **The daemon leaves an expired rejected approach out of a search ahead of the cut of its ranking, and the index
    keeps the row (#2766).** The plugins had dropped such a row behind the cut, so 40 expired ones took all 32 places of
    the answer from two live memories. A read by its id answers the text as before, and one instant judges the whole
    request. Evidence:
    `crates/daemon/tests/query_route.rs#forty_expired_records_hide_neither_live_one_at_the_production_limits` and
    `crates/daemon/tests/query_route.rs#every_validation_batch_judges_expiry_at_the_requests_instant`.
  - **A rejected approach that the agent stores again is compared field by field, and words with a masked value are not
    compared (#2780).** A stored one is the same memory where its fields are the same and its expiry is the one that the
    call states or, where it states none, one that the tool can have given. A memory whose words hold a value that
    Eidnara masks is still stored at each new call, unless the call states the mask itself: the plugin cannot tell which
    words the daemon would mask, and a guess had held back words that the daemon would have kept. A memory that is
    stored twice is no loss, and a person's words lost are one. Evidence: "a rejected approach is the same memory under
    the expiry that its call states, or under one that the tool can have given where it states none" and "a memory whose
    stored words are masked is stored again at each new call" in
    `packages/opencode-plugin/src/tools/eidnara-memory/execute.test.ts`.
  - **`/eidnara-memory-mark drop-waiting` also takes a message that a model has read and whose memory is not saved yet
    (#2755).** It was passed over: the person was told that what waits is dropped, and the next claim saved the memory.
    The drop now holds the gate under which a memory is saved. Where it does not get that gate within five seconds it
    drops nothing and says that it failed, since a drop beside a save would call a message gone whose memory then
    stands. Evidence:
    `crates/daemon/src/memory_auto_delivery_tests.rs#a_drop_takes_a_message_whose_memory_is_written_and_no_later_claim_saves_it`
    and
    `crates/daemon/src/memory_auto_delivery_tests.rs#a_drop_beside_a_held_capture_gate_fails_and_leaves_the_message_to_the_next_drop`.
  - **A session that names a person lists the files of that name alone (#2782).** A note with no person is listed in the
    sessions that name nobody: an earlier build wrote such notes for every session, so one can be of another named
    person's message. The price is that a person who sets a name no longer sees the files of her own unnamed sessions.
    Evidence: `crates/daemon/src/named_files_tests.rs#two_people_and_a_session_with_no_name_each_list_their_own_file`
    and `crates/daemon/src/named_files_tests.rs#a_record_from_before_stays_with_no_person_beside_a_named_persons_own`.
  - **A lift of a constraint that the daemon refuses stays in the summary as `Unconfirmed lift (key): …`, and where the
    fullest tier holds that line, no claim of that segment under its key is stored but one that keeps another lift of it
    (#2735).** Stored without its anchor, as before, a refused lift's claim became the key's newest value: a tool's
    words read as the current value of what the person had typed, and they undid a lift that she had typed. A claim
    shows who wrote the words that it cites and not which line they mean, so beside a tool's `Lifted` line of the same
    key her own line can be the one that reads as unconfirmed. Evidence:
    `crates/daemon/src/history_open_items_tests.rs#the_request_behind_a_refused_lift_tells_of_no_lift` and
    `crates/daemon/src/history_open_items_tests.rs#a_lift_the_user_typed_holds_behind_a_later_refused_lift_of_its_key`.
  - **Which text in a user's message nobody typed is told to the summarizer by a record of its origin where there is
    one, and else by the form that the harness gives a file (#2737, #2812).** Such a text stands in a mark,
    `[not typed: "…"]`, with its own double quotes and the brackets `«` and `»` turned into single quotes, so that it
    cannot close the mark. One with no record, as a plugin's text in OpenCode with neither flag nor marker, has no mark
    and reads as typed. Two kinds of file have no record of the harness's: one given in Pi, since #2812, and one that an
    editor attaches in OpenCode, which the plugin knows by its first line and marks. So a text that a person types in
    such a form can have the mark, in OpenCode beside another prompt alone. In Pi what stands behind a line `</file>`
    within a file, and a file beside piped input, reads as typed. Evidence:
    `crates/daemon/src/history_summarizer_not_typed_tests.rs#a_text_that_nobody_typed_stands_in_a_mark_beside_the_typed_words`,
    `crates/daemon/src/history_summarizer_not_typed_tests.rs#the_users_ranges_stand_behind_the_mark_of_a_given_file` and
    `crates/daemon/src/history_summarizer_not_typed_tests.rs#a_text_cannot_leave_its_mark`.
  - **Once a `reach` has mapped a binding, a host states where its assistant's words come from (#2742).** A part of
    `assistant` with no `source` was kept as `memory`, so a restated record of another workspace became the reader's own
    memory and stood behind the `end` of the access. Now the whole `offer` is refused with `unsupported_use`, or answers
    `denied` where another part names an alias or a source that the binding does not list. The provider decides by the
    binding, the part's `by` and the source's name and reads no text, so a host that states `memory` for such a text is
    believed. Evidence: the case file
    `crates/portable-conformance/fixtures-version-2/capture-by-the-assistant-behind-a-reach.json`, and
    `crates/daemon/tests/portable_gateway/leases.rs#an_offer_sent_again_behind_a_reach_states_its_sources_and_queues_each_part_once`.
  - **The gateway tells ended work and a replaced statement by the record that capture wrote in them, and labels them
    `outdated` (#2759).** They read `inferred`, the label of a claim that nobody verified, so a finished plan read as
    open. No word, no stored member and no call to the daemon was added. A row of that form that capture did not write
    reads so too: a writer can only lower the standing of its own text by it. Evidence:
    `crates/daemon/tests/portable_gateway/captured.rs#an_ended_plan_is_found_and_read_outdated` and
    `crates/daemon/tests/portable_gateway/scripted.rs#what_holds_no_longer_is_labeled_outdated_by_its_heads_own_record`.
  - **An import that would store a memory of the workspace without the author that its file gives is refused ahead of
    the first write (#2790).** With a name left out or mistyped it stored such a memory with no author and ended as
    done, and no later import gives an author back. `--drop-unnamed-authors` stores it so by the operator's word. No
    name is asked for where the daemon would store none. Evidence:
    `crates/daemon/tests/workspace_lifecycle/import.rs#an_import_stores_a_line_with_no_author_only_where_it_is_told_to`.
  - **The name `project:` and a digest, by which `eidnara projects` prints a project whose path the store does not keep,
    is refused where it stands alone as a workspace's id, and is not taken for the project (#2791).** Of such a row the
    list knows no folder, and it does not tell a project from a workspace that a host keeps under an id of its own. Read
    as such an id, the name had a delete print `done` while the project's memories stood. The price is that no
    `workspace` command reaches a workspace whose host gave it an id of that very spelling and no folder. Evidence:
    `crates/daemon/tests/workspace_lifecycle/show.rs#each_act_refuses_the_listed_name_and_the_six_memories_stand`.
  - **Each message that the daemon writes for OpenCode has an id made of its role and its parts, and the creation time 0
    (#2776).** Without the two, a plugin behind Eidnara that asks for both took the summary out of the request. The id
    is the same in each answer while the content is, and begins with `eidnara_`: by that alone Eidnara's plugin takes
    such a message out of what OpenCode hands over, so one that another plugin puts back does not stand twice. Evidence:
    `crates/daemon/src/codec/mod.rs#each_message_of_the_daemons_own_has_an_id_of_its_content_and_a_creation_time`, and
    "has one summary in each request with a plugin that puts the daemon's messages back" in
    `packages/e2e-tests/tests/opencode-another-plugin.test.ts`.
  - **Pi's own totals get of Eidnara's summaries what the session's file lacks (#2794).** The daemon counts a session's
    summaries by model, and Pi's plugin adds what each count has above the entries that the file already holds, so an
    opening adds nothing that an earlier run or another Pi has added. It adds nothing to a file that does not end in the
    last entry that this Pi holds. Two Pi that both read the file ahead of either's entry still add a difference twice.
    Evidence: "adds at an opening what the file lacks, and nothing that another Pi on the file has added" in
    `packages/pi-plugin/src/session-totals.test.ts`.

### D141. The Kernel's change log names each ordinary event and keeps no second copy of its payload

- State: in force (#1324). Written on 2027-01-02.
- Choice: each change still adds its row to `change_event`, with a NULL `payload`. An event with an `audit` keeps the
  bytes of its outbox row, an admission only where its cited and supporting approval differ, or where it cited an
  observation and was neither admitted nor promoted. Rows that stand keep what they hold.
- Reason: no reader of the product asks for an ordinary event's copy, and each start and each backup reads it.
- Loss, once the outbox is pruned: an operator finds an ordinary event's kind and object with `sqlite3`, and no longer the
  object's row at that time. No row says which trigger an admission of another kind named, where its subject's rows do
  not, nor which of two decisions that one commit folded into a third went with which event. No page promises either.
  To keep those triggers would cost about 2.7 of the 9.3 MB that 1,000 typed statements save.
- Evidence: `crates/kernel/tests/kernel_proofs/change_log.rs`.

### D147. Version 2 of the portable contract is what the product's release `eidnara-2026.12.29` stated of it

- State: in force (#2842). It supersedes D137 where that calls version 2 a draft.
- Choice: a change that an integration built on that release's version 2 would notice takes a new version, also ahead of the
  contract release that publishes version 2. An addition that the release's words leave room for stays in version 2.
- Reason: the release's page called itself normative, and a host built on it binds version 2 and is told of no change.
- Evidence: the release's own case files of version 2, which its tag holds, run on a later build.

### D145. What the portable memory interface campaign decided behind D143, on 2 January 2027

- State: in force. Written on 2027-01-02 with `main` at 41390cbc6, from the pull requests that landed since a5dcd7c42,
  where D143 was read. The campaign runs on. #2810 brought D84 and D115 up to date itself, on a daemon that gives no
  answer, #2803 added to D100, on the form of a tool's result, #2824 wrote D141, and #2842 wrote D147. None is repeated
  here. A sentence each of D140 (by #2815) and of two choices of D143 (by #2804 and #2812) is turned in its place. The
  number is 145 since an open pull request writes a D144, and a branch a D142.
- Choice, each with its reason and its evidence:
  - **A rule typed right behind a file in Pi stays out of the project-memory block (#2821).** The README of the release
    `eidnara-2026.12.29` says that such a rule reaches `eidnara_search` at most, and whoever put one there to keep it
    out has to be able to rely on that. #2770 had let it in. By the count that #2821 reports, over 54 rules of recorded
    messages, each typed right below a made-up file, 3 reach the next session in place of 26. With an empty line between
    it is 26 as before. Evidence:
    `crates/daemon/src/memory_auto_delivery_tests.rs#a_correction_in_a_paragraph_of_its_own_replaces_the_rule_whatever_stands_beside_it`.
  - **A Find of a principal with records of her own reads the rows of her own scopes, and rests on the order in which
    the store's rows stand (#2799).** It had stepped over every decision of the store, so that at a short deadline
    records that she may not see took her own results away. Read by the scopes, the rows come newest first only where
    they stand in the order of their commits, and no seek of an index tells whether one does not. So the store looks
    once at each open, by #2799's figures 0.3 ms for each 1,000 commits that hold a decision, and each page asks whether
    another connection has written since. Where it cannot know, as while a commit is under way, the page passes over her
    own rows first. Where one stands out of the order, or three or more scopes name the project for her, it goes by the
    commits, as before. Evidence:
    `crates/daemon/tests/portable_gateway/own.rs#a_record_out_of_the_order_of_its_commits_is_found_by_each_reader_it_is_visible_to`
    and `crates/kernel/tests/kernel_matching.rs#a_walk_gives_what_the_rows_give_and_steps_to_no_row_of_another_scope`.
  - **Only a request that asks is told that a record is hidden (#2823).** A Read of a hidden key took three calls of the
    daemon and one of a key never written took one, and that difference told a caller that the key exists. The gateway's
    Read asks with the member `head_hidden` of `kernel.chain` and needs no further call where the answer says it, which
    it does not for an id that reads as a secret. The wire document promises that an entry does not tell a hidden head
    from one served with no label, and that stands for each request that does not ask, as those of the plugins and of a
    Find. The one call of a hidden key still takes longer than that of a key never written. Evidence:
    `crates/daemon/tests/portable_gateway/write_calls.rs#a_key_that_the_binding_may_not_see_is_asked_and_answered_as_one_never_written`
    and `crates/daemon/src/kernel_routes/chain_tests.rs#the_member_is_said_and_charged_for_the_request_that_asks_alone`.
  - **A later maintenance pass empties the Memory Store's log too, where a write marked it (#2804).** Behind an erase
    that a reader held back, and behind one that was `done` while a session was open, the words stood in the store's
    files for as long as nothing else emptied the log. An erase, a project's delete, a session's delete, the end of old
    transcripts and a turn that stores another state of its session mark it now. The price is one truncation at most in
    each pass, with a median of 5.8 to 7.7 ms by run on the one disk of #2804's figures, for which the store's other
    calls wait. The store syncs the log behind it, since SQLite does not and a power cut could bring the words back. Not
    every write that takes a text out marks the log: #2804 lists those that it found. And a copy in a gap that a moved
    row left in the store's file outlasts the pass. Evidence:
    `crates/daemon/tests/workspace_lifecycle/memory_log.rs#a_pass_behind_the_reader_leaves_no_word_that_a_session_was_served`
    and `crates/memory-store/tests/deleted_session_bytes.rs#a_truncation_whose_log_is_not_shown_empty_stays_owed`.
  - **A summary's claim that cites the `Lifted` line of another key is dropped, unless a further line states its value
    and none lifts its own key (#2813).** Kept without that citation, it stood as the current value of its own key, and
    under the key of a constraint that the user had lifted it brought the constraint back. A right value that no further
    line states is lost with its claim. Evidence:
    `crates/daemon/src/history_open_items_tests.rs#a_claim_on_the_lifted_line_of_another_key_takes_the_place_of_no_claim`.
  - **Whether a start begins a new store is looked up ahead of it, and the command in the notice names the data root
    where a shell can take it as it is shown (#2809).** Behind the start the daemon has made the file. Only "no such
    file" counts, so a disk that cannot be read is not told as an empty store. A plain `eidnara daemon stop` in a shell
    with another `XDG_DATA_HOME` stops the daemon of that root or finds none, and leaves the one on the new store
    running. With `--json` nothing is said. Evidence: "tells ten demands of a session once, and a second start tells
    nothing" in `packages/opencode-plugin/src/shared/host-lifecycle/policy.test.ts`.
  - **Where the system refuses to run a program below the data root with `EACCES` or `EPERM`, the data root is named as
    the cause (#2807).** One case is taken out: a launcher's copy that has just lost its right to be run. The answer had
    been "report bug" for a disk on which no program may run. A security policy that refuses the program is told so too,
    since nothing tells the two apart. Evidence:
    `crates/daemon/src/bin/eidnara-host.rs#an_exec_refused_for_permission_is_the_file_systems_fault_and_no_other_spawn_failure_is`
    and "a data root on which no program may run" in the file of the choice above.
  - **A harness's entry of another install is told and left as it is (#2811).** It is known by its directory and not by
    its build, so a second directory of the same build is told as well. The doctor still counts it as registered and its
    exit status stays, since a checkout can be registered on purpose. Evidence:
    "an_entry_is_compared_with_this_install_by_its_directory" in `packages/cli/src/commands/doctor-opencode.test.ts`.
  - **The observer ends a poll of a repository's tags with an error wherever it cannot list one of the directories in
    which Git looks for them (#2802).** Git lists the other tags then, ends with 0 and says nothing, so the poll reads
    the directories itself. A commit whose history does not show yet is not stored as seen, or it would never be told
    once the history is there. The price is that one closed directory ends every such poll of that repository. Evidence:
    "git_tag_matching refuses a poll over a directory of tags that cannot be listed" and "git_commit_after fires when
    fetching history first connects the same tip to its base" in `packages/fs-observer/src/provider.test.ts`.
