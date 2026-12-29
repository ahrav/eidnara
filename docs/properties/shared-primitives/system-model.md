# System model

Provenance: the shared-crate source repository at `89abb40`. Crate names are the workspace names; the
PostgreSQL backend in the shared-crate source repository at `89abb40` is described where the
source described it and is not part of this workspace.

System path: `crates/lease` at revision `9e871ce`, plus the U2 working-tree changes documented here.

## Architecture and data flow

`LeaseKey` contains `(module_id, backend, scope_key)` (`LeaseKey`). The fields are joined with `U+001F`, hashed with FNV-1a-64, and mapped to `<base_dir>/<16hex>.lease` (`LeaseKey::identity`, `fnv1a`, `fnv1a_hex`, and `FileLeaseStore::lease_path`).

`open_lease_file` first opens an existing final path with Unix `O_NOFOLLOW | O_NONBLOCK` or Windows `FILE_FLAG_OPEN_REPARSE_POINT`. On `NotFound`, it creates a same-directory `NamedTempFile`, writes and syncs canonical epoch zero, calls `persist_noclobber`, and on Unix syncs the directory, which stays unsynced where its open is denied for permission, while any other failed open fails the acquisition; an `AlreadyExists` race, or a temporary file the lease holder already removed, reopens the winner within three attempts. A creation that ends before its rename leaves `.<lease file name>.<random>`, which `delete_sqlite_family` removes under the exclusive lease ahead of the family (`FileLeaseStore::remove_interrupted_creations`): a regular file of that name form that is no longer than an epoch and holds `0` digits or NUL bytes alone, or nothing, in a directory it may list. A successful publication drops the temporary-file handle and reopens the published path, behind the directory's sync, through the same lease open options (a file removed in between is retried like a lost race), so every held handle carries the lease flags and, on Windows, denies delete sharing for the guard's lifetime. The lease root is created owner-only by `create_lease_root`, independent of the umask. Descriptor metadata rejects nonregular files and Windows reparse points (`crates/lease/src/lib.rs:58-106,547-613,684-858`). Exclusive and shared acquisition then use only `File::try_lock` or `File::try_lock_shared`. Both methods classify `TryLockError::WouldBlock` as `LeaseError::Held` and unwrap `TryLockError::Error` into `LeaseError::Io` (`crates/lease/src/lib.rs:738-811`).

The crate has no network or database boundary. Its authority boundaries are the filesystem path and kernel lock table. On Windows `require_private_directory` refuses a reparse point on any component of the lease directory's path in place of the Unix ownership and mode rules. `storage` reads the SQLite fence as a resource floor under a shared lease, so a live store's exclusive lease is reported as `Held` before its file is read and no cooperating writer starts while the inspection copy is taken, then acquires the exclusive lease above the floor, claims a strictly greater epoch before exposure, and rechecks it in every fenced write, DDL included (`crates/storage/src/lib.rs:263-313,915-1092,1560-1620`).

## State and persistence

One file per derived key stores a decimal `u64`. Published files start with canonical epoch zero; ordinary exclusive acquisition rejects existing empty files, and shared acquisition reads one as epoch zero without writing. `acquire_above` treats an empty sidecar as its caller-supplied resource floor, which must cover every durable epoch previously authorized for the key, with two exceptions that pass 0: the kernel's first acquisition, which stamps nothing with its epoch before it reads the durable fence and raises the epoch above it under the same lock where it does not exceed it, and `delete_sqlite_family`, under whose epoch no store opens. Existing nonempty content must contain 1-20 ASCII decimal digits; any longer, non-decimal, or out-of-range state fails closed (`read_epoch` (`crates/lease/src/lib.rs:941-969`)). Existing variable-width decimal files remain readable. Successful updates write exactly 20 decimal digits and use checked increment above the persisted epoch and optional resource floor, so `u64::MAX` is terminal (`bump_epoch_above` and `persist_epoch` (`crates/lease/src/lib.rs:980-1005`)). There is no magic, key binding, checksum, format version, or generation.

The update does not truncate. A 1-19 byte variable-width input is extended to 20 bytes with non-decimal markers before the canonical overwrite. An empty file gets the canonical write alone, so a process that ends at it leaves the file empty or whole; a short write there can leave a low epoch, which each store raises above its fence. For canonical 20-byte values, every prefix splice from the next epoch is either equal to or greater than the prior value. `interrupted_persist_never_leaves_a_lower_parseable_epoch` injects ordered prefix-write failures through `persist_epoch` for all three widths and parses aftermath through production `read_epoch`; the canonical case is where every prefix stays parseable, so the count of parseable aftermaths is asserted to keep the monotonicity oracle non-vacuous. It does not prove `File`, device, process-interruption, or power-loss behavior (`crates/lease/src/lib.rs:941-1005,1404-1543`).

