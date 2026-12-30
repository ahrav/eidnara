# Seat h360 (use, ergonomics; O3.2): the round trip of a pointer in a host engineer's hands

Research of an outside seat of the campaign eid-1. It stands on the seat's own branch alone and enters no tree that a
ticket lands. Build under test: the default branch at `45d36df0f`, built by the README's install steps on an x86_64 host.

- `bin/env.sh` names the build, the data root and the home that every product process of the seat got; the paths are
  the seat's scratch directory and are written out as they were run.
- `bin/gw.sh` drives one `eidnara-host gateway` with one Bind and one case file; `bin/run-all.sh` runs every group;
  `bin/table.sh` makes `out/table.tsv`; `bin/back.sh` says whether each returned pointer equals one that was sent.
- `bin/make-cases.sh` writes the case files that are too long to keep (`d.txt`, `h.txt`, `m.txt`).
- `cases/identifiers.txt` holds 16 made-up identifiers; `cases/v.txt` sends each as a pointer's key and `cases/u.txt`
  reads each back from a memory that the seeding mode wrote (`out/identifiers.tsv`).
- `out/table-at-release-tag.tsv` is the same table from a debug build of the tag `eidnara-2026.12.29`.
- `bin/bisect.sh` finds the entry of a refused Find by halving; `bin/many.sh N` asks one question of N pointers;
  `bin/daemon-away.sh` stops the seat's own daemon between Finds; `bin/host-loop.sh` is the recheck-and-fetch loop
  over a directory of the seat's own.
- `cases/` holds the request lines as sent, with `@H@` in the handle's place; `out/` the answers and the gateway's logs.
- `crates/portable-conformance/examples/pointer_host.rs` is the reference client with pointers, for one finding.

The findings and the result table stand in the seat's requests to the lead (`OUTSIDE-use-*`).
