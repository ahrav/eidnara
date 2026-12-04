# Decisions

The maintainer's log of choices that a reader of the code or the pull requests cannot recover on their own. Each
entry states the choice, the reason, and the evidence it rests on. Newest entries are at the end. Measurements named
here live outside the repository (the work directories are named in each entry); this file holds the conclusions.

## 2026-12-04

### D1. Merge the left-out element (#1257) and the standing marks (#1258)

- Choice: merged both into `main` with merge commits, #1257 first. `main` then equals the measured branch `eval/w14`
  tree for tree.
- Reason: on the held-out side of the long-project evaluator (54 projects, 2,659 probes) the share of standing
  statements, open work, and named documents handled correctly rose from 76.0 to 80.1 at the default budget, a paired
  difference of +4.0 points (95% interval +2.2 to +5.9), and from 65.0 to 76.6 at a 1,350-token budget. All 42 guards
  that apply passed. Cached cost per turn was 1.03 to 1.06 times the base.
- Known at merge, accepted: a mark is never revised; a replaced statement keeps its mark; changed statements measured
  -4.1 points with an interval that includes zero (-9.6 to +2.0); the judging runs by default with the session's model.
- The `Kilo Code Review` check had been queued since 2026-12-02 without a result. REVIEW.md allows a merge when a
  requested bot review is recorded as unavailable; this entry is that record.

### D2. No configuration switch for the judging

- Choice: the judging keeps running under the capture consent (`memory.auto_capture`), with no key of its own.
- Reason: one call per session at about 0.002 USD, made in the background. A failed call leaves delivery at the order
  of the build before the marks. No measurement shows a case where a user needs the marks off while capture stays
  on, and REVIEW.md asks reviewers to challenge speculative configuration. A key is added when such a case appears.

### D3. A refused judging request is asked again in halves

- Choice: when a judging call's model run starts and then fails with a class other than `transient` or
  `auth_required`, the run asks about the call's rows again in halves, at most 12 more calls, and records every part
  that answers.
- Reason: a provider content filter refuses a whole request of up to 40 statements for one of them. On the held-out
  feed 890 of 3,293 judging calls ended that way. A daemon that stays up never asked about those rows again.
- Alternatives considered: one call per statement costs 40 calls for one refused statement among 40, where halving
  costs about 12. Recording a mark for a refused statement was rejected because the failure class does not prove a
  content refusal.

### D4. Incident cases share the parent's npm cache

- Choice: `buildCaseEnv` forwards the parent's npm cache directory to an isolated incident case as
  `npm_config_cache`.
- Reason: OpenCode installs its plugin package and peers at start through npm's cache under `HOME`. A case runs with
  a relocated `HOME`, so each case downloaded the packages again. The two green wrappers took 12 to 21 seconds in CI
  through 2026-11-30 and 171 to 240 seconds after, against a 240-second limit, and the `native addon package` job
  failed on about every second run. With the cache forwarded a wrapper takes 19 seconds locally.

### D5. The capture readings (#1252, #1253, #1256) and the session review (#1251) wait for a combined measurement

- Choice: neither stack merges until it is measured on a build that also holds D1's changes.
- Reason: the readings raise standing statements delivered from 44% to 70% on their loop set and from 53% to 77%
  held out, and they breach five guards, the most serious being rules followed in long histories (0.64 against
  0.70). That breach appears where the block is at its budget, which is what D1's marks act on. The two stacks were
  never built together.
- The long-history guard is read from three feeds per arm. Two earlier sessions measured `main` at 0.58 to 0.62 on
  one feed and at 0.69 and 0.71 on another, so a difference of 0.06 between two feeds decides nothing.

### D6. Project records live in `docs/` and need no review gate

- Choice: `docs/DECISIONS.md`, `docs/SPEND.md`, and `docs/ROADMAP.md` are tracked, and `scripts/check-gate-record.ts`
  treats them as records, so a pull request that changes only them is exempt from the review gate.
- Reason: the owner asked for these records to stay current during autonomous runs. They state no contract,
  property, or test-evidence claim, which is what the gate protects.

### D7. Sub-agents review, the maintainer implements

- Choice: the review panel of REVIEW.md runs as sub-agents for every gated change. Code and documents are written by
  the maintaining session itself.
- Reason: REVIEW.md requires fresh-context reviewers. No instruction asks for delegated implementation.
