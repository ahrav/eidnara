# Outside seat h475 (explore, fields), for the source's statement O4.1

This directory stands on the seat's own branch, `eid-outside/eid-1/outside-h475-fields`, cut from the default branch at
`ea0815e01d`. No pull request opens from it and nothing here lands with a ticket.

The target: a permitted set of a host's own records that is larger than one Find carries (1,024 candidates of 4,096
bytes of fields) or answers (32 results). The idea is a database's: a top-k under an order that reads each record
alone passes through a union, so a host ranks its set in batches of one request each and sends the batches' results
as the next round's candidates.

## What stands where

- `crates/daemon/tests/portable_build/union_law.rs`: the prototype and its measurement on real processes (the daemon
  crate's own `eidnara-host` as daemon and as gateway). `Host::ranked` is the tournament, `Host::listed` the listing
  past the limit, `ranked_by` the tournament over eight gateways at once. The oracle is the file's own ranking, written
  from the contract document's sentence on the default branch's build.
- `crates/portable-conformance/tests/union_law.rs`: the same law with no oracle and no fixed order, through the
  conformance crate's `Provider` interface. The scripted provider runs it there, and `portable_build` runs it on a real
  build.
- `planted-set-dependent-order.patch`: one change to `candidates` in `crates/portable-gateway/src/find.rs`, in no build.
  Of two candidates that hold equally many terms, the one whose terms fewer candidates of the request hold stands
  first. It keeps the contract's two ranking guarantees and passes every case file; the lanes above fail on it.
- `table-*.md`: what the tests printed. `run-planted-suites.log`: the daemon crate's `portable_gateway` and
  `portable_build` tests on the planted build.

## The runs

The tests' fixture starts the binary with a development payload, which is compiled only with debug assertions, so the
build is of the release profile with them on. It is not the shipped binary; the section on the shipped binary below
runs that one.

```
cargo build --release --config 'profile.release.debug-assertions=true' -p daemon --all-features --locked \
  --test portable_build --example test_seeder

EIDNARA_TEST_SEEDER_BIN=target/release/examples/test_seeder \
OUTSIDE_H475_SIZES=1024,2000,10000,50000,250000,1000000,h1024,h20000,h100000 OUTSIDE_H475_CASES=12 \
OUTSIDE_H475_TABLE=table.md \
cargo test --release --config 'profile.release.debug-assertions=true' -p daemon --all-features --locked \
  --test portable_build -- union_law parts_law --nocapture --test-threads=1

cargo test -p portable-conformance --all-features --locked --test union_law
```

`OUTSIDE_H475_SIZES` names the sizes of the sets, a set of records of 4,084 bytes of fields behind an `h`. Without it
the sizes are 600, 3,000 and 1,500 of 4,084 bytes, and the tests of both files take about 47 s.

The planted build: `git apply outside-h475/planted-set-dependent-order.patch`, the same build and the same tests, then
`git checkout -- crates/portable-gateway/src/find.rs`.

## The case file

`cases/host-records-beside-another-principals-own.json` is the release's `host-records-beside-hidden.json` with the
hidden record made another principal's own under version 2. The release's file needs the cautioned source, which the
scripted provider alone serves, so no case file holds a hidden record beside a host's records on a real build. This one
passes on the scripted provider (`ScriptedProvider::both_versions()`) and on a real build
(`another_principals_own_record_takes_no_place_among_the_hosts_records_on_a_real_build`). Its last step is the control:
the record's author is answered it first. A provider that ranked the record and took it out behind the cut would answer
one result at limit 2 and none at limit 1; no such provider was built here.

## The shipped binary of a release

`the_shipped_binary_of_a_release_keeps_the_law` runs the lanes on a release's own binary, where `OUTSIDE_H475_SHIPPED`
names the unpacked package. The run of `table-shipped-release.md` took the newest release's package from GitHub and
built no payload:

```
gh release download eidnara-2026.12.29 --repo ahrav/eidnara \
  --pattern eidnara-host-linux-x64-gnu-0.1.0.tgz --pattern SHA256SUMS
sha256sum -c --ignore-missing SHA256SUMS
tar -xzf eidnara-host-linux-x64-gnu-0.1.0.tgz

OUTSIDE_H475_SHIPPED=$PWD/package OUTSIDE_H475_TABLE=table.md \
OUTSIDE_H475_SIZES=1024,2000,10000,50000,250000,1000000,h1024,h20000,h100000 OUTSIDE_H475_CASES=12 \
cargo test --release --config 'profile.release.debug-assertions=true' -p daemon --all-features --locked \
  --test portable_build -- the_shipped_binary --nocapture --test-threads=1
```

The daemon and the gateways are then the package's `payload/bin/eidnara-host`, started as the README's block for a
build starts one, under a data root of the test's own and in an environment that holds nothing else. The test binary
alone is of this checkout.

## A corrected record keeps its place: a prototype, as a patch

`a_memory_corrected_under_a_find_leaves_its_place_empty_and_no_candidate_takes_it` counts the Finds of both sources
that lose a place while a second gateway corrects the memories of the list (`table-corrected-under-a-find.md`: 536,
528 and 574 of 3,000 on the tip).

`prototype-corrected-record-keeps-its-place.patch` changes `keys` and `served` in
`crates/portable-gateway/src/find.rs`, in no build: where the chain's head is another live object than the row the
scan ranked, the gateway reads that head by id on the scan's surface, and where the daemon serves it to the binding
the record keeps its place at the revision ranked; a row that the read by id no longer serves gets one more lookup
and one more read. On the patched build the same test answers the one list in 3,000 of 3,000 Finds in each of three
runs (`table-corrected-under-a-find-prototype.md`); a first version without the second lookup left 123, 175 and 138
places empty. Seven of the 494 tests of `portable_gateway` and `portable_build` fail on the patched build
(`run-prototype-suites-summary.txt`): they pin the tip's choice to leave every corrected record out.

`git apply outside-h475/prototype-corrected-record-keeps-its-place.patch`, the same build and tests, then
`git checkout -- crates/portable-gateway/src/find.rs`.
