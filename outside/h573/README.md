# Outside seat h573 (use, usability), campaign eid-1: "the file I listed"

The rig and the records behind the seat's requests (`requests/`), for the source's statement O3.5 (the local evidence
contract under expiry during citation, deletion followed by a rebuild, and identical bytes held under independent
grants). The target is the one kind of evidence that a person makes without typing anything: the exact copy that Eidnara
keeps of each file of `project_docs.files` (default `ARCHITECTURE.md` and `STRUCTURE.md`) once `source_capture.enabled`
is on, by the README's one paragraph on it (Configuration).

No code of the product is changed here and no test of the repository is added. The one change outside this directory is
the first commit of the branch, which applies `rig/readme-words.ts` to `README.md`: the words that the findings propose,
as a prototype for the lead to take, change or leave. It opens no pull request.

Build: `origin/main` at `e3c773141c3a555ed2e1fc34af4bdb7dab2ce98f`, built and installed by the README's Install block on
x86_64. The payload's eight locked inputs came from the host tarball of the release `eidnara-2026.12.29` on GitHub,
checked by the lock's sums (8 of 8), and not by `bun run inputs:fetch`. Bun 1.3.14, Node.js 24.24.0, Pi 1.10.0,
OpenCode 1.19.6. No real model was asked: `rig/peer.ts` answers as the provider on this machine.

The result tables are `requests/OUTSIDE-use-table-1.md` and `requests/OUTSIDE-use-table-2.md`; the result is
`requests/OUTSIDE-use-result.md`. The paths in the records are those of the seat's scratch
directory, `/data/tsw/tmp/h573.Gg9KuU`.

- `rig/env.sh`, `rig/lib.ts`, `rig/peer.ts`, `rig/peer-start.sh`, `rig/tty.ts`, `rig/pidelete.sh`: one person's shell
  (a `HOME` of its own, the documents' default places), a Pi or OpenCode session over its own interface, the scripted
  model behind a proxy, a pseudo terminal with scripted keys, and a Pi session deleted as the README words it. After
  seat h303's rig (`origin/eid-outside/eid-1/outside-h303-ergonomics`), with this seat's paths and ports.
- `rig/person-setup.sh`, `rig/pi-steps.json`, `rig/oc-steps.json`: the README's steps behind the install for one person.
- `rig/walk.ts` (after seat h457's), `rig/ocwalk.ts`, `rig/long.ts`, `rig/newsess.ts`, `rig/ocnew.ts`: one Pi session, one
  OpenCode session, one Pi session held open across the removal recipe, and the recipe with a new session of the same
  Pi process or of the same OpenCode server in place of a new harness.
- `rig/scan.sh`: `grep -a -o -F` for each needle over every file of a person's data root, harness directories,
  configuration and temporary directory, and over file names.
- `rig/evidence.ts`, `rig/pins.ts`, `rig/ended-at.ts`, `rig/cells.ts`: the Kernel's evidence rows and pins for an
  artifact digest, the commit that ended each row with its time, and the tables of a SQLite file whose cells hold a
  needle, each read on a copy of the file.
- `rig/surfaces.sh`: the product's commands that the README names for looking, each output kept whole.
- `rig/clockshim.c`, `rig/clock.sh`: a clock for one process tree (`LD_PRELOAD`). The tip's launchers start the daemon
  with a cleaned environment (`HOME` and `EIDNARA_CHECKED_GENERATION_START` alone), so a shim set in the person's shell
  or in Pi does not reach the daemon; this one puts its two variables back at each exec. The host's clock is not moved.
- `rig/readme-words.ts`: the three replacements in `README.md`, each of which must match exactly once.
- `out/`: each step's record by person (`p1` three ends and the 13 and 14 days; `p2` two projects and the recipe; `p3`
  ranked search and a deleted checkout; `p4` a listed file and a typed message of the same bytes, 31 days, an erase;
  `p5` the recipe's first step done wrongly, a name in force, an open session, an archived workspace, a timed delete
  of a session and the narrower bracket of the 14 days; `p6` a second run under ranked search with
  `eidnara-host search rebuild`; `p7` the sentences on size; `o1` OpenCode). `out/surfaces/`: the
  commands' whole outputs. `session-records.tar.gz`: what each session answered. `model-records.tar.gz`: every request
  that the scripted model was sent.

Ranked search, for persons `p3` and `p6` alone, was set up with `eidnara-host install-search-admission` and the two records that
`crates/daemon/examples/search_admission_records.rs` writes for the installed payload, as seat h457 did; no release
file holds such records.
