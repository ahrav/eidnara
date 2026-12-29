OUTSIDE explore: addendum to the missing search file: the same six cells on the product's own daemon (`eidnara-host start` of the built payload), where my labs had the fixture host

## What I need

Nothing. This is an outside seat's addendum to `OUTSIDE-explore-one-missing-search-file.md`. It lifts the limit "the fixture host, not the product's own daemon" for six of its rows and changes nothing else of it.

## What I have

Seat h268 (explore, system), host x86_64, the default branch's tip `bdfe76a8f`, 29 December 2026, 16:15 to 16:17 UTC. The daemon here is the product's: `packages/host-linux-x64-gnu/payload/bin/eidnara-host start --payload-dir packages/host-linux-x64-gnu --payload-manifest-digest d783e2c977f33c214bbc35d515a85daa61c16bdafa357f6b87bfc443af8d2589` of the payload that `bun run payload:release` built from the tip, on a data root of its own under my scratch directory with a configuration directory and a home of its own (`XDG_DATA_HOME`, `XDG_CONFIG_HOME`, `HOME`, `TMPDIR` set for the process by `env -i`; `lab/run-real.sh`). Each root is an equal copy of the week's stopped state, so the stores and the two admission records are as the fixture host of the same commit left them, and the product's daemon admitted them. No session and no model: the search lifecycle alone. Each root was started (the copy's own rebuild, `cause=Corruption`, 310 to 327 ms), asked, stopped by `eidnara-host stop`, changed where it lay, started again, asked 15 s and 75 s later, given the operator's `eidnara-host search rebuild`, asked 10 s later, and stopped. Every command and its output: `evidence/real-daemon/real-h<name>.txt`.

| root | removed with the daemon stopped | the daemon's line at the second start | 15 s and 75 s later | `search rebuild`, and 10 s later |
|---|---|---|---|---|
| `hctl` | nothing | `rebuild required: CatchUpHoldLost`, completed, `elapsed_ms=321` | admitted, current, checkpoint 461 = tip 461 | `recorded`; current (`rebuild-search-projection-9`) |
| `hs01` | the family's `search.sqlite` | `did not advance: replacement contract mismatch: selected database missing` | refused `no_family`, both times | `recorded`; **current** (`rebuild-search-projection-8`, `cause=OperatorRequest target=460`) |
| `hs11` | `eidnara/lifecycle/search-profile.json` | `did not advance: replacement contract mismatch: completed selection missing` | refused `no_family`, both times | `recorded`; **current** |
| `hs12` | `eidnara/lifecycle/generations/` | `did not advance: native payload invalid: generation directory is missing or insecure` | refused `no_family`, both times | `recorded`; **current** |
| `hs03` | the family's `bootstrap.json` | `did not advance: No such file or directory (os error 2)` | refused `no_family`, both times | `recorded`; still refused: `did not advance: No such file or directory (os error 2); reconcile: No such file or directory (os error 2)` |
| `hs10` | `search-lifecycle/intent.json` made unreadable | `did not advance: malformed record` | refused `recovery_required`, both times | `{"kind":"terminal","terminal":"not_current"}`, exit 1; still refused |
| `hs16` | families, lifecycle record, seed and selection file | `did not advance: source hold names a consumer that is not registered`, and 60 s later `every episode of the allowance is consumed` | refused `no_family`, both times | `not_current`, exit 1; still refused |

Seven of seven read as the fixture host's labs did. On each of the six dead roots `eidnara-host status` answered `"ok":true,"state":"running","reason":"healthy"` at 75 s.

**On `hs16` against seat h232's root `h4`.** Seat h232 reported that a root with all four removed comes back on the product's own daemon ("the Kernel rebuilds all of it in 180 ms"). Mine does not, on either daemon. The roots differ in what stands behind them: mine had been started and stopped once more before the removal, and its week holds six operator rebuilds (the record's consumer was `search-projection-7` when the files went); the new registration's consumer is `search-projection`, and the Kernel still holds the source hold of the old one. I did not run h232's order (the removal on the copy ahead of its first start) on the product's own daemon; on the fixture host that order gave the same dead state (lab `s16`).

**Limits.** One run a root, 75 s watched. No reader's surface was read here (the fixture host's labs did that).
