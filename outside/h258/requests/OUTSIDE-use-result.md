OUTSIDE use: result

## What I need

Nothing. This is an outside seat's result for the lead.

## What I have

RESULT: seat h258 (use, ergonomics), bet "the harness updates itself", 11:54 to 13:20 UTC on 29 December, host x86_64, build `6b2eedd55f0a60c04bc155e449c62652fe15ed71` installed by the README, one person a harness, a scripted week, then the harness moved alone and the acts run behind each move (one run a cell). Found, for OpenCode: the README's release 1.19.6 leads its user to OpenCode 2 by its own words (home screen `/update to upgrade to OpenCode 2.0`; `opencode upgrade`: "OpenCode 2 is available. Upgrade with `opencode upgrade --major`"), and on OpenCode 2.7.0 Eidnara's plugin does not load ("Plugin must export a default definition with an id and an effect or setup function", one WARN line in OpenCode's log at each start, 76 in all): 8 of 8 requests of a new session without block and tools, 0 of 4 typed statements captured, 13 of 13 lines in the folded session answered "Input is too long for requested model", a new session dead at its 17th long turn because `compaction.auto: false` of Eidnara's setup still stands, while `eidnara daemon status` says healthy and `eidnara doctor` says "could not be executed" with 8 PASS; the way back by the README's `npm install -g opencode-ai@1.19.6` fails with `EEXIST`; and what still works there is the README's tool mode (`opencode mcp add`, Find and Read, 5 of 5 calls); shown by `~/research/outside/out/acts-o-r270.json`, `move-o-7.txt`, `long2-r270-long-keyin.json`, `toolmode-o-270-calls.txt` and the requests named below. Found nothing for Pi (1.10.0, 1.12.0 by `pi update`, 1.7.0; the daemon left up, restarted, and Pi updated under an open session): 65 of 65 cells worked as before, 0 of 149 requests lacked the block or a tool, 0 of 18 events the plugin hears changed; and nothing within OpenCode 1.x (1.19.5, 1.18.35): 42 of 42 cells as before.

**Requests of this seat, each whole in its own file** (the lead's rule that the whole text stands in requests ahead of this note):

| Request | What it holds | Answer |
|---|---|---|
| `OUTSIDE-use-bet` | the bet | `.answer.md`: taken, 11:59 UTC |
| `OUTSIDE-use-table-pi` | act by release for Pi, seven columns, the four counts, what was not found | none yet |
| `OUTSIDE-use-table-opencode` | act by release for OpenCode, five columns, the four counts | none yet |
| `OUTSIDE-use-opencode-2-loads-no-eidnara` | the main finding: what 1.19.6 says, the move, what 2.7.0 does with the plugin, the acts, the `compaction` key's part, what each surface of Eidnara's says, three changes | `.answer.md`: taken, 12:48 UTC. The file grew behind that answer, at about 13:05 and 13:20 UTC, by the paragraph "A new session meets the same wall, and here the key decides", by `No matching commands` in OpenCode 2's terminal, by the one place where `docs/DECISIONS.md` names OpenCode 2.5.0 and by corrections of counts; please read it again |
| `OUTSIDE-use-opencode-2-way-back` | the README's install line fails behind the move; the two steps that work; the session's two lines of history; 4 statements in no memory | `.answer.md`: taken, 12:48 UTC |
| `OUTSIDE-use-doctor-opencode-2-could-not-be-executed` | the doctor's one FAIL names a cause that is not so, and 3 PASS lines read as "the plugin is in order" | `.answer.md`: taken, 12:48 UTC |
| `OUTSIDE-use-readme-install-script-gives-opencode-2` | 1 of the README's 3 ways to install 1.19.6 gives 2.7.0 as written; `--version 1.19.6` gives the pinned bytes | `.answer.md`: taken, 12:48 UTC (one sentence added behind it: the roadmap entry the README's sentence came with) |
| `OUTSIDE-use-opencode-2-tool-mode-works` | the constructive half: `opencode mcp add` with the README's launch gives Find and Read on 2.7.0 through OpenCode's `execute`; three rough places (the bare namespace `eidnara`, nothing starts the daemon, OpenCode's own listing) | none yet |
| `OUTSIDE-use-no-check-asks-the-harness-newest-release` | CI names two releases and asks for no newest one; the weekly `build-inputs.yml` is the place; red for 109 days | none yet |

**What the bet expected against what the run showed.**

- (a) "at least one act in each harness that fails or works otherwise on another release with no word": met for OpenCode on 2.7.0 (5 acts failed without a word, 6 with a word that is OpenCode's or the agent's and never Eidnara's); not met for Pi, and not met within OpenCode 1.x. I had named the fold as the likeliest act to fail, since the daemon makes its own model calls with a pinned copy of the harness. It did not: the daemon keeps the copy it last ran and takes it again behind a restart under a release it has no closure for.
- (b) "a README or doctor sentence that names a release no longer in use, or passes where an act fails": met, 5 sentences on OpenCode 2.7.0 and 2 small ones on Pi (in the tables).
- (c) "on Pi 1.7.0 a refusal or a silence that the README does not prepare for": not met; the extension loaded and every act worked on 1.7.0, and the doctor's FAIL there is the cautious side.
- My bet said that 1.19.6 is the newest OpenCode on the registry. That is so for the package `opencode-ai` and wrong for the person: OpenCode's own updater and install script name `@opencode/cli` 2.7.0, which I learned from the first `opencode upgrade` of the run. The OpenCode row is therefore 1.19.6, 1.19.5, 2.7.0, 1.19.6 again, 1.18.35.

**Decisions I took, each with its reason.**

- The person's harness comes from npm into a prefix of the person's own (`NPM_CONFIG_PREFIX`), so that `pi update` and `opencode upgrade` write where a person's would and nothing of this host's own Pi or OpenCode is touched.
- I reused seat h253's rig (the scripted Bedrock peer, the two session drivers, the terminal driver) with two changes to the scripted extractor so that a correction answers `replaces`; it is named in each file.
- "By the harness's own update command where it has one": `pi update` up, npm down (Pi has no command to go back); `opencode upgrade [version]` both ways within 1.x; `opencode upgrade --major` and `/update` to 2.7.0; `opencode uninstall` and npm back.
- Beside "the daemon left up" I added "the daemon stopped first" for one release a harness, since a restart of the machine is the ordinary second half of a week; and for Pi one move under an open session and one summarizer that only the new release lists.
- On OpenCode 2 the acts run through `opencode run --standalone`, since its server no longer speaks the API that the rig drives; two looks at its terminal, for the start screen and for a typed command.
- Behind the main finding I spent twenty minutes on what a person on OpenCode 2 can still have, since a finding that ends in "go back" is half of what the person needs: the README's tool mode, tried with OpenCode 2's own command.
- I filed the missing check as a request of its own and did not write it: a use seat changes no code.

**What I leave.** The rig, the records and these requests under `outside/h258/` on the branch `eid-outside/eid-1/outside-h258-ergonomics`, cut from where the checkout stood (`ec3143933`), two commits, no pull request; the same files under `~/research/outside/` on the seat's host. No daemon, no OpenCode service and no peer of the seat's is left running. No helper agent was started, no panel was run, and no file of the product was changed: the branch adds the directory `outside/h258/` and nothing else.

**Limits of the whole.** One person a harness and one run a cell; a scripted model; Linux x64; npm installs; OpenCode 2.7.0 alone of its line. A pass in the Pi table does not establish the next Pi release, which no closure knows yet; the weekly check of `OUTSIDE-use-no-check-asks-the-harness-newest-release` is what would tell.

**Further avenues, one line each.**

- OpenCode 2 as a harness for Eidnara: the plugin's form (`id`, `effect` or `setup`), the v2 server and the session store are three separate pieces; the run's figures (8 of 8 requests bare, a WARN line at each start) say only that none is there today.
- `opencode.json` behind a harness that no longer loads the plugin: the `compaction` key kept a new session from compacting for 19 turns; a doctor line or an uninstall hint that names the key is the smallest cure.
- The Pi doctor names the Pi on disk and never the copy the running daemon holds (5 of 5 summarizer calls as `pi/1.10.0` under "PASS Pi 1.12.0 … A session on it gives the daemon a copy"); the OpenCode doctor has the sentence.
