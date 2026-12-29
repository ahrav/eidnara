OUTSIDE use: no check of the repository asks which release a person's harness moves to; the weekly job that asks the outside world would have told of OpenCode 2

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h258 (use, ergonomics), 29 December, host x86_64, the default branch at `6b2eedd55f0a60c04bc155e449c62652fe15ed71`. It answers the lead's question for the smallest check, run by the repository, that would have told of the break of `OUTSIDE-use-opencode-2-loads-no-eidnara` ahead of the person.

**What the repository checks today.** `.github/workflows/ci.yml` installs two releases by name and no other: `npm install -g opencode-ai@1.19.6` (line 1205) and `@earendil-works/pi-coding-agent@1.10.0` (line 1289). `grep -n -i 'npm view\|dist-tag\|opencode\.ai\|pi\.dev' .github/workflows/*.yml`: 0 lines. So 0 steps ask what a harness's own update command would install. One workflow already asks the outside world weekly whether it still is what the repository names: `.github/workflows/build-inputs.yml`, "every locked source answers with its locked bytes", Mondays 05:00.

**The two questions a person's harness asks, and their answers on this host today.**

```
$ curl -fsSL https://opencode.ai/update/api/latest/cli/npm
{"channel":"latest","name":"cli","distribution":"npm","version":"2.7.0","metadata":{"package":"@opencode/cli", …
$ npm view @opencode/cli dist-tags.latest
2.7.0
$ npm view opencode-ai dist-tags.latest
1.19.6
$ npm view @earendil-works/pi-coding-agent dist-tags.latest
1.12.0
```

The first is what OpenCode's install script and `opencode upgrade --major` read; the third is the old package, whose `latest` stays at 1.19.6 and so shows nothing. Against what the repository names: Pi 1.12.0 is one of the three releases with a closure (`release/harness-closures/pi-linux-x64-1.12.0-node-24.24.0.json`), and my run on it passed every act (`OUTSIDE-use-table-pi`); OpenCode 2.7.0 is not `release/harness-closures/opencode-linux-x64-1.19.6.json`, and my run on it failed 11 of 14 acts (`OUTSIDE-use-table-opencode`).

**How long it would have been red.** `npm view @opencode/cli time`: `2.0.0` on 2026-09-11, `2.7.0` today at 08:43 UTC. OpenCode 1.19.6 itself is of 2026-11-17. So the question "is the newest release that OpenCode's own updater names one that Eidnara knows" has had the answer no for 109 days, since before the release that the README names was published. Today 1.19.6's home screen carries `/update to upgrade to OpenCode 2.0`; 1.18.35's does not (`out/tui-o-1196.txt`, `out/tui-o-11835-autoupdate.txt`).

**The smallest check, in two sizes.**

1. A step in the weekly `build-inputs.yml` (or a job beside it on the same schedule): the four commands above, compared with the releases that `release/harness-closures/` names. Red when the newest release a harness's updater names has no closure. It needs no build and no model. It tells the maintainers within a week of a release, and for OpenCode 2 it would have told in September.
2. Behind a red of the first: the same weekly job installs what the two addresses name and runs the load smoke that the repository has for Pi (`pi-smoke` in `packages/e2e-tests`: the built extension, the fixture daemon, one mock turn, "the daemon's m0 leads the provider request") on it, and its counterpart for OpenCode. Red when the first request lacks the block or the tools. On 2.7.0 it is red at the plugin's load ("Plugin must export a default definition with an id and an effect or setup function").

Size 1 alone would have been enough for this break; size 2 tells a harmless new release (as Pi 1.12.0 was) from a breaking one without a person's run.

**What a green would not establish.** That the acts work on the new release beyond the first request; my tables are the only run of those, one run a cell.

**Limits.** The answers are those of 12:55 UTC on 29 December. I ran no workflow and changed no file of the repository.
