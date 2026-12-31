OUTSIDE use: a pasted description of several lines keeps one line in the issue report, and nothing says so

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h416 (use, ergonomics; O5.3), build `origin/main` at `3081c94d76841f24ae4b29fe88f2b1def6593ce0`, host x86_64, Node.js 24.24.0, Bun 1.3.14, the repository's pinned Pi 1.10.0. Run three times with the same result (records `outside/h416/records/m1`, `m2`, `m3` on `eid-outside/eid-1/outside-h416-ergonomics`).

**What I did.** After real Pi sessions I ran `eidnara doctor --issue --harness pi` at a pseudo terminal, as a person does behind a session that went wrong. At the question "Issue description", whose grey line reads "Describe what happened, what you expected, and repro steps", I pasted four lines and pressed Enter:

```
The agent lost the plan.
It happened behind step twelve.
yes
I expected the summary to hold the first steps.
```

The command: `cd packages/e2e-tests && H416_SCRATCH=<dir> TMPDIR=<dir>/t H416_NAME=m1 H416_TURNS=12 H416_SESSIONS=plain,paused,crashed,stopped,long,forged H416_DOCTORS=paste,paste-crlf,secret bun outside-h416/walk.ts` (cells `paste`, `paste-bracketed`, `paste-crlf`, `secret`).

**What I saw, word for word.** The report's description, the fifth line of the file `eidnara-pi-issue-*.md`:

| how the lines end in the paste | the report's `## Description` | lines lost | a word about them |
| --- | --- | --- | --- |
| line feed (what a terminal's paste sends) | `I expected the summary to hold the first steps.` | 3 of 4, the first three | none |
| the same inside a bracketed paste (`ESC[200~` ... `ESC[201~`) | `I expected the summary to hold the first steps.` | 3 of 4 | none |
| carriage return and line feed | `The agent lost the plan.` | 3 of 4, the last three | none |

Each run ended with "Report written to ..." and exit status 0. On the screen the grey line "Describe what happened, what you expected, and repro steps" came back at each line feed, with the typed line gone (`doctor-paste.screen.txt`). The third pasted line, `yes`, answered no later question: the keys typed ahead are dropped, as `dropKeysTypedAhead` of `packages/cli/src/lib/prompts.ts` means them to be.

**Where it stands in the code.** `text()` in `packages/cli/src/lib/prompts.ts` hands the question to Clack's text question (`@clack/core` 1.5.0). That class reads its line through Node's `readline`: `readline` ends its line at a line feed and empties it, and Clack submits at a carriage return alone and takes `rl.line` for what was typed, which is empty behind the line feed. So each line feed throws away what stands before it. With a carriage return the first line is the answer, and the rest is typed ahead and dropped. The same file knows the case for its yes-or-no question: the class `YesOrNo` says "A line feed is an Enter, as a paste and some terminals write it. Clack takes it for an arrow." OpenCode's flow asks the same question through the same `text()` (`packages/cli/src/commands/doctor-opencode.ts`, `runIssueFlow`).

**Sentences of the documents that these runs meet.** `packages/cli/README.md`, on the report: "From the first sign of a secret on everything goes, up to the next blank line ... In a block of code it goes to the end of the block". Through the question no description holds a blank line or a block of code: a description is one line. So in the cell `secret`, where I typed one line, "It broke with password: hunter2-h416 and then the agent forgot the plan. My project is <the project>/src/main.rs and my home is <the home>.", the report holds `It broke with password: <REDACTED>` and "Cut out of the title and the description, each from the sign of a secret on: 1.": the whole sentence behind the secret went with it, the path of the project and of the home included, as the README says it does up to a blank line that nobody can type there. The README's way out holds: "you can write in the file what was lost".

**What it costs.** The person who has a problem with a fold is asked for three things in one line and is most likely to paste them. What reaches the maintainers is one line of them, which one depends on the terminal, and the person is told "Report written".

**What I would change.** The smallest change is in `text()` for this one question: take a line feed as part of the text (a blank in its place, or the line feed itself, since the report is Markdown and the redaction already knows blank lines), as `YesOrNo` already takes one for an Enter. Where that is not wanted, the question says "one line; add more in the file" and the line behind "Report written" counts the lines that were dropped. No prototype stands behind this request; the cells above are the test that a change has to pass (the report's description holds all four lines, or the screen says how many it left out).

**Limits.** One terminal emulation (Bun's pseudo terminal, 200 columns), three runs of each cell. The OpenCode flow ran the line-feed paste alone, three times, with the same result: its report holds `I expected the summary to hold the first steps.` (`outside/h416/records/ocp1` to `ocp3`, `bun outside-h416/walk-oc.ts` with `H416_PASTE=1`). No model of a provider and no `gh` took part: the `gh` on the path was a stand-in that is not logged in, and nothing was posted.
