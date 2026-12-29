# Outside seat h276 (use, usability): "this must not be kept"

The rig and the records of one walk: a person writes `retention.transient_tools` by the documents alone, in Pi and in
OpenCode, does eight tasks and makes fifteen mistakes, and each time a made-up word that a tool printed is looked for
in every file under the data root. This directory is evidence of an outside seat and lands nowhere.

## What was run

- The product: origin/main `d8ffb485e` (29 December 2026), built and installed as the README's Install block says:
  `rig/build.sh`, then `npm install` of the five tarballs in a directory of its own.
- Host: x86_64 Linux, 96 cores. Pi 1.10.0, OpenCode 1.19.6, Node.js 24.24.0, Bun 1.3.14.
- The model: `rig/peer.ts`, a Bedrock converse-stream peer on this host. A last user message with a line
  `CALL <tool> <json>` is answered with that tool call; the summarizer and the capture get the repository's own scripted
  answers (`packages/e2e-tests/src/bedrock-peer/answers.ts`). No request left the machine.
- The tool server "of somebody else's": `rig/crm-server.mjs` (stdio MCP), tools `customer_lookup` and `issue_token`.
  Each prints the reverse of its argument between fixed words, so the result's text stands nowhere in the call.
- One user a harness: `rig/penv.sh` (Pi) and `rig/oenv.sh` (OpenCode) give each its own home, configuration directory,
  data root and temporary directory under one scratch directory, and nothing of the login's.

## How a row is made

`rig/userfile.sh p|o '<the list as JSON>'` writes the person's own file. `rig/tri.sh p|o NN` starts the harness once
(`rig/pi-drive.ts` drives Pi in RPC mode, `rig/oc-drive.ts` drives `opencode serve`), sends three prompts that have the
customer tool, the token tool and the shell run, asks for `/eidnara-status`, and then counts the files that hold each
tool's word under `$XDG_DATA_HOME/eidnara`, under the temporary and cache directories, and in the harness's own store.
`rig/rows.ts ROOT WORD` reads every column of every SQLite table under a root for a word. `rig/scan.sh` adds the
requests that the scripted model received, by caller.

The scripts hold the scratch directory's path of this run (`/data/tsw/tmp/h276.wfD0Fp`) at their heads; `oc-drive.ts`
stood in `packages/e2e-tests/h276/` of the build tree so that it finds the OpenCode SDK.

## The records

`run/pNN.*` are Pi's, `run/oNN.*` OpenCode's: `.json` the steps, `.out` what the session said, `.tri` the scan.
`run/*.typescript` are the real terminals under a pty. `run/rows.txt` and `run/summarizer-excerpts.txt` hold the rows
and the summarizer's requests that the findings quote. `requests/` holds the findings and the two parts of the table as
they stood at the seat's end.

| Run | What it is |
|---|---|
| 00 | no list: the control, every word is kept |
| 01, 02 | a right name; a right prefix and the shell |
| 04, 05, 21, 22, 27, p30 | names that match nothing |
| 06, 09 | a list that cannot be read |
| 07 | the list in the project's file |
| 08, 10, 25 | a file that does not parse; the dotted key; the key in the singular |
| 11, 12 | two lists that disagree |
| 13, o19 | a session that was open before the list |
| p15, p16, p20 | Pi's `codemode` and a listed server; 16 also has the agent repeat a listed result, across a fold |
| p23 | a line of one's own with `!` in Pi, with `bash` listed, across a fold |
| 17 | what an earlier result leaves, and the whole session deleted |
| 26 | a listed shell whose command fails |
| p32 | a line of one's own with `!!` in Pi, across a fold |
| 42, 46 to 51, 53, 56 | the second runs of 02, 06 to 11, 13 and 16 |
| p18, o18, p24, o24, o28, p29, o29 | the real terminals: start notices, and how a call's name is shown |
| o31, p31 | `opencode run` and `pi -p` over a list that cannot be read |
| p66, p67, p68 | the prototype of the branch's first commit: Pi says once that its list cannot be read |
| p70, p71, o70 | the agent's `eidnara_search` for a kept result: in the session that folded it, and in another |

`pi-says-the-list-cannot-be-read.patch` is that commit's change as a file; `run/pi-plugin-tests.log` is the Pi
plugin's whole test run with it.
