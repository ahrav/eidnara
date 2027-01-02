//! A `write` of the contract over the daemon's `kernel.commit`: of `memory`, one operation under an operation key that names the
//! workspace, the principal and the `write_id`, so the daemon's receipt tells the write sent again for as long as the
//! store stands. The gateway keeps nothing of a `write`, and the commit alone decides whether the head still stands.
//!
//! A `correct` and a `retire` ask for the receipt ahead of the pair, and once more where the pair is not the head's or its
//! record is protected:
//! `written` and `write_id_reused` come ahead of what a Read of the pair says, and an earlier send of the same write can
//! land between the two. A `put` names no pair, and its commit is its own look-up of the receipt.
//!
//! A `write` of `host_references` is one operation of the daemon's, judged by the host's order and the row's in the
//! transaction that writes. It goes under an operation key that no other send has, so no receipt answers for it.

use std::time::{Duration, Instant};

use portable_contract::{
    CorrectForm, HOST_REFERENCES_SOURCE, MAX_REVISION, MemoryContent, Provenance, PutForm,
    ReadOutcome, Refusal, Scope, WriteBody, WriteForm, WriteOutcome, WriteRequest,
};
use serde_json::{Value, json};

use crate::AVAILABLE;
use crate::find::{Budget, Clock, Met, Source, decoded, is_masked};
use crate::identity::{new_handle, tagged_digest};
use crate::read::judged;
use crate::route::{Commit, Daemon, Rows};
use crate::seed::{
    Intent, PRODUCER, SOURCE_KIND, SeedMemory, committed, confirms, decision, rejection,
};

/// The domain tag of the digest that a write's operation key is and its new ids are taken from. Stores hold receipts under
/// such keys, so it never changes.
const KEY_TAG: &[u8] = b"eidnara.portable.write.v1";

/// The domain tag of a write's request digest, which stores hold too.
const REQUEST_TAG: &[u8] = b"eidnara.portable.write.request.v1";

/// The audit cause of a write's commit.
const CAUSE: &str = "portable_write";

/// The source kinds that the daemon's commit takes. A head of another, as an accepted review writes one, cannot be
/// corrected under its own.
const COMMITTED_KINDS: [&str; 4] = [SOURCE_KIND, "model", "memory_classifier", "user"];

/// The step from a write's arrival on, at whose end a `missing` is answered ([`held_for`]).
const MISSING_STEP: Duration = Duration::from_millis(10);

/// More than what Tokio's timer can end late: it takes its end up to a whole millisecond, and so its wait.
const TIMER_SLACK: Duration = Duration::from_millis(3);

/// What a `write` asks of the binding that allows it.
pub(crate) struct Writer<'a, R> {
    /// The memory of Bind's own workspace, or its references.
    pub(crate) source: Source<'a, R>,
    /// The root of that workspace.
    pub(crate) root: &'a str,
    pub(crate) principal: &'a str,
}

/// Answers `request` as [`Gateway::write`](crate::Gateway::write) states, within the budget that starts at `received`.
pub(crate) async fn write<D: Daemon>(
    daemon: &D,
    writer: &Writer<'_, D::Route>,
    clock: &Clock,
    met: &Met,
    request: &WriteRequest,
    received: Instant,
) -> WriteBody {
    let unavailable = WriteBody::Answered(WriteOutcome::Unavailable);
    let Some(budget) = Budget::starting(received, request.deadline_ms, clock, met) else {
        return unavailable;
    };
    let (key, digest) = if writer.source.name == HOST_REFERENCES_SOURCE {
        // The store keeps both, so neither is made from the reference: a digest of a key or of a field would outlive it.
        let key = new_handle();
        let digest = tagged_digest(REQUEST_TAG, &[&key]);
        (key, digest)
    } else {
        let key = operation_key(writer.root, writer.principal, &request.write_id);
        (key, request_digest(&request.form))
    };
    let sending = Sending {
        daemon,
        writer,
        budget: &budget,
        key,
        digest,
    };
    let body = sending.answer(&request.form).await.unwrap_or(unavailable);
    if body == WriteBody::Answered(WriteOutcome::Missing) {
        let took = clock().saturating_duration_since(received);
        wait(held_for(took, request.deadline_ms)).await;
    }
    body
}

