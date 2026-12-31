OUTSIDE use: a token written in a shell's form is taken as the name itself, and everyone who writes it is one person

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h467 (use, ergonomics; statement O2.5), host x86_64. Build: the default branch's tip `77cc66a206`, the daemon's `direct_host_fixture` (debug), Pi 1.10.0 over its RPC mode, a scripted model, one data root, one project a form, two people with a home each. The run: `cd packages/e2e-tests && TMPDIR=<short dir> H467_OUT=<file> H467_ONLY=dollar-user,env-upper,dollar-brace,whoami,percent,env-dot,placeholder bun scripts/outside-h467-name-slips.ts` (branch `eid-outside/eid-1/outside-h467-ergonomics`; records `~/research/outside/run1/walk-part{1,2}.md`, `~/research/outside/run2/walk.md`, on the branch under `outside-h467/`).

**The case.** The README sends two people under one login to `principal`, and for one shared user file the only way to two names is a token: "a name read with `{env:}` keeps the white space of the variable's value". The README never writes the token out whole (`{env:NAME}` stands in the schema's description of `cache_ttl` alone, not in that of `principal`), so a person writes the form she knows from a shell or from another tool. Each person of the run wrote the same text and set a variable of her own (`H467_NAME=mirel`, `H467_NAME=bren`).

**What I saw.** In 7 of 7 such forms the text itself became the name. Pi showed 0 notices at the start. The first person's marked sentence was stored under the literal text, and the second person's next session was given it with the mark `(for this user alone)`.

| Form | The file of both people | `/eidnara-status` | A route of that literal name reads | The second person's block |
| --- | --- | --- | --- | --- |
| `dollar-user` | `"principal": "$USER"` | `Name: $USER (from <file>, read at ...)` | 1 row | 1 line, `(for this user alone)` |
| `dollar-brace` | `"principal": "${USER}"` | `Name: ${USER} (from ...)` | 1 row | 1 line, `(for this user alone)` |
| `whoami` | `"principal": "$(whoami)"` | `Name: $(whoami) (from ...)` | 1 row | 1 line, `(for this user alone)` |
| `percent` | `"principal": "%USERNAME%"` | `Name: %USERNAME% (from ...)` | 1 row | 1 line, `(for this user alone)` |
| `env-upper` | `"principal": "{ENV:H467_NAME}"` | `Name: {ENV:H467_NAME} (from ...)` | 1 row | 1 line, `(for this user alone)` |
| `env-dot` | `"principal": "{env.H467_NAME}"` | `Name: {env.H467_NAME} (from ...)` | 1 row | 1 line, `(for this user alone)` |
| `placeholder` | `"principal": "<your name>"` | `Name: <your name> (from ...)` | 1 row | 1 line, `(for this user alone)` |

Word for word, form `env-dot`. mirel's list behind her sentence:

```
1 memory of <project>, page 1 of 1.
This session reads as "{env.H467_NAME}": 1 of them are kept under that name, 0 for the project.

- mem_9a2717ca8f7e39b5d02fb46b533706fd
  block, yours: User stated: Answer me in short plain sentences without emoji, marked zq48mk.
...
"yours": kept under the name "{env.H467_NAME}", for the sessions of this project that name it. A mark changes it for them alone.
```

The store: `a route of "mirel" reads 0 row(s)`, `a route of "bren" reads 0 row(s)`, `a route of "{env.H467_NAME}" reads 1 row(s), 1 with zq48mk`. The first request of bren's new session (the same line in her file, `H467_NAME=bren` in her shell), in its `<project-memory>` block, 507 bytes: `mem_9a2717ca8f7e39b5d02fb46b533706fd: (for this user alone) User stated: Answer me in short plain sentences without emoji, marked zq48mk.`

What the product does take: `{env: H467_NAME}` with a space reads as `mirel`; `{file:~/name.txt}` and `{file:name.txt}` beside the user file read as `mirel`; `{env:H467_NAME` with no closing brace and `{file:$HOME/name.txt}` are refused at the start with `Eidnara is off: The "principal" in <file> cannot be read as a name ...`; `{{env:H467_NAME}}` reads as `{mirel}`, a name of each person's own.

**Against the statement.** O2.5: a memory "records who made the statement, who can read it and whom it applies to", and "a personal preference never becomes a team instruction silently". Here the stored `author` and `applies_to` are the bytes `{env.H467_NAME}` for every person of the file, each person's preferences are given to every other one as a rule the user stated, and three surfaces tell each reader the opposite: the block's `(for this user alone)`, the list's `yours`, and the list's footer "kept under the name ..., for the sessions of this project that name it". The status and the list do print the literal, so a person who asks and reads the name sees it. Nothing is said to one who does not ask.

**Where it stands in the code.** `packages/opencode-plugin/src/config/variable.ts`, lines 80 and 81: `ENV_PATTERN = /\{env:([^}"]+)\}/g` and `FILE_PATTERN = /\{file:([^}"]+)\}/g`, lower case and a colon alone. `packages/opencode-plugin/src/config/schema/eidnara.ts`, `PrincipalSchema` (line 74): refused are a NUL and a remaining `{env:` or `{file:`; every other text of 1 to 256 bytes is a name. The care for a token that stays unreplaced is there, for the one spelling.

**What I would change.** (1) Refuse, with the sentence that the unreadable name already gets, a `principal` that has the form of a token no reader replaced: a leading `$`, `${...}`, `$(...)`, `%...%`, `{...}` or `<...>`, and `env` or `file` behind `{` in any letter case or with another separator. A person named `$USER` is not a case to keep. (2) Write the token out in the README's paragraph on the name and in the schema's description of `principal`: `"principal": "{env:EIDNARA_NAME}"`, with the sentence that one shared user file needs it. (3) Short of a refusal: a notice at the session's start that quotes the name in force where it holds one of these characters.

**Limits.** Pi alone for the seven forms; in OpenCode 1.19.6 I ran `{ENV:H467_NAME}` and `${H467_NAME}` (their rows stand in `OUTSIDE-use-result-table-2`: both taken as the name, the second person given 1 line `(for this user alone)`). One run a form, a scripted extractor, a debug build. Under one login `$USER` and `$(whoami)` would give both people one name also if a shell had replaced them; the forms that carry the case are those with a variable of each person's own (`{ENV:...}`, `{env....}`, `${...}`).
