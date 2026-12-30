OUTSIDE use: the release that the README tells a person to install reads "supported" and "the defaults are the measured configuration"; the four columns and "not measured yet" stand on the default branch alone

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h319 (use, ergonomics), 30 December 05:00 to 05:40 UTC, host x86_64. No run is needed to see this one; the runs that go with it show what follows from it.

**What a person is told to do.** README, section Install, at the tag and at the tip alike: "Build them from the newest release: in a clone of this repository, take its tag with `git checkout`. `main` holds changes that no release has yet." The newest release is `eidnara-2026.12.29` (`git tag --sort=-creatordate | head -1`), commit `64398ec5b` of 20:41 UTC on 29 December.

**What that checkout's README says of the four capabilities.**

```text
$ git show eidnara-2026.12.29:README.md | sed -n '288,292p' | cut -c1-100
| Harness | Package | State |
|---|---|---|
| Pi 1.8.0 or a later 1.x (`@earendil-works/pi-coding-agent`); CI tests 1.10.0 | `@eidnara/pi` | sup
| OpenCode 1.19.6 | `@eidnara/opencode` | supported |
| Claude Code (`@anthropic-ai/claude-code`); run once, headless, on `2.1.358` | none: the [tool mode]
$ git show eidnara-2026.12.29:README.md | grep -n 'The defaults are the measured configuration'
1558:The defaults are the measured configuration. A setting that the file does not name follows the default of each release,
```

One word, "supported", for the eight cells of Pi and OpenCode, and a sentence that every default was measured. Seat h229 filed both on 29 December against the tip of that morning.

**What the default branch says since.** The table with the four columns came with `b04a6848a` (#2358, merged 01:06 UTC on 30 December, 4 hours 25 minutes behind the tag), and with it: "Each cell says what this build serves." and "Whether a capability earns its place by a measured benefit is not measured by the repository's standing comparison yet." The sentence of L1558 is gone there (`git show origin/main:README.md | grep -c 'The defaults are the measured configuration'` prints 0). So the two published texts say opposite things of the same defaults, and the one a person holds after `git checkout <tag>` is the older.

**What the runs add.** The cells are made from `packages/e2e-tests/harnesses/{pi,opencode,claude-code}.json`, and those three files are byte for byte the same at the tag and at the tip (`git diff --stat eidnara-2026.12.29 origin/main -- packages/e2e-tests/harnesses/` prints nothing). So the table could be printed for the release as it stands, and it would be as right there as at the tip: I ran the same twelve scripted days on a build of the tag and on a build of the tip `b21f05bf5`, and of 888 compared figures 826 are alike; the 62 that differ are two texts that the tip changed (the first line of a search's answer, and one sentence more at the end of the `<project-memory>` block, 910 bytes against 767) and what also differs between two runs of one build (21 of 888: the order of the block's lines, which follows the memories' random ids, one extraction call, one first request ahead of the daemon). No cell of the table turns between the two builds (`out/same-r1-t1.txt`, `out/same-r1-r2.txt`).

**Why it matters.** The source's statement O6.5 asks that the matrix is published. Today it is published for a build that the README tells nobody to install, and the release that it tells everybody to install still carries the sentence that the campaign took back.

**What I would change.** Nothing in the product. The next release tag carries the table by itself. Until then one line in the release notes of `eidnara-2026.12.29`, or a tag cut from the tip, closes it; and since `support-matrix.test.ts` already holds the README to the harness files, a check that the newest tag's README holds the table's head would keep a later release from parting again (a gap named, not a test asked for: the lead decides whether a release gate is its place).

**Records.** The two `git show` lines above; `out/same-r1-t1.txt` and `out/same-r1-r2.txt` under `outside/h319/` on the branch `eid-outside/eid-1/outside-h319-ergonomics` and under `~/research/outside/h319/`.