`flush` is not `sync_data` or `sync_all`, and only the creation of a lease file is synced: its bytes before its name and, on Unix, its directory after it. Beyond that order the crate makes no claim about exact partial-`File` I/O outcomes, process interruption, machine power loss, storage-cache loss, torn sectors, or filesystem reordering.

The `lease` and `storage` crates never remove a lease file. The daemon removes those of a search family's directory with the family (`crates/daemon/src/search_replacement/selection.rs:1065-1075`). `lease-store-density.md:22-24` says that never unlinking a lease file avoids an unlink-inode race; the source does not enforce the assumption against external actors.

## Concurrency model

There is no internal shared mutable state. Inter-process coordination is entirely the OS advisory lock held by `HeldFileLease.file`. The crate uses standard-library `File::try_lock`, `File::try_lock_shared`, and `File::unlock`; lock semantics still depend on the target OS and backing filesystem.

The epoch read-modify-write runs only after the exclusive lock succeeds. Shared readers each use a separate file descriptor and perform no epoch write.

## Claimed safety guarantees

- No two live writers for one logical store (`crates/lease/src/lib.rs:2`).
- Persisted, monotonically increasing writer epochs; stale writes are rejected (`crates/lease/src/lib.rs:4-6`, `bump_epoch_above`).
- Distinct module/backend/scope keys do not collide on a shared root (`LeaseKey::identity`, `FileLeaseStore::lease_path`).
- Shared and exclusive holder modes exclude each other (`FileLeaseStore::acquire`, `FileLeaseStore::acquire_shared`).
- Unix existing-file opens use `O_NOFOLLOW | O_NONBLOCK`, and permission changes apply through the opened descriptor. Windows existing-file opens use `FILE_FLAG_OPEN_REPARSE_POINT` and reject reparse-point metadata. New files are private `NamedTempFile` inodes initialized before no-clobber publication (`crates/lease/src/lib.rs:58-106,508-530,547-613`). Public `protect_file` remains path-based and Unix-only (`crates/lease/src/lib.rs:37-56`).
- Genuine contention maps to `LeaseError::Held` through `TryLockError::WouldBlock` (`crates/lease/src/lib.rs:738-811`).

These remain claims under test. Code disagreements are retained in the catalog.

## Claimed liveness guarantees

- Process death releases the advisory lock and permits reclaim without stale-PID cleanup (`crates/lease/src/lib.rs:4`).
- Dropping a guard releases its lease (`HeldFileLease::drop`).
- The parked density watcher is claimed to trigger when physical size crosses 1 GiB (`lease-store-density.md:39-51`).

## Bug history and density

- `8abefe8` extracted the lease and names a prior Windows contention-classification bug class.
- `16aed47` added shared mode.
- `49bcaa2` hardens file modes after a measured deployment had permissive files. Its commit message records an initial adjacent `storage` WAL test that could not fail, direct evidence that vacuity has occurred in this subsystem's check history.
- `bed0bb7` moved file locking to the standard library, declared Rust 1.89 as the workspace MSRV, and added the lease identity/hash stability vector.
- `8da6d42` made lease identity and hexadecimal hashing public so PostgreSQL could share the derivation, then added the advisory-key stability vector.
- `f2107e5` exposed numeric `fnv1a`, retained `fnv1a_hex` for filenames, and removed PostgreSQL's hex format/parse round trip.
- `94c65ec` bumped `lease` to 0.1.1 for the public API and MSRV change.
- `lease-store-density.md:7-13` reports 20,484 lease files and 80 MiB physical use from about 20 KiB logical content.

No issue or incident tracker was supplied, so history cannot establish additional reported defects.

## Existing test strategy

Inline unit tests cover ordinary exclusivity, a same-process eight-way exclusive race, resource-floor issuance, synchronized concurrent shared-first acquisition, shared/exclusive behavior, simple key separation, separator-bearing key fields failing closed, new and variable-width epoch initialization, fail-closed epoch states, bounded epoch reads, injected ordered prefix-write failure, Unix symlink/FIFO refusal, permissions, one identity/hash/path stability vector set, and one cross-process shared-lock case. Integration tests run a child under `strace` on Linux, those of `storage` with its `sqlite` feature: `crates/lease/tests/lease_file_creation.rs` for the creation's order, its failed syncs, its failed directory open and its retry, and `crates/storage/tests/interrupted_lease_creation.rs` for a creation and a recovery that are killed and for the removal of what they leave. There are no crash-image tests, fuzz targets, model checkers, or situation-coverage assertions. See [existing-checks.md](existing-checks.md).

