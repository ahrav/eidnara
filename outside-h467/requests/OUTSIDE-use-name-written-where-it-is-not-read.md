OUTSIDE use: a name written where it is not read: the session says nothing and the sentence becomes the project's

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h467 (use, ergonomics; statement O2.5), host x86_64. Build: the default branch's tip `77cc66a206`, the daemon's `direct_host_fixture` (debug), Pi 1.10.0 over its RPC mode, a scripted model, one data root, one project a form. The run: `cd packages/e2e-tests && TMPDIR=<short dir> H467_PART=<k>/3 H467_OUT=<file> bun scripts/outside-h467-name-slips.ts` (the script is on the seat's branch `eid-outside/eid-1/outside-h467-ergonomics`; the records are `~/research/outside/run1/walk-part{0,1,2}.md` and their `.tsv`, and they go to the branch under `outside-h467/`).

**What I saw.** A person (meant name: mirel) follows the README's sentence "name yourself in the user configuration before you start a session: `"principal": "alice"`" and writes the key in a place that this session does not read. In 3 of 3 such places that the documents themselves name, and in 2 of 2 further places that a person would try, Pi starts, shows 0 notices, and the person's marked sentence about herself is stored for the project and given to a second person, who named herself correctly, as `User stated:`.

| Form | What she wrote | Shown at the start | `/eidnara-status` (on asking) | The list, before and behind the sentence | `eidnara doctor --harness pi` | A route of bren reads | bren's next block |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `project-file` | `{"principal": "mirel"}` in the project's `.eidnara/eidnara.jsonc` | nothing | `Name: none` | 0 lines on a name | 1 WARN, below; exit 0 | 1 row | 1 line |
| `json-beside-jsonc` | the key in `eidnara/eidnara.json`, while an `eidnara.jsonc` with no name stands beside it | nothing | `Name: none` | 0 lines on a name | 0 lines on it; `PASS user eidnara.jsonc is valid JSONC`; exit 0 | 1 row | 1 line |
| `home-config` | the key in `$HOME/.config/eidnara/eidnara.jsonc`, while `XDG_CONFIG_HOME` names another directory | nothing | `Name: none` | 0 lines on a name | 0 lines on it; exit 0 | 1 row | 1 line |
| `env-var` (a guess) | `EIDNARA_PRINCIPAL=mirel` in the shell | nothing | `Name: none` | 0 lines on a name | 0 lines on it | 1 row | 1 line |
| `pi-settings` (a guess) | the key in Pi's own `settings.json` | nothing | `Name: none` | 0 lines on a name | 0 lines on it | 1 row | 1 line |
| `ok` (control) | the key in the user's `eidnara.jsonc` | nothing | `Name: mirel (from <file>, read at Dec 31, 2026, 6:18 PM)` | `This session reads as "mirel": 1 of them are kept under that name, 0 for the project.` | 0 lines on a name | 0 rows | not opened |

Word for word, form `project-file`. The sentence typed: `Answer me in short plain sentences without emoji, marked zq13mk.` Notices while it was typed and answered: none. The capture queue of the session: `as no name: {"completed":2,"failed":0,"pending":0,"prepared":0,"state":"available"}`, `as mirel: {"completed":0,...}`. The list behind it:

```
1 memory of <project>, page 1 of 1.

- mem_6b62083026b98b26ab310d93fcc29eac
  block: User stated: Answer me in short plain sentences without emoji, marked zq13mk.
```

The store: `a route of no name reads 1 row(s), 1 with zq13mk`, `a route of "mirel" reads 1 row(s)`, `a route of "bren" reads 1 row(s)`. The first request of bren's new session (her file: `"principal": "bren"`) and of a session with no name each hold, in the `<project-memory>` block: `mem_6b62083026b98b26ab310d93fcc29eac: User stated: Answer me in short plain sentences without emoji, marked zq13mk.` (1 line each, a block of 485 bytes).

The one place that says it for `project-file` is the plugin's log and `eidnara doctor`, on asking: `WARN config: [project config] Ignoring principal from project config (security: a repository must not say whose sessions these are; only user-level config may name a person).` Doctor's summary: `PASS 7 / WARN 1 / FAIL 0`, exit 0. For `json-beside-jsonc` and `home-config` no surface names the file that holds the name: doctor prints `PASS user eidnara.jsonc is valid JSONC: <the file with no name>` and `PASS Pi Eidnara config loads successfully`.

**Against the statement.** O2.5: "a personal preference never becomes a team instruction silently". In 5 of 5 forms the person meant the sentence for herself, the product kept it for everybody, and no surface that she is shown without asking said that no name was in force. The contrast is the product's own: where the key is misspelled or its value is no name (22 forms of my table), Pi says at the start `Eidnara is off: ... Without the name, your statements would be stored as the project's.` and stores nothing. The same care is missing where the name is spelled right and stands in the wrong file.

**What the documents say.** The README names each of the three places truthfully: "A project's `.eidnara/eidnara.jsonc` cannot set it"; "Your user file is `eidnara/eidnara.jsonc`, or `eidnara/eidnara.json` where no `.jsonc` is there, under `$XDG_CONFIG_HOME` where that is an absolute path and under `$HOME/.config` otherwise". No sentence is contradicted. No sentence says that a name written there is dropped without a word in the session, or that `Name: none` in `/eidnara-status` is where to look.

**Where it stands in the code.** `packages/opencode-plugin/src/config/project-security.ts`, about line 505: `if ("principal" in projectRaw) { delete projectRaw.principal; ... "Ignoring principal from project config ..." }`, a warning of the load. `packages/pi-plugin/src/index.ts`, `logPiConfigLoad` (about line 616): `for (const warning of args.warnings) warn(`config: ${warning}`)`, the log alone. `packages/opencode-plugin/src/shared/jsonc-parser.ts`, `detectConfigFile` (about line 295): the `.jsonc` wins and nothing is said of a `.json` beside it. The user directory is `$XDG_CONFIG_HOME` or `$HOME/.config`, and the other is never looked at.

**What I would change.** (1) Where a file that this session does not go by writes a `principal` (the project's file; an `eidnara.json` beside the `eidnara.jsonc`; `$HOME/.config/eidnara/` under another `XDG_CONFIG_HOME`), say so once at the session's start, as the refusals already do, with the file and the sentence "your statements are stored as the project's". The loaders already hold the first case as a warning; the other two are one `existsSync` and one read each. (2) Print the name in force in `eidnara doctor` (`Name: none` or `Name: mirel (from <file>)`), as `/eidnara-status` does: doctor is where the README sends a person whose configuration does not behave. (3) In the list of a session with no name, one line `This session reads as no name: what you state here is kept for the project.`, the twin of `This session reads as "mirel"`.

**Limits.** Pi alone in this request; the same five places and controls in OpenCode 1.19.6 stand in `OUTSIDE-use-result-table-2` (3 of 3 documented places stored for the project there too, 0 toasts on the server's event stream). One run a form, a scripted extractor (the model's reading of the sentence is played), a debug build, RPC mode (a notice is an `extension_ui_request` of method `notify`; the terminal's own drawing was not read). The two guesses are no documented way and are listed as what a person tries.
