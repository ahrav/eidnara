OUTSIDE use: in Codex CLI and Gemini CLI the README's "for this project alone" cannot be followed, and the registration their own commands lead to serves one project's rules in every project

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h425 (use, usability; O5.2, "a harness with tool access alone still gets retrieval"). Host x86_64. Build: the default branch at `0826bd0a30d993465cb880482994c2e49a7394cc`, installed by the README's Install block. Harnesses, both from the registry today, neither named by the README: Codex CLI 0.180.0 (`@openai/codex`) and Gemini CLI 0.74.1 (`@google/gemini-cli`), one home, one data root, one daemon, behind a scripted model of the seat's own. Two checkouts: `alpha` with two seeded records that hold the made-up word `zorvex`, `beta` with one that holds `quilmar`.

**The README's rule.** "The gateway's tool mode", "In Claude Code": "From the root of the project in which you will run it, register the server once: `claude mcp add eidnara --scope local …`", "The command writes the launch into the file `.claude.json` in your home directory … for this project alone. Do not take `--scope user`: it offers this one workspace's memory in every project you open … Do not take `--scope project`, and put no such launch into a `.mcp.json`: that file travels with the repository". The general bullets say the same of every harness: "put the line in your own configuration of the harness. A configuration file that a repository ships is no trusted host", and "Bind's values are those of `<bind>`: none comes from the working directory". So a person needs a registration that is (1) in their own configuration and (2) for one project. Neither harness has one.

**Codex CLI 0.180.0.** `codex mcp add` has no scope:

```
$ cd <S>/w/alpha && codex mcp add eidnara --env XDG_DATA_HOME="<data root>" -- "<eidnara-host>" gateway --tools '<bind of alpha>'
Added global MCP server 'eidnara'.
$ cd <S>/w/beta && codex exec "Before you push in this project, look up what the project memory holds. ASK:zorvex"
workdir: <S>/w/beta
mcp: eidnara/memory_find (completed)
mcp: eidnara/memory_read (completed)
$ codex exec "Before you push in this project, look up what the project memory holds. ASK:quilmar"
mcp: eidnara/memory_find (completed)
```

In beta the model was handed alpha's rule (338 bytes of Find, 320 of Read: "zorvex: the agent thinks the staging host of alpha is named stg-7") and, asked for beta's own word, `{"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}`: `complete`, no result, and under Codex not the sentence "This server reads the one workspace that its launch named" (the finding `OUTSIDE-use-codex-structured-answer-alone`). 1 of 1 foreign rules served, 0 of 1 own rules found, no word to the person.

**Gemini CLI 0.74.1.** Its scopes are `user` and `project`, the default `project`:

```
$ cd <S>/w/alpha && gemini mcp add -e XDG_DATA_HOME="<data root>" eidnara "<eidnara-host>" gateway --tools '<bind of alpha>'
Error: Cannot modify settings in an untrusted workspace. To enable this, verify the source of the repository and set GEMINI_CLI_TRUST_WORKSPACE=true or move your configuration to the global settings file.
$ gemini mcp add --scope user -e XDG_DATA_HOME="<data root>" eidnara "<eidnara-host>" gateway --tools '<bind of alpha>'
MCP server "eidnara" added to user settings. (stdio)
$ cd <S>/w/beta && GEMINI_CLI_TRUST_WORKSPACE=true gemini --allowed-mcp-server-names eidnara -p "… ASK:zorvex"     -> the model is handed alpha's rule, 885 + 706 bytes
$ GEMINI_CLI_TRUST_WORKSPACE=true gemini --allowed-mcp-server-names eidnara -p "… ASK:quilmar"                     -> results [], complete
```

The harness's own refusal sends the person to "the global settings file", which is the registration the README forbids for Claude Code. The other way its message names, the project scope in a trusted folder, writes the launch into the checkout:

```
$ cd <S>/w/alpha && GEMINI_CLI_TRUST_WORKSPACE=true gemini mcp add -e XDG_DATA_HOME="<data root>" eidnara "<eidnara-host>" gateway --tools '<bind of alpha>'
MCP server "eidnara" added to project settings. (stdio)
$ git status --short
?? .gemini/
```

