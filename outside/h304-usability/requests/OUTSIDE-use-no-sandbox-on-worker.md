OUTSIDE use: on a campaign worker no run of record can start, since the sandbox cannot stand there

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

**What I saw.** The campaign is about to make its own first run of record with `eval:compare` (pull request #2366, head `bd29b007b`). On this worker (x86_64, the seat h304's) the command refuses every run of record in its first second, and nothing an operator can do on the worker lifts it: the worker's processes carry `no_new_privs`, so `sudo` cannot become root, and the kernel refuses a user namespace as well. A trial (no `--kind`) runs whole on the same worker.

**The run that shows it.** Fresh clone at `bd29b007b`, the release fixture and the addon built, a workflow, labels and inputs of my own, the scripted model in the provider's place:

```
$ bun <wrapper> --harnesses harnesses/opencode.json --workflow .../workflow.json --inputs .../inputs.json \
    --labels .../labels.json --thresholds .../thresholds.json --kind development --out .../runs/record-1
eval:compare: a run of record needs the sandbox (passwordless `sudo` that can create mount and PID namespaces). Nothing was started.
(status 1, 1 s; log b16-record-1)

$ sudo -n true
sudo: The "no new privileges" flag is set, which prevents sudo from running as root.
sudo: If sudo is running in a container, you may need to adjust the container configuration to disable the flag.

$ grep -E 'NoNewPrivs|CapBnd' /proc/self/status
CapBnd:	0000000000000000
NoNewPrivs:	1

$ unshare --user --map-root-user --mount --pid --fork --mount-proc /bin/sh -c 'mount -t tmpfs tmpfs /tmp'
unshare: unshare failed: No space left on device
```

The refusal names `sudo`; it does not say why `sudo` failed here. The probe (`sandboxAvailable` in `packages/e2e-tests/src/ab-eval/sandbox.ts`) runs `sudo -n --preserve-env unshare --mount --pid --fork --mount-proc --propagation private /bin/sh -c ...` and keeps the status alone, so the two lines of `sudo` above, which hold the cause, are not shown.

**Why, on this worker.** The seat's session is itself a sandboxed process: process 1 of its namespace is `bwrap --die-with-parent --unshare-user ...` under `tsw-chain.service`, `NoNewPrivs` reads 1 for it and for every process below it, and `/usr/bin/sudo` shows as owned by `nobody` (`ls -la /usr/bin/sudo`: `---s--x--x. 1 nobody nobody`). So the stop is not of this seat alone: each session that the campaign starts in that way meets it, and the campaign's run of record has to be made by a process outside that sandbox. I looked no further into the harness than these three lines.

**How I went on.** To see the rest of the path I put stand-ins for `sudo`, `mount`, `umount` and `setpriv` on the launcher's path, as the repository's own test does (`withoutNamespaces` in `src/ab-eval/invented-harness.ts`), and gave `isSandboxed: () => true` in code. The run then went through and left a gate object (table part 2, row 29). That run is no run of record: no namespace stood, and its report says "sandbox: on" for each arm all the same, because a record's `run.sandbox` states how the arm was launched and nothing looks from inside the arm.

**Where it stands.** `checkRecord` in `packages/e2e-tests/scripts/eval-compare.ts` (the first of its refusals); `sandboxAvailable` and `sandboxScript` in `packages/e2e-tests/src/ab-eval/sandbox.ts`.

**What I would change.**

1. For the campaign, today: make the run of record on a host where this line ends with 0, and try the line before anything is built: `sudo -n --preserve-env unshare --mount --pid --fork --mount-proc --propagation private /bin/sh -c true; echo $?`. On this worker it prints the two lines of `sudo` and 1. A worker that the harness starts under `no_new_privs` cannot be mended from inside.
2. In the README's "A comparison of record": that one line as the first prerequisite, with the sentence that a container or an agent's session with `no_new_privs` cannot make a run of record.
3. In the refusal: the probe's own standard error behind the sentence, so that the operator reads "no new privileges" and not only "passwordless sudo".
4. A way to ask for every refusal of a run of record without starting one (`--plan` with `--kind` answers the plan and checks nothing of the host today): on this walk the needs came one a start, six refused starts in all (the sandbox, the payload manifest, `--out`, then the workflow, the labels and the thresholds one after another; table part 2, rows 21 to 28). `--plan --kind development` printed the plan and ended with 0 on this worker, where four of the six stood unmet (log c13-plan-with-kind).

**Seen again at the pull request's newer head `323874e21`** (log r08): the same sentence in the first second. At that head the refusal stands ahead of every other check of a run of record.
