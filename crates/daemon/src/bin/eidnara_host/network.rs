//! The daemon's private copy of the certificates that the user trusts beside the usual roots.
//!
//! The user's harness names them by a path (`NODE_EXTRA_CA_CERTS`). The daemon outlives that
//! harness, and the path alone would let a later change of the file change whom the daemon's
//! children trust. So a fresh daemon takes the certificates, and its children get its copy. A
//! renewed certificate takes the next start.
//!
//! Two daemons can begin at once, where a launcher was killed. So each holds its certificates in
//! memory under a name of its own, and writes them only once it holds the instance. A file that
//! another daemon left, also one that cannot be removed, is named to no child of this one.

use std::io::{Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use host_runtime::model_execution::network::{
    EXTRA_CA_VARIABLE, LeftOut, MAX_CERTIFICATE_BYTES, NetworkSettings,
};
use rustls::RootCertStore;
use rustls::pki_types::CertificateDer;
use rustls::pki_types::pem::PemObject;

use crate::serve;

/// How long a start waits for the user's certificate file. A launcher gives up on a daemon that has not published within
/// ten seconds, and a network drive that hangs can hold a read for longer than that.
const READ_ANSWERS: Duration = Duration::from_secs(2);

/// The name of the copy that the daemon with this process id and this time of its start makes.
fn copy_name(pid: u32, begun_ns: u128) -> String {
    format!("extra-ca-{pid}-{begun_ns}.pem")
}

/// Whether `name` is one that [`copy_name`] gives. Any other file of the directory is not ours.
fn is_copy_name(name: &str) -> bool {
    let is_number = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    name.strip_prefix("extra-ca-")
        .and_then(|rest| rest.strip_suffix(".pem"))
        .and_then(|rest| rest.split_once('-'))
        .is_some_and(|(pid, begun)| is_number(pid) && is_number(begun))
}

/// The user's certificates and the file that this daemon alone names its children for them.
pub struct PrivateCopy {
    name: String,
    certificates: String,
}

/// Puts the path of this daemon's copy in the place of the user's certificate file and returns the
/// copy for [`place_copy`]. A file that cannot be used is left out with its reason, and the start
/// goes on: the children then trust the usual roots alone, until the daemon stops.
pub fn take_certificates(
    settings: &mut NetworkSettings,
    closure_root: &Path,
) -> Option<PrivateCopy> {
    take_within(settings, closure_root, READ_ANSWERS, read)
}

fn take_within(
    settings: &mut NetworkSettings,
    closure_root: &Path,
    limit: Duration,
    read: impl FnOnce(PathBuf) -> Result<Vec<u8>, LeftOut> + Send + 'static,
) -> Option<PrivateCopy> {
    let file = settings.extra_ca_file.take()?;
    // On a thread of its own, since no call ends an open or a read that a file system holds. What it brings behind the
    // limit is dropped, and its thread ends with the process at the latest.
    let (answer, answered) = std::sync::mpsc::channel();
    let bytes = std::thread::Builder::new()
        .name("certificate-read".to_owned())
        .spawn(move || answer.send(read(file)))
        .ok()
        .and_then(|_| answered.recv_timeout(limit).ok())
        .unwrap_or(Err(LeftOut::FileUnreadable));
    match bytes.and_then(|bytes| certificates_of(&bytes)) {
        Ok(certificates) => {
            let begun = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |since| since.as_nanos());
            let name = copy_name(std::process::id(), begun);
            settings.extra_ca_file = Some(closure_root.join(&name));
            Some(PrivateCopy { name, certificates })
        }
        Err(reason) => {
            settings
                .left_out
                .insert(EXTRA_CA_VARIABLE.to_owned(), reason);
            None
        }
    }
}

/// Runs `commit`, the daemon's own selection, and then places `own` as [`place_copy`] does. A start fails without the
/// selection and goes on without the copy, so the copy takes neither the time nor the room ahead of it.
pub fn commit_ahead_of_copy(
    commit: daemon::ConnectionKeyHook,
    own: Option<PrivateCopy>,
    closure_root: PathBuf,
) -> daemon::ConnectionKeyHook {
    Box::new(move |key, daemon| {
        commit(key, daemon)?;
        place_copy(own.as_ref(), &closure_root);
        Ok(())
    })
}

