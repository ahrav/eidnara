# h328: a model of what each reader may see, written from the documents alone

Written at 08:53 UTC on 30 December 2026, from `docs/search-projection.md`, `docs/host-wire-protocol.md` (Sections 7.16 and 7.17),
the README's sections on erasing a memory and on deleting a session, and the module text of
`crates/daemon/tests/workspace_lifecycle.rs` and its `evidence.rs` header, at `5a867a6f5`. At this time I have read no line of
`search_lifecycle_owner.rs`, `search_replacement*`, `search_seed.rs`, `projection_lifecycle.rs` or the query route.

## Readers

- K-id: `kernel.read` of the surface `explicit_search`, ungated, by `object_ids`.
- K-words: the same read with `matching` words.
- Q: `retrieval.query` (the ranked search over the selected family), on the owning workspace's route.
- Q2: `retrieval.query` on a second workspace's route.
- E: a read of a stored artifact by its evidence (`read_artifact`).
- C: a new citation of an evidence by a live decision.
- F: the cells of every family and seed database under the data root (no reader of the product; the index itself).
- S: `search.lifecycle.status`.

## Rules

- M1 The Kernel is the authority, the projection a derived family that can be built again from it (search-projection.md, first
  paragraph). So no rebuild adds to or takes from what K-id, K-words, E and C answer: these do not read the projection.
- M2 An erased revision is answered with the marker `[redacted:operator]` at every `as_of`, and the record is retired (7.16).
  K-id: the marker. K-words for its words: no row. Q for its words: no entry that holds them. F: no cell with them once a
  rebuild behind the erase is current (7.16: `pending` with `search_projection` until then).
- M3 A corrected record (supersede) serves its newest revision; the replaced text is no live row. Q for the old words alone:
  no entry with them. A retired record is no live row: K-words no row, Q no entry.
- M4 A deleted session's stored messages go, but for one that a memory cites (README, "Deleting what is stored of one Pi
  session"); with ranked search the file of such a text leaves at the first passes behind the next rebuild. Q: no entry of a
  deleted message; E by its evidence: refused; F: no cell behind a rebuild.
- M5 An expired capture (its retention deadline passed and the sweep ran) is as a deleted one; one that a memory cites stays.
- M6 Equal bytes held by two workspaces: each workspace's evidence stands or ends by itself. When one ends its own, the
  other's E still reads the text, its Q still finds it, and the object file stays while any live evidence names it.
- M7 Another workspace's rows and answers stand byte for byte across any end in the first (LC2). Q2 never holds a word that
  only the first workspace stored, and Q never one that only the second stored.
- M8 Readers revalidate canonical authorization at use (search-projection.md, "Readers and exact-lookup certificates"). So an
  entry of Q names a source that is live and readable at the answer's snapshot, also when the family's cells are older.
- M9 While a build slice runs, a Q waits for its own deadline and answers `deadline`; between slices the family that stood
  before serves again when it is inside the freshness limit, and is refused as stale when past it (search-projection.md,
  "Lifecycle work past the freshness limit", last paragraph). The window is the build's duration. So during a rebuild Q may
  answer: the same entries as before, or `deadline`, or a refusal with a code; never an entry that M2 to M8 forbid.
- M10 A restart of the daemon followed by any commit rebuilds the projection (the source holds belong to one lease).
- M11 Behind a rebuild that reached `current`, Q answers the same set of sources as before it for an unchanged store, and for a
  store changed meanwhile the set that M2 to M8 give at the new tip. Ranks may differ only where the documents give no order.
- M12 A citation (C) of an evidence that is ended is refused; one of a live evidence is taken, whatever the projection's state.
- M13 A removed or damaged family is found at its reopen and replaced by a rebuild (`Corruption`), and until then Q answers a
  refusal and no wrong entry; S names the state.
