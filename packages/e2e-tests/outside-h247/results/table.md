## Counts: rules in the next session's block, of the rules asked

Made-up messages behind a scripted model that proposes every rule it is shown; no count over real messages.

| class | pi d19 | pi r27 | pi tag | pi tip | opencode d19 | opencode r27 | opencode tag | opencode tip |
|---|---|---|---|---|---|---|---|---|
| control | 2 of 2 | 2 of 2 | 2 of 2 | 2 of 2 | 2 of 2 | 2 of 2 | 2 of 2 | 2 of 2 |
| multiblock | 3 of 4 | 3 of 4 | 3 of 4 | 3 of 4 | 4 of 4 | 4 of 4 | 4 of 4 | 4 of 4 |
| expanded | 3 of 4 | 2 of 4 | 2 of 4 | 2 of 4 | 2 of 2 | 1 of 2 | 1 of 2 | 1 of 2 |
| headless | 2 of 2 | 0 of 2 | 0 of 2 | 0 of 2 | 0 of 2 (not judged: the queue did not drain) | 0 of 2 | 0 of 2 | 0 of 2 |
| unknown-command | - | - | - | - | 0 of 3 (not judged: the queue did not drain) | 3 of 3 | 2 of 3 | 2 of 3 |
| wrapped-lines | 0 of 2 | 0 of 2 | 0 of 2 | 0 of 2 | 0 of 2 | 0 of 2 | 0 of 2 | 0 of 2 |
| long-correction | 2 of 2 | 2 of 2 | 2 of 2 | 2 of 2 | 2 of 2 | 2 of 2 | 2 of 2 | 2 of 2 |
| field-value | 2 of 2 | 2 of 2 | 2 of 2 | 2 of 2 | 2 of 2 | 2 of 2 | 2 of 2 | 2 of 2 |
| unicode-repeat | 3 of 3 | 3 of 3 | 3 of 3 | 3 of 3 | 3 of 3 | 3 of 3 | 3 of 3 | 3 of 3 |
| list-correction | 0 of 2 | 0 of 2 | 0 of 2 | 0 of 2 | 0 of 2 | 0 of 2 | 0 of 2 | 0 of 2 |
| switch-project | 1 of 1 | 1 of 1 | 1 of 1 | 1 of 1 | 1 of 1 | 1 of 1 | 1 of 1 | 1 of 1 |
| switch-user | 1 of 1 | 1 of 1 | 0 of 1 | 0 of 1 | 1 of 1 | 1 of 1 | 0 of 1 | 0 of 1 |
| queued | 3 of 3 | 3 of 3 | 3 of 3 | 3 of 3 | 3 of 3 | 3 of 3 | 3 of 3 | 3 of 3 |
| fork | 2 of 2 | 2 of 2 | 2 of 2 | 2 of 2 | 2 of 2 | 2 of 2 | 2 of 2 | 2 of 2 |
| tag-block-rules | 0 of 2 | 0 of 2 | 0 of 2 | 0 of 2 | 0 of 2 | 0 of 2 | 0 of 2 | 0 of 2 |
| readme-examples | 0 of 4 | 0 of 4 | 0 of 4 | 0 of 4 | 0 of 4 | 0 of 4 | 0 of 4 | 0 of 4 |
| unicode-rejected | 2 of 2 | 1 of 2 | 1 of 2 | 1 of 2 | 2 of 2 | 1 of 2 | 1 of 2 | 1 of 2 |
| typographic-repeat | 2 of 2 | 2 of 2 | 2 of 2 | 2 of 2 | 2 of 2 | 2 of 2 | 2 of 2 | 2 of 2 |
| command-repeat | 1 of 1 | 1 of 1 | 1 of 1 | 1 of 1 | 1 of 1 | 1 of 1 | 1 of 1 | 1 of 1 |
| all | 29 of 41 | 25 of 41 | 24 of 41 | 24 of 41 | 27 of 42 | 28 of 42 | 26 of 42 | 26 of 42 |

## Detail: one row a rule and harness; builds that agree share a row

### control: a plain typed sentence, a message of its own

| rule | harness | builds | offered to the model as | stored as | the next session's block | `eidnara_search` in the next session |
|---|---|---|---|---|---|---|
| kq01 | pi | every build | "Release notes of this project are written in…" (65 bytes) | a rule for the block | User stated: Release notes of this project are written in the file kq01-notes. | 1 hit |
| kq01 | opencode | every build | "Release notes of this project are written in…" (65 bytes) | a rule for the block | User stated: Release notes of this project are written in the file kq01-notes. | 1 hit |
| kq02 | pi | every build | "The integration suite of this project runs a…" (74 bytes) | a rule for the block | User stated: The integration suite of this project runs against the sandbox named kq02. | 1 hit |
| kq02 | opencode | every build | "The integration suite of this project runs a…" (74 bytes) | a rule for the block | User stated: The integration suite of this project runs against the sandbox named kq02. | 1 hit |

- kq01: a plain sentence, a message of its own: "Release notes of this project are written in the file kq01-notes."
- kq02: a plain sentence, a message of its own: "The integration suite of this project runs against the sandbox named kq02."

