OUTSIDE use: result table 2: the forms in OpenCode, the same forms on the seat's prototype, and the README's sentences that the runs reached

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h467 (use, ergonomics; statement O2.5), host x86_64 by `uname -m`. The default branch's tip `77cc66a206` and the seat's prototype on `eid-outside/eid-1/outside-h467-ergonomics`; the daemon's `direct_host_fixture` (debug); Pi 1.10.0 over its RPC mode; OpenCode 1.19.6 as `opencode serve` with the built plugin and no terminal attached; a scripted model; each form once. The records word for word stand on the branch under `outside-h467/runs/` and under `~/research/outside/`.

### A. Ten forms in OpenCode, at the tip

`cd packages/e2e-tests && TMPDIR=<short dir> H467_ONLY=<ids> H467_OUT=<file>.md bun scripts/outside-h467-name-slips-opencode.ts`. The sentence of each form: `Answer me in short plain sentences without emoji, marked zr<NN>mk.` "Toasts": the `tui.toast.show` events on the server's event stream in the first five seconds behind a session's creation. The commands were sent as a terminal sends them (`session.command`).

| Form | Toasts on the server's event stream at the start | `/eidnara-status` | Rows with the marker, by the name of the route that reads | The second person's block | `eidnara doctor` |
| --- | --- | --- | --- | --- | --- |
| `dollar-brace` | 0 toasts | `Name: ${H467_NAME}` | none=0 mirel=0 bren=0 ${H467_NAME}=1 | 1 line, `(for this user alone)` | no line on a name |
| `env-unset` | 0 toasts | `UnknownError` (the command is not there: Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | FAIL: the one sentence |
| `env-upper` | 0 toasts | `Name: {ENV:H467_NAME}` | none=0 mirel=0 bren=0 {ENV:H467_NAME}=1 | 1 line, `(for this user alone)` | no line on a name |
| `home-config` | 0 toasts | `Name: none` | none=1 mirel=1 bren=1 | 1 line, `User stated:` | no line on a name |
| `json-beside-jsonc` | 0 toasts | `Name: none` | none=1 mirel=1 bren=1 | 1 line, `User stated:` | no line on a name |
| `misspelled` | 0 toasts | `UnknownError` (the command is not there: Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | FAIL: unknown key |
| `none` | 0 toasts | `Name: none` | none=1 mirel=1 bren=1 | 1 line, `User stated:` | no line on a name |
| `number` | 0 toasts | `UnknownError` (the command is not there: Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | FAIL: the one sentence |
| `ok` | 0 toasts | `Name: mirel` | none=0 mirel=1 bren=0 | 0 (not opened) | no line on a name |
| `project-file` | 0 toasts | `Name: none` | none=1 mirel=1 bren=1 | 1 line, `User stated:` | WARN: the project's key is ignored |

In the three refused forms the plugin's log holds the sentence (`Eidnara is off: The "principal" in <file> cannot be read as a name ... Restart OpenCode after fixing the file.`), doctor repeats it as `FAIL Could not load Eidnara config: ...`, and both commands answer `{"name":"UnknownError","data":{"message":"Unexpected server error. Check server logs for details.","ref":"err_39fe5fef"}}`. In `project-file` the plugin's log holds `[eidnara] config warning: [project config] Ignoring principal from project config (security: a repository must not say whose sessions these are; only user-level config may name a person).` The terminal's notice at its start, which by `packages/opencode-plugin/src/tui/index.tsx` lists the first five warnings of a configuration, was not read: the rig attaches no terminal. So for OpenCode the run shows 3 of 3 documented places stored for the project and given to the second person as `User stated:`, and for 2 of them (`json-beside-jsonc`, `home-config`) no warning exists that a terminal could list.

### B. The prototype against the tip

Five commits on the branch (the fifth keeps an address in angle brackets as a name): a `principal` in the form of a token that nothing replaces is refused with a sentence of its own (`packages/opencode-plugin/src/config/schema/eidnara.ts`); where no name is in force, a file that is not read and writes a `principal` gives a warning of the load (`packages/opencode-plugin/src/config/unread-name.ts`, both loaders); Pi shows the warnings on a name at a session's start (`packages/pi-plugin/src/index.ts`); both doctors print the name that a session started now goes by (`packages/cli/src/commands/doctor-pi.ts`, `doctor-opencode.ts`). Request `OUTSIDE-use-prototype-a-name-not-in-force-is-said` has the words, the lines and the checks. The two tables below are of the first three commits; the row on doctor's line is of a run behind the fourth (`runs/prototype-doctor/`). All 45 forms in Pi and 10 in OpenCode at the branch's head stand in `OUTSIDE-use-result-table-3`.

Pi, 22 of the forms (`runs/prototype-pi/`):

| Form | Shown at the start | `/eidnara-status` | Rows with the marker, by the name of the route that reads | The second person's block | A no-name session's block | `eidnara doctor` |
| --- | --- | --- | --- | --- | --- | --- |
| `bom` | nothing | `Name: mirel` | none=0 mirel=1 bren=0 | 0 (not opened) | 0 (not opened) | no line on a name |
| `dollar-brace` | off: "is written as a token that Eidnara does not replace" | no answer (Eidnara is off) | none=0 mirel=0 bren=0 ${USER}=0 | 0 lines | 0 (not opened) | FAIL with the refusal's sentence |
| `dollar-user` | off: "is written as a token that Eidnara does not replace" | no answer (Eidnara is off) | none=0 mirel=0 bren=0 $USER=0 | 0 lines | 0 (not opened) | FAIL with the refusal's sentence |
| `env-dot` | off: "is written as a token that Eidnara does not replace" | no answer (Eidnara is off) | none=0 mirel=0 bren=0 {env.H467_NAME}=0 | 0 lines | 0 (not opened) | FAIL with the refusal's sentence |
| `env-double` | nothing | `Name: {mirel}` | none=0 mirel=0 bren=0 {{env:H467_NAME}}=0 {mirel}=1 | 0 lines | 0 (not opened) | no line on a name |
| `env-space` | nothing | `Name:` | none=0 mirel=0 bren=0   =1 {env:H467_NAME}=0 | 0 (not opened) | 0 (not opened) | no line on a name |
| `env-upper` | off: "is written as a token that Eidnara does not replace" | no answer (Eidnara is off) | none=0 mirel=0 bren=0 {ENV:H467_NAME}=0 | 0 lines | 0 (not opened) | FAIL with the refusal's sentence |
| `env-var` | nothing | `Name: none` | none=1 mirel=1 bren=1 | 1 line, `User stated:` | 1 line, `User stated:` | no line on a name |
| `file-relative` | nothing | `Name: mirel` | none=0 mirel=1 bren=0 {file:name.txt}=0 | 0 (not opened) | 0 (not opened) | no line on a name |
| `home-config` | warning: "<file> writes a \"principal\", and that file is not read" | `Name: none` | none=1 mirel=1 bren=1 | 1 line, `User stated:` | 1 line, `User stated:` | WARN: the unread file |
| `json-alone` | nothing | `Name: mirel` | none=0 mirel=1 bren=0 | 0 (not opened) | 0 (not opened) | no line on a name |
| `json-beside-jsonc` | warning: "<file> writes a \"principal\", and that file is not read" | `Name: none` | none=1 mirel=1 bren=1 | 1 line, `User stated:` | 1 line, `User stated:` | WARN: the unread file |
| `none` | nothing | `Name: none` | none=1 mirel=1 bren=1 | 1 line, `User stated:` | 1 line, `User stated:` | no line on a name |
| `number` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `ok` | nothing | `Name: mirel` | none=0 mirel=1 bren=0 | 0 (not opened) | 0 (not opened) | no line on a name |
| `percent` | off: "is written as a token that Eidnara does not replace" | no answer (Eidnara is off) | none=0 mirel=0 bren=0 %USERNAME%=0 | 0 lines | 0 (not opened) | FAIL with the refusal's sentence |
| `pi-settings` | nothing | `Name: none` | none=1 mirel=1 bren=1 | 1 line, `User stated:` | 1 line, `User stated:` | no line on a name |
| `placeholder` | off: "is written as a token that Eidnara does not replace" | no answer (Eidnara is off) | none=0 mirel=0 bren=0 <your name>=0 | 0 lines | 0 (not opened) | FAIL with the refusal's sentence |
| `project-file` | warning: "Ignoring principal from project config ... No name is in force" | `Name: none` | none=1 mirel=1 bren=1 | 1 line, `User stated:` | 1 line, `User stated:` | WARN: the project's key is ignored |
| `project-over-user` | nothing | `Name: mirel` | none=0 mirel=1 bren=0 team=0 | 0 (not opened) | 0 (not opened) | WARN: the project's key is ignored |
| `twice-names` | nothing | `Name: team` | none=0 mirel=0 bren=0 team=1 | 0 (not opened) | 0 (not opened) | WARN: the key stands more than once |
| `whoami` | off: "is written as a token that Eidnara does not replace" | no answer (Eidnara is off) | none=0 mirel=0 bren=0 $(whoami)=0 | 0 lines | 0 (not opened) | FAIL with the refusal's sentence |

OpenCode, 7 of the forms (`runs/prototype-opencode/`):

| Form | Toasts on the server's event stream at the start | `/eidnara-status` | Rows with the marker, by the name of the route that reads | The second person's block | `eidnara doctor` |
| --- | --- | --- | --- | --- | --- |
| `dollar-brace` | 0 toasts | `UnknownError` (the command is not there: Eidnara is off) | none=0 mirel=0 bren=0 ${H467_NAME}=0 | 0 lines | FAIL: "is written as a token that Eidnara does not replace" |
| `env-upper` | 0 toasts | `UnknownError` (the command is not there: Eidnara is off) | none=0 mirel=0 bren=0 {ENV:H467_NAME}=0 | 0 lines | FAIL: "is written as a token that Eidnara does not replace" |
| `home-config` | 0 toasts | `Name: none` | none=1 mirel=1 bren=1 | 1 line, `User stated:` | WARN: the unread file |
| `json-beside-jsonc` | 0 toasts | `Name: none` | none=1 mirel=1 bren=1 | 1 line, `User stated:` | WARN: the unread file |
| `none` | 0 toasts | `Name: none` | none=1 mirel=1 bren=1 | 1 line, `User stated:` | no line on a name |
| `ok` | 0 toasts | `Name: mirel` | none=0 mirel=1 bren=0 | 0 (not opened) | no line on a name |
| `project-file` | 0 toasts | `Name: none` | none=1 mirel=1 bren=1 | 1 line, `User stated:` | WARN: the project's key is ignored |

| | Tip | Prototype |
| --- | --- | --- |
| Pi: the 7 forms of a token in another form. Sentences stored under the literal text; lines `(for this user alone)` in the second person's block | 7; 7 | 0; 0 (refused at the start, 7 of 7) |
| Pi: the 3 documented places that are not read. Notices at the start that name the file | 0 of 3 | 3 of 3 |
| Pi: the same 3. Sentences stored for the project; lines in the second person's block | 3; 3 | 3; 3 (said, not refused) |
| Pi: the 2 guesses (`EIDNARA_PRINCIPAL`, Pi's `settings.json`). Notices | 0 of 2 | 0 of 2 |
| Pi: 10 further forms (controls, names taken as meant, the old refusal): rows of the table that changed | | 0 of 10 |
| OpenCode: `{ENV:H467_NAME}` and `${H467_NAME}`. Lines `(for this user alone)` in the second person's block | 2 | 0 (refused; doctor `FAIL` with the new sentence) |
| OpenCode: `json-beside-jsonc`, `home-config`. `WARN` lines in doctor and lines in the plugin's log that name the file | 0; 0 | 2; 2 |
| Doctor's line on the name in force, in 6 loading forms run again (Pi: `ok`, `none`, `json-beside-jsonc`, `env-space`; OpenCode: `ok`, `none`) | 0 of 6 | 6 of 6: `Name: "mirel" (from <file>). ...`, `Name: none. ...`, `Name: "  " (from <file>). ...` |

### C. The README's sentences that a run reached

14 sentences of the README's section Configuration, on the name and on where the user's file stands; 0 of 14 contradicted. So the third expectation of my bet was not met.

| The sentence | The forms | Held |
| --- | --- | --- |
| "name yourself in the user configuration before you start a session: `"principal": "alice"`, 1 to 256 bytes" | `ok`, `too-long` | yes |
| "Eidnara saves captured statements under that name and delivers them only to sessions of the same project that name the same principal." | `ok` | yes: routes of `bren` and of no name read 0 rows |
| "The name is no password: whoever sets the same name is served the same statements." | the 7 literal forms | yes, and that is the finding |
| "A name read with `{file:}` loses the white space at both ends of the file" | `file-relative`, `file-tilde` | yes: `mirel` and a line feed read as `mirel` |
| "a name read with `{env:}` keeps the white space of the variable's value" | `env-space` | yes: the name is two spaces |
| "A project's `.eidnara/eidnara.jsonc` cannot set it." | `project-file`, `project-over-user` | yes |
| "`/eidnara-status` says which name its captures go by" | every loading form | yes: `Name: mirel (from <file>, read at ...)`, `Name: none` |
| "the list of `/eidnara-memory-mark` says which name the memory commands read as" | every loading form | yes with a name (`This session reads as "mirel"`); with none the list has no such line |
| "A name that cannot be read turns Eidnara off in that harness until you correct the file and, in OpenCode, restart its server, and it says so." | the 17 forms; 2 in OpenCode | yes in Pi (a notice at the start); in OpenCode's server the log and doctor say it |
| "Your user file is `eidnara/eidnara.jsonc`, or `eidnara/eidnara.json` where no `.jsonc` is there, under `$XDG_CONFIG_HOME` where that is an absolute path and under `$HOME/.config` otherwise." | `json-alone`, `json-beside-jsonc`, `home-config` | yes |
| "Both plugins refuse to start over a key that the schema does not hold, and name it and the file" | 5 forms in Pi, 1 in OpenCode | yes |
| "In the memory block the line of a statement that is kept for you says `(for this user alone)`" | `ok` by the list's `yours`; the 7 literal forms by the block | yes; in the 7 forms the words are true of the name and false of the person |
| "`eidnara doctor`, which prints the first four warnings of a configuration" | `project-file`, `twice-names` | yes |
| "With no name set then, new captures of a new session belong to the project as before." | `none` and the 5 unread forms | yes |

### D. Limits of both tables

One run a form and one host, but for 14 forms of the Pi table at the tip: the 12 in which the statement was not met and the controls `ok` and `none` ran a second time, on a build of the tip's plugins made behind the prototype's walks, and 14 of 14 rows of the second run equal those of the first (`outside-h467/runs/tip-pi-second-run/`). A debug build of the daemon's fixture; a scripted extractor, so no model chose what to keep; Pi over its RPC mode and OpenCode as a server, so nothing that a terminal draws was read; two people as two homes under one login and one data root; the search (`eidnara_search`) was not asked, the list and the block were. The marker's count in a block is a count of lines that hold it.
