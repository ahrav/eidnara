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
