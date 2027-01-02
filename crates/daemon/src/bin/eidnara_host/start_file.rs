//! What a login would hand its own daemon at a start, for a daemon that root starts under a user of its own.
//!
//! `eidnara daemon start-file` writes it, and any command of that login can. It says where the text of the login's sessions
//! goes, so root sees all of it ahead of the daemon, but for the value of a key.

use std::collections::BTreeMap;
use std::fs::OpenOptions;
use std::io::{Read, Write as _};
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::Path;

use serde_json::Value;

use crate::serve::LauncherEnvelope;
use crate::spawn::MAX_ENVELOPE_BYTES;

/// The member whose values are keys.
const KEYS: &str = "credentials";
/// It stands among the keys and is none: it says where the calls go.
const REGION: &str = "credentials.AWS_REGION";

/// Reads the login's file from `file` and writes `new`, the start that `laid` becomes by it: the person stays the one that
/// root has named. Returns the lines for root, one for each difference.
pub fn show(file: impl Read, laid: &Path, new: &Path) -> Result<Vec<String>, String> {
    let told = |path: &Path, error: std::io::Error| format!("{}: {error}", path.display());
    // What an earlier look left is not what root sees now, also where this one ends with a refusal.
    match std::fs::remove_file(new) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err(told(new, error)),
        _ => {}
    }
    let before = std::fs::File::open(laid).map_err(|error| told(laid, error))?;
    let before = read(before).map_err(|why| format!("{}: {why}", laid.display()))?;
    let mut after = read(file).map_err(|why| format!("the login's file: {why}"))?;
    if after.person.is_some() {
        return Err("the file names a person, whom root alone names: it is not taken".to_owned());
    }
    let lines = changes(&before, &after);
    after.person = before.person;
    after.validate()?;
    let text = serde_json::to_vec(&after).expect("an envelope that was read is written");
    // The file that holds keys is root's alone from its first byte on.
    let mut options = OpenOptions::new();
    let mut out = (options.write(true).create_new(true).mode(0o600).open(new))
        .map_err(|error| told(new, error))?;
    (out.write_all(&text).and_then(|()| out.sync_all())).map_err(|error| told(new, error))?;
    Ok(lines)
}

/// An error repeats nothing of what it read.
fn read(file: impl Read) -> Result<LauncherEnvelope, &'static str> {
    let mut bytes = Vec::new();
    let mut file = file.take(MAX_ENVELOPE_BYTES as u64 + 1);
    (file.read_to_end(&mut bytes)).map_err(|_| "it cannot be read")?;
    if bytes.len() > MAX_ENVELOPE_BYTES {
        return Err("it is too large for a start");
    }
    let envelope: LauncherEnvelope =
        serde_json::from_slice(&bytes).map_err(|_| "it is not what a start takes")?;
    envelope.validate()?;
    Ok(envelope)
}

/// Every value that differs, whole and with no character that a terminal acts on, and a key by its name alone. They come
/// from the members as they are written, so a member that this function does not know is shown as well.
fn changes(before: &LauncherEnvelope, after: &LauncherEnvelope) -> Vec<String> {
    let [before, after] = [before, after].map(|envelope| {
        let mut values = BTreeMap::new();
        let mut whole = serde_json::to_value(envelope).expect("an envelope is an object");
        whole
            .as_object_mut()
            .map(|members| members.remove("person"));
        collect("", &whole, &mut values);
        values
    });
    let names = before
        .keys()
        .chain(after.keys())
        .collect::<std::collections::BTreeSet<_>>();
    let line = |name: &String| {
        let is_key = name.starts_with(KEYS) && name != REGION;
        let shown = |value: &String| {
            if is_key {
                String::new()
            } else {
                format!(" {value}")
            }
        };
        match (before.get(name), after.get(name)) {
            (Some(was), Some(is)) if was == is => None,
            (Some(_), Some(_)) if is_key => Some(format!("changed {name}")),
            (Some(was), Some(is)) => Some(format!(
                "changed {name}{}, before it was{}",
                shown(is),
                shown(was)
            )),
            (None, Some(is)) => Some(format!("new     {name}{}", shown(is))),
            (was, _) => was.map(|was| format!("gone    {name}{}", shown(was))),
        }
    };
    names.into_iter().filter_map(line).collect()
}

