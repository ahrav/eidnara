use std::io::Read as _;
use std::os::fd::{AsFd as _, AsRawFd as _, BorrowedFd, OwnedFd};

use rustix::fs::{self, FileType, Mode, OFlags, ResolveFlags};
use rustix::io::{self, Errno};

pub(crate) const RESOLVE: ResolveFlags = ResolveFlags::BENEATH
    .union(ResolveFlags::NO_SYMLINKS)
    .union(ResolveFlags::NO_MAGICLINKS)
    .union(ResolveFlags::NO_XDEV);

pub(crate) const MAX_COMPONENTS: usize = 16;

/// The project's own Eidnara directory and its Git store. A case-folding filesystem resolves any
/// ASCII letter case of either name to the same directory, so [`is_protected_component`] matches
/// every case.
const PROTECTED_COMPONENTS: [&str; 2] = [".eidnara", ".git"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PathRefusal {
    Invalid,
    Protected,
}

pub(crate) fn is_protected_component(name: &str) -> bool {
    PROTECTED_COMPONENTS
        .iter()
        .any(|protected| name.eq_ignore_ascii_case(protected))
}

pub(crate) fn check(relative: &str) -> Result<(), PathRefusal> {
    if relative.contains('\0') {
        return Err(PathRefusal::Invalid);
    }
    for (index, component) in relative.split('/').enumerate() {
        if component.is_empty() || component == "." || component == ".." {
            return Err(PathRefusal::Invalid);
        }
        if is_protected_component(component) {
            return Err(PathRefusal::Protected);
        }
        if index == MAX_COMPONENTS {
            return Err(PathRefusal::Invalid);
        }
    }
    Ok(())
}

pub(crate) fn open_beneath(
    dir: BorrowedFd<'_>,
    relative: &str,
    flags: OFlags,
) -> io::Result<OwnedFd> {
    #[cfg(test)]
    if let Some(open) = TEST_OPENAT2.get() {
        return open();
    }
    fs::openat2(dir, relative, flags, Mode::empty(), RESOLVE)
}

/// Opens the absolute `path`, in which no name may be a link. A mount on the way is no hindrance.
pub(crate) fn open_through_no_link(path: &std::path::Path, flags: OFlags) -> io::Result<OwnedFd> {
    #[cfg(test)]
    if let Some(open) = TEST_OPENAT2.get() {
        return open();
    }
    let resolve = ResolveFlags::NO_SYMLINKS;
    fs::openat2(fs::CWD, path, flags, Mode::empty(), resolve)
}

#[cfg(test)]
type TestOpen = fn() -> io::Result<OwnedFd>;

#[cfg(test)]
thread_local! {
    static TEST_OPENAT2: std::cell::Cell<Option<TestOpen>> = const { std::cell::Cell::new(None) };
}

/// Installs a test syscall result only for this thread and this synchronous call.
#[cfg(test)]
pub(crate) fn with_test_openat2<T>(open: TestOpen, run: impl FnOnce() -> T) -> T {
    struct Restore(Option<TestOpen>);

    impl Drop for Restore {
        fn drop(&mut self) {
            TEST_OPENAT2.set(self.0);
        }
    }

    let _restore = Restore(TEST_OPENAT2.replace(Some(open)));
    run()
}

/// Errors consistent with a host refusing the syscall or its resolve flags.
/// This does not prove the cause. The named-file fallback proves the root
/// mount and reads the held inode. The configured-document reader instead
/// uses a no-follow root-level `openat` that can cross a mount.
pub(crate) fn openat2_refused(errno: Errno) -> bool {
    matches!(
        errno,
        Errno::NOSYS | Errno::PERM | Errno::INVAL | Errno::OPNOTSUPP
    )
}

#[derive(Clone, Copy)]
pub(crate) enum NamedFileAccess {
    Metadata,
    Read,
}

impl NamedFileAccess {
    fn flags(self) -> OFlags {
        match self {
            Self::Metadata => OFlags::PATH | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            Self::Read => OFlags::RDONLY | OFlags::NONBLOCK | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        }
    }
}

/// Opens a named file. Without `openat2`, only regular files directly in the
/// held root and on its mount are eligible. The strict opener itself is unchanged.
pub(crate) fn open_named_file(
    root: BorrowedFd<'_>,
    relative: &str,
    access: NamedFileAccess,
) -> io::Result<OwnedFd> {
    check(relative).map_err(|_| Errno::INVAL)?;
    named_file_after(
        open_beneath(root, relative, access.flags()),
        root,
        relative,
        access,
    )
}

fn named_file_after(
    opened: io::Result<OwnedFd>,
    root: BorrowedFd<'_>,
    relative: &str,
    access: NamedFileAccess,
) -> io::Result<OwnedFd> {
    match opened {
        Err(errno) if openat2_refused(errno) && !relative.contains('/') => {
            open_root_file(root, relative, access, require_same_mount)
        }
        other => other,
    }
}

fn open_root_file(
    root: BorrowedFd<'_>,
    name: &str,
    access: NamedFileAccess,
    prove_mount: impl FnOnce(BorrowedFd<'_>, BorrowedFd<'_>) -> io::Result<()>,
) -> io::Result<OwnedFd> {
    // A single no-follow lookup needs no ancestral directory walk. `O_PATH`
    // pins even a mounted or special entry without opening it for data I/O.
    let pin = fs::openat(root, name, NamedFileAccess::Metadata.flags(), Mode::empty())?;
    prove_mount(root, pin.as_fd())?;
    let pinned = fs::fstat(&pin)?;
    if FileType::from_raw_mode(pinned.st_mode) != FileType::RegularFile {
        return Err(Errno::INVAL);
    }
    if matches!(access, NamedFileAccess::Metadata) {
        return Ok(pin);
    }
    // Reopen the held inode, not the mutable project pathname. The only
    // followed link is a kernel-owned alias in the current thread's fd table.
    let fds = proc_directory("/proc/thread-self/fd")?;
    let opened = fs::openat(
        &fds,
        pin.as_raw_fd().to_string(),
        NamedFileAccess::Read.flags().difference(OFlags::NOFOLLOW),
        Mode::empty(),
    )?;
    let actual = fs::fstat(&opened)?;
    if (pinned.st_dev, pinned.st_ino) != (actual.st_dev, actual.st_ino) {
        return Err(Errno::XDEV);
    }
    Ok(opened)
}

fn proc_directory(path: &str) -> io::Result<OwnedFd> {
    let dir = fs::open(
        path,
        OFlags::PATH | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )?;
    require_procfs(dir.as_fd())?;
    Ok(dir)
}

fn require_procfs(fd: BorrowedFd<'_>) -> io::Result<()> {
    if fs::fstatfs(fd)?.f_type != fs::PROC_SUPER_MAGIC {
        return Err(Errno::OPNOTSUPP);
    }
    Ok(())
}

fn require_same_mount(root: BorrowedFd<'_>, file: BorrowedFd<'_>) -> io::Result<()> {
    // A bind mount can share the original file's device and inode. fdinfo
    // reports distinct mount IDs, including before Linux supported openat2.
    let info = proc_directory("/proc/thread-self/fdinfo")?;
    if mount_id(info.as_fd(), root)? != mount_id(info.as_fd(), file)? {
        return Err(Errno::XDEV);
    }
    Ok(())
}

fn mount_id(info: BorrowedFd<'_>, target: BorrowedFd<'_>) -> io::Result<u64> {
    const MAX_INFO_BYTES: u64 = 4096;
    let fd = fs::openat(
        info,
        target.as_raw_fd().to_string(),
        OFlags::RDONLY | OFlags::NONBLOCK | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    )?;
    require_procfs(fd.as_fd())?;
    let mut text = String::new();
    let size = std::fs::File::from(fd)
        .take(MAX_INFO_BYTES + 1)
        .read_to_string(&mut text)
        .map_err(|_| Errno::IO)?;
    if size as u64 > MAX_INFO_BYTES || !text.ends_with('\n') {
        return Err(Errno::OPNOTSUPP);
    }
    parse_mount_id(&text).ok_or(Errno::OPNOTSUPP)
}

fn parse_mount_id(info: &str) -> Option<u64> {
    let mut fields = info.lines().filter_map(|line| line.strip_prefix("mnt_id:"));
    let id = fields.next()?.trim().parse().ok()?;
    (id != 0 && fields.next().is_none()).then_some(id)
}

#[cfg(test)]
pub(crate) fn open_named_file_without_openat2(
    root: BorrowedFd<'_>,
    relative: &str,
    access: NamedFileAccess,
) -> io::Result<OwnedFd> {
    with_test_openat2(
        || Err(Errno::NOSYS),
        || open_named_file(root, relative, access),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_is_ordinary_components_beneath_the_root() {
        let sixteen = vec!["d"; MAX_COMPONENTS].join("/");
        for accepted in [
            "a",
            "a/b.md",
            "docs/.github/x",
            "a/.gitignore",
            sixteen.as_str(),
        ] {
            assert_eq!(check(accepted), Ok(()), "{accepted:?}");
        }
        let seventeen = vec!["d"; MAX_COMPONENTS + 1].join("/");
        for (refused, refusal) in [
            ("", PathRefusal::Invalid),
            ("/etc/passwd", PathRefusal::Invalid),
            ("a/", PathRefusal::Invalid),
            ("a//b", PathRefusal::Invalid),
            ("./a", PathRefusal::Invalid),
            ("a/../b", PathRefusal::Invalid),
            ("a\0b", PathRefusal::Invalid),
            (seventeen.as_str(), PathRefusal::Invalid),
            (".git", PathRefusal::Protected),
            ("src/.git", PathRefusal::Protected),
            (".GIT/HEAD", PathRefusal::Protected),
            ("a/.Eidnara/x", PathRefusal::Protected),
            (".eidnara/eidnara.jsonc", PathRefusal::Protected),
        ] {
            assert_eq!(check(refused), Err(refusal), "{refused:?}");
        }
    }

    fn root_dir(dir: &tempfile::TempDir) -> OwnedFd {
        fs::open(
            dir.path(),
            OFlags::PATH | OFlags::DIRECTORY | OFlags::CLOEXEC,
            Mode::empty(),
        )
        .unwrap()
    }

    #[test]
    fn only_host_refusals_allow_root_file_fallback() {
        let dir = tempfile::tempdir().unwrap();
        let root = root_dir(&dir);
        std::fs::write(
            dir.path().join("Guide.md"),
            b"Keep the release notes current.",
        )
        .unwrap();
        for errno in [Errno::NOSYS, Errno::PERM, Errno::INVAL, Errno::OPNOTSUPP] {
            let fd = named_file_after(Err(errno), root.as_fd(), "Guide.md", NamedFileAccess::Read)
                .unwrap();
            assert!(fs::fcntl_getfl(&fd).unwrap().contains(OFlags::NONBLOCK));
            assert!(io::fcntl_getfd(&fd).unwrap().contains(io::FdFlags::CLOEXEC));
            let mut read = String::new();
            std::fs::File::from(fd).read_to_string(&mut read).unwrap();
            assert_eq!(read, "Keep the release notes current.");
        }
        for errno in [
            Errno::NOENT,
            Errno::LOOP,
            Errno::XDEV,
            Errno::ACCESS,
            Errno::AGAIN,
        ] {
            let outcome = named_file_after(
                Err(errno),
                root.as_fd(),
                "Guide.md",
                NamedFileAccess::Metadata,
            );
            assert_eq!(outcome.unwrap_err(), errno);
        }
    }

    #[test]
    fn fallback_refuses_paths_it_cannot_confine_or_read_as_regular_files() {
        let dir = tempfile::tempdir().unwrap();
        let root = root_dir(&dir);
        std::fs::create_dir(dir.path().join("docs")).unwrap();
        std::fs::write(dir.path().join("docs/Guide.md"), b"nested copy").unwrap();
        std::fs::write(dir.path().join(".GIT"), b"protected name").unwrap();
        std::os::unix::fs::symlink("docs/Guide.md", dir.path().join("Link.md")).unwrap();
        fs::mkfifoat(&root, "Pipe.md", Mode::RUSR | Mode::WUSR).unwrap();
        std::fs::write(dir.path().join("Guide.md"), b"a regular file").unwrap();
        for access in [NamedFileAccess::Read, NamedFileAccess::Metadata] {
            for path in [
                "docs/Guide.md",
                ".GIT",
                "Link.md",
                "Pipe.md",
                "docs",
                "missing.md",
            ] {
                assert!(
                    open_named_file_without_openat2(root.as_fd(), path, access).is_err(),
                    "{path}"
                );
            }
            for refusal in [Errno::XDEV, Errno::OPNOTSUPP] {
                let result = open_root_file(root.as_fd(), "Guide.md", access, |_, _| Err(refusal));
                assert_eq!(result.unwrap_err(), refusal);
            }
        }
    }

    #[test]
    fn invalid_named_file_paths_never_reach_openat2() {
        let dir = tempfile::tempdir().unwrap();
        let root = root_dir(&dir);
        with_test_openat2(
            || panic!("invalid named-file path reached openat2"),
            || {
                for access in [NamedFileAccess::Read, NamedFileAccess::Metadata] {
                    for relative in [".GIT", "docs/.eidnara/config", "/Guide.md", "../Guide.md"] {
                        assert_eq!(
                            open_named_file(root.as_fd(), relative, access).unwrap_err(),
                            Errno::INVAL
                        );
                    }
                }
            },
        );
        let nested = with_test_openat2(
            || Err(Errno::AGAIN),
            || open_named_file(root.as_fd(), "docs/Guide.md", NamedFileAccess::Read),
        );
        assert_eq!(nested.unwrap_err(), Errno::AGAIN);
    }

    #[test]
    fn mount_evidence_must_come_from_procfs() {
        let dir = tempfile::tempdir().unwrap();
        let root = root_dir(&dir);
        assert_eq!(
            proc_directory(dir.path().to_str().unwrap()).unwrap_err(),
            Errno::OPNOTSUPP
        );
        std::fs::write(
            dir.path().join(root.as_raw_fd().to_string()),
            b"mnt_id:\t7\n",
        )
        .unwrap();
        assert_eq!(mount_id(root.as_fd(), root.as_fd()), Err(Errno::OPNOTSUPP));
    }

    #[test]
    fn mount_proof_rejects_a_foreign_mount() {
        let dir = tempfile::tempdir().unwrap();
        let root = root_dir(&dir);
        let proc = proc_directory("/proc/thread-self/fd").unwrap();
        assert_eq!(
            require_same_mount(root.as_fd(), proc.as_fd()),
            Err(Errno::XDEV)
        );
    }

    #[test]
    fn fallback_rejects_a_regular_bind_mount_on_the_same_device() {
        const ROOT: &str = "EIDNARA_TEST_NAMED_FILE_MOUNT_ROOT";
        if let Some(root) = std::env::var_os(ROOT) {
            let root = fs::open(
                std::path::Path::new(&root),
                OFlags::PATH | OFlags::DIRECTORY | OFlags::CLOEXEC,
                Mode::empty(),
            )
            .unwrap();
            let pinned = fs::openat(
                &root,
                "Mounted.md",
                NamedFileAccess::Metadata.flags(),
                Mode::empty(),
            )
            .unwrap();
            let mounted = fs::fstat(&pinned).unwrap();
            assert_eq!(
                FileType::from_raw_mode(mounted.st_mode),
                FileType::RegularFile
            );
            assert_eq!(fs::fstat(&root).unwrap().st_dev, mounted.st_dev);
            let info = proc_directory("/proc/thread-self/fdinfo").unwrap();
            assert_ne!(
                mount_id(info.as_fd(), root.as_fd()).unwrap(),
                mount_id(info.as_fd(), pinned.as_fd()).unwrap()
            );
            for access in [NamedFileAccess::Metadata, NamedFileAccess::Read] {
                assert!(open_named_file_without_openat2(root.as_fd(), "Source.md", access).is_ok());
                assert_eq!(
                    open_named_file_without_openat2(root.as_fd(), "Mounted.md", access)
                        .unwrap_err(),
                    Errno::XDEV
                );
            }
            return;
        }

        let probe = std::process::Command::new("unshare")
            .args(["-Urm", "true"])
            .output();
        if !probe.is_ok_and(|run| run.status.success()) {
            eprintln!("same-device bind test needs an unprivileged user and mount namespace");
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("Source.md"), b"Release notes.\n").unwrap();
        std::fs::write(dir.path().join("Mounted.md"), b"").unwrap();
        let run = std::process::Command::new("unshare")
            .args(["-Urm", "sh", "-ec", r#"mount --bind "$1/Source.md" "$1/Mounted.md"
exec "$2" --exact confined_path::tests::fallback_rejects_a_regular_bind_mount_on_the_same_device --nocapture"#, "mount-fixture"])
            .arg(dir.path())
            .arg(std::env::current_exe().unwrap())
            .env(ROOT, dir.path())
            .output()
            .unwrap();
        assert!(
            run.status.success(),
            "{}\n{}",
            String::from_utf8_lossy(&run.stdout),
            String::from_utf8_lossy(&run.stderr)
        );
        // Do not interpret an unmatched test filter as a successful child exercise.
        assert!(String::from_utf8_lossy(&run.stdout).contains("1 passed"));
    }

    #[test]
    fn fallback_reads_the_pinned_inode_when_the_name_changes() {
        let dir = tempfile::tempdir().unwrap();
        let root = root_dir(&dir);
        let path = dir.path().join("Guide.md");
        std::fs::write(&path, b"original").unwrap();
        let fd = open_root_file(
            root.as_fd(),
            "Guide.md",
            NamedFileAccess::Read,
            |root, file| {
                require_same_mount(root, file)?;
                std::fs::rename(&path, dir.path().join("previous.md")).unwrap();
                std::fs::write(&path, b"replacement").unwrap();
                Ok(())
            },
        )
        .unwrap();
        let mut read = String::new();
        std::fs::File::from(fd).read_to_string(&mut read).unwrap();
        assert_eq!(read, "original");
    }

    #[test]
    fn mount_id_must_be_present_and_unambiguous() {
        assert_eq!(parse_mount_id("pos:\t0\nmnt_id:\t37\nino:\t42\n"), Some(37));
        for info in [
            "",
            "ino:\t37\n",
            "mnt_id:\t0\n",
            "mnt_id:\tbad\n",
            "mnt_id:\t7\nmnt_id:\t8\n",
        ] {
            assert_eq!(parse_mount_id(info), None, "{info:?}");
        }
    }

    #[test]
    fn opens_resolve_with_every_confinement_flag() {
        assert_eq!(
            RESOLVE,
            ResolveFlags::BENEATH
                | ResolveFlags::NO_SYMLINKS
                | ResolveFlags::NO_MAGICLINKS
                | ResolveFlags::NO_XDEV
        );
    }
}
