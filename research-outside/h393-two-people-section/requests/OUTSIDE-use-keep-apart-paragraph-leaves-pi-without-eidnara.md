OUTSIDE use: the keep-apart paragraph of "Two people on one machine" leaves the second person's Pi without Eidnara, and no surface says so

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h393 (use, ergonomics; O2.3). Build: default branch at `74b2e19ffc`, made and packed by the README's Install block on this host (x86_64), Pi 1.10.0, Node.js 24.24.0, Bun 1.3.14, a scripted model behind a proxy of the seat's (h239's rig).

**The sentence.** README, "Two people on one machine", last paragraph: "To keep two people apart, give each a login, or an `XDG_DATA_HOME` of their own with no `host.connection_file` that names one daemon for both and no `OPENCODE_DB` that names one database for both; for Pi set another `PI_CODING_AGENT_DIR` as well, and no session directory that both name."

**What I did.** One login: one `HOME`, one `~/.config` (one user file), one `TMPDIR`, one install directory. The first person (mira) was set up by the README's Pi steps (`pi install`, `eidnara doctor --harness pi --force`, `eidnara setup --harness pi`) with `XDG_DATA_HOME=$S/d/mira` and `PI_CODING_AGENT_DIR=$S/pi/mira`, and stated three rules in `pi --session-id standup-notes --name daily` in the folder `$S/work/harbor`. The second person (otto) did what the paragraph says and nothing else: `XDG_DATA_HOME=$S/d/otto`, `PI_CODING_AGENT_DIR=$S/pi/otto`, then `pi --session-id standup-notes --name daily` in the same folder.

**What I saw, word for word.**

- Otto's Pi opened with no `[Extensions]` line and no `eidnara:` line in the footer. No notice. (`~/research/outside/shots/k-otto-naive-open.txt`; mira's screen at the same point holds `[Extensions]` / `  dist` and `eidnara: 0 (0%)`.)
- He typed "Every commit message in this repository starts with the word brackenmoor." Files under his data root afterwards: 0 (`ls -la $S/d/otto` shows `.` and `..` alone). Model requests of his proxy: 2 of kind `conversation`, 0 of kind `memory_capture` (mira's three turns: 3 and 3).
- He typed `/eidnara-status`. Pi sent the line to the model as a message; the screen shows ` /eidnara-status` and under it ` Understood. (scripted answer 2)`. (`shots/k-otto-naive-status.txt`.) A command of the product that is typed where the product is absent goes to the model as the person's words.
- `eidnara doctor --harness pi` as otto (`runs/k-otto-naive-doctor.txt`), exit 1: `FAIL @eidnara/pi is missing from packages[]` ... `Summary: PASS 7 / WARN 0 / FAIL 1` / `Doctor found failures`. The FAIL line names no command. The cure stands in Install only (`pi install "$PWD/node_modules/@eidnara/pi"`, then `eidnara doctor --harness pi --force`); after those two as otto, `[Extensions]  dist` and `eidnara: 3K (2%) · on` showed, and his rules were stored (2 memories).

**Counts.** Of the acts the paragraph names for Pi (2: the two variables), 0 bring Eidnara into the second person's Pi; 2 more are needed (`pi install`, `doctor --force`), which the paragraph and the section do not name. Surfaces that told otto that Eidnara was absent from his session before he asked `doctor`: 0.

**Where it stands.** README.md, section "Two people on one machine" (line 484 to 487 at `74b2e19ffc`). `eidnara doctor`'s line: `packages/cli/src/commands/doctor-pi.ts` (the `packages[]` check).

**What I would change.** One clause in the paragraph: a new `PI_CODING_AGENT_DIR` holds neither Pi's sign-in nor the registration of Eidnara, so the Pi steps of Install (`pi install`, `eidnara doctor --harness pi --force`) are run again under it before the first session. And `doctor`'s FAIL line for a missing package names the command that registers it, as its WARN line for the summarizer names `eidnara setup`.

**Limits.** One run, Pi 1.10.0 alone, two people as one uid with one `HOME`. OpenCode's side of the paragraph (`OPENCODE_DB`) was not walked in this finding.
