//! Staging cut by failures the kernel reports, not by the stage observer. The observer here only records events and, for the exhaustion cells, consumes free space or inodes through ordinary file operations before the step runs; the error each cell asserts comes from the step's own syscall.
//!
//! Two mechanisms run:
//! - A file-size limit (`RLIMIT_FSIZE`) in a re-executed child with `SIGXFSZ` ignored. The write that crosses the limit returns a short count and the next one `EFBIG`, so the copy loop's short-write handling and the write-failure path run on real syscall results. This runs everywhere.
//! - A size- and inode-limited `tmpfs` mounted in an unprivileged user and mount namespace. Data and inode exhaustion return a real `ENOSPC` from `write`, `openat`, or `mkdirat`. The test is ignored because it needs `unshare -Urm`; CI runs it in its own step. The mount tests of the run-directory sweep and of a private directory's guard, and the test of another user's file in the registry, run in the same kind of namespace and cut no staging.
//!
//! Neither mechanism exercises a failed `fsync`, write-back error, quota (`EDQUOT`), or power loss: `tmpfs` syncs nothing, and the development host's kernel is built without `CONFIG_TMPFS_QUOTA`. Those cells stay unmet here.

mod support;

use std::collections::BTreeSet;
use std::fs;
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};

use daemon::vector_admission::Census;
use daemon::vector_generation::{
    BuiltVectors, CODES_FILE, ROW_IDS_FILE, ROWS_FILE, SCALES_FILE, SIDECAR_FILE, TOMBSTONES_FILE,
    VectorRefusal, build, stage, stage_observed, verify,
};
use host_runtime::generation::{
    CurrentProfile, FILE_HASH_BUFFER_BYTES, GENERATIONS_DIR_NAME, GenerationStore, StageEvent,
};
use retrieval::batch::ProjectionCheckpoint;
use retrieval::dense::export::{ExportedRow, LiveRows};

use support::vector_store::*;

const MANIFEST_FILE: &str = "manifest.json";
const CHILD_CELL: &str = "EIDNARA_KERNEL_FAULT_CELL";
const CHILD_WITNESS: &str = "EIDNARA_KERNEL_FAULT_WITNESS";

/// Dimension and row count of the wide layer, so `rows.f32` spans several pages and a write can be cut inside it.
const WIDE: u32 = 1024;
const WIDE_ROWS: u8 = 8;

/// Every file the vector stager writes, in the order it writes them: the six payload files in path order, then the manifest.
fn staged_files() -> Vec<&'static str> {
    let mut files = vec![
        CODES_FILE,
        ROW_IDS_FILE,
        ROWS_FILE,
        SCALES_FILE,
        TOMBSTONES_FILE,
        SIDECAR_FILE,
    ];
    files.sort_unstable();
    files.push(MANIFEST_FILE);
    files
}

/// The event that precedes writing `file`.
fn before_write(file: &str) -> StageEvent {
    if file == MANIFEST_FILE {
        StageEvent::BeforeManifestWrite
    } else {
        StageEvent::BeforeCopy(file.to_owned())
    }
}

/// The event that follows writing `file`.
fn after_write(file: &str) -> StageEvent {
    if file == MANIFEST_FILE {
        StageEvent::AfterManifestWrite
    } else {
        StageEvent::AfterCopy(file.to_owned())
    }
}

fn wide_export(fixture: &Fixture) -> LiveRows {
    let mut state = 0x2545_f491u32;
    let rows = (0..WIDE_ROWS)
        .map(|index| {
            let raw: Vec<f64> = (0..WIDE)
                .map(|_| {
                    state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    f64::from(state >> 8) / f64::from(1u32 << 24) - 0.5
                })
                .collect();
            let norm = raw.iter().map(|value| value * value).sum::<f64>().sqrt();
            ExportedRow {
                occurrence_id: format!("{:02x}", index + 1).repeat(32),
                vector: raw.iter().map(|value| (value / norm) as f32).collect(),
            }
        })
        .collect();
    LiveRows {
        generation: fixture.generation.clone(),
        kernel_incarnation_id: KERNEL.to_owned(),
        checkpoint: ProjectionCheckpoint {
            snapshot_commit_seq: 9,
            checkpoint_commit_seq: 10,
            hold_id: "hold-7".to_owned(),
        },
        rows,
        tombstones: Vec::new(),
    }
}

