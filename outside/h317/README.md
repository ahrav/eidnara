# Outside seat h317 (use, usability), campaign eid-1: "the afternoon the team changed"

This directory stands on the seat's own branch and is no part of any tree that lands. It holds the rig and the records
behind the seat's requests (`~/requests/OUTSIDE-use-*.md` on the seat's host, copied under `requests/`). It is no test
of the repository and no benchmark. The branch's second commit is a proposal for two paragraphs of `README.md`.

The bet (the lead's, of 04:30 UTC on 30 December 2026, for the source's statement O2.4): a team shares what it knows
across two workspaces by a grant; one member leaves and one grant is taken back while four sessions are open; sit in
the three chairs (the one who takes back, the one who lost access, the one who stays) by the published documents alone,
on the newest release, in both harnesses, at three moments (a session idle, a turn in flight, a fold at work), for a
membership as for a grant.

## What was run

- The product: the release `eidnara-2026.12.29` (`64398ec5b`), built and packed by the README's Install block on this
  host (x86_64; `rig/build.sh`, `logs/build.log`), installed from the five tarballs, with `pi install`,
  `eidnara doctor --harness pi --force`, `eidnara setup --harness pi` and `eidnara setup --harness opencode` typed at a
  pseudo terminal (`out/02` to `out/04`). Pi 1.10.0 from npm, OpenCode 1.19.6, Node.js 24.24.0, Bun 1.3.14.
- A third walk ran on a build of `origin/main` `3a878c455`, built by the same block and installed over the release
  by the README's update steps (`logs/build-tip.log`, `out/30`, `out/31`), on a new data root for the team.
- Further runs on that build, with ivy: her tool-mode registration removed by mistake and put back, and the tool
  mode's membership taken at a fold at work in each harness (`out/33-tool-mode-fold-at-work.txt`, and
  `out/console.log` from the lines `--- the wrong one, by the tool mode` and `--- the membership by the tool mode, a
  fold at work`).
- The model: a script (`rig/peer.ts`, after the peers of seats h229, h252 and h300). It answers Amazon Bedrock's
  `converse-stream` under Bedrock's host name behind a CONNECT proxy, for the harnesses and for the daemon's own
  calls; no request left the machine but npm's and the model lists'. A typed line `CALL <tool> <json>` makes the
  scripted agent call that tool; `FILL <n> <word>` makes it answer n KB of prose, which brings a fold; a tool's result
  is answered `TOOL SAID: …` (the agent repeats it) or `Done.` where the file `quietresults` stands; the extractor
  keeps each typed sentence that holds "always" or "never"; the summarizer keeps the head of each message and each
  sentence it is shown that holds "pilot ledger". Every request is logged with the count of the three made-up words
  of the granted records and the place of each (`marks`).
- The people: ada takes back; ben (first walk), fay (second walk) and hal (third walk) lose; cyd, gus and ivy stay; dan and eve are the
  pair of the `retention.transient_tools` run. Each but ada has a home, a data root and a checkout for each harness
  (`rig/mkperson.sh`, `rig/pe.sh`). The team's memory stands under a third data root with a daemon of its own, in the
  workspaces `tide` (three records) and `quay` (one), written by the seeding mode (`out/01-ada-seed.txt`).
- The grant: a host of the seat's own, `rig/teamhost.mjs`, written from `docs/portable-contract.md`: a server of the
  Model Context Protocol beside the plugin that starts `eidnara-host gateway`, sends Bind of version 2 and `reach`,
  forwards a Find and a Read, and follows a roster file: a grant that leaves the roster gets `end` with its `source`,
  a member that leaves it `end` of the binding, a grant given again a new gateway.
- The membership by the product's own host: the tool mode, `eidnara-host gateway --tools '<bind>'`, registered in Pi's
  `mcp.json` and OpenCode's `opencode.jsonc`.

## What stands where

- `rig/console.ts` holds the sessions open (Pi in RPC mode, OpenCode through its server; `rig/lib.ts`) and types what
  `rig/c.sh`'s `c` appends: `open`, `say`, `saybg` (a turn in flight), `cmd`, `sh`, `resume`, `close`. `rig/walk.sh`
  is the afternoon as one script (the second and the third walk); the first walk was typed step by step. `rig/gw.ts` writes a few
  lines to one gateway as a host does. `rig/patch*.ts`, `rig/fix-*.ts` are the one-time edits, in order.
- `out/console.log`: every typed line, answer and notice of the two walks and the further runs, with UTC times; the
  lines `---` name the moments. `out/00` to `out/08`: the daemon's start, the seeding, the install and setup, what
  commands there are, who is bound, the gateway's lines, the tool mode with an alias. `out/20-second-walk-counts.txt`
  and `out/32-tip-walk-counts.txt`: the counts of the second and the third walk.
- `host/`: the log of each session's host, every line to and from its gateway with its time (handles cut to eight
  digits). `peer-digests.tar.xz`: every request that the scripted model was sent, by session, with its size, its
  count of the words and the script's answer (cut). `session-records.tar.xz`: every event of each Pi and OpenCode
  session, one file a session. `shots/`: what Pi's and OpenCode's terminals showed in the two
  terminal checks, and `typed.log`.
- `proposed/readme-taking-a-person-out.patch`: the two paragraphs as a patch to the release's `README.md`; with it
  applied, `cargo nextest run --profile ci -p daemon --all-features --locked --test portable_gateway` passed (344
  tests), `bun test scripts/readme-search-claim.test.ts` passed and `bun scripts/check-doc-anchors.ts
  eidnara-2026.12.29` reported no citation that fails.
- `requests/`: the seat's requests as filed: the bet, five findings, the table in three parts, the sentences held
  against the runs, and the result.

## Limits

Three walks on one host, the second and the third a script of the first, the third on a build of the default
branch's tip; the further runs once each. The model, the extractor and the
summarizer are a script: the records show what reached a request, what the stores served and what each surface said,
not what an agent does with it. All people are one operating-system user, as a gateway's deployment requires. The
grant's host is the seat's own. Claude Code, the one harness for which the README registers the tool mode, was not
run. The paths in these files are the seat's scratch paths.
