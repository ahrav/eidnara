# Seat h156 (explore, fields): what one turn costs as a project's memory grows

The measurement of an outside seat of the campaign eid-1, 27 December 2026, on the default branch at
`9bf1e8da9`. Nothing in this directory is for landing: it is the run behind the requests
`OUTSIDE-explore-turn-rereads-all-memory` and `OUTSIDE-explore-outbox-never-pruned`, kept beside the prototype
commit of this branch. No script writes into a store's file; each speaks to a daemon through the plugins' own host
client.

- `install-steps.sh`, `pack-build.sh`, `env.sh`, `envx.sh`, `refuse-proxy.mjs`: the README's install, a second
  install of another build, the environment (a `HOME`, a data root and a configuration of the seat's own) and the
  proxy that refuses every call that would leave the host.
- `lib.ts`: a client of the daemon's Context route on the plugins' host client and kernel client.
- `fill.ts`: fills one project's memory through `memory.capture`, `memory.capture.next` and
  `memory.capture.submit`, 32 typed lines a session, with a scripted extraction answer. `fill.jsonl` is its log.
- `campaign.sh`, `startup.sh`, `first.ts`, `measure.ts`: fill to a size, then the daemon's start to its first
  answer and its first block, the store's bytes, and ten runs of each request of a turn for Pi and for OpenCode.
  `results.jsonl` holds every run; `small.sh` and `small.jsonl` are the first block at 100 and 1,000 on a second
  data root.
- `turns.ts`, `ab.sh`, `ab.jsonl`: ten sessions of ten turns against a copy of the 10,000-memory data root, the
  default branch's tip twice and the prototype twice.
- `instrumentation.patch`, `claim-slice-instrumentation.patch`, `claims.ts`, `claims.sh`, `onenext.ts`,
  `claim-slices-10k.log`, `served-domain-decisions.sql`: the timers that stood in for a profiler on a host without
  one, what they printed, and the kernel's statement for a domain's served rows.
- `cold.ts`, `tipmoves.ts`, `tipwatch.ts`, `timing.ts`, `kstatus.ts`: single probes named in the requests.
- `mutants.sh`: the wrong memos run against the prototype's test.
- `realpi.ts`, `real-pi-first-pass-profile.log`, `pi-plugin-first.log`, `pi-plugin-proto.log`: a real Pi process
  (`pi -p`, one session a run) with the installed plugin against the 10,000-memory copy, the plugin's own log of
  its first passes on the default branch's build and on the prototype's, and what the build with timers printed
  for one such pass. Behind the request `OUTSIDE-explore-real-pi-first-pass`.
