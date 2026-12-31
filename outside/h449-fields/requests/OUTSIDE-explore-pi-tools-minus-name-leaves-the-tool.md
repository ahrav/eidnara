OUTSIDE explore: in a new session of Pi 1.10.0 the switch that the plugin's notice names, `--tools -<name>`, leaves the tool in the request; the README's `--exclude-tools` takes it away

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

The finding was met beside the bet: the lattice needed an arm in Pi without `eidnara_search` or `eidnara_memory`. This text replaces the one filed at 15:50 UTC, whose title and whose paragraph on the statement read the notice more widely than my runs bear; the runs and their words are unchanged.

Seat h449 (explore, fields; the source's statement O6.5), host x86_64 (`uname -m`), 15:35 to 15:47 UTC on 31 December. Build: the default branch at `0c8b9e4804` with the outside seat h419's branch merged in (`eid-outside/eid-1/outside-h449-fields`); Pi 1.10.0 (the copy that the tree's harness pins under `~/.cache/eidnara/e2e`), Node 24.24.0; the comparison's arm `eidnara` in Pi (`piArmLaunch`, `packages/e2e-tests/src/ab-eval/arms.ts`), with one hook of mine that adds words to Pi's command line (`H449_PI_ARGS`).

**What the documents say.** The README's matrix says of memory writes in Pi: "it has no key of its own: the harness's own tool switch takes the tool away". The README names Pi's switch once, for another tool (README.md:227): "take `eidnara_reduce` out by Pi's own switch: start it with `--exclude-tools eidnara_reduce`". The plugin names another switch where it turns its tools on again in a session (`packages/pi-plugin/src/index.ts`, the notice of `giveBack`): "Eidnara's tools were off in this session and are on again: ${names}. To keep one off, open the session with `--tools -<name>` each time."

**What I did and saw, word for word.** I opened the arm's Pi with the notice's switch. The process's own command line, read from `/proc/<pid>/cmdline` while it ran:

```
/opt/node/node-v24.24.0-linux-x64/bin/node /home/tsw/.cache/eidnara/e2e/pi-285c8a7ba623724392db6d3a2582e0f2f3082495f5dfc8d45d18cbb549314f72/lib/node_modules/@earendil-works/pi-coding-agent/dist/bundle/cli.js --mode rpc --no-extensions --no-skills --no-prompt-templates --no-themes --extension /data/tsw/checkout/packages/pi-plugin --tools -eidnara_memory --model amazon-bedrock/invented.scripted-model-v1
```

The comparison's driver holds the tools of a task's request against the run's stated inputs and ended the arm at the first task, in the arm's second session (the arm starts a Pi process of its own for each session, each a new session with the switch on its command line):

```
Error: the arm pi-fresh-eidnara: Error: turn 1:2 offered bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,read,todowrite,write and the inputs state bash,edit,eidnara_note,eidnara_reduce,eidnara_search,read,todowrite,write
```

The same with `--tools -eidnara_search` ("turn 1:2 offered bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,eidnara_search,read,todowrite,write and the inputs state bash,edit,eidnara_memory,eidnara_note,eidnara_reduce,read,todowrite,write"), and in each of the 48 arms of the lattice that have tool access, memory writes or both off (16 with `-eidnara_search`, 16 with `-eidnara_memory`, 16 with both names in one value): 48 of 48 ended at turn 1:2 with the tool or tools offered. With the README's switch in its place, `--exclude-tools eidnara_search,eidnara_memory` (and each name alone), the same 48 arms left their records, 48 of 48, and their requests offered what the inputs state.

```
H449_PI_SWITCH=tools outside/h449-fields/arm.sh "$S" ptm 101111 --harness pi    # --tools -eidnara_memory: ends at turn 1:2
outside/h449-fields/arm.sh "$S" pe3 101111 --harness pi                          # --exclude-tools eidnara_memory: a record
```

**Where it stands in the code, by my reading of the installed files.** Pi 1.10.0 applies a `-name` of `--tools` in two places. For a new session it applies it to the list of its default tools (`dist/core/sdk.js`: `applyToolModifiers(defaultToolNames, toolModifiers)`), in which an extension's tool does not stand, and an extension's tool is activated when it registers. For a session that is opened again with a recorded set of tools it applies it to that set and to the tools registered since (`dist/core/agent-session.js`: "The recorded loadout plus the new tools, with `--tools +name`/`-name` applied"). The plugin reads the same word of the command line only to decide what it gives back (`giveBackTools`, `packages/pi-plugin/src/tools/index.ts`) and takes no tool away for it. So the notice's switch can hold for the session in which the notice appears, once that session is opened again, which my runs did not try; it does not hold for the next new session.

**What it says for the statement O6.5.** The cell's sentence holds in Pi for the switch that the README names (`--exclude-tools`). The product names two switches in two places, and the one in the notice does nothing for a new session: a person who reads "open the session with `--tools -<name>` each time" and starts the next session with it is still offered `eidnara_memory` there, and the agent can still write a memory. What my runs contradict is that sentence read as a rule for any session; for the session that is opened again they establish nothing.

**What I would change.** The notice names the switch that the README names, `--exclude-tools <name>`, which holds for a new session and for one opened again alike; or it says that its switch is for opening this session again. A test that rejects the present state: the plugin's e2e for Pi opens a new session with the notice's switch and holds the first request's tools against the list without the tool.

**What a pass here leaves unestablished.** I saw the tools of a task's request, which is the third turn of the arm's second session, in RPC mode; the driver does not check the turns before it, so I did not see whether the first session's requests offered the tool. A session opened again with the switch, Pi 1.11.0 and 1.12.0, a session opened by `pi` at a terminal, and a plugin installed as a Pi package and not by `--extension` were not tried. The lines of Pi's code are my reading of the installed files, not a run.
