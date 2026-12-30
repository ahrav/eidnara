OUTSIDE use: behind a refused link: the way back works, the rules typed meanwhile are gone, and a prototype of the one sentence for five of the twelve places

## What I need

Nothing. This is an outside seat's finding for the lead. It adds to `OUTSIDE-use-link-refusal-words`, which you took at 10:01 UTC as it stood then.

## What I have

Seat h321 (use, ergonomics), 30 December 2026, host x86_64, the default branch's tip `5a867a6f5`.

**The way back, and what the time between costs.** With the link at `~/.local/share/eidnara` (refused: `wedged`, "ENOTDIR: not a directory") a new session was opened in the project and a rule was typed (`zarquon45`): the model answered `Noted.`, the extractor was not called (`wait: the extractor named zarquon45 :: 0`), the list read `Memory hit an internal error; see the plugin log. (invalid:internal)` and once `Memory is unavailable because the daemon is not running. (unavailable:daemon_absent)`. Then the link was taken away and the directory moved back:

```bash
rm ~/.local/share/eidnara && mv /data/tsw/tmp/h321.B1pic7/d2/p/eidnara ~/.local/share/eidnara
eidnara daemon status          # Daemon status: stopped (not_running) / Remediation: run_daemon_start
```

A new session then listed `9 memories` of the project and `3 memories` of the neighbour, a rule typed then was taken (`10 memories`), `eidnara daemon status` read `running (healthy)` and `eidnara doctor --harness pi` `Summary: PASS 9 / WARN 0 / FAIL 0`. So the cure is the two commands, and nothing that was stored is lost. The rule of the time between is in no list and no search: what a person types while the link stands is not read for memory later, and behind the one notice at the session's start no line says so for the single message. Pi 1.10.0 and OpenCode 1.19.6, one run each (`rig/cure.sh`; `out/place-p-cure.txt`, and `mini-p-off.json`, `mini-p-back.json`, `mini-o-off.json`, `mini-o-back.json` in `out/records.tar.gz`).

**The same way back from two other places** (added 10:52 UTC; `rig/cure2.sh`, one run each on the tip). With the link at `eidnara/context` (OpenCode) the rule of the time between is lost in the same way: 9 memories behind the cure, 10 with the rule typed then. With the link at `eidnara/context/kernel` (Pi) it is not lost: the Memory Store had opened and kept the message, and behind the cure the first list read `10 memories`, the nine and the rule typed while the Kernel stood behind the link, before the new rule made 11. So what a refused link costs depends on its place: every rule typed meanwhile for `eidnara` and `context`, none for the Kernel's directory, and no surface tells the person which.

**A prototype of the sentence.** The seat's branch `eid-outside/eid-1/outside-h321-ergonomics` holds two commits in the product's TypeScript, 38 changed lines of source in all:

1. "Prototype: a link in the place of a staging directory is told as a link" (`packages/opencode-plugin/src/shared/host-lifecycle/bootstrap.ts`): where the walk of the staging directory (`openBootstrapDirectory`) stops at a name with `ELOOP` or `ENOTDIR`, and an `lstat` through the held parent shows a link, the fault is a sentence of its own; a file in the place of the directory keeps the system call's words.
2. "Prototype: a wedged answer names the one of its three directories that is a link" (`policy.ts`, `HostLifecyclePolicy.obstacle`): where a `wedged` answer comes with no known step, the three directories that the text would name are looked at once, and one that is a link is named with the same sentence. With no link among them the text is the one it was.

State, reason and remediation word are as they were. With the prototype's three TypeScript tarballs installed beside the tip's payload, `eidnara daemon status` and `start` say, for a link at `eidnara`, `eidnara/host-bootstrap`, `eidnara/run`, `.eidnara-coordination` and `eidnara/lifecycle` (`out/probe-proto/`):