/// Writes `own` and removes the copies of other daemons. The caller holds the instance, so no other
/// daemon has children that read one. Nobody reads the copy once this daemon is gone, so no disk is
/// waited for. A write that fails leaves no file at the name, which the children take as no
/// certificates and [`NetworkSettings::report`] tells.
pub fn place_copy(own: Option<&PrivateCopy>, closure_root: &Path) {
    let entries = std::fs::read_dir(closure_root);
    for entry in entries.into_iter().flatten().flatten() {
        let name = entry.file_name();
        let is_copy = name.to_str().is_some_and(is_copy_name);
        if is_copy && own.is_none_or(|own| name != own.name.as_str()) {
            let _ = std::fs::remove_file(entry.path());
        }
    }
    let Some(own) = own else { return };
    if let Err(reason) =
        serve::promote_private_file(closure_root, &own.name, own.certificates.as_bytes(), false)
    {
        let _ = writeln!(
            std::io::stderr(),
            "eidnara-host serve: the copy of the user's certificates: {reason}"
        );
    }
}

fn read(file: PathBuf) -> Result<Vec<u8>, LeftOut> {
    // A link is followed, since distributions keep their certificates behind links. `O_NONBLOCK`
    // keeps a FIFO at the path from holding the start.
    let opened = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_CLOEXEC)
        .open(file)
        .map_err(|error| match error.kind() {
            std::io::ErrorKind::NotFound => LeftOut::FileMissing,
            _ => LeftOut::FileUnreadable,
        })?;
    if !opened.metadata().is_ok_and(|metadata| metadata.is_file()) {
        return Err(LeftOut::FileUnreadable);
    }
    let mut bytes = Vec::new();
    opened
        .take(MAX_CERTIFICATE_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| LeftOut::FileUnreadable)?;
    if bytes.len() > MAX_CERTIFICATE_BYTES {
        return Err(LeftOut::FileTooLarge);
    }
    Ok(bytes)
}