fn wide_fixture() -> (Fixture, BuiltVectors) {
    let fixture = Fixture::with_dimension(WIDE);
    let built = build(
        &fixture.expected(),
        &wide_export(&fixture),
        &fixture.work_dir(),
    )
    .unwrap();
    (fixture, built)
}

/// The size of each file the build stages, the manifest included.
fn sizes(built: &BuiltVectors) -> Vec<(&'static str, u64)> {
    let manifest = built.sidecar.stage_manifest();
    staged_files()
        .into_iter()
        .map(|name| {
            let size = if name == MANIFEST_FILE {
                manifest.canonical_bytes().len() as u64
            } else {
                manifest
                    .files
                    .iter()
                    .find(|file| file.path == name)
                    .unwrap()
                    .size
            };
            (name, size)
        })
        .collect()
}

/// Checks the store after a kernel-reported failure cut the staging of `built`: the last event the observer saw is `cut`, two reopenings agree that nothing is selected and nothing is named, the ledger holds nothing, `prune` finds no residue, and a complete staging of the same build then succeeds, verifies, and selects.
fn assert_recovers(
    fixture: &Fixture,
    built: &BuiltVectors,
    trace: &[StageEvent],
    cut: Option<&StageEvent>,
) {
    assert_eq!(trace.last(), cut, "the failure came from the cut step");
    let root = fixture.root.path();
    let reopen = || {
        let store = GenerationStore::open(Some(root)).unwrap();
        let entries: BTreeSet<String> = fs::read_dir(store.root().join(GENERATIONS_DIR_NAME))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        (
            store.read_search_current().unwrap(),
            store.read_vector_current().unwrap(),
            entries,
        )
    };
    let first = reopen();
    assert_eq!(first, reopen(), "{cut:?}: reopening is stable");
    assert_eq!(
        first,
        (
            CurrentProfile::Absent,
            CurrentProfile::Absent,
            BTreeSet::new()
        ),
        "{cut:?}: the failed attempt removed its temp and published nothing"
    );
    assert_eq!(fixture.ledger.census(), Census::default(), "{cut:?}");
    let report = fixture.store.prune(&BTreeSet::new()).unwrap();
    assert_eq!(
        (report.removed_temps, report.removed_generations),
        (0, 0),
        "{cut:?}"
    );
    let digest = stage(built, &fixture.staging()).unwrap();
    assert_eq!(digest, built.digest(), "{cut:?}");
    assert!(verify(&fixture.store, &digest, &fixture.expected(), u64::MAX).is_ok());
    fixture
        .store
        .select_vector(&digest, fixture.transaction(), &mut |_| Ok(()))
        .expect_err("a bare layer is not a composition");
    fixture
        .store
        .select_search(&digest, fixture.transaction(), &mut |_| Ok(()))
        .unwrap();
}

/// One cell of the file-size-limit matrix: the file whose write crosses the limit, and the limit.
struct SizeCell {
    file: &'static str,
    limit: u64,
}