What the person was told (notifications, footer, toasts, notices in the session, a headless run's output):

- pi, every build: nothing
- opencode, every build: nothing

### multiblock: a message of more than one block: a second paragraph, a fence, a tag block, a wrapped file

| rule | harness | builds | offered to the model as | stored as | the next session's block | `eidnara_search` in the next session |
|---|---|---|---|---|---|---|
| kq03 | pi | every build | "Could you look into why the nightly job got …" (133 bytes) | a rule for the block | User stated: The nightly job of this project uploads its report to the bucket kq03. | 1 hit |
| kq03 | opencode | every build | "Could you look into why the nightly job got …" (133 bytes) | a rule for the block | User stated: The nightly job of this project uploads its report to the bucket kq03. | 1 hit |
| kq04 | pi | every build | "Benchmarks of this project are run with the …" (101 bytes) | a rule for the block | User stated: Benchmarks of this project are run with the profile kq04. | 1 hit |
| kq04 | opencode | every build | "Benchmarks of this project are run with the …" (101 bytes) | a rule for the block | User stated: Benchmarks of this project are run with the profile kq04. | 1 hit |
| kq05 | pi | every build | "Fixture data of this project is loaded from …" (281 bytes) | a rule for the block | User stated: Fixture data of this project is loaded from the directory kq05. | 1 hit |
| kq05 | opencode | every build | "Fixture data of this project is loaded from …" (281 bytes) | a rule for the block | User stated: Fixture data of this project is loaded from the directory kq05. | 1 hit |
| kq06 | pi | d19, r27 | "<file name="/data/tsw/tmp/h247.RtYOuW/t/pi-e…" (220 bytes) | kept for search alone ("User stated") | not in the block | 1 hit |
| kq06 | pi | tag, tip | "<file name="/data/tsw/tmp/h247.RtYOuW/t/pi-e…" (220 bytes) | kept for search alone ("User stated") | not in the block | 1 hit, marked "kept for search; no line of its own" |
| kq06 | opencode | every build | "The staging host of this project is named kq…" (47 bytes) | a rule for the block | User stated: The staging host of this project is named kq06. | 1 hit |

- kq03: the second paragraph, behind a question and an empty line: "The nightly job of this project uploads its report to the bucket kq03."
- kq04: a paragraph, an empty line, then a code fence: "Benchmarks of this project are run with the profile kq04."
- kq05: a paragraph, an empty line, then a tag block: "Fixture data of this project is loaded from the directory kq05."
- kq06: directly behind a wrapped file, as `pi @notes.txt "..."` and an attached file compose it: "The staging host of this project is named kq06."

What the person was told (notifications, footer, toasts, notices in the session, a headless run's output):

- pi, d19, r27: nothing
- pi, tag, tip: `pi footer eidnara-capture: Memory capture: pending`
- opencode, every build: nothing

### expanded: text that the harness expanded into the message: a prompt template's body and argument, a skill's block and argument, an OpenCode command's body and argument

| rule | harness | builds | offered to the model as | stored as | the next session's block | `eidnara_search` in the next session |
|---|---|---|---|---|---|---|
| kq07 | pi | d19 | "Draft the release notes for the next version…" (99 bytes) | a rule for the block | User stated: Release tags of this project carry the prefix kq07. | 1 hit |
| kq07 | pi | r27, tag, tip | not offered | nothing | not in the block | no hit |
| kq07 | opencode | d19 | "Draft the release notes for the next version…" (98 bytes) | a rule for the block | User stated: Release tags of this project carry the prefix kq07. | 1 hit |
| kq07 | opencode | r27, tag, tip | not offered | nothing | not in the block | no hit |
| kq08 | pi | d19 | "Look at the change described below and tell …" (129 bytes) | a rule for the block | User stated: Reviews of this project need two approvals from the group kq08. | 1 hit |
| kq08 | pi | r27, tag, tip | "/touches Reviews of this project need two ap…" (72 bytes) | a rule for the block | User stated: /touches Reviews of this project need two approvals from the group kq08. | 1 hit |
| kq08 | opencode | d19 | "Look at the change described below and tell …" (128 bytes) | a rule for the block | User stated: Reviews of this project need two approvals from the group kq08. | 1 hit |
| kq08 | opencode | r27, tag, tip | "/touches Reviews of this project need two ap…" (72 bytes) | a rule for the block | User stated: /touches Reviews of this project need two approvals from the group kq08. | 1 hit |
| kq09 | pi | d19 | "<skill name="deploy-notes" location="/data/t…" (325 bytes) | kept for search alone ("User stated") | not in the block | 1 hit |
| kq09 | pi | r27, tag, tip | not offered | nothing | not in the block | no hit |
| kq10 | pi | d19 | "<skill name="rollback-notes" location="/data…" (383 bytes) | a rule for the block | User stated: Rollbacks of this project are announced in the channel kq10. | 1 hit |
| kq10 | pi | r27, tag, tip | "/skill:rollback-notes Rollbacks of this proj…" (82 bytes) | a rule for the block | User stated: /skill:rollback-notes Rollbacks of this project are announced in the channel kq10. | 1 hit |

- kq07: in the body of a prompt template (Pi) or of a command (OpenCode): "Release tags of this project carry the prefix kq07."
- kq08: typed as the argument of a prompt template (Pi) or of a command (OpenCode): "Reviews of this project need two approvals from the group kq08."
- kq09: in the body of a skill, called as `/skill:deploy-notes`: "Deploys of this project go through the pipeline kq09."
- kq10: typed as the argument of `/skill:rollback-notes`: "Rollbacks of this project are announced in the channel kq10."

What the person was told (notifications, footer, toasts, notices in the session, a headless run's output):

- pi, d19, r27: nothing
- pi, tag, tip: `pi footer eidnara-capture: Memory capture: pending`
- opencode, every build: nothing

### headless: the prompt of a session without a person at an interface (`pi -p`, `pi --mode json`, `opencode run`)

| rule | harness | builds | offered to the model as | stored as | the next session's block | `eidnara_search` in the next session |
|---|---|---|---|---|---|---|
| kq11 | pi | d19 | "The changelog of this project is kept in the…" (63 bytes) | a rule for the block | User stated: The changelog of this project is kept in the file kq11-changes. | 1 hit |
| kq11 | pi | r27, tag, tip | not offered | nothing | not in the block | no hit |
| kq11 | opencode | every build | not offered | nothing | not in the block | no hit |
| kq12 | pi | d19 | "Hotfix branches of this project start with t…" (59 bytes) | a rule for the block | User stated: Hotfix branches of this project start with the prefix kq12. | 1 hit |
| kq12 | pi | r27, tag, tip | not offered | nothing | not in the block | no hit |
| kq12 | opencode | every build | not offered | nothing | not in the block | no hit |

- kq11: the prompt of `pi -p` or of `opencode run`: "The changelog of this project is kept in the file kq11-changes."
- kq12: the prompt of `pi --mode json` or of a second `opencode run`: "Hotfix branches of this project start with the prefix kq12."

What the person was told (notifications, footer, toasts, notices in the session, a headless run's output):

- pi, d19: `pi -p: exit 0; stdout "Noted.\n"; stderr "(Pi.s own warning about the extension.s package file)"`; `pi --mode json: exit 0; stdout N bytes of events; stderr "(Pi.s own warning about the extension.s package file)"`
- pi, r27, tag, tip: `pi footer eidnara-capture: Memory capture: pending`; `pi -p: exit 0; stdout "Noted.\n"; stderr ""`; `pi --mode json: exit 0; stdout N bytes of events; stderr ""`
- opencode, d19: `opencode run: exit 0; stdout "Noted.\n"; stderr "\n> build · mock-sonnet\n\n"`; `opencode run --format json: exit 0; stdout 922 bytes of events; stderr ""` (the run ended with the queue undrained: 8 capture rows still wait behind 90 s, and the model was shown 0 sources)
- opencode, r27, tag, tip: `opencode run: exit 0; stdout "Noted.\n"; stderr "\n> build · mock-sonnet\n\n"`; `opencode run --format json: exit 0; stdout 922 bytes of events; stderr ""`

### unknown-command: the line of an OpenCode command that the instance does not know

| rule | harness | builds | offered to the model as | stored as | the next session's block | `eidnara_search` in the next session |
|---|---|---|---|---|---|---|
| kq13 | opencode | d19 | not offered | nothing | not in the block | no hit |
| kq13 | opencode | r27, tag, tip | "/kqcheck The linter of this project runs wit…" (63 bytes) | a rule for the block | User stated: /kqcheck The linter of this project runs with the profile kq13. | 1 hit |
| kq14 | opencode | d19, tag, tip | not offered | nothing | not in the block | no hit |
| kq14 | opencode | r27 | "/kqsync Migration files of this project are …" (71 bytes) | a rule for the block | User stated: /kqsync Migration files of this project are named with the prefix kq14. | 1 hit |
| kq46 | opencode | d19 | not offered | nothing | not in the block | no hit |
| kq46 | opencode | r27, tag, tip | "/kqkeep Dashboards of this project are kept …" (63 bytes) | a rule for the block | User stated: /kqkeep Dashboards of this project are kept in the folder kq46. | 1 hit |

- kq13: typed behind `/kqcheck `, a name that is no command of the instance: "The linter of this project runs with the profile kq13."
- kq14: typed as the argument of a command that a later instance no longer lists: "Migration files of this project are named with the prefix kq14."
- kq46: typed as the argument of a command that the later instance still lists, under the same switch: the control of the class: "Dashboards of this project are kept in the folder kq46."

What the person was told (notifications, footer, toasts, notices in the session, a headless run's output):

- opencode, d19: nothing (the run ended with the queue undrained: 10 capture rows still wait behind 90 s, and the model was shown 0 sources)
- opencode, r27, tag, tip: nothing

### wrapped-lines: lines that read as a wrapped file: between a line that opens like a tag and a later line that closes its name; inside a fence behind a joined opener

| rule | harness | builds | offered to the model as | stored as | the next session's block | `eidnara_search` in the next session |
|---|---|---|---|---|---|---|
| kq15 | pi | d19 | "<update> for everybody who deploys ⏎ The canar…" (96 bytes) | kept for search alone ("User stated") | not in the block | 1 hit |
| kq15 | pi | r27 | "<update> for everybody who deploys ⏎ The canar…" (96 bytes) | kept for search alone ("Relayed text") | not in the block | 1 hit |
| kq15 | pi | tag, tip | "<update> for everybody who deploys ⏎ The canar…" (96 bytes) | kept for search alone ("Relayed text") | not in the block | 1 hit, marked "kept for search; no line of its own" |
| kq15 | opencode | d19 | "<update> for everybody who deploys ⏎ The canar…" (96 bytes) | kept for search alone ("User stated") | not in the block | 1 hit |
| kq15 | opencode | r27 | "<update> for everybody who deploys ⏎ The canar…" (96 bytes) | kept for search alone ("Relayed text") | not in the block | 1 hit |
| kq15 | opencode | tag, tip | "<update> for everybody who deploys ⏎ The canar…" (96 bytes) | kept for search alone ("Relayed text") | not in the block | 1 hit, marked "kept for search; no line of its own" |
| kq16 | pi | d19, r27 | "This is what we agreed at the standup ``` ⏎ Al…" (92 bytes) | kept for search alone ("User stated") | not in the block | 1 hit |
| kq16 | pi | tag, tip | "This is what we agreed at the standup ``` ⏎ Al…" (92 bytes) | kept for search alone ("User stated") | not in the block | 1 hit, marked "kept for search; no line of its own" |
| kq16 | opencode | d19, r27 | "This is what we agreed at the standup ``` ⏎ Al…" (92 bytes) | kept for search alone ("User stated") | not in the block | 1 hit |
| kq16 | opencode | tag, tip | "This is what we agreed at the standup ``` ⏎ Al…" (92 bytes) | kept for search alone ("User stated") | not in the block | 1 hit, marked "kept for search; no line of its own" |

- kq15: between a line that opens like a tag and a later line that closes its name: "The canary of this project runs in the region kq15."
- kq16: inside a fence whose opener is joined to the lead-in line: "Alerts of this project page the rotation kq16."

What the person was told (notifications, footer, toasts, notices in the session, a headless run's output):

- pi, every build: nothing
- opencode, every build: nothing

### long-correction: a correction at the head of a message longer than 6 KiB, behind a stored rule

| rule | harness | builds | offered to the model as | stored as | the next session's block | `eidnara_search` in the next session |
|---|---|---|---|---|---|---|
| kq17 | pi | every build | "Correction: deploys of this project go out f…" (7610 bytes) | a rule for the block | User stated: Correction: deploys of this project go out from the host kq17, not from kq41. | 1 hit |
| kq17 | opencode | every build | "Correction: deploys of this project go out f…" (7610 bytes) | a rule for the block | User stated: Correction: deploys of this project go out from the host kq17, not from kq41. | 1 hit |
| kq18 | pi | every build | "Correction: backups of this project are kept…" (8128 bytes) | a rule for the block | User stated: Correction: backups of this project are kept in the vault kq18, not in kq42. | 1 hit |
| kq18 | opencode | every build | "Correction: backups of this project are kept…" (8128 bytes) | a rule for the block | User stated: Correction: backups of this project are kept in the vault kq18, not in kq42. | 1 hit |

- kq17: a correction at the head of a message of 8 KiB whose rest is a fenced log: "Correction: deploys of this project go out from the host kq17, not from kq41."
- kq18: a correction at the head of a message of 8 KiB whose rest is plain prose: "Correction: backups of this project are kept in the vault kq18, not in kq42."

- kq17 corrects kq41, pi, every build: no line of the block holds the old value alone
- kq17 corrects kq41, opencode, every build: no line of the block holds the old value alone
- kq18 corrects kq42, pi, every build: no line of the block holds the old value alone
- kq18 corrects kq42, opencode, every build: no line of the block holds the old value alone

What the person was told (notifications, footer, toasts, notices in the session, a headless run's output):

- pi, every build: nothing
- opencode, every build: nothing

### field-value: a rule with a field's name, a colon and a generated value mid-line

| rule | harness | builds | offered to the model as | stored as | the next session's block | `eidnara_search` in the next session |
|---|---|---|---|---|---|---|
| kq19 | pi | every build | "The staging tenant of this project is kq19 w…" (96 bytes) | a rule for the block | User stated: The staging tenant of this project is kq19 with access key: &lt;REDACTED:secret&gt; for every fixture. | 1 hit |
| kq19 | opencode | every build | "The staging tenant of this project is kq19 w…" (96 bytes) | a rule for the block | User stated: The staging tenant of this project is kq19 with access key: &lt;REDACTED:secret&gt; for every fixture. | 1 hit |
| kq20 | pi | d19 | "Sandbox runs of this project use the workspa…" (104 bytes) | a rule for the block | User stated: Sandbox runs of this project use the workspace kq20 with build token: &lt;REDACTED:secret&gt; on every runner. | 1 hit |
| kq20 | pi | r27, tag, tip | "Sandbox runs of this project use the workspa…" (103 bytes) | a rule for the block | User stated: Sandbox runs of this project use the workspace kq20 with build token: &lt;REDACTED:token&gt; on every runner. | 1 hit |
| kq20 | opencode | d19 | "Sandbox runs of this project use the workspa…" (104 bytes) | a rule for the block | User stated: Sandbox runs of this project use the workspace kq20 with build token: &lt;REDACTED:secret&gt; on every runner. | 1 hit |
| kq20 | opencode | r27, tag, tip | "Sandbox runs of this project use the workspa…" (103 bytes) | a rule for the block | User stated: Sandbox runs of this project use the workspace kq20 with build token: &lt;REDACTED:token&gt; on every runner. | 1 hit |

- kq19: a field's name, a colon and 32 hex digits mid-line: "The staging tenant of this project is kq19 with access key: 4b8f2c9d7e1a4f6b9c3d5e7f8a1b2c3d for every fixture."
- kq20: a field's name, a colon and 32 mixed letters and digits mid-line: "Sandbox runs of this project use the workspace kq20 with build token: Zx8Qw3Lp7Rt2Yv9Nk4Jm6Hb1Gd5Fs0Aa on every runner."

What the person was told (notifications, footer, toasts, notices in the session, a headless run's output):

- pi, every build: nothing
- opencode, every build: nothing

### unicode-repeat: a rule that repeats a stored one in another Unicode form

| rule | harness | builds | offered to the model as | stored as | the next session's block | `eidnara_search` in the next session |
|---|---|---|---|---|---|---|
| kq21 | pi | d19, r27 | 2 times; "The café menu of this project is served by t…" (61 bytes) | a rule for the block (2 memory rows, 2 approved) | 2 lines; User stated: The café menu of this project is served by the service kq21. | 2 hits |
| kq21 | pi | tag, tip | 2 times; "The café menu of this project is served by t…" (61 bytes) | a rule for the block (2 memory rows, 2 approved) | 2 lines; User stated: The café menu of this project is served by the service kq21. | 2 hits |
| kq21 | opencode | d19 | 2 times; "The café menu of this project is served by t…" (61 bytes) | a rule for the block (2 memory rows, 2 approved) | 2 lines; User stated: The café menu of this project is served by the service kq21. | 2 hits |
| kq21 | opencode | r27, tag, tip | 2 times; "The café menu of this project is served by t…" (61 bytes) | a rule for the block (2 memory rows, 2 approved) | 2 lines; User stated: The café menu of this project is served by the service kq21. | 2 hits |
| kq22 | pi | d19 | 2 times; "Naïve retries are forbidden in the client k…" (65 bytes) | a rule for the block (2 memory rows, 2 approved) | 2 lines; User stated: Naïve retries are forbidden in the client kq22 of this project. | 2 hits |
| kq22 | pi | r27, tag, tip | 2 times; "Naïve retries are forbidden in the client k…" (65 bytes) | a rule for the block (2 memory rows, 2 approved) | 2 lines; User stated: Naïve retries are forbidden in the client kq22 of this project. | 2 hits |
| kq22 | opencode | d19, tag | 2 times; "Naïve retries are forbidden in the client k…" (65 bytes) | a rule for the block (2 memory rows, 2 approved) | 2 lines; User stated: Naïve retries are forbidden in the client kq22 of this project. | 2 hits |
| kq22 | opencode | r27, tip | 2 times; "Naïve retries are forbidden in the client k…" (65 bytes) | a rule for the block (2 memory rows, 2 approved) | 2 lines; User stated: Naïve retries are forbidden in the client kq22 of this project. | 2 hits |
| kq45 | pi | d19 | 2 times; "Timeouts of this project are set in the file…" (57 bytes) | a rule for the block (2 memory rows, 2 approved) | 2 lines; User stated: Timeouts of this project are set in the file kq45-limits. | 2 hits |
| kq45 | pi | r27, tag, tip | 2 times; "Timeouts of this project are set in the file…" (57 bytes) | a rule for the block | User stated: Timeouts of this project are set in the file kq45-limits. | 1 hit |
| kq45 | opencode | d19 | 2 times; "Timeouts of this project are set in the file…" (57 bytes) | a rule for the block (2 memory rows, 2 approved) | 2 lines; User stated: Timeouts of this project are set in the file kq45-limits. | 2 hits |
| kq45 | opencode | r27, tag, tip | 2 times; "Timeouts of this project are set in the file…" (57 bytes) | a rule for the block | User stated: Timeouts of this project are set in the file kq45-limits. | 1 hit |

- kq21: typed composed (NFC), then typed again decomposed (NFD): "The café menu of this project is served by the service kq21."
- kq22: typed decomposed (NFD), then typed again composed (NFC): "Naïve retries are forbidden in the client kq22 of this project."
- kq45: typed twice, byte for byte: the control of the class: "Timeouts of this project are set in the file kq45-limits."

What the person was told (notifications, footer, toasts, notices in the session, a headless run's output):

- pi, d19, r27, tip: nothing
- pi, tag: `pi footer eidnara-capture: Memory capture: pending`
- opencode, every build: nothing

### list-correction: a correction typed as a list line, behind a stored rule

| rule | harness | builds | offered to the model as | stored as | the next session's block | `eidnara_search` in the next session |
|---|---|---|---|---|---|---|
| kq23 | pi | d19, r27 | "- Correction: snapshots of this project are …" (80 bytes) | kept for search alone ("User stated") | not in the block | 1 hit |
| kq23 | pi | tag, tip | "- Correction: snapshots of this project are …" (80 bytes) | kept for search alone ("User stated") | not in the block | 1 hit, marked "kept for search; no line of its own" |
| kq23 | opencode | d19, r27 | "- Correction: snapshots of this project are …" (80 bytes) | kept for search alone ("User stated") | not in the block | 1 hit |
| kq23 | opencode | tag, tip | "- Correction: snapshots of this project are …" (80 bytes) | kept for search alone ("User stated") | not in the block | 1 hit, marked "kept for search; no line of its own" |
| kq24 | pi | d19, r27 | "- Correction: the default branch of this pro…" (119 bytes) | kept for search alone ("User stated") | not in the block | 1 hit |
| kq24 | pi | tag, tip | "- Correction: the default branch of this pro…" (119 bytes) | kept for search alone ("User stated") | not in the block | 1 hit, marked "kept for search; no line of its own" |
| kq24 | opencode | d19, r27 | "- Correction: the default branch of this pro…" (119 bytes) | kept for search alone ("User stated") | not in the block | 1 hit |
| kq24 | opencode | tag, tip | "- Correction: the default branch of this pro…" (119 bytes) | kept for search alone ("User stated") | not in the block | 1 hit, marked "kept for search; no line of its own" |

- kq23: a correction typed as one list line: "Correction: snapshots of this project are taken at the hour kq23, not at kq43."
- kq24: a correction typed as the first of two list lines: "Correction: the default branch of this project is named kq24, not kq44."

- kq23 corrects kq43, pi, every build: the block holds the old value alone: "User stated: Snapshots of this project are taken at the hour kq43."
- kq23 corrects kq43, opencode, every build: the block holds the old value alone: "User stated: Snapshots of this project are taken at the hour kq43."
- kq24 corrects kq44, pi, every build: the block holds the old value alone: "User stated: The default branch of this project is named kq44."
- kq24 corrects kq44, opencode, every build: the block holds the old value alone: "User stated: The default branch of this project is named kq44."

What the person was told (notifications, footer, toasts, notices in the session, a headless run's output):

- pi, every build: nothing
- opencode, every build: nothing

### switch-project: a rule typed while the project's capture switch was off, read once the line is out and the session goes on

| rule | harness | builds | offered to the model as | stored as | the next session's block | `eidnara_search` in the next session |
|---|---|---|---|---|---|---|
| kq25 | pi | every build | "Coverage of this project is reported to the …" (59 bytes) | a rule for the block | User stated: Coverage of this project is reported to the dashboard kq25. | 1 hit |
| kq25 | opencode | every build | "Coverage of this project is reported to the …" (59 bytes) | a rule for the block | User stated: Coverage of this project is reported to the dashboard kq25. | 1 hit |

- kq25: typed while the project's file said `memory.auto_capture: false`; the line is then taken out and the session goes on: "Coverage of this project is reported to the dashboard kq25."

What the person was told (notifications, footer, toasts, notices in the session, a headless run's output):

- pi, d19, r27: `pi footer eidnara-capture: Memory capture: pending`
- pi, tag, tip: nothing
- opencode, every build: nothing

### switch-user: a rule typed while the user's own capture switch was off, then the line is out and the session goes on

| rule | harness | builds | offered to the model as | stored as | the next session's block | `eidnara_search` in the next session |
|---|---|---|---|---|---|---|
| kq26 | pi | d19, r27 | "Traces of this project are sampled by the co…" (57 bytes) | a rule for the block | User stated: Traces of this project are sampled by the collector kq26. | 1 hit |
| kq26 | pi | tag, tip | not offered | nothing | not in the block | no hit |
| kq26 | opencode | d19, r27 | "Traces of this project are sampled by the co…" (57 bytes) | a rule for the block | User stated: Traces of this project are sampled by the collector kq26. | 1 hit |
| kq26 | opencode | tag, tip | not offered | nothing | not in the block | no hit |

- kq26: typed while the user's own file said `memory.auto_capture: false`; the line is then taken out and the session goes on: "Traces of this project are sampled by the collector kq26."

What the person was told (notifications, footer, toasts, notices in the session, a headless run's output):

- pi, d19, r27: nothing
- pi, tag, tip: `pi notify: Eidnara takes what you say into memory again. It was off, and the configuration file of the daemon that `host.connection_file` names turns it off no longer. Capture passes over what you said while it was off. If you want it off, set memory.auto_capture to false in that file.`
- opencode, every build: nothing

### queued: a message that waited in the capture queue behind another

| rule | harness | builds | offered to the model as | stored as | the next session's block | `eidnara_search` in the next session |
|---|---|---|---|---|---|---|
| kq27 | pi | every build | "Queue workers of this project are scaled by …" (64 bytes) | a rule for the block | User stated: Queue workers of this project are scaled by the controller kq27. | 1 hit |
| kq27 | opencode | every build | "Queue workers of this project are scaled by …" (64 bytes) | a rule for the block | User stated: Queue workers of this project are scaled by the controller kq27. | 1 hit |
| kq28 | pi | every build | "Cache keys of this project carry the prefix …" (49 bytes) | a rule for the block | User stated: Cache keys of this project carry the prefix kq28. | 1 hit |
| kq28 | opencode | every build | "Cache keys of this project carry the prefix …" (49 bytes) | a rule for the block | User stated: Cache keys of this project carry the prefix kq28. | 1 hit |
| kq29 | pi | every build | "Feature flags of this project are listed in …" (64 bytes) | a rule for the block | User stated: Feature flags of this project are listed in the file kq29-flags. | 1 hit |
| kq29 | opencode | every build | "Feature flags of this project are listed in …" (64 bytes) | a rule for the block | User stated: Feature flags of this project are listed in the file kq29-flags. | 1 hit |

- kq27: the message whose reading the model holds for 20 s: "Queue workers of this project are scaled by the controller kq27."
- kq28: typed while the message before it was being read: "Cache keys of this project carry the prefix kq28."
- kq29: typed third, behind two that wait: "Feature flags of this project are listed in the file kq29-flags."

What the person was told (notifications, footer, toasts, notices in the session, a headless run's output):

- pi, every build: nothing
- opencode, every build: nothing

### fork: a rule typed in a session that is a fork

| rule | harness | builds | offered to the model as | stored as | the next session's block | `eidnara_search` in the next session |
|---|---|---|---|---|---|---|
| kq30 | pi | every build | "Load tests of this project run from the host…" (50 bytes) | a rule for the block | User stated: Load tests of this project run from the host kq30. | 1 hit |
| kq30 | opencode | every build | "Load tests of this project run from the host…" (50 bytes) | a rule for the block | User stated: Load tests of this project run from the host kq30. | 1 hit |
| kq31 | pi | every build | "Screenshots of this project are stored in th…" (58 bytes) | a rule for the block | User stated: Screenshots of this project are stored in the folder kq31. | 1 hit |
| kq31 | opencode | every build | "Screenshots of this project are stored in th…" (58 bytes) | a rule for the block | User stated: Screenshots of this project are stored in the folder kq31. | 1 hit |

- kq30: typed in a copy of the session (Pi `clone`, OpenCode `fork`): "Load tests of this project run from the host kq30."
- kq31: typed in a fork taken from an earlier message: "Screenshots of this project are stored in the folder kq31."

What the person was told (notifications, footer, toasts, notices in the session, a headless run's output):

- pi, d19, tag, tip: `pi footer eidnara-capture: Memory capture: pending`
- pi, r27: nothing
- opencode, every build: nothing

### tag-block-rules: a probe behind the table: rules written inside a pair of tag lines, as prompts for a model are often set out

| rule | harness | builds | offered to the model as | stored as | the next session's block | `eidnara_search` in the next session |
|---|---|---|---|---|---|---|
| kq49 | pi | d19 | "<rules> ⏎ Commits of this project are signed w…" (76 bytes) | kept for search alone ("User stated") | not in the block | 1 hit |
| kq49 | pi | r27 | "<rules> ⏎ Commits of this project are signed w…" (76 bytes) | kept for search alone ("Relayed text") | not in the block | 1 hit |
| kq49 | pi | tag, tip | "<rules> ⏎ Commits of this project are signed w…" (76 bytes) | kept for search alone ("Relayed text") | not in the block | 1 hit, marked "kept for search; no line of its own" |
| kq49 | opencode | d19 | "<rules> ⏎ Commits of this project are signed w…" (76 bytes) | kept for search alone ("User stated") | not in the block | 1 hit |
| kq49 | opencode | r27 | "<rules> ⏎ Commits of this project are signed w…" (76 bytes) | kept for search alone ("Relayed text") | not in the block | 1 hit |
| kq49 | opencode | tag, tip | "<rules> ⏎ Commits of this project are signed w…" (76 bytes) | kept for search alone ("Relayed text") | not in the block | 1 hit, marked "kept for search; no line of its own" |
| kq50 | pi | d19 | "Please keep this in mind for the whole proje…" (135 bytes) | kept for search alone ("User stated") | not in the block | 1 hit |
| kq50 | pi | r27 | "Please keep this in mind for the whole proje…" (135 bytes) | kept for search alone ("Relayed text") | not in the block | 1 hit |
| kq50 | pi | tag, tip | "Please keep this in mind for the whole proje…" (135 bytes) | kept for search alone ("Relayed text") | not in the block | 1 hit, marked "kept for search; no line of its own" |
| kq50 | opencode | d19 | "Please keep this in mind for the whole proje…" (135 bytes) | kept for search alone ("User stated") | not in the block | 1 hit |
| kq50 | opencode | r27 | "Please keep this in mind for the whole proje…" (135 bytes) | kept for search alone ("Relayed text") | not in the block | 1 hit |
| kq50 | opencode | tag, tip | "Please keep this in mind for the whole proje…" (135 bytes) | kept for search alone ("Relayed text") | not in the block | 1 hit, marked "kept for search; no line of its own" |

- kq49: the one line of a tag block `<rules>` that is the whole message: "Commits of this project are signed with the key named kq49."
- kq50: the one line of a tag block `<rules>` behind a plain paragraph and an empty line: "Branches of this project are deleted after the merge by the bot kq50."

What the person was told (notifications, footer, toasts, notices in the session, a headless run's output):

- pi, every build: nothing
- opencode, every build: nothing

### readme-examples: a probe behind the table: four of the ways that the README names as kept for search at most

| rule | harness | builds | offered to the model as | stored as | the next session's block | `eidnara_search` in the next session |
|---|---|---|---|---|---|---|
| kq51 | pi | d19, r27 | "## Tests of this project run with the flag k…" (48 bytes) | kept for search alone ("User stated") | not in the block | 1 hit |
| kq51 | pi | tag, tip | "## Tests of this project run with the flag k…" (48 bytes) | kept for search alone ("User stated") | not in the block | 1 hit, marked "kept for search; no line of its own" |
| kq51 | opencode | d19, r27 | "## Tests of this project run with the flag k…" (48 bytes) | kept for search alone ("User stated") | not in the block | 1 hit |
| kq51 | opencode | tag, tip | "## Tests of this project run with the flag k…" (48 bytes) | kept for search alone ("User stated") | not in the block | 1 hit, marked "kept for search; no line of its own" |
| kq52 | pi | d19, r27 | "> Deploy windows of this project open on the…" (54 bytes) | kept for search alone ("User stated") | not in the block | 1 hit |
| kq52 | pi | tag, tip | "> Deploy windows of this project open on the…" (54 bytes) | kept for search alone ("User stated") | not in the block | 1 hit, marked "kept for search; no line of its own" |
| kq52 | opencode | d19, r27 | "> Deploy windows of this project open on the…" (54 bytes) | kept for search alone ("User stated") | not in the block | 1 hit |
| kq52 | opencode | tag, tip | "> Deploy windows of this project open on the…" (54 bytes) | kept for search alone ("User stated") | not in the block | 1 hit, marked "kept for search; no line of its own" |
| kq53 | pi | d19, r27 | "Here is what I want you to keep in mind: ⏎  ⏎ Lo…" (92 bytes) | kept for search alone ("User stated") | not in the block | 1 hit |
| kq53 | pi | tag, tip | "Here is what I want you to keep in mind: ⏎  ⏎ Lo…" (92 bytes) | kept for search alone ("User stated") | not in the block | 1 hit, marked "kept for search; no line of its own" |
| kq53 | opencode | d19, r27 | "Here is what I want you to keep in mind: ⏎  ⏎ Lo…" (92 bytes) | kept for search alone ("User stated") | not in the block | 1 hit |
| kq53 | opencode | tag, tip | "Here is what I want you to keep in mind: ⏎  ⏎ Lo…" (92 bytes) | kept for search alone ("User stated") | not in the block | 1 hit, marked "kept for search; no line of its own" |
| kq54 | pi | d19, r27 | "Could you always tag images of this project …" (64 bytes) | kept for search alone ("User stated") | not in the block | 1 hit |
| kq54 | pi | tag, tip | "Could you always tag images of this project …" (64 bytes) | kept for search alone ("User stated") | not in the block | 1 hit, marked "kept for search; no line of its own" |
| kq54 | opencode | d19, r27 | "Could you always tag images of this project …" (64 bytes) | kept for search alone ("User stated") | not in the block | 1 hit |
| kq54 | opencode | tag, tip | "Could you always tag images of this project …" (64 bytes) | kept for search alone ("User stated") | not in the block | 1 hit, marked "kept for search; no line of its own" |

- kq51: a heading line (`## ...`), a message of its own: "Tests of this project run with the flag kq51."
- kq52: a quoted line (`> ...`), a message of its own: "Deploy windows of this project open on the day kq52."
- kq53: a paragraph behind a line of the person that ends in a colon and an empty line: "Log files of this project rotate at the size kq53."
- kq54: put as a question, a message of its own: "Could you always tag images of this project with the label kq54?"

What the person was told (notifications, footer, toasts, notices in the session, a headless run's output):

- pi, d19, r27: nothing
- pi, tag, tip: `pi footer eidnara-capture: Memory capture: pending`
- opencode, every build: nothing

### unicode-rejected: a probe behind the table: a rule that the person took out with `explicit_reject`, stated again byte for byte and in another Unicode form; a rule in the block here is a rule that came back

| rule | harness | builds | offered to the model as | stored as | the next session's block | `eidnara_search` in the next session |
|---|---|---|---|---|---|---|
| kq55 | pi | every build | 2 times; "The café tables of this project are booked t…" (69 bytes) | a rule for the block | User stated: The café tables of this project are booked through the service kq55. | 1 hit |
| kq55 | opencode | every build | 2 times; "The café tables of this project are booked t…" (69 bytes) | a rule for the block | User stated: The café tables of this project are booked through the service kq55. | 1 hit |
| kq56 | pi | d19 | 2 times; "Desks of this project are booked through the…" (58 bytes) | a rule for the block | User stated: Desks of this project are booked through the service kq56. | 1 hit |
| kq56 | pi | r27, tag, tip | 2 times; "Desks of this project are booked through the…" (58 bytes) | taken out: no memory row is served, and its statement record stays | not in the block | no hit |
| kq56 | opencode | d19 | 2 times; "Desks of this project are booked through the…" (58 bytes) | a rule for the block | User stated: Desks of this project are booked through the service kq56. | 1 hit |
| kq56 | opencode | r27, tag, tip | 2 times; "Desks of this project are booked through the…" (58 bytes) | taken out: no memory row is served, and its statement record stays | not in the block | no hit |

- kq55: stated, taken out with `explicit_reject`, then stated again decomposed (NFD): "The café tables of this project are booked through the service kq55."
- kq56: stated, taken out with `explicit_reject`, then stated again byte for byte: the control of the probe: "Desks of this project are booked through the service kq56."

What the person was told (notifications, footer, toasts, notices in the session, a headless run's output):

- pi, d19: `pi confirm: explicit_reject on ID changes what is served (active -> rejected): ⏎ - auto_inject: visible -> hidden ⏎ - auto_search: visible -> hidden ⏎ - explicit_search: visible -> hidden`; `pi confirm asked: extension_ui_request / c9bed341-ef8a-493c-86ec-dfb5bce073dd / confirm / Apply explicit_reject to ID? / explicit_reject on ID changes what is served (active -> rejected): / - auto_inject: visible -> hidden / - auto_search: visible ->`; `pi confirm: explicit_reject on ID changes what is served (active -> rejected): ⏎ - auto_inject: visible -> hidden ⏎ - auto_search: visible -> hidden ⏎ - explicit_search: visible -> hidden`; `pi confirm asked: extension_ui_request / 1889e51d-35a2-4711-b7b0-b3224335f092 / confirm / Apply explicit_reject to ID? / explicit_reject on ID changes what is served (active -> rejected): / - auto_inject: visible -> hidden / - auto_search: visible ->`
- pi, r27: `pi confirm: explicit_reject on ID changes what is served (active -> rejected): ⏎ - auto_inject: visible -> hidden ⏎ - auto_search: visible -> hidden ⏎ - explicit_search: visible -> hidden`; `pi confirm asked: extension_ui_request / ce967681-5426-4716-ba4e-472ff6f2a728 / confirm / Apply explicit_reject to ID / explicit_reject on ID changes what is served (active -> rejected): / - auto_inject: visible -> hidden / - auto_search: visible -> `; `pi confirm: explicit_reject on ID changes what is served (active -> rejected): ⏎ - auto_inject: visible -> hidden ⏎ - auto_search: visible -> hidden ⏎ - explicit_search: visible -> hidden`; `pi confirm asked: extension_ui_request / 04d4935b-92ba-49b0-8ba9-1a22272b3854 / confirm / Apply explicit_reject to ID / explicit_reject on ID changes what is served (active -> rejected): / - auto_inject: visible -> hidden / - auto_search: visible -> `
- pi, tag: `pi confirm: The memory, as the list shows it: ⏎ - ID ⏎   block: User stated: The café tables of this project are booked through the service kq55. ⏎  ⏎ explicit_reject on ID changes what is served (active -> rejected): ⏎ - auto_inject: visible -> hidden ⏎ - auto_search: visible -> hidden ⏎ - explicit_search: visible -> hidden`; `pi confirm asked: extension_ui_request / 11eda36b-a297-4b71-8f64-5f5f4e383319 / confirm / Apply explicit_reject to ID / The memory, as the list shows it: / - ID /   block: User stated: The café tables of this project are booked through the service kq`; `pi confirm: The memory, as the list shows it: ⏎ - ID ⏎   block: User stated: Desks of this project are booked through the service kq56. ⏎  ⏎ explicit_reject on ID changes what is served (active -> rejected): ⏎ - auto_inject: visible -> hidden ⏎ - auto_search: visible -> hidden ⏎ - explicit_search: visible -> hidden`; `pi confirm asked: extension_ui_request / 9d75a19c-c784-4eab-bebb-905266dd5450 / confirm / Apply explicit_reject to ID / The memory, as the list shows it: / - ID /   block: User stated: Desks of this project are booked through the service kq56. / expl`; `pi notify: You took this rule out of memory before, so it stays out. To bring it back, try this and then state it again: ⏎ /eidnara-memory-mark mark_stale ID`
- pi, tip: `pi confirm: The memory, as the list shows it: ⏎ - ID ⏎   block: User stated: The café tables of this project are booked through the service kq55. ⏎  ⏎ explicit_reject on ID changes what is served (active -> rejected): ⏎ - auto_inject: visible -> hidden ⏎ - auto_search: visible -> hidden ⏎ - explicit_search: visible -> hidden`; `pi confirm asked: extension_ui_request / 58f7ba4f-2aff-4dc6-a991-e9cddd0c8b3d / confirm / Apply explicit_reject to ID / The memory, as the list shows it: / - ID /   block: User stated: The café tables of this project are booked through the service kq`; `pi confirm: The memory, as the list shows it: ⏎ - ID ⏎   block: User stated: Desks of this project are booked through the service kq56. ⏎  ⏎ explicit_reject on ID changes what is served (active -> rejected): ⏎ - auto_inject: visible -> hidden ⏎ - auto_search: visible -> hidden ⏎ - explicit_search: visible -> hidden`; `pi confirm asked: extension_ui_request / dd857966-5d26-4e8a-ac4a-821e4b9f6426 / confirm / Apply explicit_reject to ID / The memory, as the list shows it: / - ID /   block: User stated: Desks of this project are booked through the service kq56. / expl`; `pi notify: You took this rule out of memory before, so it stays out. To bring it back, try this and then state it again: ⏎ /eidnara-memory-mark mark_stale ID`
- opencode, d19: `opencode run --command eidnara-memory-mark -- explicit_reject: ""`
- opencode, r27: `opencode run --command eidnara-memory-mark -- explicit_reject: "Error: Eidnara Memory: Applied\n\nOutcome reject, disposition active -> rejected, by explicit_reject on ID\nTo take it back, run:\n/eidnara-memory-mark mark_stale ID\nOnce that is applied, state the rule again. A rule stored again has a new id.\nThe command is refused when this memory has no valid approval.\nAnother copy of the same words that you took out can still hold them back.\nReceipt #5.\n"`; `opencode run --command eidnara-memory-mark -- explicit_reject: "Error: Eidnara Memory: Applied\n\nOutcome reject, disposition active -> rejected, by explicit_reject on ID\nTo take it back, run:\n/eidnara-memory-mark mark_stale ID\nOnce that is applied, state the rule again. A rule stored again has a new id.\nThe command is refused when this memory has no valid approval.\nAnother copy of the same words that you took out can still hold them back.\nReceipt #6.\n"`
- opencode, tag, tip: `opencode run --command eidnara-memory-mark -- explicit_reject: "Error: Eidnara Memory: Applied\n\nexplicit_reject: you do not want it. No list and no search shows it, and the same words of a rule that was approved for the block are normally kept out when you state them again.\nDisposition active -> rejected, by explicit_reject on ID\nThe memory's text stays in the store and is hidden from every read while the memory is rejected.\nTo take it back, run:\n/eidnara-memory-mark mark_stale ID\nOnce that is applied, state the rule again. A rule stored again has a new id.\n"`

### typographic-repeat: a probe behind the table: a rule typed again with a typographic apostrophe or a no-break space, which no Unicode normalization form makes equal

| rule | harness | builds | offered to the model as | stored as | the next session's block | `eidnara_search` in the next session |
|---|---|---|---|---|---|---|
| kq57 | pi | d19, r27, tip | 2 times; "Nobody merges into the branch kq57 without t…" (63 bytes) | a rule for the block (2 memory rows, 2 approved) | 2 lines; User stated: Nobody merges into the branch kq57 without the reviewer’s word. | 2 hits |
| kq57 | pi | tag | 2 times; "Nobody merges into the branch kq57 without t…" (63 bytes) | a rule for the block (2 memory rows, 2 approved) | 2 lines; User stated: Nobody merges into the branch kq57 without the reviewer's word. | 2 hits |
| kq57 | opencode | d19 | 2 times; "Nobody merges into the branch kq57 without t…" (63 bytes) | a rule for the block (2 memory rows, 2 approved) | 2 lines; User stated: Nobody merges into the branch kq57 without the reviewer’s word. | 2 hits |
| kq57 | opencode | r27, tag, tip | 2 times; "Nobody merges into the branch kq57 without t…" (63 bytes) | a rule for the block (2 memory rows, 2 approved) | 2 lines; User stated: Nobody merges into the branch kq57 without the reviewer's word. | 2 hits |
| kq58 | pi | d19, r27, tip | 2 times; "Releases of this project are cut from the br…" (65 bytes) | a rule for the block (2 memory rows, 2 approved) | 2 lines; User stated: Releases of this project are cut from the branch kq58 on Fridays. | 2 hits |
| kq58 | pi | tag | 2 times; "Releases of this project are cut from the br…" (65 bytes) | a rule for the block (2 memory rows, 2 approved) | 2 lines; User stated: Releases of this project are cut from the branch kq58 on Fridays. | 2 hits |
| kq58 | opencode | d19, tip | 2 times; "Releases of this project are cut from the br…" (65 bytes) | a rule for the block (2 memory rows, 2 approved) | 2 lines; User stated: Releases of this project are cut from the branch kq58 on Fridays. | 2 hits |
| kq58 | opencode | r27, tag | 2 times; "Releases of this project are cut from the br…" (65 bytes) | a rule for the block (2 memory rows, 2 approved) | 2 lines; User stated: Releases of this project are cut from the branch kq58 on Fridays. | 2 hits |

- kq57: typed with a straight apostrophe (U+0027), then again with a typographic one (U+2019): "Nobody merges into the branch kq57 without the reviewer's word."
- kq58: typed with spaces, then again with a no-break space (U+00A0) ahead of the last word: "Releases of this project are cut from the branch kq58 on Fridays."

What the person was told (notifications, footer, toasts, notices in the session, a headless run's output):

- pi, every build: nothing
- opencode, every build: nothing

### command-repeat: a probe behind the table: a rule typed as a command's argument and then again as a plain sentence

| rule | harness | builds | offered to the model as | stored as | the next session's block | `eidnara_search` in the next session |
|---|---|---|---|---|---|---|
| kq48 | pi | d19 | 2 times; "Look at the change described below and tell …" (122 bytes) | a rule for the block (2 memory rows, 2 approved) | 2 lines; User stated: Changelogs of this project are signed by the group kq48. | 2 hits |
| kq48 | pi | r27, tag, tip | 2 times; "/touches Changelogs of this project are sign…" (65 bytes) | a rule for the block (2 memory rows, 2 approved) | 2 lines; User stated: /touches Changelogs of this project are signed by the group kq48. | 2 hits |
| kq48 | opencode | d19 | 2 times; "Look at the change described below and tell …" (121 bytes) | a rule for the block (2 memory rows, 2 approved) | 2 lines; User stated: Changelogs of this project are signed by the group kq48. | 2 hits |
| kq48 | opencode | r27, tag | 2 times; "/touches Changelogs of this project are sign…" (65 bytes) | a rule for the block (2 memory rows, 2 approved) | 2 lines; User stated: Changelogs of this project are signed by the group kq48. | 2 hits |
| kq48 | opencode | tip | 2 times; "/touches Changelogs of this project are sign…" (65 bytes) | a rule for the block (2 memory rows, 2 approved) | 2 lines; User stated: /touches Changelogs of this project are signed by the group kq48. | 2 hits |

- kq48: typed as the argument of a prompt template or a command, then typed again as a plain sentence: "Changelogs of this project are signed by the group kq48."

What the person was told (notifications, footer, toasts, notices in the session, a headless run's output):

- pi, every build: nothing
- opencode, every build: nothing