/// How long a `missing`, made `took` behind the arrival of its write, waits: until the end of the [`MISSING_STEP`] in
/// which it was made, or the deadline where that comes first. The look-up of a record that the binding may not see walks
/// that record's rows, and so takes longer than that of a key never written, which the time of the answer would tell. Of a
/// look-up that outlasts a step it tells the step.
fn held_for(took: Duration, deadline_ms: u32) -> Duration {
    let step = took.as_nanos() / MISSING_STEP.as_nanos() + 1;
    let end = u32::try_from(step).map_or(Duration::MAX, |step| MISSING_STEP.saturating_mul(step));
    let deadline = Duration::from_millis(deadline_ms.into());
    end.min(deadline).saturating_sub(took)
}

/// Waits for `held`. Tokio's timer ends whole milliseconds behind the instant at which it begins to wait, so its end would
/// tell what the look-up left of one. It wakes ahead of the end, and the rest passes in turns of the runtime.
async fn wait(held: Duration) {
    let end = Instant::now() + held;
    if let Some(far) = held.checked_sub(TIMER_SLACK) {
        tokio::time::sleep(far).await;
    }
    while Instant::now() < end {
        tokio::task::yield_now().await;
    }
}

/// The operation key of the write `write_id` by `principal` in the workspace at `root`.
fn operation_key(root: &str, principal: &str, write_id: &str) -> String {
    tagged_digest(KEY_TAG, &[root, principal, write_id])
}

/// The digest by which the daemon tells a write sent again from another under its `write_id`: over the members of the
/// contract alone, and nothing that the gateway read from the store.
fn request_digest(form: &WriteForm) -> String {
    let revision;
    let mut parts = match form {
        WriteForm::Put(_) => vec!["put"],
        WriteForm::Correct(correct) => {
            revision = correct.revision.to_string();
            vec!["correct", &correct.key, &revision]
        }
        WriteForm::Retire(retire) => {
            revision = retire.revision.to_string();
            vec!["retire", &retire.key, &revision]
        }
        // No form of `memory`: [`write`] makes no digest of a reference.
        WriteForm::Refer(_) => vec!["refer"],
    };
    if let WriteForm::Put(PutForm { content }) | WriteForm::Correct(CorrectForm { content, .. }) =
        form
    {
        parts.extend([&*content.category, &content.summary, &content.rationale]);
    }
    tagged_digest(REQUEST_TAG, &parts)
}

/// One send of a write, with the identity that the daemon tells it by.
struct Sending<'a, D: Daemon> {
    daemon: &'a D,
    writer: &'a Writer<'a, D::Route>,
    budget: &'a Budget<'a>,
    key: String,
    digest: String,
}

/// What a `correct`, with its content, or a `retire` changes: the record of the pair that the caller read.
#[derive(Clone, Copy)]
struct Change<'a> {
    key: &'a str,
    revision: u64,
    content: Option<&'a MemoryContent>,
}

impl Change<'_> {
    /// The answer where the change took effect: the record's new pair, or the pair that was retired.
    fn written(self) -> WriteBody {
        written(self.key, self.revision + u64::from(self.content.is_some()))
    }
}

fn written(key: &str, revision: u64) -> WriteBody {
    let key = key.to_owned();
    WriteBody::Answered(WriteOutcome::Written { key, revision })
}

const fn refused(refusal: Refusal) -> WriteBody {
    WriteBody::Refused { refusal }
}

/// The memory of `content` as the memory tool writes one.
fn tool_memory(content: &MemoryContent) -> SeedMemory<'_> {
    SeedMemory {
        rationale: &content.rationale,
        ..SeedMemory::tool(&content.category, &content.summary)
    }
}

/// Whether a record under `lineage` is one that capture wrote, of what was said or of a command that failed. No `write`
/// changes one: the daemon keeps the workspace's from a route that names a principal, and would let the principal's own go.
fn is_of_capture(lineage: &str) -> bool {
    ["memory_capture", "tool_failure"].contains(&lineage) || lineage.starts_with("tool_failure:")
}

/// Whether the commit cannot keep what a `correct` keeps of the record that a Read answers so at `revision`: no revision
/// follows its own, the commit does not take its source kind, or it names another to apply to than the commit writes,
/// which is the binding's `principal` on that principal's own record and nobody on a shared one.
fn cannot_keep(revision: u64, provenance: &Provenance, principal: &str) -> bool {
    let written = (provenance.scope == Scope::Principal).then_some(principal);
    revision >= MAX_REVISION
        || !COMMITTED_KINDS.contains(&&*provenance.source_kind)
        || provenance.applies_to.as_deref() != written
}