/// The certificates of a PEM file and nothing else of it, as PEM: a private key or a comment
/// beside them stays behind. One that does not parse as a trust anchor stays behind too, because
/// the AWS helper's client ends the process on it.
fn certificates_of(bytes: &[u8]) -> Result<String, LeftOut> {
    let mut roots = RootCertStore::empty();
    let mut pem = String::new();
    for certificate in CertificateDer::pem_slice_iter(bytes).flatten() {
        let body = STANDARD.encode(&certificate);
        if roots.add(certificate).is_err() {
            continue;
        }
        pem.push_str("-----BEGIN CERTIFICATE-----\n");
        let mut rest = body.as_str();
        while !rest.is_empty() {
            let (line, behind) = rest.split_at(rest.len().min(64));
            pem.push_str(line);
            pem.push('\n');
            rest = behind;
        }
        pem.push_str("-----END CERTIFICATE-----\n");
    }
    if pem.is_empty() {
        return Err(LeftOut::NotCertificates);
    }
    // A file of long lines grows here, and the AWS helper takes no copy above the bound.
    if pem.len() > MAX_CERTIFICATE_BYTES {
        return Err(LeftOut::FileTooLarge);
    }
    Ok(pem)
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    fn certificate(name: &str) -> (String, String) {
        let made = rcgen::generate_simple_self_signed(vec![name.to_owned()]).unwrap();
        (made.cert.pem(), made.signing_key.serialize_pem())
    }

    fn der(pem: &str) -> Vec<CertificateDer<'static>> {
        CertificateDer::pem_slice_iter(pem.as_bytes())
            .collect::<Result<_, _>>()
            .unwrap()
    }

    /// A data directory with the closure root that every start opens ahead of the copy.
    fn data_dir() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        host_runtime::harness_closure::HarnessClosureStore::open(&serve::closure_root(dir.path()))
            .unwrap();
        dir
    }

    fn settings(file: &Path) -> NetworkSettings {
        NetworkSettings {
            extra_ca_file: Some(file.to_owned()),
            ..NetworkSettings::default()
        }
    }

    /// The children trust what the file held when the daemon started, whatever becomes of it.
    #[test]
    fn a_start_copies_the_certificates_and_nothing_else_of_the_file() {
        let data = data_dir();
        let root = serve::closure_root(data.path());
        let (first, key) = certificate("one.corp");
        let (second, _) = certificate("two.corp");
        let file = data.path().join("corp.pem");
        std::fs::write(&file, format!("# our roots\n{first}{key}{second}")).unwrap();
        let link = data.path().join("link.pem");
        std::os::unix::fs::symlink(&file, &link).unwrap();

        let mut kept = settings(&link);
        let taken = take_certificates(&mut kept, &root);
        assert!(kept.left_out.is_empty(), "{kept:?}");
        let copy = kept.extra_ca_file.unwrap();
        assert!(copy.starts_with(&root));
        std::fs::write(&file, "changed").unwrap();
        place_copy(taken.as_ref(), &root);
        let text = std::fs::read_to_string(&copy).unwrap();
        assert_eq!(der(&text), der(&format!("{first}{second}")));
        assert!(!text.contains("PRIVATE") && !text.contains("our roots"));
        let mode = std::fs::metadata(&copy).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);

        // A daemon without the setting leaves no copy behind.
        let mut none = NetworkSettings::default();
        let taken = take_certificates(&mut none, &root);
        assert!(none.is_empty());
        place_copy(taken.as_ref(), &root);
        assert!(!copy.exists());
    }

    /// Two daemons can begin at once, and either can take the instance, also a second time. What the other one brought
    /// is in no file until then, and the one that holds the instance has its own.
    #[test]
    fn the_copy_is_that_of_the_daemon_that_holds_the_instance() {
        let data = data_dir();
        let root = serve::closure_root(data.path());
        let file = data.path().join("corp.pem");
        let begin = |name: &str| {
            let (pem, _) = certificate(name);
            std::fs::write(&file, &pem).unwrap();
            let mut kept = settings(&file);
            let taken = take_certificates(&mut kept, &root);
            (kept.extra_ca_file.unwrap(), taken, der(&pem))
        };
        // The user's own file can stand in this directory as well, under a like name.
        let theirs = root.join("extra-ca-corp.pem");
        std::fs::write(&theirs, "theirs").unwrap();
        let first = begin("one.corp");
        let second = begin("two.corp");
        assert_ne!(first.0, second.0);
        assert!(!first.0.exists() && !second.0.exists());
        for (own, other) in [(&first, &second), (&second, &first), (&first, &second)] {
            place_copy(own.1.as_ref(), &root);
            assert_eq!(der(&std::fs::read_to_string(&own.0).unwrap()), own.2);
            assert!(!other.0.exists());
        }
        assert!(file.exists() && theirs.exists(), "only copies go");
    }

    /// A copy that cannot be written stops no start, and the report says so in the place of the certificates. One of an
    /// earlier daemon that cannot be removed is named to nobody.
    #[test]
    fn a_copy_that_cannot_be_written_is_told_and_an_earlier_one_is_never_taken_for_it() {
        let data = data_dir();
        let root = serve::closure_root(data.path());
        let (pem, _) = certificate("one.corp");
        let file = data.path().join("corp.pem");
        std::fs::write(&file, pem).unwrap();
        // A directory can neither be removed as a file nor replaced by one.
        let earlier = root.join("extra-ca-1-1.pem");
        std::fs::create_dir(&earlier).unwrap();
        for is_blocked in [false, true] {
            let mut kept = settings(&file);
            let taken = take_certificates(&mut kept, &root);
            let own = kept.extra_ca_file.clone().unwrap();
            assert_ne!(own, earlier);
            if is_blocked {
                std::fs::create_dir(&own).unwrap();
            }
            place_copy(taken.as_ref(), &root);
            let told = if is_blocked {
                serde_json::json!({ "taken": [], "left_out": { EXTRA_CA_VARIABLE: "copy_failed" } })
            } else {
                serde_json::json!({ "taken": [EXTRA_CA_VARIABLE], "left_out": {} })
            };
            assert_eq!(kept.report(), told);
            assert_eq!(kept.helper().is_some(), !is_blocked);
        }
    }

    /// A network drive that hangs holds a read for as long as it likes. The start goes on without the certificates, and
    /// what the read brings later changes nothing.
    #[test]
    fn a_read_that_hangs_leaves_the_certificates_out_and_brings_nothing_later() {
        let data = data_dir();
        let root = serve::closure_root(data.path());
        let (pem, _) = certificate("one.corp");
        let (release, held) = std::sync::mpsc::channel::<()>();
        let (ended, end) = std::sync::mpsc::channel();
        let mut kept = settings(&data.path().join("corp.pem"));
        let begun = std::time::Instant::now();
        let taken = take_within(&mut kept, &root, Duration::from_millis(50), move |_| {
            let _ = held.recv();
            ended.send(()).unwrap();
            Ok(pem.into_bytes())
        });
        assert!(begun.elapsed() < Duration::from_secs(5));
        let left_out = |kept: &NetworkSettings| {
            assert_eq!(kept.extra_ca_file, None);
            assert_eq!(
                kept.left_out.get(EXTRA_CA_VARIABLE),
                Some(&LeftOut::FileUnreadable)
            );
        };
        assert!(taken.is_none());
        left_out(&kept);
        release.send(()).unwrap();
        end.recv().unwrap();
        place_copy(taken.as_ref(), &root);
        left_out(&kept);
        let copies = std::fs::read_dir(&root).unwrap().flatten();
        assert!(
            !copies
                .map(|entry| entry.file_name())
                .any(|name| is_copy_name(name.to_str().unwrap()))
        );
    }

    /// The selection is what a start cannot do without, so it is on the disk ahead of the copy, and a start that fails on
    /// it leaves no copy.
    #[test]
    fn the_selection_is_committed_ahead_of_the_copy() {
        for commits in [true, false] {
            let data = data_dir();
            let root = serve::closure_root(data.path());
            let (pem, _) = certificate("one.corp");
            let file = data.path().join("corp.pem");
            std::fs::write(&file, pem).unwrap();
            let mut kept = settings(&file);
            let taken = take_certificates(&mut kept, &root);
            let copy = kept.extra_ca_file.unwrap();
            let ahead = copy.clone();
            let commit: daemon::ConnectionKeyHook = Box::new(move |_, _| {
                assert!(!ahead.exists());
                if commits { Ok(()) } else { Err("no room") }
            });
            let hook = commit_ahead_of_copy(commit, taken, root);
            assert_eq!(hook([0; 32], 1).is_ok(), commits);
            assert_eq!(copy.exists(), commits);
        }
    }

    /// The harness would trust such a copy and the AWS helper would not.
    #[test]
    fn a_copy_that_outgrows_the_bound_is_left_out() {
        let data = data_dir();
        let (pem, _) = certificate("one.corp");
        let body: String = pem.lines().filter(|line| !line.starts_with('-')).collect();
        let long_line = format!("-----BEGIN CERTIFICATE-----\n{body}\n-----END CERTIFICATE-----\n");
        let file = data.path().join("long-lines.pem");
        let text = long_line.repeat(MAX_CERTIFICATE_BYTES / long_line.len());
        std::fs::write(&file, text).unwrap();
        assert!(read(file.clone()).is_ok());

        let mut kept = settings(&file);
        assert!(take_certificates(&mut kept, &serve::closure_root(data.path())).is_none());
        assert_eq!(kept.extra_ca_file, None);
        assert_eq!(
            kept.left_out.get(EXTRA_CA_VARIABLE),
            Some(&LeftOut::FileTooLarge)
        );
    }

    /// A file that cannot be used stops no start and leaves the rest of the settings.
    #[test]
    fn a_file_that_cannot_be_used_is_left_out_with_its_reason() {
        let data = data_dir();
        let file = |name: &str, bytes: &[u8]| {
            let path = data.path().join(name);
            std::fs::write(&path, bytes).unwrap();
            path
        };
        let (_, key) = certificate("one.corp");
        let broken = "-----BEGIN CERTIFICATE-----\nAAAA\n-----END CERTIFICATE-----\n";
        for (path, reason) in [
            (data.path().join("absent.pem"), LeftOut::FileMissing),
            (data.path().to_owned(), LeftOut::FileUnreadable),
            (
                file("large.pem", &vec![b'#'; MAX_CERTIFICATE_BYTES + 1]),
                LeftOut::FileTooLarge,
            ),
            (file("key.pem", key.as_bytes()), LeftOut::NotCertificates),
            (
                file("broken.pem", broken.as_bytes()),
                LeftOut::NotCertificates,
            ),
        ] {
            let mut given = settings(&path);
            given
                .variables
                .insert("HTTPS_PROXY".to_owned(), "http://proxy.corp".to_owned());
            let mut kept = given.clone();
            assert!(take_certificates(&mut kept, &serve::closure_root(data.path())).is_none());
            assert_eq!(kept.extra_ca_file, None, "{path:?}");
            assert_eq!(
                kept.left_out.get(EXTRA_CA_VARIABLE),
                Some(&reason),
                "{path:?}"
            );
            assert_eq!(kept.variables, given.variables);
            assert_eq!(kept.validate(), Ok(()));
        }
    }
}
