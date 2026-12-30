# Outside seat h303 (use, ergonomics), campaign eid-1: "I deleted it; let me look"

The rig and the records behind the seat's requests (`requests/`). No part of a tree that lands: no code of the product is changed
and no test of the repository is here. Build: `origin/main` at `a611e993f0d347baeceb130422e80298c72ca9e1`, built and installed by the
README's Install block; Pi 1.10.0, OpenCode 1.19.6, Node.js 24.24.0, Bun 1.3.14, x86_64. The result tables are
`requests/OUTSIDE-use-table-1.md` (way by place on disk) and `requests/OUTSIDE-use-table-2.md` (way by what the product shows and sends,
the counts, the three owed sentences, the limits).

Forty sentences (`rig/words.ts`), ten sessions of four: Pi 01..20, OpenCode 21..40. Four pairs of persons, each a HOME of its own:
`p1`/`o1` (a look through the product behind each way), `p2`/`o2` (no look between the ways), `p3`/`o3` (edge probes),
`p4`/`o4` (`source_capture.enabled` on). One run a cell. The paths in the records are those of the seat's scratch directory.

- `rig/peer.ts`, `lib.ts`, `tty.ts`, `env.sh`, `install.sh`, `setup.sh`, `build.sh`: after seat h253's rig, with changes: the scripted
  model (it answers as Amazon Bedrock behind a proxy, with the repository's `bedrock-peer` event stream), the two harness sessions, the
  terminal, one person's shell, the README's install and setup. The AWS keys in the rig are made up and belong to no account.
- `rig/talk.ts`: the ten sessions. `rig/sess.ts`: a session of either harness and the look (a new session's first request, a search a
  sentence, the list, the status). `rig/way.ts <person> <way> [nolook]`: one way of forgetting with a scan before and behind it.
  `rig/pidelete.sh`: a Pi session deleted at the terminal as the README words it, then `/eidnara-forget`.
- `rig/scan.ts`: every file of a person's HOME and TMPDIR, counted for each made-up word, each memory's id and each sentence's SHA-256.
  `rig/tables.ts`: which tables of a store hold a word, on a copy. `rig/cells.ts`, `modelsaw.ts`, `wordgrep.sh`: readers of the records.
- `rig/extra.ts`, `cmd.ts`, `idsearch.ts`, `fold.ts`: the edge probes (a dropped session opened again, `opencode session delete`, a
  delete under a stopped daemon, a named file, a note, a search by id, the summarizer's request behind the marks).
- `rig/clock.ts`, `clockshim.c`, `waitstate.sh`: the README's waits with a clock preloaded into one person's processes. It does not
  reach a daemon started the product's way, which gets an environment of two variables; with `serve` started by hand under the
  preload (the request `OUTSIDE-use-waits-behind-a-moved-clock.md` says how) the seven days of a waiting message were passed.
  `rig/openerase.ts`: a session open across an erase. `rig/docs.ts`, `fifth.sh`, `ocdel.ts`: a document on `project_docs.files`,
  the file taken off the list, and the sessions that were shown it deleted (fresh persons `p1`/`o1`).
- `out/`: the records, one JSON a run (`way-*`, `look-*`, `talk-*`, `extra-*`), the screens of the terminal runs, the run logs.
  `scans.tar.gz`: every scan. `session-records.tar.gz`: what the harnesses answered. `peer-logs.tar.gz`: each request the scripted
  model got, as of 01:36 UTC; `peer-logs-pair4.tar.gz`: those of pair 4 to its end; `peer-logs-documents.tar.gz`: those of the
  document's persons.
