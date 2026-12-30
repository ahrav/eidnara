//! A host's pointer to a record of its own (`docs/host-wire-protocol.md`, Section 7.20): what the data root holds of one
//! behind each write, a retirement and a project's delete, and who is served it. The words of the tests are made up. Each
//! search for a word is a search for it in clear, in hexadecimal and in base64.

use std::path::Path;

use base64::Engine as _;
use daemon::kernel_route_fixtures::{
    admission, decision_spec_in_domain, ensure_domain, ensure_route_scope, intent, route_identity,
};
use host_runtime::{BindOutcome, CompositeComponent as _, RouteHandle};
use kernel::{EventKind, SourceClass, TaintClass};
use serde_json::{Value, json};

use super::delete::delete;
use super::scene::*;
use super::support::data_files::holding;
use super::support::kernel_daemon::{
    KernelDaemon, SESSION, commit_request, object_ids, retire_decision, state_kind,
};

/// A route on the daemon's own project that names a principal, or none.
struct Host<'a> {
    daemon: &'a KernelDaemon,
    route: RouteHandle,
}

impl<'a> Host<'a> {
    async fn open(daemon: &'a KernelDaemon, channel: u16, principal: Option<&str>) -> Self {
        let route = RouteHandle { channel, epoch: 1 };
        let mut identity = route_identity(daemon.project(), "test", SESSION);
        identity.principal = principal.map(str::to_owned);
        let bound = daemon.handler().bind(route, identity).await;
        assert!(matches!(bound, BindOutcome::Accept));
        Self { daemon, route }
    }

    async fn commit(&self, key: &str, operations: Vec<Value>) -> Value {
        let request = commit_request(self.daemon.project(), key, key, operations);
        self.daemon.call_on(self.route, request).await
    }

    async fn committed(&self, key: &str, operations: Vec<Value>) -> Value {
        let answer = self.commit(key, operations).await;
        assert_eq!(state_kind(&answer), "available", "{key}: {answer}");
        answer
    }

    /// A matching page of `domain`.
    async fn page(&self, words: &str, domain: &str) -> Value {
        let request = json!({
            "method": "kernel.read", "session_id": SESSION, "project_root": self.daemon.project(),
            "surface": "explicit_search", "gated": false, "matching": words, "decisions_of": domain,
        });
        let page = self.daemon.call_on(self.route, request).await;
        assert_eq!(state_kind(&page), "available", "{page}");
        page
    }
}

/// `word` as it is, in hexadecimal, and in base64 at each of the three places where it can begin in an encoded text.
fn forms(word: &str) -> Vec<String> {
    let hex = word.bytes().map(|byte| format!("{byte:02x}")).collect();
    let base64 = (0..3).map(|ahead: usize| {
        let text = [&[0; 3][..ahead], word.as_bytes()].concat();
        let encoded = base64::engine::general_purpose::STANDARD_NO_PAD.encode(&text);
        // The characters that the word alone decides.
        encoded[(ahead * 8).div_ceil(6)..text.len() * 8 / 6].to_owned()
    });
    [word.to_owned(), hex].into_iter().chain(base64).collect()
}

/// Which of `words` stand under `root`, in any form.
fn standing_words<'a>(root: &Path, words: &[&'a str]) -> Vec<&'a str> {
    let forms: Vec<_> = words.iter().map(|word| forms(word)).collect();
    let needles: Vec<&str> = forms.iter().flatten().map(String::as_str).collect();
    let found = holding(root, &needles);
    let mut found = found.chunks(forms[0].len());
    let mut stands = |_: &&&str| found.next().unwrap().iter().any(|files| !files.is_empty());
    words.iter().filter(|word| stands(word)).copied().collect()
}

/// A decision of a domain that a caller names, which `retire_decision` ends, still stands under the data root with its
/// words; the project's delete takes them. So a plain retirement is no way to end a pointer, and the search that must
/// find nothing in the tests below finds what stands, in each form. A matching page serves a row of any domain that it
/// names, one of the daemon's own among them.
#[tokio::test]
async fn a_retired_decision_keeps_its_words_until_the_projects_delete() {
    let encoded = tempfile::tempdir().unwrap();
    for (at, form) in forms("quillmarsh").iter().enumerate() {
        std::fs::write(encoded.path().join("text"), form).unwrap();
        assert_eq!(
            standing_words(encoded.path(), &["quillmarsh"]),
            ["quillmarsh"],
            "{at}"
        );
    }
    assert_eq!(
        forms("quillmarsh")[2..],
        ["cXVpbGxtYXJza", "F1aWxsbWFyc2", "xdWlsbG1hcnNo"]
    );

    let daemon = KernelDaemon::start().await;
    let root = daemon.data_home();
    let alice = Host::open(&daemon, 21, Some("alice")).await;
    let words = ["quillmarsh", "tarnfeather", "ossuaryglen"];
    let mut pointer = spec("pointer", 1, "tarnfeather ossuaryglen", "quillmarsh");
    pointer["domain_id"] = json!("a-tests-own");
    pointer["principal_only"] = json!(true);
    let insert = json!({"op": "insert_decision", "spec": pointer});
    alice.committed("insert", vec![insert]).await;
    let page = alice.page("tarnfeather", "a-tests-own").await;
    assert_eq!(object_ids(&page), ["pointer"]);
    let written = daemon.store().commit(intent("daemons"), |envelope| {
        let (_, scope) = ensure_route_scope(envelope, daemon.project())?;
        ensure_domain(envelope, "named-files")?;
        let row = (
            "file",
            "named-files",
            "named_file_use",
            "docs/tarnfeather.md",
        );
        envelope.insert_decision(decision_spec_in_domain(row.0, &scope, row.1, row.2, row.3))?;
        let model = (SourceClass::ModelInference, TaintClass::AssistantInference);
        envelope.record_admission(admission(row.0, EventKind::Other, None, model))?;
        Ok(String::new())
    });
    written.unwrap();
    let page = alice.page("tarnfeather", "named-files").await;
    assert_eq!(object_ids(&page), ["file"]);

    alice
        .committed("retire", vec![retire_decision("pointer")])
        .await;
    let page = alice.page("tarnfeather", "a-tests-own").await;
    assert_eq!(object_ids(&page), [""; 0]);
    assert_eq!(standing_words(root, &words), words);
    assert_eq!(payload(root, "pointer")["rationale"], "quillmarsh");
    let deleted = alice.committed("delete", vec![delete()]).await;
    assert_eq!(
        (erased(&deleted), standing_words(root, &words)),
        (&done(), vec![])
    );
}
