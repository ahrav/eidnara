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