/// The frozen file-size-limit matrix over the wide layer. A limit cuts the first file larger than it, so a cell exists only for a file larger than every file written before it; each cell's limit is half that file, raised to the largest earlier file. The cell list is fixed before any cell runs, and each precondition is asserted.
fn size_cells(sizes: &[(&'static str, u64)]) -> Vec<SizeCell> {
    let cells: Vec<SizeCell> = [CODES_FILE, ROWS_FILE]
        .into_iter()
        .map(|file| {
            let index = sizes.iter().position(|(name, _)| *name == file).unwrap();
            let earlier = sizes[..index]
                .iter()
                .map(|(_, size)| *size)
                .max()
                .unwrap_or(0);
            let size = sizes[index].1;
            let limit = earlier.max(size / 2);
            assert!(
                limit < size,
                "{file}: a limit of {limit} cannot cut a {size}-byte write after {earlier} bytes"
            );
            assert!(limit > 0, "{file}: a zero limit fails the first write");
            assert!(
                size <= FILE_HASH_BUFFER_BYTES as u64,
                "{file}: {size} bytes span more than one copy buffer, so the write that crosses the limit may be full rather than short"
            );
            SizeCell { file, limit }
        })
        .collect();
    assert_eq!(cells.len(), 2, "the size matrix is frozen");
    cells
}

/// Runs one size cell in this process: lowers `RLIMIT_FSIZE`, stages under an observer that records every event, restores the limit, and checks the outcome and recovery. The caller ignores `SIGXFSZ`, so the crossing write returns a short count and the next one `EFBIG`.
fn run_size_cell(index: usize, witness: &Path) {
    let (fixture, built) = wide_fixture();
    let cell = &size_cells(&sizes(&built))[index];
    let mut trace = Vec::new();
    let unlimited = rustix::process::getrlimit(rustix::process::Resource::Fsize);
    rustix::process::setrlimit(
        rustix::process::Resource::Fsize,
        rustix::process::Rlimit {
            current: Some(cell.limit),
            maximum: unlimited.maximum,
        },
    )
    .unwrap();
    let staged = stage_observed(&built, &fixture.staging(), &mut |event| {
        trace.push(event);
        Ok(())
    });
    rustix::process::setrlimit(rustix::process::Resource::Fsize, unlimited).unwrap();
    assert_eq!(
        staged,
        Err(VectorRefusal::Store(
            "native payload invalid: staging output write failed".to_owned()
        )),
        "{}: EFBIG is a write fault, not exhaustion",
        cell.file
    );
    assert!(!trace.contains(&after_write(cell.file)), "{}", cell.file);
    assert_recovers(&fixture, &built, &trace, Some(&before_write(cell.file)));
    fs::write(witness, format!("{:?}", before_write(cell.file))).unwrap();
}

/// A file-size limit cuts the copy of a file mid-write. Each cell runs in a child that ignores `SIGXFSZ`, so the kernel's short write and `EFBIG` reach the copy loop instead of killing the process.
#[test]
fn a_file_size_limit_cuts_a_copy_with_a_short_write_and_efbig_and_the_store_recovers() {
    if let Some(index) = std::env::var_os(CHILD_CELL) {
        let witness = PathBuf::from(std::env::var_os(CHILD_WITNESS).unwrap());
        run_size_cell(index.to_str().unwrap().parse().unwrap(), &witness);
        return;
    }
    let (_, built) = wide_fixture();
    let cells = size_cells(&sizes(&built));
    let scratch = tempfile::tempdir().unwrap();
    for (index, cell) in cells.iter().enumerate() {
        let witness = scratch.path().join(format!("witness-{index}"));
        let output = std::process::Command::new("sh")
            .args([
                "-c",
                "trap '' XFSZ; exec \"$@\"",
                "sh",
                std::env::current_exe().unwrap().to_str().unwrap(),
                "--exact",
                "a_file_size_limit_cuts_a_copy_with_a_short_write_and_efbig_and_the_store_recovers",
                "--nocapture",
            ])
            .env(CHILD_CELL, index.to_string())
            .env(CHILD_WITNESS, &witness)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}: {:?}\n{}\n{}",
            cell.file,
            output.status.signal(),
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            fs::read_to_string(&witness).unwrap(),
            format!("{:?}", before_write(cell.file)),
            "the child ran the declared cell"
        );
    }
}

