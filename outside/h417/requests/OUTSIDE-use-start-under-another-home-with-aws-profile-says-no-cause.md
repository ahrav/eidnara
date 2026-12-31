OUTSIDE use: the first start of a second organization's daemon under another `HOME`, from a shell that exports `AWS_PROFILE`, answers `stopped (harness_unavailable)` with no word of the cause, and `doctor` sends the operator back to `start`

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h417 (use, usability; O2.7), host x86_64, the default branch at `0674f79024`, installed by the README's Install block. It answers the avenue that seat h339 left open in its result ("`eidnara daemon start` from a shell that carried the seat's own environment answered `stopped (harness_unavailable)` with `\"remediation\":null`; … which variable it was I did not find"): the variable is `AWS_PROFILE`, where `AWS_REGION` is set too and the launch's `HOME` does not hold that profile.

**Why an operator of two organizations meets it.** The README's organization paragraph asks for "a data root each, served by a daemon that runs as a user of that organization alone". The operator's own shell exports `AWS_PROFILE` and `AWS_REGION`, as a shell does that works with Bedrock (this seat's own did). The start of the second organization's daemon then runs with another `HOME`, the service user's, and the operator's variables (`sudo -E -u …`, `su` with a preserved environment, a unit file that copies the environment). I had no second login on this host, so I gave the launch a `HOME` of its own, which is the part of a second user that matters here.

**What I did, and saw word for word** (`runs/aws-profile.txt`; each launch under `env -i` with the variables on its line and `HOME=$S/home`, which holds no `.aws`):

```
$ AWS_PROFILE=work AWS_REGION=us-east-1 XDG_DATA_HOME=$S/x eidnara daemon start   # a profile that this HOME does not hold
Daemon start: stopped (harness_unavailable)
Check lifecycle.fences: pass (healthy)
Check lifecycle.publication: skip (healthy)
Versions: release=0.1.0 context=0.1.0 local_embeddings=0.1.0 model_execution=0.1.0
 exit=1
$ … eidnara daemon start --json | the members reason and remediation
{"state":"stopped","reason":"harness_unavailable","remediation":null}
$ … eidnara daemon doctor | head -2
Daemon doctor: stopped (not_running)
Remediation: run_daemon_start
$ XDG_DATA_HOME=$S/x eidnara daemon start                       # the same line without the profile
Daemon start: running (started)
```

The daemon's log under the root (`$S/x/.eidnara-coordination/eidnara.log`) ends with three lines on the configuration file, the reviewer's gate and the search lifecycle, and none on credentials. The neighbouring case does say its cause: with `AWS_PROFILE=work` and no `AWS_REGION` the same command answers `Daemon start: unavailable (harness_unavailable)` and "The AWS source selection is not admissible (AWS_REGION: missing). Set AWS_REGION, or unset AWS_PROFILE."

**The count.** Commands until a word names the cause: none of the three the product offers (`start`, `start --json`, `doctor`); `start` answers a reason with no remediation, `doctor` answers the remediation `run_daemon_start`, and the two point at each other. Bytes on the screen that name `AWS_PROFILE`, `HOME` or a profile: 0.

**What the documents say.** README, under the provider keys: "With `AWS_PROFILE` set, the daemon renews the credentials by itself, and the profile must resolve from the same `HOME`. When it does not, the daemon stays off and `eidnara daemon start` reports `harness_unavailable`." So the cause is documented, 130 lines below the organization paragraph (lines 905 and 775 of the README at this commit), under a reason word that the README also uses for two other causes (a restart from a shell without the daemon's keys; a build that does not know the kept harness release).

**Where it stands.** `packages/cli/src/commands/daemon.ts`: the hint is printed only for the policy's own refusal, `result.reason === "harness_unavailable" && result.state === "unavailable"` (`harnessHint`); the launcher's refusal of a profile that does not resolve comes back with the state `stopped`, and its comment says "The launcher gives the reason for other causes too and does not say which".

**What I would change.** Have the launcher say which cause it met (a line on standard error as it has for a refused data root, or a member of the result), and have the CLI print for `stopped (harness_unavailable)` at `start` at least the candidates: "`AWS_PROFILE` is set and its profile did not resolve from `HOME=<path>`: unset it, or start the daemon with the `HOME` that holds it". `doctor` should not answer `run_daemon_start` where the last `start` under the same environment was refused for this reason.

**Limits.** One host, one build, each line run once or twice. No second login, so the second user is a second `HOME` here; a real `sudo -u` without `-E` drops `AWS_PROFILE` and does not meet the case.
