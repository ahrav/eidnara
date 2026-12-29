//! The network settings of the user that the daemon's children take: the proxy variables and a
//! file of certificates beside the usual roots.
//!
//! The launcher receives them beside the credentials, from the environment the user's harness was
//! started with. Two children get them: the harness that makes a model call, and the AWS helper.
//! The daemon's own loopback traffic reads none of them, and they are no part of a credential
//! claim or of the selection on disk.
//!
//! A proxy's address can hold a password. So [`NetworkSettings`] prints names alone, and
//! [`NetworkSettings::report`] gives names and fixed reasons.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

/// The proxy variables in both cases. They are handed on as they stand, so each harness applies
/// its own order to them.
pub const PROXY_VARIABLES: [&str; 8] = [
    "HTTPS_PROXY",
    "https_proxy",
    "HTTP_PROXY",
    "http_proxy",
    "ALL_PROXY",
    "all_proxy",
    "NO_PROXY",
    "no_proxy",
];

/// The variable that names a file of certificates to trust beside the usual roots.
pub const EXTRA_CA_VARIABLE: &str = "NODE_EXTRA_CA_CERTS";

/// The most bytes in a proxy address or certificate path.
pub const MAX_VALUE_BYTES: usize = 4 * 1024;
const MAX_BYPASS_BYTES: usize = 16 * 1024;

/// The most bytes of the certificates a child is told to trust, which leaves room for them in a
/// helper request.
pub const MAX_CERTIFICATE_BYTES: usize = 512 * 1024;

/// The member of the component's health metrics that holds [`NetworkSettings::report`].
pub const NETWORK_KEY: &str = "network";

/// Why a setting of the user reaches no child.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LeftOut {
    /// The value or certificate path exceeds its bound (16 KiB for a bypass list, 4 KiB otherwise).
    ValueTooLong,
    /// The path of the certificates is not absolute.
    PathNotAbsolute,
    FileMissing,
    FileUnreadable,
    /// The file, or the copy of its certificates, is longer than [`MAX_CERTIFICATE_BYTES`].
    FileTooLarge,
    /// The file holds no certificate that parses.
    NotCertificates,
    /// The daemon's private copy is not there: it could not be written, or it was removed.
    CopyFailed,
    /// The settings do not fit a start envelope beside the rest of it.
    NoRoom,
}

/// The settings as both start envelopes carry them.
#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NetworkSettings {
    /// Values of [`PROXY_VARIABLES`].
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub variables: BTreeMap<String, String>,
    /// The file of certificates: the user's own on the way to the daemon, and the daemon's private
    /// copy of its certificates on the way to its children.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra_ca_file: Option<PathBuf>,
    /// The settings that were left out, by name.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub left_out: BTreeMap<String, LeftOut>,
}

impl std::fmt::Debug for NetworkSettings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NetworkSettings")
            .field("taken", &self.taken())
            .field("left_out", &self.left_out)
            .finish()
    }
}

impl NetworkSettings {
    pub fn is_empty(&self) -> bool {
        self == &Self::default()
    }

