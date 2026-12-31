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