/// One cell of the exhaustion matrix.
#[derive(Debug, Clone, Copy)]
enum SpaceCell {
    /// Every free inode before staging starts, so the staging temp's `mkdirat` fails.
    TempCreate,
    /// Every free data block before writing `file`, so its first write fails.
    Blocks(&'static str),
    /// Every free inode before writing `file`, so its creation fails.
    Inodes(&'static str),
    /// All but `keep` free data blocks before writing `file`.
    Partway { file: &'static str, keep: u64 },
}

impl SpaceCell {
    /// The file whose write the cell cuts; the temp cell cuts before any write.
    fn file(self) -> Option<&'static str> {
        match self {
            Self::TempCreate => None,
            Self::Blocks(file) | Self::Inodes(file) | Self::Partway { file, .. } => Some(file),
        }
    }
}

/// Pages of `size` bytes.
fn pages(size: u64, page: u64) -> u64 {
    size.div_ceil(page)
}

fn size_of(sizes: &[(&'static str, u64)], file: &str) -> u64 {
    sizes.iter().find(|(name, _)| *name == file).unwrap().1
}

/// The frozen exhaustion matrix: data blocks and inodes before every staged file and the manifest, a write left half the blocks `rows.f32` needs, and inodes before the staging temp is created.
fn space_cells(sizes: &[(&'static str, u64)], page: u64) -> Vec<SpaceCell> {
    let mut cells: Vec<SpaceCell> = staged_files()
        .into_iter()
        .flat_map(|file| [SpaceCell::Blocks(file), SpaceCell::Inodes(file)])
        .collect();
    let rows = pages(size_of(sizes, ROWS_FILE), page);
    assert!(rows >= 4, "the rows span several pages");
    cells.push(SpaceCell::Partway {
        file: ROWS_FILE,
        keep: rows / 2,
    });
    cells.push(SpaceCell::TempCreate);
    assert_eq!(cells.len(), 16, "the exhaustion matrix is frozen");
    cells
}

/// Fills the filesystem holding `dir` as `cell` says, inside a directory the caller drops to release the space.
fn exhaust(dir: &Path, cell: SpaceCell) -> tempfile::TempDir {
    let fill = tempfile::Builder::new()
        .prefix("fill-")
        .tempdir_in(dir)
        .unwrap();
    let keep = match cell {
        SpaceCell::TempCreate | SpaceCell::Inodes(_) => {
            let mut count = 0usize;
            loop {
                match fs::File::create(fill.path().join(format!("inode-{count}"))) {
                    Ok(_) => count += 1,
                    Err(error) if error.raw_os_error() == Some(libc::ENOSPC) => break,
                    Err(error) => panic!("filling inodes: {error}"),
                }
            }
            assert_eq!(rustix::fs::statvfs(dir).unwrap().f_ffree, 0);
            return fill;
        }
        SpaceCell::Blocks(_) => 0,
        SpaceCell::Partway { keep, .. } => keep,
    };
    let stat = rustix::fs::statvfs(dir).unwrap();
    let free = stat.f_bavail.saturating_sub(keep) * stat.f_frsize;
    let file = fs::File::create(fill.path().join("blocks")).unwrap();
    rustix::fs::fallocate(&file, rustix::fs::FallocateFlags::empty(), 0, free).unwrap();
    assert_eq!(rustix::fs::statvfs(dir).unwrap().f_bavail, keep);
    fill
}

/// Stages a fresh wide layer, exhausting the `tmpfs` as `cell` says at its step, and returns the fixture, the build, the outcome, and the observed trace.
fn stage_exhausted(
    cell: SpaceCell,
) -> (
    Fixture,
    BuiltVectors,
    Result<String, VectorRefusal>,
    Vec<StageEvent>,
) {
    let (fixture, built) = wide_fixture();
    let root = fixture.root.path().to_owned();
    let mut held = None;
    if cell.file().is_none() {
        held = Some(exhaust(&root, cell));
        // The store's free-space check counts data blocks, so it passes and the inode shortage reaches `mkdirat`.
        let stat = rustix::fs::statvfs(&root).unwrap();
        assert!(stat.f_bavail * stat.f_frsize > 256 << 20, "{cell:?}");
    }
    let cut = cell.file().map(before_write);
    let mut trace = Vec::new();
    let staged = stage_observed(&built, &fixture.staging(), &mut |event| {
        if Some(&event) == cut.as_ref() {
            held = Some(exhaust(&root, cell));
        }
        trace.push(event);
        Ok(())
    });
    drop(held.expect("the cell fired"));
    (fixture, built, staged, trace)
}

/// Runs every exhaustion cell inside the namespace's `tmpfs`, where `TMPDIR` points.
fn run_space_cells() {
    let (probe, built) = wide_fixture();
    let page = rustix::fs::statvfs(probe.root.path()).unwrap().f_frsize;
    let sizes = sizes(&built);
    drop(probe);
    for cell in space_cells(&sizes, page) {
        let (fixture, built, staged, trace) = stage_exhausted(cell);
        assert_eq!(
            staged,
            Err(VectorRefusal::InsufficientStorage),
            "{cell:?}: the kernel's ENOSPC is storage exhaustion"
        );
        if let Some(file) = cell.file() {
            assert!(!trace.contains(&after_write(file)), "{cell:?}");
        }
        let cut = cell.file().map(before_write);
        assert_recovers(&fixture, &built, &trace, cut.as_ref());
    }
    // The partway cell's control: with every block `rows.f32` needs left free, the same exhaustion lets that copy finish and stops a later write, so the partway refusal comes from the half of the file that had no room.
    let (_, _, staged, trace) = stage_exhausted(SpaceCell::Partway {
        file: ROWS_FILE,
        keep: pages(size_of(&sizes, ROWS_FILE), page),
    });
    assert_eq!(staged, Err(VectorRefusal::InsufficientStorage));
    assert!(trace.contains(&after_write(ROWS_FILE)), "{trace:?}");
}

/// Set in the environment of a test that runs again in a namespace of its own.
const NAMESPACE_CHILD: &str = "EIDNARA_KERNEL_NAMESPACE_CHILD";

/// Each exhaustion cell consumes free data blocks or inodes of a `tmpfs` just before one staging step, so that step's `write`, `openat`, or `mkdirat` gets the kernel's `ENOSPC`. The `tmpfs` is larger than the store's lifecycle reserve, so the store's own free-space check passes before the cell consumes the space.
#[test]
#[ignore = "needs an unprivileged user and mount namespace (`unshare -Urm`)"]
fn kernel_storage_exhaustion_at_every_staged_write_reports_insufficient_storage_and_recovers() {
    if std::env::var_os(NAMESPACE_CHILD).is_some() {
        run_space_cells();
        return;
    }
    run_again_in_a_namespace(
        "kernel_storage_exhaustion_at_every_staged_write_reports_insufficient_storage_and_recovers",
    );
}

/// Runs the ignored test `name` of this binary again as root of a user and mount namespace of its own, with [`NAMESPACE_CHILD`] set and `TMPDIR` in a fresh `tmpfs`, and asserts that it ran and passed.
fn run_again_in_a_namespace(name: &str) {
    let mount = tempfile::tempdir().unwrap();
    let exe = std::env::current_exe().unwrap();
    // The stores refuse ancestors they do not own, and every host directory belongs to an unmapped root inside the namespace, so the child runs chrooted into the `tmpfs` with the host's system directories and the test binary's directory bound in.
    let script = r#"
        root=$0; exe_dir=$1; exe_name=$2; shift 2
        mount -t tmpfs -o size=320m,nr_inodes=4096,mode=0700 eidnara-faults "$root" || exit 101
        for dir in /usr /lib /lib64 /bin /sbin /etc /dev /proc; do
            if [ -L "$dir" ]; then ln -s "$(readlink "$dir")" "$root$dir"
            elif [ -d "$dir" ]; then mkdir -p "$root$dir" && mount --rbind "$dir" "$root$dir" || exit 102
            fi
        done
        mkdir "$root/exe" "$root/work" && mount --bind "$exe_dir" "$root/exe" || exit 103
        TMPDIR=/work exec chroot "$root" "/exe/$exe_name" "$@"
    "#;
    let output = std::process::Command::new("unshare")
        .args([
            "-Urm",
            "sh",
            "-c",
            script,
            mount.path().to_str().unwrap(),
            exe.parent().unwrap().to_str().unwrap(),
            exe.file_name().unwrap().to_str().unwrap(),
            "--exact",
            name,
            "--ignored",
            "--nocapture",
        ])
        .env(NAMESPACE_CHILD, "1")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{:?}\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("1 passed"),
        "the child ran the test: {stdout}"
    );
}

/// What a start's sweep leaves of a dead run's directory with a mount one level below it.
#[derive(Debug, PartialEq, Eq)]
struct SweptAroundAMount {
    row: &'static str,
    answer: Result<usize, std::io::ErrorKind>,
    file_below_the_mount: bool,
    own_file: bool,
    mount_point: bool,
}

/// Sweeps a run directory of a dead owner that holds a file and a mount point. The mount is a `tmpfs`, or a bind of a directory beside the state root, whose device is the run directory's own.
fn sweep_around_a_mount(row: &'static str, bind: bool) -> SweptAroundAMount {
    use std::os::unix::fs::MetadataExt;

    use host_runtime::model_execution::subprocess::group_registry::{
        StateRoot, sweep_orphaned_run_dirs,
    };

    let data = tempfile::tempdir().unwrap();
    let state = StateRoot::resolve(Some(data.path())).unwrap();
    let orphan = state
        .run_root()
        .unwrap()
        .join("model_execution-pi-ffffffffffffffff-2-1-000000000000dead");
    let own = orphan.join("prompt.txt");
    let point = orphan.join("mounted");
    fs::create_dir_all(&point).unwrap();
    fs::write(&own, b"a dead run's").unwrap();
    let source = data.path().join("source");
    fs::create_dir(&source).unwrap();
    let mut mount = std::process::Command::new("mount");
    if bind {
        mount.arg("--bind").arg(&source);
    } else {
        mount.args(["-t", "tmpfs", "eidnara-below"]);
    }
    assert!(mount.arg(&point).status().unwrap().success(), "{row}");
    let device = |path: &Path| fs::metadata(path).unwrap().dev();
    assert_eq!(device(&point) == device(&orphan), bind, "{row}");
    let below = point.join("kept.txt");
    fs::write(&below, b"another's").unwrap();

    let answer = sweep_orphaned_run_dirs(&state).map_err(|error| error.kind());
    SweptAroundAMount {
        row,
        answer,
        file_below_the_mount: below.exists(),
        own_file: own.exists(),
        mount_point: point.exists(),
    }
}

/// A mount below a dead run's directory holds what no host of this product wrote. The start's sweep removes the run's own file, keeps the mount with everything below it, and answers the kernel's error for a mount point. The bind mount has its parent's device, so a walk that compares devices alone empties it.
#[test]
#[ignore = "needs an unprivileged user and mount namespace (`unshare -Urm`)"]
fn a_mount_below_an_orphaned_run_directory_keeps_its_files() {
    if std::env::var_os(NAMESPACE_CHILD).is_none() {
        run_again_in_a_namespace("a_mount_below_an_orphaned_run_directory_keeps_its_files");
        return;
    }
    let rows = [("a tmpfs", false), ("a bind of the same file system", true)];
    let kept = rows.map(|(row, _)| SweptAroundAMount {
        row,
        answer: Err(std::io::ErrorKind::ResourceBusy),
        file_below_the_mount: true,
        own_file: false,
        mount_point: true,
    });
    assert_eq!(
        rows.map(|(row, bind)| sweep_around_a_mount(row, bind)),
        kept
    );
}

/// The guard of a run's own private directory removes by the sweep's walk: a mount below the directory keeps its file, the run's own file goes, and the cleanup answers the kernel's error for a mount point.
#[test]
#[ignore = "needs an unprivileged user and mount namespace (`unshare -Urm`)"]
fn a_mount_below_a_private_directory_keeps_its_files() {
    use host_runtime::model_execution::subprocess::{PrivateDir, group_registry::StateRoot};

    if std::env::var_os(NAMESPACE_CHILD).is_none() {
        run_again_in_a_namespace("a_mount_below_a_private_directory_keeps_its_files");
        return;
    }
    let data = tempfile::tempdir().unwrap();
    let state = StateRoot::resolve(Some(data.path())).unwrap();
    let guard = PrivateDir::create(&state, "guard").unwrap();
    let own = guard.write_private("prompt.txt", b"a run's").unwrap();
    let point = guard.path().join("mounted");
    fs::create_dir(&point).unwrap();
    let mount = std::process::Command::new("mount")
        .args(["-t", "tmpfs", "eidnara-below"])
        .arg(&point)
        .status()
        .unwrap();
    assert!(mount.success());
    let below = point.join("kept.txt");
    fs::write(&below, b"another's").unwrap();

    let answer = guard.cleanup().map_err(|failure| failure.kind);
    assert_eq!(answer, Err(std::io::ErrorKind::ResourceBusy));
    assert_eq!(fs::read(&below).unwrap(), b"another's");
    assert!(!own.exists(), "the run's own file stands");
}

/// A file of another user under the name of a record still being written is no record of this host. Both readers of the registry answer the refusal of a published one, and the file stands. No other user can be had in the namespace, so a file of the host's root is bound to the name; it is old enough for a temp to go.
#[test]
#[ignore = "needs an unprivileged user and mount namespace (`unshare -Urm`)"]
fn another_users_file_at_a_temps_name_fails_the_registry_readers() {
    use std::os::unix::fs::MetadataExt;

    use host_runtime::model_execution::subprocess::group_registry::{
        StateRoot, own_residue, sweep_orphaned_groups,
    };

    if std::env::var_os(NAMESPACE_CHILD).is_none() {
        run_again_in_a_namespace("another_users_file_at_a_temps_name_fails_the_registry_readers");
        return;
    }
    let data = tempfile::tempdir().unwrap();
    let state = StateRoot::resolve(Some(data.path())).unwrap();
    state.run_root().unwrap();
    let temp = state.path().join(".9-0000000000000001.tmp");
    fs::write(&temp, b"").unwrap();
    let mount = std::process::Command::new("mount")
        .args(["--bind", "/etc/passwd"])
        .arg(&temp)
        .status()
        .unwrap();
    assert!(mount.success());
    let owner = fs::metadata(&temp).unwrap().uid();
    assert_ne!(owner, rustix::process::geteuid().as_raw());

    let refused = "a registry record is not a regular file owned by this user";
    let swept = sweep_orphaned_groups(&state).unwrap_err();
    assert_eq!(swept.to_string(), refused);
    assert_eq!(own_residue(&state).unwrap_err().to_string(), refused);
    assert!(temp.exists());
}
