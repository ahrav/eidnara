//! A host's pointer to a record of its own (issue #2435; `docs/host-wire-protocol.md`, Section 7.22): what the store
//! keeps of one, and what is left of it behind a newer hand-in, a retirement and a project's delete.
//!
//! Every key and every field is made up. A scan for a word looks for it in clear, in base64 and in hexadecimal under the
//! test's own data root, and each scan that must find nothing stands beside one that found the word.

use std::collections::BTreeSet;
use std::path::Path;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD_NO_PAD;
use daemon::kernel_route_fixtures::{
    decision_spec_in_domain, ensure_domain, ensure_route_scope, intent, read_request,
};
use host_runtime::RouteHandle;
use serde_json::{Value, json};

use super::delete::{bind_as, delete};
use super::scene::*;
use super::support::data_files::holding;
use super::support::kernel_daemon::{
    KernelDaemon, SESSION, commit_request, object_ids, retire_decision, state_kind,
};

/// `word` in clear, in hexadecimal of either case, and in base64 at each of its three places in a group of three bytes,
/// less the characters that a neighbour of the word shares.
fn forms(word: &str) -> [String; 6] {
    let hex = |byte: u8| format!("{byte:02x}");
    let hex: String = word.bytes().map(hex).collect();
    let base64 = |ahead: usize| {
        let bytes = ["\0".repeat(ahead).as_bytes(), word.as_bytes()].concat();
        let encoded = STANDARD_NO_PAD.encode(&bytes);
        encoded[(8 * ahead).div_ceil(6)..8 * bytes.len() / 6].to_owned()
    };
    let capitals = hex.to_uppercase();
    [
        word.to_owned(),
        hex,
        capitals,
        base64(0),
        base64(1),
        base64(2),
    ]
}

/// The files and names under `root` that hold a form of one of `words`, each with the word.
fn places(root: &Path, words: &[&str]) -> BTreeSet<(String, String)> {
    let forms: Vec<_> = (words.iter())
        .flat_map(|word| forms(word).map(|form| (*word, form)))
        .collect();
    let needles: Vec<_> = forms.iter().map(|(_, form)| form.as_str()).collect();
    (forms.iter().zip(holding(root, &needles)))
        .flat_map(|((word, _), files)| files.into_iter().map(|file| (file, (*word).to_owned())))
        .collect()
}

/// Asserts that the Kernel's file or its log holds each word, so that a later scan could find it.
fn assert_stands(root: &Path, words: &[&str]) {
    let places = places(root, words);
    for word in words {
        let of_the_store = |(file, held): &(String, String)| {
            held == word && [KERNEL_STORE, KERNEL_LOG].contains(&file.as_str())
        };
        assert!(places.iter().any(of_the_store), "{word} in {places:?}");
    }
}

/// The answer to a matching page of `domain` for `query` on `route`.
async fn page(daemon: &KernelDaemon, route: RouteHandle, domain: &str, query: &str) -> Value {
    let mut request = read_request(daemon.project(), SESSION, "explicit_search", None);
    request["matching"] = json!(query);
    request["decisions_of"] = json!(domain);
    let answer = daemon.call_on(route, request).await;
    assert_eq!(state_kind(&answer), "available", "{answer}");
    answer
}

async fn send(daemon: &KernelDaemon, route: RouteHandle, key: &str, operation: Value) -> Value {
    let request = commit_request(daemon.project(), key, key, vec![operation]);
    daemon.call_on(route, request).await
}

async fn alice(daemon: &KernelDaemon) -> RouteHandle {
    bind_as(daemon, 8, daemon.project(), "test", SESSION, Some("alice")).await
}

/// The scan finds a word in each form that it looks for. The forms are of `printf 'xxlanternquay' | base64` and
/// `printf 'lanternquay' | xxd -p`, with no `x`, one and two ahead of the word.
#[test]
fn the_scan_finds_a_word_in_each_form() {
    let root = tempfile::tempdir().unwrap();
    for (name, text) in [
        ("clear", "a lanternquay b"),
        ("hex", "6c616e7465726e71756179"),
        ("capitals", "6C616E7465726E71756179"),
        ("base64-0", "bGFudGVybnF1YXk="),
        ("base64-1", "eGxhbnRlcm5xdWF5"),
        ("base64-2", "eHhsYW50ZXJucXVheQ=="),
        ("none", "lantern quay"),
    ] {
        std::fs::write(root.path().join(name), text).unwrap();
    }
    let found = places(root.path(), &["lanternquay"]);
    let found: Vec<_> = found.iter().map(|(file, _)| file.as_str()).collect();
    let forms = ["base64-0", "base64-1", "base64-2", "capitals", "clear"];
    assert_eq!(found, [&forms[..], &["hex"]].concat());
}

/// Why a reference has operations of its own: a decision of any domain that `retire_decision` retired stands under the
/// data root with its words, and a project's delete takes them. A matching page serves the domain that it names, one of
/// the daemon's own among them.
#[tokio::test]
async fn a_retired_decision_keeps_its_words_until_the_delete() {
    let daemon = KernelDaemon::start().await;
    let (root, alice) = (daemon.data_home(), alice(&daemon).await);
    let words = ["lanternquay", "cobaltmooring"];
    let mut row = json!({"op": "insert_decision", "spec": spec("pointer", 1, words[0], words[1])});
    row["spec"]["domain_id"] = json!("a-tests-own");
    row["spec"]["principal_only"] = json!(true);
    let written = send(&daemon, alice, "write", row).await;
    assert_eq!(state_kind(&written), "available", "{written}");
    let served = page(&daemon, alice, "a-tests-own", "cobaltmooring").await;
    assert_eq!(object_ids(&served), ["pointer"]);
    let own = daemon.store().commit(intent("own"), |envelope| {
        let (_, scope) = ensure_route_scope(envelope, daemon.project())?;
        ensure_domain(envelope, "named-files")?;
        let spec = decision_spec_in_domain("file", &scope, "named-files", "record", "ambertiller");
        envelope.insert_decision(spec)?;
        daemon::kernel_route_fixtures::verify_decision(envelope, "file")?;
        Ok(String::new())
    });
    own.unwrap();
    let served = page(&daemon, alice, "named-files", "ambertiller").await;
    assert_eq!(object_ids(&served), ["file"]);

    let retired = send(&daemon, alice, "retire", retire_decision("pointer")).await;
    assert_eq!(state_kind(&retired), "available", "{retired}");
    assert_stands(root, &words);
    let deleted = send(&daemon, alice, "delete", delete()).await;
    assert_eq!(erased(&deleted), &done());
    assert_eq!(places(root, &words), BTreeSet::new());
}
