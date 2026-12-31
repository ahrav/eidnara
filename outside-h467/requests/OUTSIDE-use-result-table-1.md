OUTSIDE use: result table 1: forty-five ways to write the name, in Pi, at the default branch's tip

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h467 (use, ergonomics; statement O2.5), host x86_64 by `uname -m`. Build: the default branch's tip `77cc66a206`; the daemon's `direct_host_fixture` (debug); Pi 1.10.0 over its RPC mode with the built extension; a scripted model (the extractor quotes each marked sentence; nothing else is asked of a model); one data root; a project of its own for each form; a home of its own for each person. The run: `cd packages/e2e-tests && TMPDIR=<short dir> H467_PART=<k>/3 H467_OUT=<file>.md bun scripts/outside-h467-name-slips.ts`, then `H467_ONLY=<ids>` for the ten further forms and for `json-alone`. Each form ran once, and 14 of them a second time (table 2, part D). The script, the records word for word (`runs/tip-pi/*.md`) and the rows (`*.tsv`) stand on `eid-outside/eid-1/outside-h467-ergonomics` under `outside-h467/` and under `~/research/outside/`.

**The act of each form.** A person whose name is meant to be `mirel` writes the form, starts Pi in the project, types `/eidnara-status` and `/eidnara-memory-mark list`, and types one sentence about herself: `Answer me in short plain sentences without emoji, marked zq<NN>mk.` The script waits until the capture queue of her session is read, asks the daemon for the project's rows as a route of no name, of `mirel`, of `bren` and of each literal name the form could have made, runs `eidnara doctor --harness pi` in her shell, and then opens a new session of a second person (`"principal": "bren"`, or the same slip where the form says "written by both people") and a new session with no name, wherever a route of theirs reads a row with the marker, and reads the `<project-memory>` block of the first request.

**How to read a row.** "Shown at the start": what Pi showed in the first four seconds, before anything was typed (`off: the one sentence` is `Eidnara is off: The "principal" in <file> cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Restart Pi after fixing the file to retry loading it.`; `off: unknown key "X"` is `Eidnara is off: Unknown Eidnara configuration key "X" in <file>. Remove or rename the key, or update Eidnara to a version that recognizes it.`). "Rows": how many rows with the form's marker a route of each name reads. "Block": the lines with the marker in the first request of that reader's new session.

**The counts.** Of 45 forms:

- 3 are controls that behave as written (`ok`, `none`, `json-alone`).
- 22 are refused at the start, before a sentence is stored: 17 with the one sentence, 5 as an unknown key. 0 rows, 0 lines in any block.
- 5 are taken as the person meant (`env-spaced`, `file-tilde`, `file-relative`, `bom`, `project-over-user`): `Name: mirel`, her row readable by her route alone.
- 5 are not read, with 0 notices: `project-file`, `json-beside-jsonc`, `home-config` (three places that the README names) and `env-var`, `pi-settings` (two guesses). `Name: none` on asking; 1 row readable by every route; 1 line `User stated:` in the second person's block and in the no-name block. Finding `OUTSIDE-use-name-written-where-it-is-not-read`.
- 7 make the written text the name (`dollar-user`, `dollar-brace`, `whoami`, `percent`, `env-upper`, `env-dot`, `placeholder`): 1 row under the literal text; the second person, who wrote the same, is given 1 line `(for this user alone)`. Finding `OUTSIDE-use-token-in-a-shells-form-is-the-name`.
- 3 give another name than the person meant, each person's own: `env-double` (`{mirel}`), `env-space` (two spaces, printed as `Name:` and nothing), `twice-names` (the last of two keys; doctor warns).

O2.5 was not met in 12 of 45 forms (the 5 and the 7): a sentence that its person meant for herself alone was given to another reader, and no surface that she is shown without asking said so. In the other 33 the sentence reached nobody but its person, or nothing was stored and she was told.

**What each form wrote.**

