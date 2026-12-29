OUTSIDE use: back from OpenCode 2 the README's install line fails, and what was typed there is in no session and in no memory

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h258 (use, ergonomics), 29 December, host x86_64. Build: the default branch at `6b2eedd55f0a60c04bc155e449c62652fe15ed71`, installed by the README; the person of `OUTSIDE-use-opencode-2-loads-no-eidnara`, who took `opencode upgrade --major` to OpenCode 2.7.0, found that Eidnara is gone there, and now wants the README's release back. Records: `~/research/outside/out/move-o-3.txt`, `move-o-3b.txt`, `move-o-3c.txt`, `move-o-7.txt` (the way back, walked twice), `acts-o-r1196b.json` (the acts on 1.19.6 behind it), `export-old-on-270.json`, `export-old-on-1196-back.json`.

**1. The README's line for the supported release fails with npm's word.** README, Install: "For OpenCode, install release 1.19.6: with npm (`npm install -g opencode-ai@1.19.6`) …". Typed on the machine that holds OpenCode 2.7.0 (`out/move-o-7.txt`):

```
$ npm install -g opencode-ai@1.19.6
npm error code EEXIST
npm error path /…/o/g/bin/opencode
npm error EEXIST: file already exists
npm error File exists: /…/o/g/bin/opencode
npm error Remove the existing file and try again, or run npm
npm error with --force to overwrite files recklessly.
exit 1
```

`opencode upgrade --major` had put `@opencode/cli` in the place of `opencode-ai`, and its `bin/opencode` holds the name. `eidnara setup --harness opencode` sends the person to the same line: "Setup cancelled: make `/…/opencode --version` print its version on a line of its own, or put opencode-ai@1.19.6 first on PATH, and try again."

**2. The harness's own command has no way back.** `opencode upgrade 1.19.6` on 2.7.0: `npm error notarget No matching version found for @opencode/cli@1.19.6.` / `└ Failed`, exit 1.

**3. What works**, found by reading OpenCode 2's help, in two steps that no document of Eidnara's names: `opencode uninstall --force` ("Uninstall OpenCode, keeping session data, configuration, and state"; it removes `~/.cache/opencode`, stops OpenCode 2's background service and runs `npm uninstall --global @opencode/cli`), then `npm install -g opencode-ai@1.19.6`. Behind them `opencode --version` prints `1.19.6`, `eidnara doctor --harness opencode` is `PASS 11 / WARN 0 / FAIL 0`, and every act works as before the move (`out/acts-o-r1196b.json`: the old session opens, 21 of 21 requests hold the block, the tools and the summaries; a rule, a correction, a fold, a search, a mark and a note all as on the first day).

**4. What was typed on OpenCode 2 is not in the session on 1.19.6, and what is typed on 1.19.6 is not in the session on OpenCode 2.** The old session `ses_d3e4c7296ffecgS76tftMR27Ek`, exported by each program after the person had typed in both:

| Word of a typed line | typed on | `opencode export` on 1.19.6 (2,870,719 bytes) | `opencode session export` on 2.7.0 (1,451,408 bytes) |
|---|---|---|---|
| `zarquon42` | 1.19.5, before the move | 14 | 5 |
| `zarquon44` (a rule) | 2.7.0 | 0 | 1 |
| `zarquon64` (a correction of `zarquon06`) | 2.7.0 | 0 | 1 |
| `zarquon46`, `zarquon66` | 1.19.6, behind the first way back | 9, 9 | 0, 0 |

OpenCode 2 keeps its own line of each session from its first start on, in the same `opencode.db` (which it also sets to mode 0600 and which 1.19.6 still opens), and OpenCode 1 goes on with its own. Neither tells the person. So the 13 typed lines of the old session on OpenCode 2 (each answered "Input is too long") and the 7 of the new session there are gone from every session the person can open on the README's release.

**5. Eidnara's part: 4 statements, 0 stored, 0 words.** Of the two rules and two corrections typed on OpenCode 2, none is in the memory behind the return: `opencode run --command eidnara-memory-mark -- list zarquon44` answers "No memory of /…/o/work/shop has "zarquon44". A rejected memory is not listed, and one that a correction replaced can be missing as well." (the same for `zarquon64`, `zarquon45`, `zarquon65`); `zarquon44`, `zarquon64`, `zarquon45` and `zarquon65` stand in 0 of the requests that the scripted model got from the three sessions behind the return (`peer-logs/o/r1196b-old.jsonl`, `-new.jsonl`, `-check.jsonl`), and the first request of a new session still gives the two rules the person corrected (`zarquon06`, `zarquon01`). The README's sentence for an update, "of a session that goes on what you typed so in the last 48 hours" is read for memory, does not reach them, since 1.19.6's session never held them. No surface says that a stretch of the person's typing was outside Eidnara: `/eidnara-status` in the old session on 1.19.6 shows `Passes: 58 received, 0 rejected` and names no gap, `eidnara daemon status` counted `stored 229` before and after the stretch on OpenCode 2, and the doctor passes.

**What I would change.**

1. README, beside the row for OpenCode: the way back from OpenCode 2 in its two steps (`opencode uninstall --force`, then `npm install -g opencode-ai@1.19.6`), and that what was typed in OpenCode 2 stays in OpenCode 2's own line of the session, so rules stated there have to be stated again.
2. `eidnara setup`'s cancel text: name `opencode uninstall` where the program found is OpenCode 2, since "put opencode-ai@1.19.6 first on PATH" leads to `EEXIST`.
3. Nothing in the product can read OpenCode 2's line of a session today, so I would not try to capture from it; a sentence is enough.

**Limits.** One person, the way back walked twice with the same result; npm 11.21.3 and a global prefix of the person's own (`NPM_CONFIG_PREFIX`); OpenCode 2.7.0 alone; a person who installed OpenCode by its install script or another package manager has another first step, which I did not walk.