## Failure and degradation

- Replacing a locked path creates a new lock domain.
- Unsupported or differently scoped filesystem locks can fail closed or fail open depending on behavior.
- Machine-power-loss and storage-tear behavior remain untested and, beyond the sync order of a lease file's creation, unspecified.
- Windows acquisition rejects reparse points, but has compile-only coverage in this change; other non-Unix targets have no explicit no-follow flag.
- Shared acquisition needs write access because it creates and hardens the lease file.

## Dependencies

The crate uses `tempfile::NamedTempFile::persist_noclobber` for initialized no-clobber publication and depends on `libc` on Unix for `O_NOFOLLOW`, `O_NONBLOCK`, and the FIFO test. Its lock API needs Rust 1.89 or later; the workspace pins `rust-version = "1.98"` in `Cargo.toml` and `channel = "1.98"` in `rust-toolchain.toml`, and CI (`.github/workflows/ci.yml`) installs both 1.98 and moving stable, runs format, clippy with `-D warnings`, tests, doctests and docs, and the default and all-features configurations on 1.98 under `--locked`, runs clippy and tests on stable under `--locked`, and checks 1.98 against a regenerated lockfile of latest dependencies. The cross-process test on Unix runs the test binary again as its child. The standard-library lock implementation and `TryLockError` behavior remain platform contracts.

## Product context

The lease guards module-owned durable stores. SQLite holds the exclusive handle for the store lifetime and exposes an epoch-fenced write API. Shared mode's documented example protects a blob reader against exclusive GC, and `open_sqlite` holds a shared acquisition for its inspection.

The density decision explicitly prioritizes single-writer correctness over reclaiming small files (`lease-store-density.md:15-34`).

## Unproven assumptions

- Lease roots are on filesystems whose advisory-lock scope matches all writers.
- Lease paths and inodes are not replaced while held.
- Key fields never contain the tuple separator and hash collisions need no handling.
- The intended epoch crash model is narrower than machine power loss.
- Regular-file writes are observed in issued byte order within the stated process model.
- Shared-handle epochs are never routed to writes although the type shows its mode only by refusing `raise_above`.
- External consumers preserve the lease-path format across overlapping versions.
- One OS account owns and can write each lease root.

Targeted portfolio follow-up found two additional boundary assumptions: every logical store has one canonical `(lease root, LeaseKey)`, and every durable mutation claimed as fence-protected reaches the fenced write API.

## Wildcard findings

- File-backed acquisition returns the concrete `HeldFileLease`; PostgreSQL remains a separate native session-lock implementation with no shared mode.
- `HeldFileLease::epoch` serves both modes, so shared guards still expose an observability-only value through the same concrete type.
- The source repository declared Rust 1.89 as the MSRV without compiling or testing with it. The destination pins Rust 1.98 and CI compiles and tests on that pinned toolchain and on moving stable, so this lead is closed here.
- External blocker and draft status are tracked in the [durable consumer inventory](durable-consumer-inventory.md).

## Property-lens coverage

| Lens | Result |
|---|---|
| Data integrity | Epoch monotonicity, crash durability, malformed state, failed-write preservation, key binding, and input bounds cataloged. |
| Concurrency | Exclusive uniqueness, mode matrix, inode stability, contention classification, and coverage races cataloged. |
| Failure recovery | Dead-holder reclaim, epoch interruption, and file replacement cataloged. |
| Protocol contracts | Fence use, key/path format, and backend write fencing cataloged. |
| Resource boundaries | Unbounded reads and lease-file growth cataloged. |
| Security boundaries | File mode and symlink/TOCTOU properties cataloged. |
| Distributed coordination | Consensus/quorum/election are not present. Filesystem lock scope is cataloged because it controls cross-host exclusion. |
| Lifecycle transitions | Acquire, held, drop, process death, restart, and rolling-version overlap represented. |
| Idempotency and replay | No request/replay protocol exists. Failed-attempt state preservation is cataloged. |
| Version compatibility | Lease-path persistence and shared cross-crate identity/FNV-1a derivation represented. |
| Wildcard | Guard-mode ambiguity, external backend divergence, and stale README claim retained as leads; the source repository's untested-MSRV lead is closed by the pinned 1.98 CI gate. |
