# `shared-epoch-never-authorizes-write`

- **Discovery:** protocol-contract and interface wildcard passes.
- **Primary evidence:** `HeldFileLease::epoch` serves both modes; `FileLeaseStore::acquire` and `FileLeaseStore::acquire_shared` both return that concrete guard, while the shared-method docs restrict its epoch to observation.
- **Existing evidence:** `an_exclusive_holder_blocks_shared_and_shared_holders_never_advance_the_epoch` confirms a shared handle returns the current writer epoch. The one production in-repo caller of `acquire_shared`, `open_sqlite`, drops the guard without reading its epoch.
- **Failure scenario:** consumer loses acquisition-mode provenance and passes shared `epoch()` into a write fence that accepts equal epochs.
- **Timing window:** no fault; misuse at consumer boundary.
- **Instrumentation:** the guard holds its mode in a private field that only `raise_above` reads; missing a public mode accessor and a write-site provenance assertion.
- **Open-question log:** external consumers named in the density doc were not supplied. Whether shared mode is used remains `(needs human input)`.
