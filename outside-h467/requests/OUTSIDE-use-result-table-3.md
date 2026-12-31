OUTSIDE use: result table 3: all forty-five forms in Pi and ten in OpenCode at the head of the seat's prototype

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h467 (use, ergonomics; statement O2.5), host x86_64 by `uname -m`. Branch `eid-outside/eid-1/outside-h467-ergonomics` at its head of code `9a3d51568e` (five commits of a prototype over the default branch's tip `77cc66a206`; request `OUTSIDE-use-prototype-a-name-not-in-force-is-said`). The same walks as in tables 1 and 2, each form once: `cd packages/e2e-tests && TMPDIR=<short dir> H467_PART=<k>/3 H467_OUT=<file>.md bun scripts/outside-h467-name-slips.ts` and `H467_ONLY=<ids> ... bun scripts/outside-h467-name-slips-opencode.ts`. The daemon's `direct_host_fixture` (debug), Pi 1.10.0 over its RPC mode, OpenCode 1.19.6 as a server, a scripted model. The records stand on the branch under `outside-h467/runs/prototype-head-pi/` and `runs/prototype-head-opencode/`, and under `~/research/outside/proto3/`.

**Against the tip (table 1), Pi, 45 forms.** In what a session shows, stores and gives, 10 rows changed and 35 are equal:

- the 7 forms of a token in another form are refused at the start (`Eidnara is off: The "principal" in <file> is written as a token that Eidnara does not replace, ...`): rows under the literal text 7 to 0, lines `(for this user alone)` in the second person's block 7 to 0;
- the 3 documented places that are not read show a warning at the start that names the file or the project's key, with `No name is in force, so what you state is stored as the project's.`: notices 0 to 3; the sentence is stored for the project and given as before (3 and 3);
- the 2 guesses, the 3 controls, the 22 older refusals, the 5 names taken as meant and the 3 names of each person's own: 35 of 35 rows equal.

Doctor's column: the line on the name stands in 16 of 16 forms in which the configuration loads (0 of 23 at the tip, where the 7 token forms loaded too), read in the records word for word. Five rows of the Pi table show the warning alone, since the walk's row keeps the first 300 characters of doctor's lines on a name: `home-config`, `json-beside-jsonc`, `project-file`, `project-over-user` and `twice-names`. The records hold their lines: `INFO Name: none. ...` for the first three, `INFO Name: "mirel" (from <file>). ...` and `INFO Name: "team" (from <file>). ...`.

Forms in which O2.5 is not met, by the bet's own count (a sentence that its person meant for herself alone given to another reader, and no surface that she is shown without asking says so): 12 of 45 at the tip; at this head 2 of 45, the two guesses (`EIDNARA_PRINCIPAL` in the shell, the key in Pi's `settings.json`). In the 3 documented places the sentence still reaches the second person, and its person is told at the start.

**Pi** (`awk -F'\t' -f outside-h467/table.awk outside-h467/runs/prototype-head-pi/*.tsv | sort`):

| Form | Shown at the start | `/eidnara-status` | Rows with the marker, by the name of the route that reads | The second person's block | A no-name session's block | `eidnara doctor` |
| --- | --- | --- | --- | --- | --- | --- |
| `bom` | nothing | `Name: mirel` | none=0 mirel=1 bren=0 | 0 (not opened) | 0 (not opened) | `Name: "mirel"` |
| `capital` | off: unknown key "Principal" | no answer (Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `comment-syntax` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `dollar-brace` | off: "is written as a token that Eidnara does not replace" | no answer (Eidnara is off) | none=0 mirel=0 bren=0 ${USER}=0 | 0 lines | 0 (not opened) | FAIL with the refusal's sentence |
| `dollar-user` | off: "is written as a token that Eidnara does not replace" | no answer (Eidnara is off) | none=0 mirel=0 bren=0 $USER=0 | 0 lines | 0 (not opened) | FAIL with the refusal's sentence |
| `empty` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `env-dot` | off: "is written as a token that Eidnara does not replace" | no answer (Eidnara is off) | none=0 mirel=0 bren=0 {env.H467_NAME}=0 | 0 lines | 0 (not opened) | FAIL with the refusal's sentence |
| `env-double` | nothing | `Name: {mirel}` | none=0 mirel=0 bren=0 {{env:H467_NAME}}=0 {mirel}=1 | 0 lines | 0 (not opened) | `Name: "{mirel}"` |
| `env-empty` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 {env:H467_NAME}=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `env-space` | nothing | `Name:` | none=0 mirel=0 bren=0   =1 {env:H467_NAME}=0 | 0 (not opened) | 0 (not opened) | `Name: " "` |
| `env-spaced` | nothing | `Name: mirel` | none=0 mirel=1 bren=0 {env: H467_NAME}=0  H467_NAME=0 | 0 lines | 0 (not opened) | `Name: "mirel"` |
| `env-unclosed` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 {env:H467_NAME=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `env-unset` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 {env:H467_NAME}=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `env-upper` | off: "is written as a token that Eidnara does not replace" | no answer (Eidnara is off) | none=0 mirel=0 bren=0 {ENV:H467_NAME}=0 | 0 lines | 0 (not opened) | FAIL with the refusal's sentence |
| `env-var` | nothing | `Name: none` | none=1 mirel=1 bren=1 | 1 line, `User stated:` | 1 line, `User stated:` | `Name: none.` |
| `file-dir` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `file-empty` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `file-home-var` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 {file:$HOME/name.t=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `file-missing` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 {file:name.txt}=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `file-relative` | nothing | `Name: mirel` | none=0 mirel=1 bren=0 {file:name.txt}=0 | 0 (not opened) | 0 (not opened) | `Name: "mirel"` |
| `file-space` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `file-tilde` | nothing | `Name: mirel` | none=0 mirel=1 bren=0 {file:~/name.txt}=0 | 0 (not opened) | 0 (not opened) | `Name: "mirel"` |
| `home-config` | warning: "<file> writes a \"principal\", and that file is not read" | `Name: none` | none=1 mirel=1 bren=1 | 1 line, `User stated:` | 1 line, `User stated:` | WARN: the unread file |
| `json-alone` | nothing | `Name: mirel` | none=0 mirel=1 bren=0 | 0 (not opened) | 0 (not opened) | `Name: "mirel"` |
| `json-beside-jsonc` | warning: "<file> writes a \"principal\", and that file is not read" | `Name: none` | none=1 mirel=1 bren=1 | 1 line, `User stated:` | 1 line, `User stated:` | WARN: the unread file |
| `list` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `misspelled` | off: unknown key "pricipal" | no answer (Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `none` | nothing | `Name: none` | none=1 mirel=1 bren=1 | 1 line, `User stated:` | 1 line, `User stated:` | `Name: none.` |
| `null` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `number` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `object` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `ok` | nothing | `Name: mirel` | none=0 mirel=1 bren=0 | 0 (not opened) | 0 (not opened) | `Name: "mirel"` |
| `percent` | off: "is written as a token that Eidnara does not replace" | no answer (Eidnara is off) | none=0 mirel=0 bren=0 %USERNAME%=0 | 0 lines | 0 (not opened) | FAIL with the refusal's sentence |
| `pi-settings` | nothing | `Name: none` | none=1 mirel=1 bren=1 | 1 line, `User stated:` | 1 line, `User stated:` | `Name: none.` |
| `placeholder` | off: "is written as a token that Eidnara does not replace" | no answer (Eidnara is off) | none=0 mirel=0 bren=0 <your name>=0 | 0 lines | 0 (not opened) | FAIL with the refusal's sentence |
| `project-file` | warning: "Ignoring principal from project config ... No name is in force" | `Name: none` | none=1 mirel=1 bren=1 | 1 line, `User stated:` | 1 line, `User stated:` | WARN: the project's key is ignored |
| `project-over-user` | nothing | `Name: mirel` | none=0 mirel=1 bren=0 team=0 | 0 (not opened) | 0 (not opened) | WARN: the project's key is ignored |
| `single-quotes` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `too-long` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 mmmmmmmmmmmmmmmmmm=0 mmmmmmmmmmmmmmmmmm=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `twice-names` | nothing | `Name: team` | none=0 mirel=0 bren=0 team=1 | 0 (not opened) | 0 (not opened) | WARN: the key stands more than once |
| `twice` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `under-memory` | off: unknown key "memory.principal" | no answer (Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `whoami` | off: "is written as a token that Eidnara does not replace" | no answer (Eidnara is off) | none=0 mirel=0 bren=0 $(whoami)=0 | 0 lines | 0 (not opened) | FAIL with the refusal's sentence |
| `word-name` | off: unknown key "name" | no answer (Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `word-user` | off: unknown key "user" | no answer (Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |

**OpenCode**, 10 forms (`awk -F'\t' -f outside-h467/table-oc.awk outside-h467/runs/prototype-head-opencode/*.tsv | sort`). Against table 2, part A: the 2 token forms are refused (lines `(for this user alone)` in the second person's block 2 to 0); doctor warns of the unread file in 2 of 2 forms where it said nothing; doctor's line on the name stands in 5 of 5 loading forms; the event stream of a server with no terminal carried 0 toasts at the start, as at the tip.

| Form | Toasts on the server's event stream at the start | `/eidnara-status` | Rows with the marker, by the name of the route that reads | The second person's block | `eidnara doctor` |
| --- | --- | --- | --- | --- | --- |
| `dollar-brace` | 0 toasts | `UnknownError` (the command is not there: Eidnara is off) | none=0 mirel=0 bren=0 ${H467_NAME}=0 | 0 lines | FAIL: "is written as a token that Eidnara does not replace" |
| `env-unset` | 0 toasts | `UnknownError` (the command is not there: Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | FAIL: the one sentence |
| `env-upper` | 0 toasts | `UnknownError` (the command is not there: Eidnara is off) | none=0 mirel=0 bren=0 {ENV:H467_NAME}=0 | 0 lines | FAIL: "is written as a token that Eidnara does not replace" |
| `home-config` | 0 toasts | `Name: none` | none=1 mirel=1 bren=1 | 1 line, `User stated:` | WARN: the unread file; `Name: none.` |
| `json-beside-jsonc` | 0 toasts | `Name: none` | none=1 mirel=1 bren=1 | 1 line, `User stated:` | WARN: the unread file; `Name: none.` |
| `misspelled` | 0 toasts | `UnknownError` (the command is not there: Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | FAIL: unknown key |
| `none` | 0 toasts | `Name: none` | none=1 mirel=1 bren=1 | 1 line, `User stated:` | `Name: none.` |
| `number` | 0 toasts | `UnknownError` (the command is not there: Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | FAIL: the one sentence |
| `ok` | 0 toasts | `Name: mirel` | none=0 mirel=1 bren=0 | 0 (not opened) | `Name: "mirel"` |
| `project-file` | 0 toasts | `Name: none` | none=1 mirel=1 bren=1 | 1 line, `User stated:` | WARN: the project's key is ignored; `Name: none.` |

**Limits.** As for tables 1 and 2: one run a form at this head (the 22 Pi forms and 7 OpenCode forms of table 2, part B, ran once before, behind the prototype's first three commits, with equal rows for what is shown, stored and given); one host; debug builds; a scripted extractor; Pi over RPC and OpenCode as a server, so the notice of OpenCode's terminal was not read.
