OUTSIDE use: the table of the work laptop, condition by step

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h250 (use, ergonomics), host x86_64, build `origin/main` at `532923fca776c43ba5387160766a2edce79a460a`, Pi 1.12.0, OpenCode 1.19.6, Node.js 24.24.0, Bun 1.3.14, npm 11.21.3. A scripted model answers as Amazon Bedrock; no provider and no account. One walk a condition, each with a home, a clone and an install of its own.

**The 17 steps.** 01 `bun install`, 02 `cargo build`, 03 `build:native`, 04 `bun run build`, 05 `inputs:fetch`, 06 `payload:release`, 07 the pack loop, 08 `npm install`, 08b install Pi, 08c install OpenCode, 09 `pi install`, 10 `eidnara doctor --harness pi --force`, 11 setup for Pi, 12 setup for OpenCode, 13 first Pi session (a rule typed, then the status), 14 second Pi session, 15 OpenCode session.

**The kinds.** W: worked as written. G: worked behind a guess. L: failed with words that led to the cure. N: failed with words that did not. 0: failed with no word. X: not finished by the seat.

| condition | W | G | L | N | 0 | X | steps that are not W | minutes to the stored rule |
|---|---|---|---|---|---|---|---|---|
| none (control) | 16 | 1 | | | | | 08b G | 5.1 |
| 1. proxy with the company's certificate, `NODE_EXTRA_CA_CERTS` | 16 | 1 | | | | | 08b G | 5.5 |
| 1b. the same, the proxy asks for a login in its address | 16 | 1 | | | | | 08b G | 5.1 |
| 1c. the same as 1, the root by `NODE_USE_SYSTEM_CA` and `SSL_CERT_FILE` | 16 | 1 | | | | | 08b G; folding fails later, below | 5.1 |
| 2. registry mirror in `~/.npmrc`, the public one closed | 14 | 1 | | 2 | | | 08b G; 13, 14 N (not the mirror's doing, below) | 5.5, in the second session |
| 3. home that refuses execution, data root in it | 13 | 1 | | 3 | | | 08b G; 13, 14, 15 N | never; with `XDG_DATA_HOME` moved, in the first session |
| 4. data and configuration moved to a path with spaces | 16 | 1 | | | | | 08b G | 5.5 |
| 4b. clone, install and project in paths with spaces as well | 16 | 1 | | | | | 08b G | 5.1 |
| 5. login shell `fish`, its profile prints a line | 15 | 2 | | | | | 07 G (bash), 08b G | 5.4 |
| 6a. umask 077 | 16 | 1 | | | | | 08b G | 5.3 |
| 6b. umask 002 | 16 | 1 | | | | | 08b G | 5.3 |
| 7. another Node.js first on the path (26.15.1, **not an older one**) | 15 | 1 | | | | 1 | 08b G; 11 X | 5.3 |
| 8. no compiler | 15 | 1 | 1 | | | | 02 L, 08b G | 5.1, with the compiler put back |
| **sum of 221** | **200** | **14** | **1** | **5** | **0** | **1** | | |

The minutes are the sum of the steps' own times on 96 cores, with up to four walks side by side. They hold no reading time, and nobody typed: a program did. They are a floor and no measure of a person. From 5 I took off 120 s, and from 7 about 113 s, that my rig waited by its own faults.

**What each condition was made of, and where it is not the lead's condition.**

- **3 is imitated.** I may make no mount here. EACCES came from a preloaded shim (it reached the harness) and from strace's injection at the launcher. Step 13 failed under the injection, step 15 under the shim; step 14 follows from 13 and was not run. Under the shim alone 13 and 14 worked, since the launcher drops the shim. A real `noexec` mount was not run.
- **7 is a substitute.** The host holds no Node.js older than 24, and the bounds forbid a download. So "an older Node first on the path" was **not run**. The README asks for 24.15 or newer, and `packages/cli/src/index.ts` holds a message for an older one, which I read and did not see printed. With 26 first, setup asks whether to fetch a Pi and a Node.js. I did not answer yes, since that downloads a Node release; my rig left the question open until its time limit, behind the written configuration. Memory worked; folding would not without the fetch, and a notice says so with the step.
- **5 is `fish -l -c`**, a login shell and no interactive one. `zsh` is not on the host and was not run.
- **1 has no real firewall.** The person's programs had no route but loopback by the shim; strace shows the daemon's own calls went to the proxy (condition 1 alone).
- **8 is a `PATH` without compilers**, not a machine without them.
- **2** closed the 24 addresses that the public registry's name gave at that minute, by the shim.

**Checks beside the 17 steps.**

| check | outcome |
|---|---|
| Folding under 1 (16 long turns a harness) | 6 summarizer calls in Pi, 6 in OpenCode, all by the proxy |
| Folding under 1b | 6 and 6; the proxy's password stands in no file below the data root, the configuration, the logs or the session records |
| Folding under 1c | 0 in Pi, in two sessions; N. OpenCode: 0, by my stand-in for the store (`OUTSIDE-use-system-store-root`) |
| Data root made under one umask, used under the other, both ways | rule found in Pi and OpenCode, doctor PASS 9 / FAIL 0; no file below the data root readable by others; one directory, `context/model-context-limits`, was made 0775 under umask 002, below a 0700 parent |
| A data root of 104 bytes with spaces | refused with words that lead to the cure, in `daemon start`, the doctor and Pi: L |
| Proxy that refuses Hugging Face | `inputs:fetch` fails: L for asking an exception, no word on carrying the files in (`OUTSIDE-use-install-small-stops`) |

**Outside the directories the README names (control).** In the home: `~/.bun` 26,206 files (510 MB), `~/.cargo` 18,225 (365 MB), `~/.cache/opencode` 1 (7 MB), `~/.config/opencode/node_modules` 3,649 (64 MB). `~/.npm` (1,200 files, 999 MB) is named, with "about 550 MB". In `$TMPDIR`: about 600 files, 25 MB, of which the README names the 2 plugin logs. In `/tmp`, whatever `TMPDIR` says: 3 entries, 13 MB, from the daemon's OpenCode (`OUTSIDE-use-daemon-opencode-tmp`). All but the last come from Bun, cargo, Node.js and OpenCode themselves.

**Step 13 and 14 under condition 2.** The first rule was not stored in the session it was typed in, and the second session's block and search did not have it. The mirror is not the cause: it is a race of the daemon's first start, seen in 4 of 122 first starts: this one, two under condition 6a and one under condition 4, and in none of 27 later first starts under condition 2. `OUTSIDE-use-first-rule-race` has the count.

**What the bet expected and what came.** I expected at least three of the eight conditions to stop the README's path with words that do not lead to the cure. One did (3), by an imitation; a variant of 1 stops folding with such words, behind the README's path. The proxy, the mirror, the spaces, both umasks and the shell's printed line, where I expected faults, held. The older Node.js is open.