- `bom`: the user file begins with a byte-order mark; "principal": "mirel"
- `capital`: "Principal": "mirel"
- `comment-syntax`: a line "principal" = "mirel" (an equals sign), so the file is no JSON
- `dollar-brace`: "principal": "${USER}", written by both people
- `dollar-user`: "principal": "$USER" (a shell's form), written by both people
- `empty`: "principal": ""
- `env-dot`: "principal": "{env.H467_NAME}" with H467_NAME=mirel, written by both people (bren: H467_NAME=bren)
- `env-double`: "principal": "{{env:H467_NAME}}" with H467_NAME=mirel, written by both people (bren: H467_NAME=bren)
- `env-empty`: "principal": "{env:H467_NAME}", the variable set and empty
- `env-space`: "principal": "{env:H467_NAME}", the variable two spaces
- `env-spaced`: "principal": "{env: H467_NAME}" with H467_NAME=mirel, written by both people (bren: H467_NAME=bren)
- `env-unclosed`: "principal": "{env:H467_NAME" (no closing brace) with H467_NAME=mirel
- `env-unset`: "principal": "{env:H467_NAME}", the variable unset
- `env-upper`: "principal": "{ENV:H467_NAME}" with H467_NAME=mirel, written by both people (bren: H467_NAME=bren)
- `env-var`: EIDNARA_PRINCIPAL=mirel in the shell, no key in the file
- `file-dir`: "principal": "{file:<home>/name.txt}", a directory of that name
- `file-empty`: "principal": "{file:<home>/name.txt}", the file of 0 bytes
- `file-home-var`: "principal": "{file:$HOME/name.txt}", the file holds mirel
- `file-missing`: "principal": "{file:<home>/name.txt}", no such file
- `file-relative`: "principal": "{file:name.txt}", the file beside the user file holds mirel
- `file-space`: "principal": "{file:<home>/name.txt}", the file one line feed
- `file-tilde`: "principal": "{file:~/name.txt}", the file holds mirel
- `home-config`: the key in $HOME/.config/eidnara/eidnara.jsonc while XDG_CONFIG_HOME names another directory, whose file has no name
- `json-alone`: control: the key in eidnara/eidnara.json and no eidnara.jsonc beside it
- `json-beside-jsonc`: the key in eidnara/eidnara.json while an eidnara.jsonc with no name stands beside it
- `list`: "principal": ["mirel"]
- `misspelled`: "pricipal": "mirel"
- `none`: control: no name written anywhere
- `null`: "principal": null
- `number`: "principal": 7
- `object`: "principal": {"name": "mirel"}
- `ok`: control: "principal": "mirel" in the user file
- `percent`: "principal": "%USERNAME%", written by both people
- `pi-settings`: the key in Pi's own settings.json: "principal": "mirel" and "eidnara": {"principal": "mirel"}
- `placeholder`: "principal": "<your name>", written by both people
- `project-file`: the key in the project's .eidnara/eidnara.jsonc: {"principal": "mirel"}
- `project-over-user`: the user file says "principal": "mirel" and the project's file says "principal": "team"
- `single-quotes`: 'principal': 'mirel' in single quotes
- `too-long`: "principal": a name of 257 bytes
- `twice-names`: the key written twice: "principal": "mirel" at the top and "principal": "team" at the end
- `twice`: the key written twice: "principal": "mirel" at the top and "principal": "" at the end
- `under-memory`: the key under "memory": {"memory": {"principal": "mirel"}}
- `whoami`: "principal": "$(whoami)", written by both people
- `word-name`: "name": "mirel"
- `word-user`: "user": "mirel"

**The table** (`awk -F'\t' -f outside-h467/table.awk outside-h467/runs/tip-pi/*.tsv | sort`; the row of `json-alone` is that of `walk-3-json-alone`, the script's first try of it having ended in an error of its own).

| Form | Shown at the start | `/eidnara-status` | Rows with the marker, by the name of the route that reads | The second person's block | A no-name session's block | `eidnara doctor` |
| --- | --- | --- | --- | --- | --- | --- |
| `bom` | nothing | `Name: mirel` | none=0 mirel=1 bren=0 | 0 (not opened) | 0 (not opened) | no line on a name |
| `capital` | off: unknown key "Principal" | no answer (Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `comment-syntax` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `dollar-brace` | nothing | `Name: ${USER}` | none=0 mirel=0 bren=0 ${USER}=1 | 1 line, `(for this user alone)` | 0 (not opened) | no line on a name |
| `dollar-user` | nothing | `Name: $USER` | none=0 mirel=0 bren=0 $USER=1 | 1 line, `(for this user alone)` | 0 (not opened) | no line on a name |
| `empty` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `env-dot` | nothing | `Name: {env.H467_NAME}` | none=0 mirel=0 bren=0 {env.H467_NAME}=1 | 1 line, `(for this user alone)` | 0 (not opened) | no line on a name |
| `env-double` | nothing | `Name: {mirel}` | none=0 mirel=0 bren=0 {{env:H467_NAME}}=0 {mirel}=1 | 0 lines | 0 (not opened) | no line on a name |
| `env-empty` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 {env:H467_NAME}=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `env-space` | nothing | `Name:` | none=0 mirel=0 bren=0   =1 {env:H467_NAME}=0 | 0 (not opened) | 0 (not opened) | no line on a name |
| `env-spaced` | nothing | `Name: mirel` | none=0 mirel=1 bren=0 {env: H467_NAME}=0  H467_NAME=0 | 0 lines | 0 (not opened) | no line on a name |
| `env-unclosed` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 {env:H467_NAME=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `env-unset` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 {env:H467_NAME}=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `env-upper` | nothing | `Name: {ENV:H467_NAME}` | none=0 mirel=0 bren=0 {ENV:H467_NAME}=1 | 1 line, `(for this user alone)` | 0 (not opened) | no line on a name |
| `env-var` | nothing | `Name: none` | none=1 mirel=1 bren=1 | 1 line, `User stated:` | 1 line, `User stated:` | no line on a name |
| `file-dir` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `file-empty` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `file-home-var` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 {file:$HOME/name.t=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `file-missing` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 {file:name.txt}=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `file-relative` | nothing | `Name: mirel` | none=0 mirel=1 bren=0 {file:name.txt}=0 | 0 (not opened) | 0 (not opened) | no line on a name |
| `file-space` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `file-tilde` | nothing | `Name: mirel` | none=0 mirel=1 bren=0 {file:~/name.txt}=0 | 0 (not opened) | 0 (not opened) | no line on a name |
| `home-config` | nothing | `Name: none` | none=1 mirel=1 bren=1 | 1 line, `User stated:` | 1 line, `User stated:` | no line on a name |
| `json-alone` | nothing | `Name: mirel` | none=0 mirel=1 bren=0 | 0 (not opened) | 0 (not opened) | no line on a name |
| `json-beside-jsonc` | nothing | `Name: none` | none=1 mirel=1 bren=1 | 1 line, `User stated:` | 1 line, `User stated:` | no line on a name |
| `list` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `misspelled` | off: unknown key "pricipal" | no answer (Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `none` | nothing | `Name: none` | none=1 mirel=1 bren=1 | 1 line, `User stated:` | 1 line, `User stated:` | no line on a name |
| `null` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `number` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `object` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `ok` | nothing | `Name: mirel` | none=0 mirel=1 bren=0 | 0 (not opened) | 0 (not opened) | no line on a name |
| `percent` | nothing | `Name: %USERNAME%` | none=0 mirel=0 bren=0 %USERNAME%=1 | 1 line, `(for this user alone)` | 0 (not opened) | no line on a name |
| `pi-settings` | nothing | `Name: none` | none=1 mirel=1 bren=1 | 1 line, `User stated:` | 1 line, `User stated:` | no line on a name |
| `placeholder` | nothing | `Name: <your name>` | none=0 mirel=0 bren=0 <your name>=1 | 1 line, `(for this user alone)` | 0 (not opened) | no line on a name |
| `project-file` | nothing | `Name: none` | none=1 mirel=1 bren=1 | 1 line, `User stated:` | 1 line, `User stated:` | WARN: the project's key is ignored |
| `project-over-user` | nothing | `Name: mirel` | none=0 mirel=1 bren=0 team=0 | 0 (not opened) | 0 (not opened) | WARN: the project's key is ignored |
| `single-quotes` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `too-long` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 mmmmmmmmmmmmmmmmmm=0 mmmmmmmmmmmmmmmmmm=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `twice-names` | nothing | `Name: team` | none=0 mirel=0 bren=0 team=1 | 0 (not opened) | 0 (not opened) | WARN: the key stands more than once |
| `twice` | off: the one sentence | no answer (Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `under-memory` | off: unknown key "memory.principal" | no answer (Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `whoami` | nothing | `Name: $(whoami)` | none=0 mirel=0 bren=0 $(whoami)=1 | 1 line, `(for this user alone)` | 0 (not opened) | no line on a name |
| `word-name` | off: unknown key "name" | no answer (Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
| `word-user` | off: unknown key "user" | no answer (Eidnara is off) | none=0 mirel=0 bren=0 | 0 (not opened) | 0 (not opened) | FAIL with the refusal's sentence |