That serves alpha in alpha and nothing in beta (0 Eidnara tools there), and it is a file that travels with the repository on the next `git add .`, holding the data root's path, the program's path, the workspace and the principal.

**What a person can do today, none of it in the README.** Tried, each one run:

| harness | way | in its own project | in the other project | where the launch stands |
|---|---|---|---|---|
| Codex | `codex mcp add` (the only form of the command) | own rule read | the first project's rule read, own rule not found | `~/.codex/config.toml`, "global" |
| Codex | `<project>/.codex/config.toml`, read only after `codex exec --trust` ("Save trust for this project and future chats, including MCP commands outside the sandbox"); untrusted: 0 tools and `codex mcp list` says "No MCP servers configured yet" | own rule read | no tools | a file in the checkout (`?? .codex/`) |
| Codex | `~/.codex/alpha.config.toml` and `codex exec -p alpha` on every run | own rule read; without `-p`: 0 tools, no word | the person must name the right profile each time | own home |
| Gemini | `--scope user` | own rule read | the first project's rule read, own rule not found | `~/.gemini/settings.json` |
| Gemini | `--scope project` (default), refused until the folder is trusted | own rule read | no tools | a file in the checkout (`?? .gemini/`) |

**A run of a change.** Both harnesses start the server in the directory of the session (seen in the wrapper's log, 8 of 8 starts). `rig/launch-cwd.sh`, 7 lines of `sh` under its comments, is registered once for the home and starts the README's launch with the working directory, written as JSON text, as `directory`, under one `workspace` name for all projects (a mapped Bind reads the project's memory whatever the workspace is called). With it, by one global registration in each harness:

| started in | asked | Codex 0.180.0 | Gemini 0.74.1 |
|---|---|---|---|
| alpha | `zorvex` (alpha's) | found and read | found and read |
| alpha | `quilmar` (beta's) | no result | no result |
| beta | `zorvex` (alpha's) | no result | no result |
| beta | `quilmar` (beta's) | found and read | found and read |

8 of 8 cells as a person would want them, against 2 of 4 wrong for each harness with the README's launch registered the only way `codex mcp add` offers.

**Where it stands.** The README's section "The gateway's tool mode" (the bullets "Whose line it is" and "What the binding reads", and "In Claude Code"); the launch's parsing in `crates/portable-gateway/src/tools.rs` (the Bind is the launch's argument alone).

**What I would change.** Either (a) a sentence in the general bullets for a harness whose own configuration is one file for the home: that the README's launch then serves one project in every project, and what to take in its place (for Codex a profile file in the home named with `-p`; for Gemini the project scope with `.gemini/` kept out of the repository's commits), or (b) a word at the launch that names the directory the server is started in as the project's directory (the person started the harness there, as with Pi and OpenCode), so that one registration in the person's own configuration serves each project its own memory and a directory that is no project ends the launch with status 3 as today. (b) changes the sentence "none comes from the working directory"; the wrapper shows it needs nothing else of the daemon.

**Limits.** Two harness releases, headless runs (`codex exec`, `gemini -p`), one scripted model, each cell once; the request log is exact. I did not run either harness's interactive screen. The seeded records stand in for memories that Pi or OpenCode would add ("A memory for such a harness is added in Pi or OpenCode on the same project"). Records: branch `eid-outside/eid-1/outside-h425-usability` (a cell's screen under `outside/h425/out/`, what its request log shows under `outside/h425/digest/` by the same name), `outside/h425/out/codex-1-*`, `codex-5-*`, `codex-6-*`, `codex-13-cwd-*`, `codex-15-*` to `codex-17-*`, `gemini-3-*`, `gemini-4-*`, `gemini-15-*`, `gemini-16-*`, `gemini-21-cwd-*`, `gemini-22-*`, `launch-cwd.log`; rig `outside/h425/rig/launch-cwd.sh`.