    /// Refuses a name outside the closed set, a name that is both taken and left out, an oversized
    /// value, one with a NUL, and a path that is relative or oversized. The sender
    /// leaves out what does not fit, so a refusal here speaks of the sender and not of the user's
    /// settings.
    pub fn validate(&self) -> Result<(), &'static str> {
        for (name, value) in &self.variables {
            if !PROXY_VARIABLES.contains(&name.as_str()) {
                return Err("network settings name an unsupported variable");
            }
            let limit = if matches!(name.as_str(), "NO_PROXY" | "no_proxy") {
                MAX_BYPASS_BYTES
            } else {
                MAX_VALUE_BYTES
            };
            if value.len() > limit || value.contains('\0') {
                return Err("network settings hold an invalid value");
            }
        }
        if let Some(file) = &self.extra_ca_file
            && !file.is_absolute()
        {
            return Err("network settings name a relative certificate file");
        }
        if let Some(file) = &self.extra_ca_file
            && file.as_os_str().len() > MAX_VALUE_BYTES
        {
            return Err("network settings name a certificate file by an oversized path");
        }
        let taken = self.taken();
        if self
            .left_out
            .keys()
            .any(|name| !is_known(name) || taken.contains(&name.as_str()))
        {
            return Err("network settings leave out an unsupported variable");
        }
        Ok(())
    }

    fn taken(&self) -> Vec<&str> {
        let file = self.extra_ca_file.as_ref().map(|_| EXTRA_CA_VARIABLE);
        self.variables
            .keys()
            .map(String::as_str)
            .chain(file)
            .collect()
    }

    /// The same settings with each one left out for want of room in a start envelope.
    #[must_use]
    pub fn without_room(&self) -> Self {
        let mut left_out = self.left_out.clone();
        for name in self.taken() {
            left_out.insert(name.to_owned(), LeftOut::NoRoom);
        }
        Self {
            left_out,
            ..Self::default()
        }
    }

    /// The variables a model child gets.
    pub fn child_env(&self) -> impl Iterator<Item = (OsString, OsString)> + '_ {
        let file = self
            .extra_ca_file
            .iter()
            .filter(|file| copy_is_file(file.as_path()))
            .map(|file| (EXTRA_CA_VARIABLE.into(), file.clone().into_os_string()));
        self.variables
            .iter()
            .map(|(name, value)| (name.into(), value.into()))
            .chain(file)
    }

    /// Which nonempty settings the children get now and which were left out, by name.
    pub fn report(&self) -> serde_json::Value {
        let (mut taken, mut left_out) = (self.taken(), self.left_out.clone());
        taken.retain(|name| {
            self.variables
                .get(*name)
                .is_none_or(|value| !value.is_empty())
        });
        if self
            .extra_ca_file
            .as_ref()
            .is_some_and(|copy| !copy_is_file(copy))
        {
            taken.retain(|name| *name != EXTRA_CA_VARIABLE);
            left_out.insert(EXTRA_CA_VARIABLE.to_owned(), LeftOut::CopyFailed);
        }
        serde_json::json!({ "taken": taken, "left_out": left_out })
    }

    /// What the AWS helper gets, or `None` of nothing. It makes HTTPS requests alone. Of two names
    /// that differ in case the lower one goes first, as Pi and Bun read them. The exception list is
    /// rewritten for the helper's client: commas and blanks separate entries, a port of 443 is the
    /// host, another port falls out, and `*.name` and `*name` become `.name`.
    ///
    /// Reads the certificate file once, through the descriptor it opened. One that is gone, a link,
    /// or no longer text is left out, so the helper trusts the usual roots, as a model child whose
    /// file is gone does. The children still open the path themselves.
    pub fn helper(&self) -> Option<HelperNetwork> {
        let first = |names: [&str; 2]| {
            let value = names
                .iter()
                .find_map(|name| self.variables.get(*name).filter(|value| !value.is_empty()));
            value.map(|value| Zeroizing::new(value.clone()))
        };
        let certificates = self.extra_ca_file.as_deref().and_then(read_copy);
        let network = HelperNetwork {
            proxy: first(["https_proxy", "HTTPS_PROXY"])
                .or_else(|| first(["all_proxy", "ALL_PROXY"])),
            no_proxy: first(["no_proxy", "NO_PROXY"])
                .map(|list| Zeroizing::new(https_exceptions(&list))),
            certificates,
        };
        (network.proxy.is_some() || network.certificates.is_some()).then_some(network)
    }
}