fn collect(name: &str, value: &Value, values: &mut BTreeMap<String, String>) {
    match value {
        Value::Object(members) => {
            for (member, value) in members {
                let member = member.escape_debug();
                let name = if name.is_empty() {
                    member.to_string()
                } else {
                    format!("{name}.{member}")
                };
                collect(&name, value, values);
            }
        }
        Value::String(text) => drop(values.insert(name.to_owned(), format!("{text:?}"))),
        other => drop(values.insert(name.to_owned(), other.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAID: &str = r#"{"schema":2,"credentials":{"GEMINI_API_KEY":"old-secret","OPENAI_API_KEY":"same-secret"},
        "network":{"variables":{"HTTPS_PROXY":"http://before:1","NO_PROXY":"same.example"}},
        "person":{"uid":1000,"door":"/run/eidnara-ann/eidnara/run","homes":["/home/ann"]}}"#;

    fn shown(file: &str) -> (Result<Vec<String>, String>, Option<Value>) {
        let directory = tempfile::tempdir().unwrap();
        let (laid, new) = (directory.path().join("laid"), directory.path().join("new"));
        std::fs::write(&laid, LAID).unwrap();
        // What an earlier look left is no part of this one.
        std::fs::write(&new, "earlier").unwrap();
        let lines = show(file.as_bytes(), &laid, &new);
        assert_eq!(
            std::fs::read_to_string(&laid).unwrap(),
            LAID,
            "a look lays nothing"
        );
        let written = std::fs::read(&new).ok();
        let written = written.map(|text| serde_json::from_slice(&text).unwrap());
        if written.is_some() {
            use std::os::unix::fs::PermissionsExt as _;
            assert_eq!(
                std::fs::metadata(&new).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
        (lines, written)
    }

    #[test]
    fn root_sees_every_change_and_the_name_of_a_key_alone() {
        let region = r#"{"schema":2,"credentials":{"AWS_ACCESS_KEY_ID":"id-text","AWS_REGION":"eu-west-1","AWS_SECRET_ACCESS_KEY":"secret-text"}}"#;
        let lines = shown(region).0.unwrap();
        assert!(
            lines.contains(&r#"new     credentials.AWS_REGION "eu-west-1""#.to_owned()),
            "{lines:?}"
        );
        assert!(!lines.join("").contains("-text"), "{lines:?}");
        let (lines, written) = shown(
            r#"{"schema":2,
            "pi":{"manifest_sha256":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","source_roots":{"runtime":"/opt/node/bin"}},
            "credentials":{"ANTHROPIC_API_KEY":"new-secret","OPENAI_API_KEY":"same-secret"},
            "bedrock":{"endpoint":"https://a.example/"},
            "network":{"variables":{"HTTPS_PROXY":"http://after:2/\u001b[2K\u202e","NO_PROXY":"same.example"},"extra_ca_file":"/home/ann/ca.pem"}}"#,
        );
        let expected = [
            r#"new     bedrock.endpoint "https://a.example/""#,
            "new     credentials.ANTHROPIC_API_KEY",
            "gone    credentials.GEMINI_API_KEY",
            r#"new     network.extra_ca_file "/home/ann/ca.pem""#,
            r#"changed network.variables.HTTPS_PROXY "http://after:2/\u{1b}[2K\u{202e}", before it was "http://before:1""#,
            r#"new     pi.manifest_sha256 "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa""#,
            r#"new     pi.source_roots.runtime "/opt/node/bin""#,
        ];
        assert_eq!(lines.unwrap(), expected);
        // Root's person goes on, and all else is the login's.
        let written = written.unwrap();
        let laid: Value = serde_json::from_str(LAID).unwrap();
        assert_eq!(written["person"], laid["person"]);
        assert_eq!(written["credentials"]["ANTHROPIC_API_KEY"], "new-secret");
        assert_eq!(written["credentials"].as_object().unwrap().len(), 2);
    }

    #[test]
    fn a_changed_key_is_named_and_an_unchanged_file_shows_nothing() {
        let mut same: Value = serde_json::from_str(LAID).unwrap();
        same.as_object_mut().unwrap().remove("person");
        assert_eq!(shown(&same.to_string()).0.unwrap(), Vec::<String>::new());
        same["credentials"]["GEMINI_API_KEY"] = "another-secret".into();
        let lines = shown(&same.to_string()).0.unwrap();
        assert_eq!(lines, ["changed credentials.GEMINI_API_KEY"]);
    }

    #[test]
    fn a_file_that_names_a_person_or_is_no_start_lays_nothing_and_is_not_repeated() {
        let person = r#""person":{"uid":7,"door":"/run/x/eidnara/run","homes":["/"]}"#;
        for file in [
            format!(r#"{{"schema":2,{person}}}"#),
            r#"{"schema":2,"person":null}"#.to_owned(),
            r#"{"schema":2,"another":"secret-text"}"#.to_owned(),
            r#"{"schema":1}"#.to_owned(),
            r#"{"schema":2,"credentials":{"PATH":"secret-text"}}"#.to_owned(),
            "secret-text".to_owned(),
            String::new(),
            format!("{}{}", r#"{"schema":2}"#, " ".repeat(MAX_ENVELOPE_BYTES)),
        ] {
            let (lines, written) = shown(&file);
            let why = lines.unwrap_err();
            assert!(!why.contains("secret-text"), "{why}");
            assert_eq!(written, None, "{file:.60}");
        }
        assert!(
            shown(&format!(r#"{{"schema":2,{person}}}"#))
                .0
                .unwrap_err()
                .contains("a person")
        );
    }
}
