# `returned-epoch-is-crash-durable`

- **Discovery:** state/persistence and crash-recovery passes.
- **Primary evidence:** persisted epochs are part of the process-level fencing design; `persist_epoch` calls `Write::flush` but no data sync. No documentation promises power-loss atomicity.
- **Contradictory code evidence:** no sync follows an acquisition's epoch write; `flush` at `crates/lease/src/lib.rs:1004` is not a stable-storage barrier for `File`. The file's creation alone is synced: `open_lease_file` syncs epoch zero under the temporary name before the rename and, on Unix, the directory after it; a directory whose open is denied for permission stays unsynced, and any other failed open fails the acquisition (`crates/lease/src/lib.rs:547-613`).
- **Existing evidence:** `epoch_persists_across_store_instances` recreates `FileLeaseStore` in a live process, which preserves page cache and directory state. `a_fresh_lease_file_is_synced_before_its_rename_and_its_directory_after_it` (`crates/lease/tests/lease_file_creation.rs:152-197`) records the creation's calls and requires that order; it covers no later epoch write.
- **Failure scenario:** an acknowledged epoch is lost on power failure; the next writer reuses an old value unless its resource supplies a floor. A lease root that `create_lease_root` made is lost the same way, since its parent is not synced.
- **Timing window:** after `acquire` returns and before kernel writeback. The name of a fresh file can be lost until its creator's directory sync completes, also behind another opener's return.
- **Instrumentation:** missing crash-image or power-cut replay and acknowledgement witness keyed by physical root plus `LeaseKey` fields.
- **Open-question log:** machine-power-loss durability is unsupported unless a separate protocol and test campaign are added.
