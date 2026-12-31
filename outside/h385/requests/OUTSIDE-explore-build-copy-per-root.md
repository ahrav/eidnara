OUTSIDE explore: every organization's data root holds a copy of the build, 683 MB with the installed product's payload; a clone takes the bytes and costs a first start (prototype, a measured trade)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat outside-h385-system (explore, system; O2.7), host x86_64 (`uname -m`), kernel 6.12.120-145.220.amzn2023, data roots on XFS. Tip: default branch at f33db02f65648f12846cb86cc0eedf018649dc23, release build.

**What I saw.** The rule that keeps two organizations apart is a data root each (contract, Deployment; README). The first `eidnara-host start` under a root copies the whole build into it (`<root>/eidnara/lifecycle/generations/<digest>/`), and the daemon then runs that copy (`/proc/<pid>/exe`). So a host of N organizations holds N copies of the build, and no two daemons share a page of the program.

- With a payload of the launcher alone (59,651,216 bytes, as the contract release's pinned build is staged): a fresh root holds 61,428,329 bytes, 97 % of them the copy; eight first starts took 494,702,592 bytes of the volume (`df`, behind a `sync`).
- With the installed product's payload, built on this host by the README's steps (`bun run inputs:fetch`, `cargo build --release -p shm-native --locked`, `bun scripts/build-host-payload.ts --release --out <dir> --launcher <stripped release launcher> --addon target/release/libshm_native.so`: `payload/model/gte-modernbert-base-f32/model.onnx` 596,392,315 bytes, `payload/ort/libonnxruntime.so` 22,065,056, the launcher 59,651,216, the tokenizer 3,583,228, the addon 2,223,528): a fresh root holds 685,767,411 bytes, and one first start took 682,680,320 bytes of the volume and 2.43 to 2.50 s (4.22 s the first time, when the payload itself was read from the volume). A second start under the same root took 320 ms.
- Of a daemon's 132 MB at work, 30.8 MB are file-backed pages of its own root's copy of the launcher (`Private_Clean` about 30 MB each), paid again by every organization.
- `strace -f -T` of one first start (launcher alone): 2,288 `read` calls and 299 MB on descriptors of files named `eidnara-host`: the 59.65 MB of the build are read five times over between staging and the daemon's start.

The README names the payload's weight once, in the build steps ("an embedding model, its tokenizer, and ONNX Runtime; about 600 MB"), and no sentence of it or of the contract says that each data root holds a copy.

**The prototype, and why I do not recommend it as it stands.** Commit 6d75272feebac8f8de52db7a6cd50356838f2c0a on `eid-outside/eid-1/outside-h385-system`, "Clone a staged file from its source where the file system can": `copy_source_into` in `crates/host-runtime/src/generation.rs` (+20 -9) asks the file system to share the source's blocks with the staged file (`FICLONE`), hashes the staged file's own bytes, and falls back to the copy where the clone is refused. `outside/h385/disk.sh <build> <N> <dir>`:

| payload | `start` | the volume's used bytes for the fresh roots | first start, ms | second start, ms |
| --- | --- | --- | --- | --- |
| the launcher alone | copies (tip) | +494,702,592 for 8 roots | 432 to 435 | 314 to 317 |
| the launcher alone | clones (prototype) | +17,465,344 for 8 roots | 617 to 628 | not run |
| the installed product's | copies (tip) | +682,680,320 for 1 root | 2,428 to 2,500 | 320 |
| the installed product's | clones (prototype) | +8,781,824 for 4 roots | 4,551 to 5,015 | 320 |

The clone takes 96 % and 99.7 % of the bytes and makes the first start 43 % and 87 % slower on this host. The cause I can show: the staged file shares blocks and no page of the system's cache with its source, so the launcher's first read of it is from the volume (0.250 s inside `read` against 0.039 s, by `strace -T`, launcher alone). A hint to read ahead (`posix_fadvise`) changed nothing and is not in the commit. The crate's tests pass with the clone taken (`cargo +1.98 nextest run --profile ci -p host-runtime --all-features --locked`: 1390 passed, 23 skipped; `strace` of `stage_validate_and_read_current_roundtrip` shows four `ioctl(…, FICLONE, …) = 0`). The way back to the copy ran once by hand, with the payload on another file system (a tmpfs) and the root on XFS: `ioctl(15, BTRFS_IOC_CLONE or FICLONE, 13) = -1 EXDEV (Invalid cross-device link)`, `ftruncate(15, 0) = 0`, `start` answered `running`, the staged launcher's SHA-256 was its source's, and a statement was stored.

**What I would change, in the order of what the numbers support.**
1. Say in the README's paragraph on two organizations what the arrangement holds per organization (a copy of the build under each root, a daemon each), with the two figures above or the installed payload's own.
2. Where disk per organization matters more than a first start (many organizations, small or slow volumes), take the clone; a ticket would first cut the five reads of the build to one that the later checks trust, which would also shorten every first start that copies (2.4 s with the installed product's payload).
3. Leave the program's pages as they are: sharing them between organizations would need the daemons to run one file, which is the opposite of a copy under each root.

**Limits.** One host, one volume (reads from it at about 300 MB/s in the launcher's reads of 128 KiB), XFS with shared blocks; on a file system that cannot share blocks the prototype copies as the tip does. The installed product's payload was built and started here; its embedding model was never loaded, since no search admission was installed. `df` figures of runs that stood beside a compile of mine are left out. First-start times are of N = 4 or 8 starts in a row, one after the other.
