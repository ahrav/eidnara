# Outside seat h417 (use, usability), campaign eid-1: the README's remedy for two organizations, walked by hand

This directory stands on the seat's own branch (`eid-outside/eid-1/outside-h417-usability`) and is no part of any tree
that lands. It holds the rig and the records that the seat's requests cite (`requests/`, copies of
`~/requests/OUTSIDE-use-*.md` on the seat's host). No gate runs anything here.

The bet (the seat's own, for the source's statement O2.7): at `0674f79024` the isolation set's registry holds 0 rows and
15 probes are `same` by a sentence of the contract; those sentences, and the README's four paragraphs behind the
isolation target, tell an operator of two organizations what to do (a data root each, a daemon's user each, the
variable `XDG_DATA_HOME` on every launch line, names that differ on one root). The seat did that with the published
documents alone, on a build of the default branch's tip installed by the README's Install block on an x86_64 host, one
login, with Pi 1.12.0 and OpenCode 1.19.6 behind a scripted model.

## What stands here

- `requests/`: the bet, seven findings, the result table in three parts and the result note, as filed.
- `host.ts`, `host-burst.ts`, `env.sh`, `launches/`: the operator's smallest host (one `eidnara-host gateway`, one
  Bind, Finds and Reads, the gateway's log and exit status), the three ways of ending a binding (probe 5.2), the
  operator's shell with nothing but the variables on the line, and each launch as a file.
- `rig/`: the people of the harness walks, after the rig of seat h339 (`eid-outside/eid-1/outside-h339-fields`,
  `outside/h339/rig`: `lib.ts`, `people.ts`, `peer.ts`, `eventstream.ts`, `tty.ts`, `gw.ts`, `ctx.ts` and its setup
  scripts, with this seat's paths). This seat's own: `pi-walk.ts` (w1), `pi-walk2.ts` (w2, and w3 with
  `PI_CODING_AGENT_DIR` as the control), `pi-walk4.ts` (w4, `host.connection_file`), `pi-walk5.ts` (w5, the variable
  written empty and relative), `pi-walk6.ts` (behind w2: acme's delete), `pi-walk8.ts` (w8, the variable left out),
  `pi-walk9.ts` (w9: acme's session made 72 hours old; w10: `pi --fork`),
  `oc-walk.ts` (w7, OpenCode), `setup-oc.sh`.
- `runs/`: every output that a request quotes. `target-fixture.log` and `target-build.log` are the isolation target's
  own runs on this host; `f1*.txt` the daemon's commands; `gw-*.txt`, `ruled-*.txt`, `p52.txt`, `p62-p63-p56.txt`,
  `seed-b.txt`, `shared-project.txt`, `spellings.txt` the gateway's rows; `pi-w*.log`, `oc-w7.log` the harness walks
  with the blocks and status texts beside them; `empty-value.txt`, `aws-profile.txt`, `exports.txt`;
  `e2e-two-roots.log` and `e2e-control.log` the failing test and its sibling; `plugin-log-pi.txt` the Pi plugin's log
  of the walks. In a `pi-w*.log` the word `undefined` behind `XDG_DATA_HOME=` says that the variable was not in the
  environment.
- `exports/`: the two files of `workspace export` that one finding compares.

## The failing test

`packages/e2e-tests/tests/two-roots-one-login-pi.test.ts` (commit `6f543b9e73` of this branch, with its entry in
`mode-manifest.json`): one home, two fixture daemons for two data roots, a Pi process each, the second on the first's
session file. It expects the second daemon's capture queue to hold nothing that was typed under the first and fails on
the default branch at `0674f79024`:

```bash
cd packages/e2e-tests && EIDNARA_E2E_MODE=rust EIDNARA_E2E_REQUIRE_PI=1 bun test tests/two-roots-one-login-pi.test.ts
```

## To walk it again

```bash
export PATH=/opt/node/line-24/bin:$PATH
# The scratch directory is written into the files (S in env.sh, host.ts, rig/lib.ts and the setup scripts).
# The README's Install block, its package.json and `npm install` in $S/install; then
npm install -g --prefix $S/g @earendil-works/pi-coding-agent@1.12.0 opencode-ai@1.19.6
bun rig/peer.ts $S/peer-0 18417 &          # the scripted model
env -i bash rig/setup-home.sh $S/hb        # pi install, eidnara doctor --force, eidnara setup --harness pi
env -i bash rig/setup-oc.sh                # eidnara setup --harness opencode
bun rig/pi-walk2.ts w2                      # the crossing; `bun rig/pi-walk2.ts w3 agentdir` is the control
bun rig/pi-walk4.ts w4; bun rig/pi-walk5.ts w5; bun rig/pi-walk6.ts w2; bun rig/oc-walk.ts w7
bun rig/pi-walk9.ts w9 old; bun rig/pi-walk9.ts w10 fork
. ./env.sh; op XDG_DATA_HOME=$A eidnara daemon start     # and the rows of runs/f1.txt, runs/ruled-1.txt by hand
```

The rig starts daemons under data roots of its own (at most 84 bytes in their paths) with a home of its own, uses no
login of the host and no provider, and names made-up credentials that only the scripted model sees. Each daemon was
stopped with `eidnara daemon stop` at the seat's end and each root removed.
