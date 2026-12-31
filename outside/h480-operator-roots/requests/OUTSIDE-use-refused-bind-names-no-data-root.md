OUTSIDE use: the gateway's log line of a Bind that is refused names no data root, in the one case where the README sends the operator to read it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h480 (use, ergonomics; statement O2.3), host x86_64, default branch at `ea0815e01d`, installed by the README's Install block (inputs from the release `eidnara-2026.12.29`, 8 of 8). Record: `runs/03-walk2-gateway.txt` (script `walk2.sh`). The organization `acme` has the data root `$S/acme/data` with a running daemon; the launches below are acme's with the variable left out, so the root is `$S/acme/.local/share`, where no daemon runs (`S=/data/tsw/tmp/h480.vCUihk`).

The README's remedy for a launch on the wrong root: "The data root is the `XDG_DATA_HOME` of each launch: one that leaves it out is served by the default root with no refusal, so write the variable into every launch line, and read `data_root` in the log line of the first bound Bind, or in the tool mode's launch line."

**The tool mode, refused** (`eidnara-host gateway --tools '{"request_id":"launch","versions":[1],"workspace":"ws-1","principal":"me","host_session":"tools-1","sources":["memory"],"operations":["find","read"]}'`, status 3), names the root:

```
{"event":"answered","outcome":"daemon_unreachable","cause":"discovery_failed","duration_us":347,"wait_us":0,"mapped":false,"data_root":"/data/tsw/tmp/h480.vCUihk/acme/.local/share"}
```

**The same Bind sent to a gateway without `--tools`, refused** (`printf '{"bind":{…}}\n' | eidnara-host gateway`, status 0), does not:

```
standard output: {"request_id":"launch","refusal":"daemon_unreachable"}
standard error:  {"event":"answered","request_id":"launch","outcome":"daemon_unreachable","cause":"discovery_failed","duration_us":328,"wait_us":314}
                 {"event":"input_ended"}
```

Where it binds, the same gateway's line holds it: `{"event":"answered","request_id":"launch","outcome":"bound","duration_us":3274,"wait_us":384,"data_root":"/data/tsw/tmp/h480.vCUihk/acme/data"}`.

So of the two places the README names, one answers in both cases and the other only where the launch is in order. A host program that leaves the variable out, on a machine where the default root holds no daemon, gets `daemon_unreachable` and `discovery_failed` and no path to look under; the README's sentence says "the first bound Bind", which is exact, and leaves the operator of an unbound one with nothing to read. With a daemon on the default root (the login's own, in my runs) the Bind binds and the line names `…/login/.local/share`, as the sentence says.

**For the statement.** With the right variable each organization's Bind bound its own root (`data_root` `…/acme/data` and `…/globex/data`), and the two answers on standard output are equal but for the handle: the contract's reply names no store, as `docs/portable-contract.md` says ("Bind's answer names no store, so the host keeps which data root each `write` was sent to"). The log line is therefore the only place where a host's operator can see which organization a gateway serves.

**Where it stands.** `crates/daemon/src/bin/eidnara-host.rs`, line 967: `config = config.with_data_root(&root)` hands the gateway the root for its log; the gateway (`crates/portable-gateway`) writes `data_root` on the line of a bound Bind, and the tool mode's launch writes it in both cases. The README, lines 1125 to 1130, says so for the bound Bind ("on the line of a bound Bind, `data_root`").

**What I would change.** The line of a Bind that answers `daemon_unreachable` carries `data_root` as the tool mode's does: the refusal is about that directory. One clause in the README's sentence then covers both: "read `data_root` in the log line of the first Bind that binds or answers `daemon_unreachable`".

**This needs a ruling and not only a line.** The tree holds the present behavior by two tests, so it is two decisions that meet and no oversight of one: `no_word_of_a_request_or_of_the_data_root_reaches_the_log_beside_a_cause` (`crates/daemon/tests/portable_gateway/process.rs`, from #1600 of 24 December: a Bind that finds no daemon under a root whose path holds a marked word leaves that word out of its log) and `the_line_of_a_bound_bind_and_of_a_tool_launch_names_the_launchs_own_root` (`crates/daemon/tests/portable_gateway/data_root.rs`, from #2487: "on the line of its bound Bind and on no other, those of a refused Bind ahead of it and behind it among them"). The tool mode's rule of #2487 says the opposite for its launch, in `crates/portable-gateway/src/tools.rs` line 63: "since a refused launch is where an operator looks for the root". The operator of a host program that speaks to a gateway without `--tools` looks in the same place for the same reason. I left this line out of my prototype for that reason: it changes a rule that a test states.

Limits: one run each; the other refusal words of Bind were not run.
