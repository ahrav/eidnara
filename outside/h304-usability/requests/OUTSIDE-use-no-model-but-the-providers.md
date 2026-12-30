OUTSIDE use: the command takes no model but the provider's, and says "Could not load credentials from any providers" after 113 s of builds

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

**What I saw.** Two things of one cause. (1) On a host with no provider credential the documented command builds for 113 s and then ends with one line that names no provider, no variable and no cure. (2) The repository's scripted model, which its own tests put in the provider's place, cannot be given to the command: there is no flag, no variable and no word of it in the README or in `--help`. To make a run with it, as the lead's bet asks, I wrote 20 lines of TypeScript that call the command's `main` with `{ upstream: scriptedModel(truth) }`.

**The run that shows it.** Clone at `bd29b007b` (the head of pull request #2366), fixture and addon built, my own workflow, on the seat's worker (x86_64). The environment of the command held no AWS credential and named a credentials file and a configuration file that do not exist:

```
$ env -u AWS_PROFILE ... AWS_SHARED_CREDENTIALS_FILE=/nonexistent/credentials AWS_CONFIG_FILE=/nonexistent/config AWS_EC2_METADATA_DISABLED=true \
  bun run --cwd packages/e2e-tests eval:compare --harnesses harnesses/opencode.json --workflow .../workflow.json \
  --inputs .../inputs.json --labels .../labels.json --out .../runs/trial-1
$ bun scripts/eval-compare.ts --harnesses harnesses/opencode.json ...
      (100 s with no line: `ps` shows `cargo build -p daemon --example eval_runner --features eval-runner --locked`)
$ bun run --cwd ../opencode-plugin build && bun run ensure:pi-dist
      (the two bundles' builds, 30 lines)
eval:compare: Could not load credentials from any providers
error: script "eval:compare" exited with code 1
(status 1, 113 s; log b09-trial-no-provider)
```

`--help` says of the model: "It needs: a harness file for each harness, a workflow file, a model the provider answers for". The provider is named under "Eidnara on/off evaluation" alone ("AWS credentials that Bedrock answers for in `AWS_REGION`, else `us-west-2`"), which is the section of the other command.

**Where it stands.** `packages/e2e-tests/scripts/eval-compare.ts`, `run`: `upstream: given.upstream ?? providerUpstream()`, and `given` comes from a caller in code alone. Its comment says "What refuses a run stands ahead of the first build and of the install of Pi"; the model's check (`checkModel` in `src/ab-eval/compare.ts`) stands behind the build of `eval_runner` and of the bundles. `providerUpstream` in `src/ab-eval/gateway.ts` is a Bedrock client.

**What it costs.** A newcomer cannot make the smallest run without a Bedrock account, though the repository holds all that a run without one needs. A campaign's seat or a CI job that wants a run with the scripted model must copy the tests' wiring. An operator with the wrong profile waits two minutes for a sentence that does not name Bedrock.

**What I would change.** (1) Send the one request to the model ahead of the builds, and let the sentence name the provider, the region it used and the README's line on credentials. (2) Print one line ahead of the build of `eval_runner` ("building eval_runner, about two minutes on the first run"). (3) Give the command a documented way to take the scripted model for a trial, for example `--scripted <file>` with the file that tells the model each task's answer, and have such a run state it in its manifest's `model` value and refuse `--kind` with it; my wrapper and the file it reads stand on my branch as the smallest form of it.

**Seen again at the pull request's newer head `323874e21`** (logs r05, r06): the same sentence, behind the two bundles' builds, in 8 s and 7 s once `eval_runner` is built; the 113 s above were its first build on the clone. At that head the install of Pi (172 MB through npm) stands ahead of the model's first call as well (`ensurePiInstall` in `run`).

**A prototype of (3).** The patch `outside/h304-usability/patches/0003-take-the-scripted-model-for-a-trial.patch` on my branch `eid-outside/eid-1/outside-h304-usability` applies to `323874e21` (two files, 13 lines added): a flag `--scripted <file>` that gives `scriptedModel` of `src/ab-eval/scripted-model.ts` the file's truth as the upstream, and a refusal of it with `--kind`. With it, and with no credential in the environment, the documented command line made my whole trial (log p04): `bun run --cwd packages/e2e-tests eval:compare --harnesses harnesses/opencode.json --workflow .../workflow.json --inputs .../inputs.json --labels .../labels.json --thresholds .../thresholds.json --scripted .../truth.json --out .../runs/p04`, status 0 in 173 s, correctness 2/4, 4/4, 4/4, 2/4 in both cells as through my wrapper. With `--kind development` beside it: `eval:compare: --scripted is for a trial, and a run of record takes the provider's model. Nothing was started.` `--help` lists the flag. `bunx biome check` and `bunx tsc --noEmit -p tsconfig.json` are clean with it and `bun test scripts/eval-compare.test.ts` reads 33 pass, 0 fail. The patch adds no test, does not check the file's form beyond what `scriptedModel` refuses, and does not yet state in the manifest that the model was scripted; those are what a ticket would add.

**The sibling command already says it well.** `eval:ab` at the default tip `4b1fc29ab`, with the same environment and no credential, in its first second and ahead of its builds (log q06): `eval:ab: Amazon Bedrock in us-east-1 gave no answer for global.anthropic.claude-opus-5-6: Could not load credentials from any providers. No arm was started.` The sentence stands in `packages/e2e-tests/scripts/eval-ab.ts` (line 429 at the default tip, line 414 at `323874e21`): the provider, the region, the model and what was not started. `eval:compare` at `323874e21` prints the cause alone, behind the install and the builds. Change (1) is to say for `eval:compare` what `eval:ab` says, at the place where `eval:ab` says it.
