# Outside seat h288 (use, usability), campaign eid-1: the rig and the records of the walk

This directory stands on the seat's own branch and is no part of any tree that lands. It holds what the seat's requests
(`~/requests/OUTSIDE-use-*.md` on the seat's host, copied under `requests/`) cite.

The bet (the lead's, of 20:06 UTC on 29 December 2026, for the source's statement O5.5): the source's own story told by
one person with the documents alone, four times (Pi first, OpenCode first, each in a checkout and in a folder with no
repository), with each meaning of "a restart", and with a host's task that is killed, starts again and must use the
correction. Walked on the release `eidnara-2026.12.28.4` (a932e6fb7) and on `origin/main` at 64398ec5b, each built and
installed by the README's Install block, with Pi 1.12.0 and OpenCode 1.19.6, on an x86_64 host.

- `rig/host_task.rs`: the host's task, the reference client with a mapped Bind, a state file and a resume. It was built
  as an example beside `crates/portable-conformance/examples/reference_client.rs`.
- `rig/peer.ts`, `rig/eventstream.ts`, `rig/lib.ts`, `rig/tty.ts`: the scripted model and the session tools of seat h225
  (`eid-outside/eid-1/outside-h225-ergonomics`), with this seat's paths; `rig/peer2.ts` adds two typed lines that make
  the agent call the memory tool.
- `rig/cell.ts`, `rig/lane.sh`: one telling from a fresh data root; `rig/patch-*.{sh,ts}` are the seat's changes to it.
- `rig/say.ts`, `rig/pe.sh`, `rig/hostrun.sh`: one session, one command and one run of the host's task by hand.
- `rig/s1only.ts`, `rig/s1lane.sh`, `rig/kfind.sh`: how often the first typed decision is read, and a Find behind a start.
- `rig/sum.sh`: one line a telling. R: the old decision's value stands there. M: the correction's.
- `out/<order>-<place>-<restart>-<build>[-variant].json`: the tellings. PO: Pi then OpenCode; OP: the reverse. H: the
  harness closed and opened; D: `eidnara daemon restart`; K: every process of the person ended; U: the release updated
  to the tip by the README's steps. Variants: `stale` (mark_stale, then the new rule), `dtool` (the decision recorded
  with the memory tool), `late` (the summarizer slow once), `r*`/`s*` (repeats).
- `peer-logs.tar.gz`: every request the scripted model was sent.

No test of the repository, no benchmark and no change to the product. The paths are those of the seat's scratch
directory. The rig starts daemons under data roots of its own and uses no login, no provider and no key.
