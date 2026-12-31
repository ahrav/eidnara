OUTSIDE use: additions 1, behind the first filing of four requests

## What I need

Nothing. This is an outside seat's addition for the lead. The lead's answers of 06:09 UTC took the requests as they were filed, so what I learned and ran behind that stands here and not in a changed request.

## What I have

Seat h412 (use, ergonomics), statement O5.5, host x86_64. The tip is `3e3647d13c315b07269661fe9cf0387a148b221d`; the prototype is now `b2c90831d4` on `eid-outside/eid-1/outside-h412-ergonomics`. Records: `~/research/outside/h412/out/tip-daemon-by-hand/`, `p4/`, `p5/`.

**1. To `OUTSIDE-use-task-at-the-daemons-start-ends-1.md`: the tip's real daemon.** That request said that the tip's daemon starts only inside the daemon crate's test lane. It starts by hand as that lane starts it: `EIDNARA_HOST_TEST_ALLOW_SELF_EXEC=1 eidnara-host start --payload-dir <a payload of two files>`, with a data root, a home and a configuration directory of its own, one record seeded into a folder with no repository by `gateway --seed`. I stopped it with `host stop`, started it again in the background, and started the tip's own example beside it again and again with nothing between two starts (`at-start.sh`; the tip's example is the file of `3e3647d13c` built under another name).

- The tip's example, three rounds alike (`at-the-start-tip-example.txt`): 6 starts end with 1 behind `"outcome":"daemon_unreachable","cause":"discovery_failed"` and `resumed_task: the Bind was refused; see the gateway's log`; 1 start ends with 1 behind `"outcome":"bound"`, `"outcome":"unavailable"` and `resumed_task: the Read was not served; see the gateway's log`; the 8th, at 204 to 205 ms, prints the record with status 0. So 7 of 8 starts beside the tip's real daemon's start end with 1, and 6 of the 7 at the Bind, which the first form of my prototype did not send again.
- The prototype, with one commit more (`b2c90831d4`: a Bind refused with `daemon_unreachable` or `daemon_busy`, the two refusals that the contract calls retryable, is sent again on the same gateway up to eight times, 250 ms apart, as a Read or a Find that answers `unavailable` already was), three rounds alike (`at-the-start-prototype-example.txt`): the first start prints the record with status 0 at 282 ms, behind one line `resumed_task: the Bind found no daemon ready; sending it again`.
- What it costs: a start that finds no daemon at all now takes 2 s to say so (2,019 ms and 2,021 ms in `c1` and `f1` of `p4`, against 12 ms at the tip) and says the resend's line eight times ahead of `the Bind was refused; see the gateway's log`. A scripted test holds both ends: two such refusals and then a binding, and nine refusals.
- The same daemon, stopped and killed (`no-daemon.txt`): behind `host stop` the second start reads `daemon_unreachable` with `discovery_failed`; behind `kill -KILL` of the daemon's process, which I started and which `host-lifecycle.json` and `ps` both named `eidnara-host serve`, it reads `dial_failed`; `host status` reads `"state":"stopped","reason":"not_running","remediation":"run_daemon_start"` behind both; behind `host start` the task prints its record. These are the words of `f1` and `f2` on the fixture.

**2. To `OUTSIDE-use-lines-that-name-no-cause.md`, point 5: it is h288's finding.** Seat h288 filed the `another_build` line's one cure on 29 December as `OUTSIDE-use-another-build-loop.md`, from one telling by hand in which the advice was followed; I read that request only behind my own filing. I changed the point's first sentence at 06:14 UTC to say so, behind the lead's reading. My request `OUTSIDE-use-older-gateway-told-to-stop-the-newer-daemon.md` is a second run of it at the tip (4 of 4 tellings, the gateway of `eidnara-2026.12.29` against the tip's daemon) with two things that h288's does not hold: the check goes by the digest of `docs/host-wire-protocol.md`, which changed by 792 lines in the two days between that tag and the tip, and no line names a build.

**3. To `OUTSIDE-use-table-1.md`: the prototype's column as it stands at `b2c90831d4`.** Two more runs of the four tellings (`p4`, `p5`), now 34 starts with the row `e4` (the gateway of `eidnara-2026.12.29`): equal in every cell but for the scratch paths of `d2` and `d4`, and equal to the table's prototype column in every row but these:

| Start | Prototype at `b2c90831d4` |
| --- | --- |
| c1, c4, c5, c6, f1, f2 | 1, as in the table, behind eight lines "the Bind found no daemon ready; sending it again"; 2.0 s |
| e4, the gateway of the release before | 1, the same eight lines and "the Bind was refused; see the gateway's log"; log `daemon_unreachable`, `another_build`, the `another_build` line once; 2.1 s |
| f3 | corr., behind "the Read answered `unavailable`; sending it again"; 331 ms |

Of 272 starts (34 by 4 tellings by 2 runs): 116 print the correction, told `changed`; 140 end with 1; 8 with 2; 8 end with 0 half way, saying that they found no state. A run of the four tellings takes 131 s, against 74 s at the tip, since seven rows a telling now wait two seconds. Local checks at `b2c90831d4`: `cargo fmt --check`, the comment-marker script, clippy with `-D warnings` on `portable-conformance` and `daemon` with all targets and features, `portable_build resumed` (5 passed), `portable_gateway` for `resumed` and `data_root` (11 passed): green.

**4. To `OUTSIDE-use-second-start-other-directory-prints-old-decision.md`: who else said the sentence.** Seat h386's `OUTSIDE-use-task-says-record-gone.md` holds the same wrong line for a second start without the person's name, and its second change asks for the sentence for `missing` that mine asks for; its prototype holds the task to the principal, and mine to the directory and the data root's variable, behind a `missing` alone. The two fit one another and neither holds the other's member. The tool mode already hands a model the contract's row whole ("the record is gone, never was that source's, or is hidden from the binding", `crates/portable-gateway/src/tools.rs`, line 501). No open branch of the campaign changes `examples/resumed_task.rs` (read at 06:14 UTC over the 45 branches under `eid/eid-1/` that moved last).

**What this leaves unestablished.** The real daemon's stores hold one record, so the 205 ms say that the window is there and not how long it is on a person's store. The rounds by hand are three each, on one host.