/// `None` is `unavailable` throughout: a call failed, was not sent for want of time, or answered what does not say
/// whether the write took effect.
impl<D: Daemon> Sending<'_, D> {
    async fn answer(&self, form: &WriteForm) -> Option<WriteBody> {
        if !self.memory_is_on().await? {
            return Some(WriteBody::Answered(WriteOutcome::Denied));
        }
        if self.writer.source.name == HOST_REFERENCES_SOURCE {
            return self.hand_in(form).await;
        }
        let (key, revision, content) = match form {
            WriteForm::Put(PutForm { content }) => return self.put(content).await,
            WriteForm::Correct(it) => (&it.key, it.revision, Some(&it.content)),
            WriteForm::Retire(it) => (&it.key, it.revision, None),
            WriteForm::Refer(_) => return Some(WriteBody::Answered(WriteOutcome::Denied)),
        };
        self.change(Change {
            key,
            revision,
            content,
        })
        .await
    }

    /// Whether memory is on for the binding's route: by the configuration that the route was opened with, which the daemon
    /// does not ask of a command-line client's commit, and by no archive of the workspace, which an operator sets and ends
    /// at any time. So each write asks. A read of no object at snapshot 1 answers snapshot 0 where memory
    /// is off. An `unavailable` state, as of a store that is not open or holds no commit, does not say that it is off, so the
    /// write goes on, and the daemon refuses its commit where an archive stands. Only the two shapes that the daemon gives
    /// are a verdict: a whole page of no row, which names no position to read on from, and a state alone with its reason.
    async fn memory_is_on(&self) -> Option<bool> {
        let left = Some(self.budget.left()).filter(|left| !left.is_zero())?;
        let rows = Rows::Objects {
            ids: &[],
            as_of: Some(1),
        };
        let source = &self.writer.source;
        let answer = self.daemon.read(source.route, rows, left).await;
        let page: Value = decoded(self.budget, source.is_own, answer, |_| true).ok()??;
        let is_whole =
            page["rows"] == json!([]) && page["truncated"] == false && page["next"].is_null();
        let known_as_of = page["known_as_of"].as_u64().filter(|_| is_whole);
        let reason = page["state"]["reason"].as_str().unwrap_or_default();
        let is_bare = page.as_object().is_some_and(|it| it.len() == 1) && !reason.is_empty();
        match (page["state"]["kind"].as_str(), known_as_of) {
            (Some(AVAILABLE), Some(0)) => Some(false),
            (Some(AVAILABLE), Some(1)) => Some(true),
            (Some("unavailable"), _) if is_bare => Some(true),
            _ => None,
        }
    }

    /// Sends a `refer` or a `retire` of a reference and answers what the daemon says stands behind it. The refusal
    /// `invalid_input` is of a `refer` alone whose key or field, or whose principal's name, the store would mask: the bounds
    /// of the two forms are the contract's. A key that holds a mark of the store's is denied ahead of the commit: the store
    /// takes it, and no Find could name it.
    async fn hand_in(&self, form: &WriteForm) -> Option<WriteBody> {
        let (op, mut operation, key, revision) = match form {
            WriteForm::Refer(it) if !is_masked(&it.key) => {
                ("refer_reference", json!(it), &it.key, it.revision)
            }
            WriteForm::Retire(it) => ("retire_reference", json!(it), &it.key, it.revision),
            _ => return Some(WriteBody::Answered(WriteOutcome::Denied)),
        };
        operation["op"] = json!(op);
        let answer = self.send(operation, SOURCE_KIND, false).await?;
        if let Some(refused) = rejection(&answer) {
            let is_refused = refused == ("invalid", "invalid_input");
            return is_refused.then_some(WriteBody::Answered(WriteOutcome::Denied));
        }
        let is_bare = answer["tokens"] == json!([]) && answer["merged"] == json!([]);
        committed(&answer).filter(|_| is_bare && answer["state"]["kind"] == AVAILABLE)?;
        let told = &answer["reference"];
        let stands = told["revision"].as_u64();
        let order = told["order"].as_u64().filter(|it| *it <= MAX_REVISION);
        match (form, told["outcome"].as_str()?) {
            (_, outcome) if told["order"].is_null() != (outcome == "missing") => None,
            (_, outcome) if order.is_none() && outcome != "missing" => None,
            (WriteForm::Refer(it), _) if order < Some(it.order) => None,
            (WriteForm::Retire(it), "stands") if order <= it.order => None,
            (WriteForm::Refer(it), "done")
                if stands == Some(revision) && order == Some(it.order) =>
            {
                Some(written(key, revision))
            }
            (WriteForm::Retire(_), "done") if told["revision"].is_null() => {
                Some(written(key, revision))
            }
            (_, "stands") => {
                let (key, revision) = (key.clone(), stands.filter(|it| *it <= MAX_REVISION)?);
                Some(WriteBody::Answered(WriteOutcome::Changed { key, revision }))
            }
            (WriteForm::Refer(_), "retired") | (WriteForm::Retire(_), "missing")
                if told["revision"].is_null() =>
            {
                Some(WriteBody::Answered(WriteOutcome::Missing))
            }
            _ => None,
        }
    }

    async fn put(&self, content: &MemoryContent) -> Option<WriteBody> {
        let memory = tool_memory(content);
        let (spec, new) = decision(&self.key, &memory, 1, false);
        let operation = json!({"op": "insert_decision", "spec": spec});
        let written = written(&new.object_id, new.revision);
        let object_id = Some(&*new.object_id);
        let said = self.commit(operation, SOURCE_KIND, object_id, false, written);
        said.await?.ok()
    }

    async fn change(&self, change: Change<'_>) -> Option<WriteBody> {
        let pair = (change.key, change.revision);
        let read = async || judged(self.daemon, &self.writer.source, self.budget, pair).await;
        if let Some(earlier) = self.earlier(change).await? {
            return Some(earlier);
        }
        let (mut outcome, head) = read().await?;
        let mut is_protected = false;
        if let ReadOutcome::Content { provenance, .. } = &outcome {
            let is_unkept = change.content.is_some()
                && cannot_keep(change.revision, provenance, self.writer.principal);
            is_protected = is_unkept || is_of_capture(&provenance.lineage);
            if !is_protected {
                let said = self.commit_change(change, Some((&head, provenance)));
                is_protected = match said.await? {
                    Ok(answer) => return Some(answer),
                    Err(reason) => match &*reason {
                        "invalid:admission_policy" => true,
                        "invalid:not_found" | "invalid:revision_not_advanced" => false,
                        _ => return None,
                    },
                };
                // Between the Read and the commit another write can take the head, and a person's mark can hide it, which
                // a `correct`'s commit refuses as its policy too: the pair is judged again.
                outcome = read().await?.0;
            }
        }
        if let Some(earlier) = self.earlier(change).await? {
            return Some(earlier);
        }
        let outcome = match outcome {
            ReadOutcome::Changed { key, revision } => WriteOutcome::Changed { key, revision },
            ReadOutcome::Missing => WriteOutcome::Missing,
            ReadOutcome::Content { .. } if is_protected => {
                return Some(refused(Refusal::RecordProtected));
            }
            _ => return None,
        };
        Some(WriteBody::Answered(outcome))
    }

    /// The answer where the daemon holds a receipt under this identity, `Some(None)` where it holds none. A receipt whose
    /// pair the contract cannot carry, a revision behind the last, is no answer: this build's commit writes none.
    async fn earlier(&self, change: Change<'_>) -> Option<Option<WriteBody>> {
        use WriteOutcome::Written;
        match self.commit_change(change, None).await? {
            Ok(WriteBody::Answered(Written { revision, .. })) if revision > MAX_REVISION => None,
            Ok(answer) => Some(Some(answer)),
            Err(reason) => (reason == "invalid:not_found").then_some(None),
        }
    }

    /// Commits `change` of the record with the head `head`, an object id and what a Read says of its record, whose source
    /// kind, lineage and scope a `correct` keeps. With no head it asks for the receipt alone: the write's own operation goes
    /// with one token at snapshot 0, which the daemon refuses for every id behind its look-up of the receipt. The token names
    /// the empty id, which no stored object can have, so neither the refusal nor its time depends on the pair or on what the
    /// store holds. The pair's
    /// key stands in the head's place and the memory tool's names in the record's, since the digest covers neither.
    async fn commit_change(
        &self,
        change: Change<'_>,
        head: Option<(&str, &Provenance)>,
    ) -> Option<Result<WriteBody, String>> {
        let is_look_up = head.is_none();
        let id = head.map_or(change.key, |(id, _)| id);
        let Some(content) = change.content else {
            let known = head.map(|(id, _)| id);
            let operation = json!({"op": "retire_decision", "object_id": id});
            let commit = self.commit(operation, SOURCE_KIND, known, is_look_up, change.written());
            return commit.await;
        };
        let mut memory = tool_memory(content);
        let mut is_own = false;
        if let Some((_, kept)) = head {
            (memory.source_kind, memory.lineage) = (&kept.source_kind, &kept.lineage);
            is_own = kept.scope == Scope::Principal;
        }
        let (spec, new) = decision(&self.key, &memory, change.revision + 1, is_own);
        let operation = json!({"op": "supersede_decision", "replaced_object_id": id, "spec": spec});
        let object_id = Some(&*new.object_id);
        let kind = memory.source_kind;
        self.commit(operation, kind, object_id, is_look_up, change.written())
            .await
    }

    /// The daemon's answer to `operation`, sent alone.
    async fn send(&self, operation: Value, source_kind: &str, is_look_up: bool) -> Option<Value> {
        let left = Some(self.budget.left()).filter(|left| !left.is_zero())?;
        let commit = Commit {
            intent: Intent {
                producer: PRODUCER,
                operation_key: &self.key,
                actor: self.writer.principal,
                cause: CAUSE,
            },
            request_digest: &self.digest,
            source_kind,
            operation,
            is_look_up,
        };
        let source = &self.writer.source;
        let sent = self.daemon.commit(source.route, commit, left);
        decoded(self.budget, source.is_own, sent.await, |_| true).ok()?
    }

    /// Sends `operation` alone. `Ok` holds the answer, `written` where the operation took effect, now or when it was first
    /// sent. `Err` is the daemon's other refusal, `<kind>:<reason>`, by which this send wrote nothing.
    /// `object_id` is the object that the answer has to name, where the caller knows it.
    async fn commit(
        &self,
        operation: Value,
        source_kind: &str,
        object_id: Option<&str>,
        is_look_up: bool,
        written: WriteBody,
    ) -> Option<Result<WriteBody, String>> {
        let answer = self.send(operation, source_kind, is_look_up).await?;
        // Only a stored receipt answers a look-up, which writes nothing itself.
        let is_told = !is_look_up || answer["receipt"]["replayed"] == true;
        match rejection(&answer) {
            // The key is spent under another digest, or the text that its write stored was erased.
            Some(("invalid", "operation_key_reused")) => Some(Ok(refused(Refusal::WriteIdReused))),
            Some((kind, reason)) => Some(Err(format!("{kind}:{reason}"))),
            None => (is_told && confirms(&answer, object_id)).then_some(Ok(written)),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;

    use portable_contract::RetireForm;

    use super::*;
    use crate::MEMORY_SOURCE;
    use crate::route::{CallFailed, Unreachable};

    /// `unmapped_root("ws-alpha")`, a reference vector of the workspace's identity.
    const ROOT: &str = "/proc/eidnara-workspace/./ebe1a80826c08b9c0decc776f37f77dc62eb68e204108d2b704c025fc6aae1b2";

    /// A daemon that holds no receipt and no record, and whose memory is on or off.
    struct Empty {
        is_on: bool,
    }

    impl Daemon for Empty {
        type Route = ();

        async fn open(&self, _: &Path, _: &str, _: Option<&str>) -> Result<(), Unreachable> {
            unreachable!("the write has its route")
        }

        async fn read(&self, _: &(), _: Rows<'_>, _: Duration) -> Result<Vec<u8>, CallFailed> {
            let page = json!({"state": {"kind": "available"}, "known_as_of": u8::from(self.is_on),
                "rows": [], "truncated": false});
            Ok(page.to_string().into_bytes())
        }

        async fn chain(&self, _: &(), _: &[&str], _: Duration) -> Result<Vec<u8>, CallFailed> {
            let chains = json!({"state": {"kind": "available"}, "chains": [{"state": "absent"}]});
            Ok(chains.to_string().into_bytes())
        }

        async fn commit(&self, _: &(), _: Commit<'_>, _: Duration) -> Result<Vec<u8>, CallFailed> {
            let refused = json!({"state": {"kind": "invalid", "reason": "not_found"}});
            Ok(refused.to_string().into_bytes())
        }
    }

    /// A `missing` is answered at the end of the step of 10 ms in which it was made, counted from the write's arrival, or
    /// at its deadline where that comes first. A `denied` of the same write, as where memory is off, waits for nothing.
    /// Tokio's time is paused, so what it passed is what the wait asked of the timer, [`TIMER_SLACK`] short of the whole.
    ///
    /// Rejects an answer at once, a wait on top of the time that the look-up took, one that ends with the first step alone,
    /// one that ignores a short deadline or takes a part of it, and a wait of each answer.
    #[tokio::test(start_paused = true)]
    async fn a_missing_alone_is_answered_at_the_end_of_a_step() {
        let form = WriteForm::Retire(RetireForm {
            key: "k-1".to_owned(),
            revision: 1,
            order: None,
        });
        let writer = Writer {
            source: Source {
                name: MEMORY_SOURCE,
                route: &(),
                is_own: true,
                shared_scope: None,
            },
            root: ROOT,
            principal: "p-1",
        };
        for (is_on, deadline_ms, took, waited) in [
            (true, 5_000, 0, 7),
            (true, 5_000, 4, 3),
            (true, 5_000, 12, 5),
            (true, 5_000, 30, 7),
            (true, 8, 1, 4),
            (true, 16, 11, 2),
            (false, 5_000, 0, 0),
        ] {
            let request = WriteRequest {
                request_id: "w-1".to_owned(),
                handle: "h-1".to_owned(),
                source: MEMORY_SOURCE.to_owned(),
                write_id: "lamp".to_owned(),
                deadline_ms,
                form: form.clone(),
            };
            let received = Instant::now();
            let clock: Clock = Arc::new(move || received + Duration::from_millis(took));
            let (daemon, met) = (Empty { is_on }, Met::default());
            let began = (tokio::time::Instant::now(), Instant::now());
            let body = write(&daemon, &writer, &clock, &met, &request, received).await;
            let said = match is_on {
                true => WriteOutcome::Missing,
                false => WriteOutcome::Denied,
            };
            assert_eq!(body, WriteBody::Answered(said));
            let asked = began.0.elapsed().as_millis();
            assert_eq!(asked, waited, "{deadline_ms}, {took}");
            let slack = if is_on { TIMER_SLACK } else { Duration::ZERO };
            assert!(began.1.elapsed() >= slack, "{deadline_ms}, {took}");
        }
    }

    /// Stores hold receipts under the producer and the key, and tell a write sent again by the digest, so a build that
    /// changes one of the three does not know the write of an earlier build again. Under another key a `put` is written a
    /// second time, and under another digest it is refused as another write. The digests are worked with `sha256sum`
    /// over the domain's tag and each part behind its length in bytes, as eight big-endian bytes.
    #[test]
    fn the_identity_of_a_write_never_changes() {
        assert_eq!((PRODUCER, CAUSE), ("plugin", "portable_write"));
        assert_eq!(
            operation_key(ROOT, "p-1", "lamp"),
            "b97a31caecaa5294b165e9bb6cf21814d686f92120ae1dbf967bfb1ac713841c"
        );
        let content = |rationale: &str| MemoryContent {
            category: "FACT".to_owned(),
            summary: "the harbor".to_owned(),
            rationale: rationale.to_owned(),
        };
        let key = "k-1".to_owned();
        let put = PutForm {
            content: content(""),
        };
        let correct = CorrectForm {
            key: key.clone(),
            revision: 41,
            content: content("a reason"),
        };
        for (form, digest) in [
            (
                WriteForm::Put(put),
                "5c36d67e66a6c67514e405fd2d8fc50a301afefe912f0e70164de499b574886b",
            ),
            (
                WriteForm::Correct(correct),
                "5d72c7b578e443ff42f21f9e217a481c925553932600b0f234c38139c604174c",
            ),
            (
                WriteForm::Retire(RetireForm {
                    key,
                    revision: 41,
                    order: None,
                }),
                "817cc8b6a2f5593f47d005f45ed3a2ef411a1586859b0ee542585b5606b212fb",
            ),
        ] {
            assert_eq!(request_digest(&form), digest, "{form:?}");
        }
    }
}