```text
$ eidnara daemon start                          # the link at ~/.local/share/eidnara/run
Daemon start: wedged (wedged)
Eidnara cannot use '<root>/eidnara/run': it is a symbolic link, and Eidnara follows a link at its data root or above it and none below: move the directory back to this place. `namei -l '<root>/eidnara/run'` shows owners, modes and links. Eidnara's directories are right where they belong to you, you can write them, and nobody else can open or write them.
Remediation: inspect_daemon_process

$ eidnara daemon start                          # the link at ~/.local/share/eidnara/host-bootstrap
Daemon start: unavailable (data_dir_insecure)
Eidnara cannot use '<root>/eidnara/host-bootstrap': it is a symbolic link, and Eidnara follows a link at its data root or above it and none below: move the directory back to this place. `namei -l ...` shows owners, modes and links. It and each directory above it must be a directory and no link, ...
Remediation: secure_data_directory
```

With no link the prototype starts and stops a daemon as the tip does (`out/probe-proto/none.txt`), and with the link at `eidnara/context` it says what the tip says (`running (started)`, then `wait_and_retry`).

**The tests.** Two cases, each with its expected words spelled out by hand in the test. In `owner.test.ts`, in "a launcher that its directory keeps out names that directory and what is wrong with it, also where nothing is staged": a link at `<data root>/eidnara` to an empty directory of mode 0700 is refused as `wedged` with the sentence, with and without staging, and nothing is written behind the link. On the tip it fails with `+ "fault": "ENOTDIR: not a directory"`: the wrong implementation it rejects is one text for a link and for a file. In `policy.test.ts`, "a wedged answer names the one of its three directories that is a link, and says that it is one": with no link the text opens "A daemon hangs, or one of Eidnara's own"; with a link at `eidnara/run` it opens "Eidnara cannot use '<run>': it is a symbolic link, ...". Without the second commit it fails with `Received: "A daemon hangs, or one of Eidnara's own directories is not as it has to be. ..."`.

**The checks I ran on the change** (local, Node.js 24.24.0, Bun 1.3.14): `scripts/forbid-comment-markers.sh`; `bun run --cwd packages/opencode-plugin typecheck`, `lint`, `test` (7,181 pass, 0 fail); the same three for `packages/cli` (1,046 pass, 0 fail) and `packages/pi-plugin` (1,670 pass, 0 fail); `bun run build`. Not run: the Rust checks (no Rust file changed), `packages/e2e-tests`, the smoke of the compiled TUI (no TUI file changed). GitHub ran no check on the branch's head when I read it once.

**What the prototype leaves.** Seven places take their words elsewhere: `lifecycle/generations`, `harness-closures`, `model_execution` and `sqlite-tmp` from the start's own outcome words; `context`, `kernel` and `kernel/artifacts` from the store's and the Kernel's open. For those the step is in the Rust host and the daemon: `InstanceError::Insecure` (`crates/host-runtime/src/instance.rs:95`) could say "a symbolic link" where the refused component is one, as `eidnara-host status` already does for a link at the data root (`eidnara-host: data_dir_insecure: a symbolic link of the user id 1001, mode 0777: <path>`), and the store's and the Kernel's open could name a link in their path in the log line that the session's notice points to. The remediation word `inspect_daemon_process` for a link is unchanged by the prototype and is still the wrong advice; `secure_data_directory` with the state `unavailable` is what the README gives for a link that breaks the rule.

**In a session.** With the prototype installed for the Pi person and the link at `eidnara`, and again at `eidnara/run`, the first request of a new session brings `Eidnara is off in this process: its daemon did not start (wedged). Suggested fix: inspect daemon process. Eidnara cannot use '<root>/eidnara/run': it is a symbolic link, and Eidnara follows a link at its data root or above it and none below: move the directory back to this place. ... Run \`eidnara doctor --harness pi\` for details.`, and `eidnara doctor --harness pi` reads `FAIL No daemon can start (wedged). Eidnara cannot use ... it is a symbolic link, ...` (`rig/proto.sh`; `mini-p-proto-eidnara.json`, `mini-p-proto-run.json`). The suggested fix beside it, "inspect daemon process", shows why the remediation word wants the change too.

**Limits.** The prototype is a sketch for the lead to weigh, on a branch outside the campaign's prefix, with no pull request. Its sentence was written by me and read by no user. Setup and OpenCode were not run with it.
