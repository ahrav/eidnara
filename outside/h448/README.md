# Outside seat h448 (use, ergonomics; the source's statement O4.4)

The seat of the engineer who changes the shared acceptance cases: a person who adds one shared case file, with the
README, `docs/portable-contract.md` and the page of `cargo doc -p portable-conformance` in hand. Default branch at
`0c8b9e4804`, host x86_64, 31 December 2026. Nothing here is part of a lane or of a ticket.

- `author/` — `h448-author <dir> <release|memory|both|write> [<report.json>]`: loads a directory of case files as the
  suite does and runs it on the scripted provider. A crate of its own beside the workspace; build it with a target
  directory outside the checkout.
- `cases/first-try/`, `cases/base/` — the new case, `shared-case-2-corrected-twice.json`, as first written and as the
  base of every mistake (the same bytes).
- `mistakes.sh` — part 2: 67 ordinary mistakes of a case's author, one a directory, each with the loader's words.
  `taken.sh` runs those that the loader took on the scripted provider and on a real build. `table.sh` prints the table.
- `arrangements.sh`, `seams.sh` — part 3: one arrangement of the checkout's case directories at a time, and four lanes
  over it.
- `records/mistakes/` — the table (`table.tsv`), the words of each row (`<id>.txt`), the taken rows on both runners.
  `records/mistakes-prototype/` — the same on the prototype; six rows differ (14, 22, 25, 57, 58, 63).
- `records/seams/<row>/` — the logs of the lanes, the failed tests, and for row 1 the pins of each round to green.
- `records/tip/` — the two case directories on a real build of the tip, and the eleven shared-case files by runner.
- `records/passed-with-a-case-not-run/` — runs that pass with a case that no runner ran.
- `records/prototype/` — the trial of a capability rule that three of the crate's own tests speak against (not kept),
  the extended tests on the tip's code (both fail), and the place named in a file of 405 members.
- `requests/` — the requests as filed.

The probe on a real build is one ignored test at the end of `crates/daemon/tests/portable_build.rs`:

```bash
H448_DIR=<a directory of case files> H448_OUT=<a file> \
  cargo test --locked -p daemon --test portable_build -- --ignored --exact h448_a_directory_of_its_author_on_a_real_build
```

The prototype is the change of `crates/portable-conformance/src/case.rs` and of two tests of
`crates/portable-conformance/tests/cases.rs`: a refusal for a call that its binding does not allow names the gateway
with no binding or what the Bind asked, and the refusal of a file in another form names the place of the value.
