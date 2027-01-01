OUTSIDE use: a prototype in which the gateway's log names the member of a refer that the store would not keep

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h582 (use, ergonomics; for the source's statement O3.2). This is the prototype behind the second proposal of `OUTSIDE-use-one-word-for-twelve-causes` and of `OUTSIDE-use-labels-the-store-refuses`. It stands on `eid-outside/eid-1/outside-h582-ergonomics`, commit `654d8a9979` (one commit above the seat's first, which is cut from the default branch at `4660e6fa98`); it opens no pull request and is no change of a ticket.

**What it does.** On the gateway's log line of a `refer` of `host_references` that is answered `denied`, a member `unkept` names the member that the store would not keep as it was sent: `key` (the scan reads a secret in the key, or the key holds a mark of the store), `fields` (the scan reads one in a field, or in the fields as the daemon stores them side by side) or `principal` (in the name that Bind gave). It holds no text. The answer on standard output is unchanged, `{"request_id":"…","outcome":"denied"}`. A `denied` line without `unkept` is then of the binding, of the memory switch or of an archive.

```
{"event":"answered","request_id":"a21","outcome":"denied","form":"refer","unkept":"key","duration_us":…,"wait_us":…}
{"event":"answered","request_id":"a22","outcome":"denied","form":"refer","unkept":"fields","duration_us":…,"wait_us":…}
{"event":"answered","request_id":"c10","outcome":"denied","form":"refer","unkept":"principal","duration_us":…,"wait_us":…}
{"event":"answered","request_id":"c04","outcome":"denied","form":"refer","duration_us":…,"wait_us":…}
```

**The change.** 3 files, 107 lines added and 6 removed (`git show --stat 654d8a9979 -- crates README.md`): `crates/portable-gateway/src/write.rs` (a function `unkept` of 15 lines with its comment, over `context_core::redaction::detect_windowed_durable_text`, and one test), `crates/portable-gateway/src/serve.rs` (the member on `Answered` and on `Note`, set in the arm of a `write`), and five lines of the README's paragraph on the log.

**What I ran.**

- `cargo test --locked -p portable-gateway --all-features`: 47, 2 and 1 tests pass, the new one among them. Its expected values are the answers of a real daemon of the default branch to the same hand-ins (`outside/h582/out/run2`), not the function's own output.
- `cargo test --locked -p daemon --test portable_gateway --all-features`: 495 pass, 0 fail (142.8 s).
- `cargo fmt --all -- --check` and `cargo clippy --locked -p portable-gateway --all-targets --all-features`: clean. I did not run the workspace's whole clippy, its doc build or the other crates' tests, since the branch lands nowhere.
- One whole run on a daemon and a gateway of the prototype's commit, `outside/h582/run-all.sh`, records in `outside/h582/out/run4-prototype`: of its 429 table lines, 39 differ from the run without the prototype (`diff out/run2/table.tsv out/run4-prototype/table.tsv`), and each of the 39 is the log line of a `refer` that the daemon refused for its text, now with its member: `key` for 19 (the 17 forms handed in as the key, and a21, a24), `fields` for 18 (the 17 forms handed in as a field, and a22), `principal` for 2 (c10, l07). The 9 `refer` lines that were `denied` for the binding, the memory switch or an archive (a29, a36, c01, c02, c03, c04, c07, c12, l01) name none. So the gateway's copy of the rule agreed with the daemon's verdict on 39 of 39 refused and on every one of the run's hand-ins that were written (no `written` line can carry the member, since it is set on a `denied` alone). The search of the data root and the logs is equal to the run without the prototype (`cmp` of `scan-behind-the-stop.tsv`).
- With it the first `denied` of the record of `bisect.sh` reads `"unkept":"fields"` (`out/run4-prototype/m.gateway.stderr`, three such lines): the engineer knows at the first line that a field is the cause and that no later send helps, so the probe `retire` and the key with no field fall away, 5 further `write` lines in place of 7; which of the sixteen fields it is still takes the halves.

**What it costs (measured, debug build, this host, one run of the prototype against two of the base).** The first refused `refer` of a gateway process took 46.9 ms against 2.7 and 2.8 ms, since the gateway then loads the scanner's rules for the first time; the later refused ones took a median 1.70 ms against 1.53 and 1.52 ms (34 lines each; the two base runs differ by 1 percent); a `refer` that is written took a median 6.26 ms against 6.23 and 6.14 ms (138 lines each). A release build was not measured.

**Its limits, and what a landed change would do otherwise.** The gateway repeats two things that the daemon owns: the scan, and the stored form of the fields (`[revision,[fields]]`, `Refer::rationale` in `crates/daemon/src/kernel_routes/reference.rs`). A change that lands should have the daemon's `invalid_input` name the member, so that one owner keeps the rule and the gateway loads no scanner; that is a word on the wire (`docs/host-wire-protocol.md`, Section 7.22) and the lead's to weigh. The prototype names `fields` and not which field. It does not speak for a `retire` (the daemon scans none) nor for the `denied` of memory off and of an archive, which the contract keeps without a cause on purpose.

**Added at 21:08 UTC: the same on a release build.** The prototype's commit built by the README's Install block (`cargo build --release -p daemon --bin eidnara-host --locked`, `bun run payload:release`, the inputs from the release `eidnara-2026.12.29`, 8 of 8 against the lock), two runs of `run-all.sh` on fresh data roots (`out/run7-prototype-release-1`, `-2`), beside two runs of the default branch's own release build (`out/run5-release`, `out/run6-release`). The tables of the two prototype runs are equal to each other and to the debug prototype's (429 lines, `cmp`). The first refused `refer` of a gateway process took 25.5, 24.3, 27.1 and 25.9 ms (a21 and the first of session `i`, in each run) against 0.77 and 0.89 ms without the prototype; the later refused ones took a median 0.445 and 0.474 ms against 0.401 and 0.440 ms (34 lines a run; the two base runs differ by 10 percent, so this difference is inside the spread); a `refer` that is written took a median 4.30 and 4.34 ms against 4.30 and 4.33 ms (138 lines a run). So the cost is one load of the scanner's rules, about 25 ms, at the first refused `refer` of each gateway process, and it is what a landed change avoids by having the daemon name the member.