/// The exceptions for the helper's requests, which all go to host names on port 443, in the form
/// its client matches. A bare `*` and `*:443` exempt every host.
fn https_exceptions(list: &str) -> String {
    list.split(|c: char| c == ',' || c.is_whitespace())
        .filter(|entry| !entry.is_empty())
        .filter_map(|entry| {
            let host = match entry.rsplit_once(':') {
                Some((host, "443")) => host,
                Some(_) => return None,
                None => entry,
            };
            if host.is_empty() {
                return None;
            }
            // Pi compares without case. The helper's client does not, so each entry is lowered.
            let host = host.to_lowercase();
            if host == "*" {
                return Some("*".to_owned());
            }
            if let Some(rest) = host.strip_prefix('*') {
                let rest = rest.strip_prefix('.').unwrap_or(rest);
                return (!rest.is_empty()).then(|| format!(".{rest}"));
            }
            Some(host.to_owned())
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// One open: no link, a regular file, and the byte bound on that descriptor.
fn read_copy(file: &std::path::Path) -> Option<String> {
    use std::io::Read as _;
    use std::os::unix::fs::OpenOptionsExt as _;
    let opened = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC)
        .open(file)
        .ok()?;
    if !opened.metadata().ok()?.is_file() {
        return None;
    }
    let mut text = String::new();
    let cap = MAX_CERTIFICATE_BYTES as u64 + 1;
    opened.take(cap).read_to_string(&mut text).ok()?;
    (text.len() <= MAX_CERTIFICATE_BYTES).then_some(text)
}

/// A copy that is a link, or not a regular file, is one that could not be written for this daemon.
fn copy_is_file(file: &std::path::Path) -> bool {
    std::fs::symlink_metadata(file).is_ok_and(|metadata| metadata.is_file())
}

/// `block` as a status answer may hold it: a [`NetworkSettings::report`] of known names and
/// reasons, or `None` of anything else.
pub fn sanitize(block: &serde_json::Value) -> Option<serde_json::Value> {
    #[derive(Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Report {
        taken: Vec<String>,
        left_out: BTreeMap<String, LeftOut>,
    }
    let report = Report::deserialize(block).ok()?;
    let mut names = report.taken.iter().chain(report.left_out.keys());
    let known = names.all(|name| is_known(name));
    let bounded = report.taken.len() <= PROXY_VARIABLES.len() + 1;
    (known && bounded)
        .then(|| serde_json::to_value(report).ok())
        .flatten()
}

fn is_known(name: &str) -> bool {
    name == EXTRA_CA_VARIABLE || PROXY_VARIABLES.contains(&name)
}

/// The network settings in a request to the AWS helper.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HelperNetwork {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proxy: Option<Zeroizing<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub no_proxy: Option<Zeroizing<String>>,
    /// PEM certificates parsed by the serving daemon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub certificates: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    const ADDRESS: &str = "http://user:hunter-two@proxy.corp:3128";

    fn settings(variables: &[(&str, &str)]) -> NetworkSettings {
        NetworkSettings {
            variables: variables
                .iter()
                .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
                .collect(),
            ..NetworkSettings::default()
        }
    }

    #[test]
    fn a_model_child_gets_each_setting_as_it_stands() {
        let dir = tempfile::tempdir().unwrap();
        let copy = dir.path().join("extra-ca.pem");
        std::fs::write(&copy, "certificates").unwrap();
        let mut both = settings(&[("HTTPS_PROXY", ADDRESS), ("https_proxy", "http://other")]);
        both.extra_ca_file = Some(copy.clone());
        assert_eq!(both.validate(), Ok(()));
        let env: BTreeMap<OsString, OsString> = both.child_env().collect();
        let expected = [
            ("HTTPS_PROXY", ADDRESS),
            ("https_proxy", "http://other"),
            (EXTRA_CA_VARIABLE, copy.to_str().unwrap()),
        ];
        assert_eq!(
            env,
            expected
                .map(|(name, value)| (name.into(), value.into()))
                .into()
        );
        assert_eq!(NetworkSettings::default().child_env().count(), 0);
    }

    #[test]
    fn an_empty_proxy_value_is_forwarded_but_is_not_a_configured_proxy() {
        let network = settings(&[
            ("HTTPS_PROXY", ""),
            ("https_proxy", "http://proxy.invalid:3128"),
            ("NO_PROXY", ""),
        ]);
        assert_eq!(network.validate(), Ok(()));
        let child: BTreeMap<OsString, OsString> = network.child_env().collect();
        assert_eq!(
            child.get(&OsString::from("HTTPS_PROXY")),
            Some(&OsString::new())
        );
        assert_eq!(
            child.get(&OsString::from("NO_PROXY")),
            Some(&OsString::new())
        );
        assert_eq!(
            network.report()["taken"],
            serde_json::json!(["https_proxy"])
        );
        let selected = network.helper().and_then(|helper| helper.proxy);
        assert_eq!(
            selected.map(|value| value.to_string()),
            Some("http://proxy.invalid:3128".to_owned())
        );
        assert!(settings(&[("HTTPS_PROXY", "")]).helper().is_none());
    }

    #[test]
    fn neither_the_debug_form_nor_the_report_holds_a_value() {
        let mut network = settings(&[("HTTPS_PROXY", ADDRESS), ("NO_PROXY", "intern.corp")]);
        let dir = tempfile::tempdir().unwrap();
        let corp = dir.path().join("corp.pem");
        std::fs::write(&corp, "").unwrap();
        network.extra_ca_file = Some(corp.clone());
        network
            .left_out
            .insert("http_proxy".to_owned(), LeftOut::ValueTooLong);
        let report = network.report();
        assert_eq!(
            report,
            serde_json::json!({
                "taken": ["HTTPS_PROXY", "NO_PROXY", EXTRA_CA_VARIABLE],
                "left_out": { "http_proxy": "value_too_long" },
            })
        );
        assert_eq!(sanitize(&report), Some(report.clone()));
        std::fs::remove_file(&corp).unwrap();
        let without = network.report();
        assert_eq!(
            without["taken"],
            serde_json::json!(["HTTPS_PROXY", "NO_PROXY"])
        );
        assert_eq!(without["left_out"][EXTRA_CA_VARIABLE], "copy_failed");
        assert_eq!(sanitize(&without), Some(without.clone()));
        for (member, value) in [
            ("taken", serde_json::json!([ADDRESS])),
            ("taken", serde_json::json!(vec!["NO_PROXY"; 10])),
            ("left_out", serde_json::json!({ "NO_PROXY": ADDRESS })),
            ("left_out", serde_json::json!({ "PATH": "value_too_long" })),
            ("address", serde_json::json!(ADDRESS)),
        ] {
            let mut other = report.clone();
            other[member] = value;
            assert_eq!(sanitize(&other), None, "{other}");
        }
        assert_eq!(sanitize(&serde_json::Value::Null), None);
        for text in [format!("{network:?}"), report.to_string()] {
            for value in ["hunter-two", "proxy.corp", "intern.corp", "corp.pem"] {
                assert!(!text.contains(value), "{text}");
            }
        }
    }

    #[test]
    fn only_the_bypass_list_accepts_sixteen_kibibytes() {
        let at = "é".repeat(8_192);
        let over = format!("{at}x");
        for name in ["NO_PROXY", "no_proxy"] {
            assert_eq!(settings(&[(name, &at)]).validate(), Ok(()));
            assert!(settings(&[(name, &over)]).validate().is_err());
        }
        assert!(settings(&[("HTTPS_PROXY", &at)]).validate().is_err());
    }

    #[test]
    fn a_sender_that_breaks_the_form_is_refused() {
        let long = "x".repeat(MAX_VALUE_BYTES + 1);
        for (name, value) in [
            ("NODE_TLS_REJECT_UNAUTHORIZED", "0"),
            ("NODE_OPTIONS", "--require x"),
            (EXTRA_CA_VARIABLE, "/a"),
            ("HTTPS_PROXY", "a\0b"),
            ("HTTPS_PROXY", &long),
        ] {
            assert!(settings(&[(name, value)]).validate().is_err(), "{name}");
        }
        for file in ["corp.pem", &format!("/{long}")] {
            let settings = NetworkSettings {
                extra_ca_file: Some(file.into()),
                ..NetworkSettings::default()
            };
            assert!(settings.validate().is_err());
        }
        for name in ["PATH", "HTTPS_PROXY"] {
            let mut left = settings(&[("HTTPS_PROXY", ADDRESS)]);
            left.left_out.insert(name.to_owned(), LeftOut::ValueTooLong);
            assert!(left.validate().is_err(), "{name}");
        }
    }

    #[test]
    fn the_helper_takes_the_proxy_for_https_and_the_certificates() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("extra-ca.pem");
        std::fs::write(&file, "certificates").unwrap();
        let of = |variables: &[(&str, &str)], file: Option<&PathBuf>| {
            let network = NetworkSettings {
                extra_ca_file: file.cloned(),
                ..settings(variables)
            };
            network.helper().map(|network| {
                let text = |value: Option<Zeroizing<String>>| value.map(|text| text.to_string());
                (
                    text(network.proxy),
                    text(network.no_proxy),
                    network.certificates,
                )
            })
        };
        let some = |text: &str| Some(text.to_owned());

        // A plain HTTP proxy is no proxy for the helper's requests, and an exception alone is none.
        assert_eq!(of(&[("HTTP_PROXY", "a"), ("NO_PROXY", "b")], None), None);
        assert_eq!(
            of(
                &[
                    ("https_proxy", "low"),
                    ("HTTPS_PROXY", "up"),
                    ("ALL_PROXY", "all")
                ],
                None
            ),
            Some((some("low"), None, None))
        );
        assert_eq!(
            of(&[("all_proxy", "all"), ("no_proxy", "b")], Some(&file)),
            Some((some("all"), some("b"), some("certificates")))
        );
        // A file that went after the start leaves the usual roots.
        std::fs::remove_file(&file).unwrap();
        assert_eq!(of(&[], Some(&file)), None);
    }

    #[test]
    fn exceptions_take_the_form_the_helper_matches() {
        assert_eq!(
            https_exceptions("*.amazonaws.com *corp:443 host:8443, plain sts.amazonaws.com:443"),
            ".amazonaws.com,.corp,plain,sts.amazonaws.com"
        );
        assert_eq!(https_exceptions("* *:443"), "*,*");
        assert_eq!(
            https_exceptions("*.Amazonaws.COM STS.AMAZONAWS.COM:443"),
            ".amazonaws.com,sts.amazonaws.com"
        );
        let listed = settings(&[
            ("https_proxy", "http://proxy.corp"),
            ("no_proxy", "sts.amazonaws.com:443"),
        ]);
        let helper = listed.helper().unwrap();
        assert_eq!(helper.no_proxy.unwrap().as_str(), "sts.amazonaws.com");
    }
}
