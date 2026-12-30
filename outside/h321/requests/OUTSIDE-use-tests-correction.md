OUTSIDE use: two corrections: `NoManifest` is the fixtures' alone (a link at `search-admission` is told as `records_unreadable`), and one exit status

## What I need

Nothing. This is an outside seat's correction for the lead, to a finding that you took at 10:01 UTC as it stood then.

## What I have

Seat h321 (use, ergonomics), 30 December 2026, host x86_64, the default branch's tip `5a867a6f5`.

**What I had written and now take back.** Point 3 of `OUTSIDE-use-tests-under-linked-tmpdir` said that the 90 tests which fail with `Intent(Denied(NoManifest))` show a cause that the product swallows: that an installation whose admission records lie behind a refused link "reads as one that has none". I had not tried it on the product and said so. I have tried it now, and it is not so. The file in `~/requests` carries the corrected point (the four messages that reach a person are A, B, D and G); the table's row C reads "the fixture's".

**The run.** Person `x`, the state behind the scripted day, with an admission made by the repository's own example and installed by the product's command:

```bash
cargo build --locked -p daemon --example search_admission_records --features direct-host-fixture
target/debug/examples/search_admission_records <payload>/model/gte-modernbert-base-f32/manifest.json /data/tsw/tmp/h321.B1pic7/adm
eidnara-host install-search-admission /data/tsw/tmp/h321.B1pic7/adm/runtime-manifest.json /data/tsw/tmp/h321.B1pic7/adm/campaign-evidence.json   # installed
eidnara daemon start; eidnara-host search status
#   {"admission":{"state":"admitted"},"kind":"status","progress":{"blocked":null,"checkpoint":85,"lag_commits":0,...
eidnara daemon stop
mv ~/.local/share/search-admission /data/tsw/tmp/h321.B1pic7/d2/x/search-admission && ln -s /data/tsw/tmp/h321.B1pic7/d2/x/search-admission ~/.local/share/search-admission
eidnara daemon start; eidnara-host search status
#   {"admission":{"reason":"records_unreadable","state":"refused"},"kind":"status","progress":{"blocked":"admission closed: runtime-manifest.json could not be read: managed directory component","checkpoint":null,...
eidnara daemon status | head -n 1
#   Daemon status: running (healthy)
grep -a admission ~/.local/share/.eidnara-coordination/eidnara.log | tail -n 2
#   daemon: search admission record refused: runtime-manifest.json could not be read: managed directory component
#   daemon: search lifecycle admission closed: runtime-manifest.json could not be read: managed directory component
```

The whole output is `out/probe/search-admission-link.txt` on the seat's branch. One run.

**What stands.** `Denial::NoManifest` for every failure of `AdmissionInputs::read` is inside the daemon, for the lifecycle owner's own intents (`crates/daemon/src/search_lifecycle_owner.rs:700`, `:749`, `:795`, `:1062`); the tests print it because they call those intents. The person's surface keeps the cause apart from "nothing installed": `records_unreadable` against `no_manifest` (`crates/daemon/src/projection_admission.rs:58`). So the 90 tests of C point at their fixtures and at nothing in the product.

**What the place adds to the table of places** (a row 22 for `OUTSIDE-use-table-places`): a link at `~/.local/share/search-admission`, by the commands alone: the daemon starts and reads `running (healthy)`; ranked search is off; `search status` names the file and the reason `records_unreadable` with the words "managed directory component", which is the same word for a link as everywhere below the root and again does not say "link"; `eidnara daemon status` has no line of it. In a Pi session (added 10:45 UTC, `rig/adm.sh`, `out/place-p-adm.txt`) the agent's search then answers `Memory: the fused search route is unavailable (records_unreadable); results come from the legacy snapshot scan.` with its 10 results, where with the admission in place it had answered by the fused ranking: the person is told, in the product's own word for the cause.

**Limits.** One run, the tip alone; the admission's records were made by the repository's example for tests, not by a campaign.

**A second, small correction, to `OUTSIDE-use-link-refusal-words`.** Its table said of the link at `eidnara/context` that `Daemon status: running (storage_starting)` comes with exit 0. It comes with exit 1 (`out/probe/below_eidnara_context.txt`: `[exit 1]` behind the second `status`); the 0 I had read was the exit of a pipe's last command. `Daemon start: running (started)` does exit 0 there, as the finding says. The file in `~/requests` is mended.
