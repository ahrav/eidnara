//! Change detection at the end of a session: one request to the review model that reads a session's user messages beside every statement the project's memory delivers, and names each statement a message changes.
//!
//! A later message that changes a standing statement rarely names it or repeats its words: the user restates the value, replaces one part, adds an exception, or moves on to other work. So the pass does not pick the statements a message may bear on; it lists them. The statements are the rows a new session of the project receives now (the block, bounded by the user's memory budget), and the messages are the user messages of one session that ended, within [`MAX_MESSAGE_BYTES`] a request; a session that holds more is read over successive passes, in the order its messages were published. The model answers with the statements a message changes and how: replaced, narrowed, moot, or, for work in progress, ended, each with the message and its words.
//!
//! A session is read once it has ended: when a caller drains the worker at a session's end (a host that knows the session ended), when its newest message is [`QUIET`] old, or when a newer session of the project has started. Each pass reads at most one session, the oldest of the project's [`MAX_SESSIONS_CONSIDERED`] most recent sessions that holds user messages no pass covered. The worker's loop leaves unread a session that ended more than [`HISTORY`] before the project's review began.
//!
//! The daemon checks each answer against the stores before it writes: the statement is one the request listed, the message is one the request listed and no earlier pass covered, the message was written after the statement and is not the message the statement was taken from, and the words are copied from that message exactly. Each change is written in a commit that first checks the message's blocks are still live and served below `Secret`, so a session deleted or reclassified while the request waited writes nothing. A change is written so it can be undone, and the changed row stays on explicit search with what changed it:
//! - replaced: the user's later sentence is recorded as the user's statement, approved for delivery when the model read it as the user's own words and it is one or more whole sentences of a plain-prose paragraph of the message, and the old statement is superseded by a labeled row whose rationale names the change. Otherwise the old statement stays delivered and its line is marked contested by the sentence.
//! - narrowed: the statement stays delivered and its line is marked contested by the sentence, with both dates.
//! - moot: the statement is superseded by a labeled row that names the change, when the model read the words as the user's own whole sentences of such a paragraph; otherwise it is contested.
//! - ended: the work in progress leaves the work section and stays on search as ended by the sentence, when the model read the words as the user's own whole sentences of such a paragraph; otherwise it is contested.
//! - an answer the model gives with low confidence, an answer that reads one statement two ways at one message, or words that end where the message was cut, mark the statement contested at most.
//! - words outside the message's plain-prose paragraphs (a list item, a quoted line, a heading, what a fence or a tag block encloses) change and contest nothing, whoever is read as their speaker.
//!
//! Each pass records a receipt for the newest user message it considered, which covers the session through that message, so a session is read again only while it holds a user message published after it; the messages earlier passes covered are then sent as context, and a change citing one of them is not written. A request whose run the host classed as transient, or that ended by a lost connection, is sent again inside its own wait (`HostExecution::complete_resending`). One that ends on a provider's error that can be about its content is not sent again, and its messages are recorded covered as behind the last attempt. Another one that fails is asked again after [`RETRY_AFTER`] from the failure, doubled at each failure, and after [`MAX_ATTEMPTS`] counted failures at one receipt message, counted within the running daemon (a failure counts when a request left the daemon for a run, or when a verdict or the delivered block could not be read; a request held back because the Kernel now refuses its text, or one the host proves unsent, waits without counting, unless an earlier send of the same request was refused as transient or ended by a lost connection), the messages the pass considered are recorded covered without completing their review; an answer from a model other than the one configured, or a refused credential, closes review for the rest of the process as it does on the per-memory route.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::num::NonZeroUsize;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use context_core::redaction::contains_redaction_token;
use kernel::applicability::EvalBudget;
use kernel::source_identity::OccurrenceClass;
use kernel::{
    ArtifactDestination, ArtifactHandle, CommitIntent, DecisionRow, EligibilityCandidate,
    KernelError, KernelStore, MAX_ELIGIBILITY_CANDIDATES, ProjectScope, Sensitivity, SourceClass,
    Surface,
};
use memory_store::memory_reviewer_ledger::ResponseAllowance;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use tokio_util::sync::CancellationToken;

use super::broker::{check_json, check_render, check_whole_artifact};
use super::coordinator::{MAX_REPORTED_MODEL_CHARS, Rejection};
use super::host_execution::{CHILD_SESSION_PREFIX, HostAnswer, HostExecution};
use super::lifecycle::MemoryReviewerStatus;
use super::model_request::{ResponseAccounting, SendError};
use super::model_response::StopReason;
use super::steps::unfenced;
use crate::canonical_memory::{CanonicalMemory, delivered_rows, session_row_handle};
use crate::config::ReviewReads;
use crate::harness_sources::MAX_SOURCE_UNIT_BYTES;
use crate::kernel_routes::{ProjectBinding, archive};
use crate::memory_capture::switch::{CaptureWord, LastRestore};
use crate::memory_capture::{self, Change, ReviewedSentence, ReviewedTexts, UserConsent};
use crate::memory_render::{CURRENT_WORK_SECTION, RowHandle};

/// The producer of every commit a pass makes.
pub const PRODUCER: &str = "eidnara-daemon/memory-reviewer-change-detection";
/// The user messages one request carries: about 6,000 tokens of prose, which holds a long session's typed messages and keeps the request inside a model's reliable reading length beside the statements. Uncovered messages past it are read by the next pass.
pub const MAX_MESSAGE_BYTES: usize = 24 * 1024;
/// One message's share of [`MAX_MESSAGE_BYTES`]: a pasted log or file stays a part of one request's messages. The head is kept, where a user's own words come first.
pub const MAX_ONE_MESSAGE_BYTES: usize = 6 * 1024;
/// The statement text one request carries. Statements split by section into requests of at most this many bytes and at most 64 statements, each with the same messages.
pub const MAX_STATEMENT_BYTES: usize = 24 * 1024;
/// Requests one pass sends at most, a request sent again counted once, so at most 256 statements a pass. Statements past them are loaded and left out of the prompts, and the pass counts them in its log line.
pub const MAX_REQUESTS_PER_PASS: usize = 4;
/// The answer's output cap. An answer lists only the statements that changed.
pub const MAX_TOKENS: u32 = 4096;
/// Attempts at one frontier: after the last failed one the messages the pass considered are recorded covered without completing their review, and its log line says so.
pub const MAX_ATTEMPTS: u32 = 3;
/// The wait after a failed attempt before the next, doubled at each further failure.
pub const RETRY_AFTER: Duration = Duration::from_secs(60);
/// The longest a pass waits for capture's queue of the project to settle; after it the pass reads the session beside the statements capture has written so far, and logs that it did.
pub const CAPTURE_WAIT: Duration = Duration::from_secs(30 * 60);
/// Recent sessions of a project a pass considers for one whose user messages no pass covered: the newest four that hold a user message, by their newest message.
pub const MAX_SESSIONS_CONSIDERED: usize = 4;
/// The longest a request waits for its answer, its further sends behind a refusal included.
const REQUEST_WAIT: Duration = Duration::from_secs(90);
/// Changes one answer may carry; an answer with more is read as cut short. [`chunks`] closes a request at this many statements, so an answer that names each listed statement once fits the count.
const MAX_CHANGES_PER_ANSWER: usize = 64;
/// The longest sentence a change may cite; a user's statement is a few sentences.
const MAX_SENTENCE_BYTES: usize = 2048;
/// Places one finding's words may stand in their message for the speaker settlement.
const MAX_PLACES: usize = 64;
/// Message descriptors of one project a pass holds to find the project's sessions. A project with more makes the pass stop without a reading, and it logs that once.
const MAX_SCANNED_DESCRIPTORS: usize = 32 * 1024;
/// Message descriptors of the store a pass examines to find the project's own: 256 pages of 1,024. The Kernel pages the store's live message descriptors by object id and examines a page's worth whichever project each names, so every page read is charged in full, whether or not it held a row of the project. A store with more makes the pass stop without a reading, and it logs that once.
const MAX_EXAMINED_DESCRIPTORS: usize = 256 * 1024;
const DESCRIPTOR_PAGE: NonZeroUsize = NonZeroUsize::new(1024).unwrap();
/// The longest the pass's store reads and its eligibility judgement take: one read's scan and its selection of messages share one such budget, and each check before a request has its own.
const READ_DEADLINE: Duration = Duration::from_secs(10);

/// The fixed instructions of every request. They quote no project, so a provider can cache them. They state the exclusions of capture's instructions ([`memory_capture::CAPTURE_SYSTEM_PROMPT`]) in the same words, because a cited sentence can be recorded as a capture row.
pub const SYSTEM_TEXT: &str = r#"You check whether the stored statements of a coding project still hold after the user's latest session.

You receive one JSON object with two lists. `statements` is what the project's memory tells every new session now. Each statement has an id, its section, the day it was recorded, and its text; most are statements the user made earlier ("User stated: ..."). A statement with "work": true is work the user left in progress. A statement with "from" was taken from that message of the list. `messages` is what the user wrote in the latest session, oldest first, each with an id and its time.

For each statement, decide whether something the user wrote in `messages` changes what a new session should be told by it. A message changes a statement when it:
- replaced: gives a new value, a new choice, or a new rule for the same thing, so the statement no longer holds as recorded. The message need not mention the statement or its words; a restatement with another value replaces it, and so does a reversal to an earlier value.
- narrowed: changes one part of the statement, adds an exception or a condition, or limits where it applies, while the rest of it still holds.
- moot: makes the statement pointless without giving a replacement, for example by removing or abandoning what it is about.
- ended: for work in progress, shows that the work is finished, cancelled, or set aside: the user says so, or moves the work on to something else in its place.

A statement no message changes is left out of your answer. A message that repeats a statement, agrees with it, applies it, adds a fact about something else, asks a question, or asks for a one-off task that leaves the standing statement in force does not change it. A statement taken from a message is not changed by that same message.

Read who is speaking. A message can quote or paste the words of another person, a document, an issue, a tool's output, or an assistant. Words the user passes on from another source change a statement only where the user adopts them in their own words.

The sentence you cite is stored as project memory. Leave out a change whose sentence holds credentials, personal data, or a request not to retain something.

For each change give:
- statement: the statement's id
- effect: replaced, narrowed, moot, or ended
- message: the id of the message that makes the change; the latest one when several do
- sentence: the words of that message that state the change, copied exactly, as one or more whole sentences
- speaker: user when the sentence is the user's own words; other when it holds words the user passes on from another source
- confidence: high when the message plainly changes the statement; low when it reads either way

Answer with one JSON object and nothing else:
{"changes":[{"statement":"s3","effect":"replaced","message":"m2","sentence":"Exact words from m2.","speaker":"user","confidence":"high"}]}
When nothing changed, answer {"changes":[]}."#;

/// When a pass runs: at a session's end, which a drain marks, or on the worker's own loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Moment {
    SessionEnd,
    Idle,
}

/// How long the newest session of a project is left alone after its newest message before the worker's loop reads it: a session that has gone this long without a message has ended in practice, so its messages are read once rather than once per turn.
pub const QUIET: Duration = Duration::from_secs(10 * 60);
/// How long before a project's session review began a session may have ended and still be read by the worker's loop. A session whose newest message is older is history from before the review: the loop leaves it unread, so the first passes of a project send the model the sessions of the review's own time. The review began at the project's first pass, which records that in the Kernel, so the time holds across restarts and a session that ended while the daemon was down is still read.
pub const HISTORY: Duration = Duration::from_secs(2 * 24 * 60 * 60);

/// The user block through which a pass covers a session ([`SessionRead::newest`]), the frontier a pass covers: its receipt names it, and its attempts are counted against it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Frontier {
    project: String,
    harness: String,
    session: String,
    newest: String,
}

/// The failed attempts at one frontier and when the next may run.
#[derive(Default)]
struct Retry {
    /// Failures that count toward [`MAX_ATTEMPTS`]: a request left the daemon for a run, or a verdict or the delivered block could not be read.
    counted: u32,
    /// Failures of any kind, which set the wait.
    failures: u32,
    next_ms: i64,
    /// Every request answered and every change settled; only the receipt is left to write.
    answered: bool,
}

/// What a pass remembers between passes, in this process: the Kernel tip at which a project had nothing left to read; when a project's sessions still going become quiet; the failed attempts at each frontier; a project whose frontier is waiting or whose scan stopped at its bound, at the tip it was found; since when capture's queue has held a project back; whether its scan stopped at its bound; and when its session review began. Each map holds at most 4,096 entries; at that bound a new frontier's failure takes the place of the frontier whose wait ended longest ago, which counts afresh if it is read again. The attempt bound holds within one daemon process: a restarted daemon counts afresh.
#[derive(Default)]
pub struct DetectionMemory {
    quiet_at: Mutex<HashMap<String, i64>>,
    waiting_until: Mutex<HashMap<String, (i64, i64)>>,
    retries: Mutex<HashMap<Frontier, Retry>>,
    held: Mutex<HashMap<String, (i64, i64)>>,
    capture_wait: Mutex<HashMap<String, CaptureWait>>,
    cut_scans: Mutex<HashSet<String>>,
    /// When each project's session review began, as the Kernel records it, read once per process.
    began: Mutex<HashMap<String, i64>>,
}

/// Capture's unsettled queue holding a project back: since when, and whether the wait ran out, which lets the pass read until the queue settles.
#[derive(Clone, Copy)]
struct CaptureWait {
    since: i64,
    expired: bool,
}

fn locked<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn bounded_insert<K: std::hash::Hash + Eq, V>(map: &mut HashMap<K, V>, key: K, value: V) {
    if map.len() >= DetectionMemory::MAX_ENTRIES && !map.contains_key(&key) {
        map.clear();
    }
    map.insert(key, value);
}

impl DetectionMemory {
    const MAX_ENTRIES: usize = 4096;

    fn quiet(&self, project: &str, tip: i64) -> bool {
        locked(&self.quiet_at).get(project) == Some(&tip)
    }

    fn note_quiet(&self, project: &str, tip: i64) {
        bounded_insert(&mut locked(&self.quiet_at), project.to_string(), tip);
    }

    /// Whether the loop found only sessions still going at `tip` and none of them is quiet yet at `now_ms`.
    fn still_waiting(&self, project: &str, tip: i64, now_ms: i64) -> bool {
        locked(&self.waiting_until)
            .get(project)
            .is_some_and(|(at_tip, until)| *at_tip == tip && now_ms < *until)
    }

    fn note_waiting(&self, project: &str, tip: i64, until: i64) {
        bounded_insert(
            &mut locked(&self.waiting_until),
            project.to_string(),
            (tip, until),
        );
    }

    /// Whether a project found backing off, or with a scan cut at its bound, at `tip` is still held back at `now_ms`: its sessions are not read again until the tip moves or the wait ends.
    fn held_back(&self, project: &str, tip: i64, now_ms: i64) -> bool {
        locked(&self.held)
            .get(project)
            .is_some_and(|(at_tip, until)| *at_tip == tip && now_ms < *until)
    }

    fn hold_back(&self, project: &str, tip: i64, frontier: &Frontier) {
        let until = locked(&self.retries)
            .get(frontier)
            .map_or(i64::MIN, |retry| retry.next_ms);
        bounded_insert(&mut locked(&self.held), project.to_string(), (tip, until));
    }

    /// Whether the failed attempts at `frontier` leave the next one to wait at `now_ms`.
    fn backing_off(&self, frontier: &Frontier, now_ms: i64) -> bool {
        locked(&self.retries)
            .get(frontier)
            .is_some_and(|retry| now_ms < retry.next_ms)
    }

    /// The failures at `frontier` counted toward [`MAX_ATTEMPTS`] so far.
    fn attempts(&self, frontier: &Frontier) -> u32 {
        locked(&self.retries)
            .get(frontier)
            .map_or(0, |retry| retry.counted)
    }

    /// Records a failed attempt at `frontier` observed at `now_ms`, counted toward the bound when `counted`, and returns the attempts counted.
    fn note_failure(&self, frontier: &Frontier, counted: bool, now_ms: i64) -> u32 {
        self.update_retry(frontier, now_ms, |retry| {
            retry.counted += u32::from(counted)
        })
    }

    /// Spends the attempts at `frontier` behind a provider's error that can be about the content of a request: the same request is not sent again.
    fn note_doubt(&self, frontier: &Frontier, now_ms: i64) {
        self.update_retry(frontier, now_ms, |retry| retry.counted = MAX_ATTEMPTS);
    }

    /// Records that a pass at `frontier` settled everything but its receipt, observed at `now_ms`.
    fn note_answered(&self, frontier: &Frontier, now_ms: i64) {
        self.update_retry(frontier, now_ms, |retry| retry.answered = true);
    }

    /// Whether the last pass at `frontier` settled everything but its receipt.
    fn answered(&self, frontier: &Frontier) -> bool {
        locked(&self.retries)
            .get(frontier)
            .is_some_and(|retry| retry.answered)
    }

    /// Applies `change` to `frontier`'s retry state as one more failure observed at `now_ms`, which doubles the wait, and returns the attempts counted. At its bound the map drops the frontier whose wait ended longest ago: a frontier still read is failed again or cleared when its wait ends, so the earliest wait belongs to the one least likely to be read again.
    fn update_retry(
        &self,
        frontier: &Frontier,
        now_ms: i64,
        change: impl FnOnce(&mut Retry),
    ) -> u32 {
        let mut retries = locked(&self.retries);
        if retries.len() >= Self::MAX_ENTRIES && !retries.contains_key(frontier) {
            let stalest = retries
                .iter()
                .min_by_key(|(_, retry)| retry.next_ms)
                .map(|(stalest, _)| stalest.clone());
            if let Some(stalest) = stalest {
                retries.remove(&stalest);
            }
        }
        let retry = retries.entry(frontier.clone()).or_default();
        retry.failures += 1;
        change(retry);
        let wait = RETRY_AFTER.saturating_mul(1 << (retry.failures - 1).min(8));
        retry.next_ms = now_ms.saturating_add(i64::try_from(wait.as_millis()).unwrap_or(i64::MAX));
        retry.counted
    }

    /// Ends every wait after a failed attempt and every hold on a project, as the passing of time does.
    #[cfg(test)]
    pub(crate) fn end_waits_for_test(&self) {
        for retry in locked(&self.retries).values_mut() {
            retry.next_ms = i64::MIN;
        }
        locked(&self.held).clear();
    }

    fn clear_failures(&self, frontier: &Frontier) {
        locked(&self.retries).remove(frontier);
        locked(&self.held).remove(&frontier.project);
    }

    /// Whether capture's unsettled queue still holds the pass back at `now_ms`. The first call of an unsettled stretch logs it and starts its clock; once [`CAPTURE_WAIT`] has passed the pass reads, and logs that once, until the queue settles.
    fn capture_holds(&self, project: &str, now_ms: i64) -> bool {
        let mut waits = locked(&self.capture_wait);
        let wait = match waits.get(project) {
            Some(wait) => *wait,
            None => {
                reportln!(
                    "daemon: memory_reviewer change detection waits for capture's queue of a project to settle"
                );
                let wait = CaptureWait {
                    since: now_ms,
                    expired: false,
                };
                bounded_insert(&mut waits, project.to_string(), wait);
                wait
            }
        };
        if wait.expired {
            return false;
        }
        let bound = i64::try_from(CAPTURE_WAIT.as_millis()).unwrap_or(i64::MAX);
        if now_ms.saturating_sub(wait.since) < bound {
            return true;
        }
        reportln!(
            "daemon: memory_reviewer change detection reads a session while capture's queue of its project is unsettled after {} minutes",
            CAPTURE_WAIT.as_secs() / 60
        );
        waits.insert(
            project.to_string(),
            CaptureWait {
                expired: true,
                ..wait
            },
        );
        false
    }

    fn capture_settled(&self, project: &str) {
        locked(&self.capture_wait).remove(project);
    }

    fn began(&self, project: &str) -> Option<i64> {
        locked(&self.began).get(project).copied()
    }

    fn note_began(&self, project: &str, began_ms: i64) {
        bounded_insert(&mut locked(&self.began), project.to_string(), began_ms);
    }

    /// Logs once per project that its descriptor scan stopped at a bound, and holds the project back until the tip moves.
    fn note_cut_scan(&self, project: &str, tip: i64) {
        bounded_insert(
            &mut locked(&self.held),
            project.to_string(),
            (tip, i64::MAX),
        );
        let mut cut = locked(&self.cut_scans);
        if cut.len() >= Self::MAX_ENTRIES {
            return;
        }
        if cut.insert(project.to_string()) {
            reportln!(
                "daemon: memory_reviewer change detection stopped a project's session scan at a bound ({MAX_EXAMINED_DESCRIPTORS} message descriptors of the store examined, {MAX_SCANNED_DESCRIPTORS} of the project held, or {} seconds); its sessions are not read until the store changes",
                READ_DEADLINE.as_secs()
            );
        }
    }
}

/// One user message of the session a pass reads.
#[derive(Debug, Clone)]
pub struct SessionMessage {
    /// The native message id.
    pub message_id: String,
    /// Every text block of the message in block order: its descriptor, its source revision, and its artifact digest. Every request judges them again before it is sent, the change key digests them, and a write first checks each is still live.
    pub blocks: Vec<EligibilityCandidate>,
    /// The harness's timestamp, in milliseconds.
    pub written_ms: i64,
    /// The commit that published the message's last text block.
    pub published_seq: i64,
    /// The text the model is shown and a finding's words must stand in: the joined text of the message's blocks, or its head of at most [`MAX_ONE_MESSAGE_BYTES`] where the message was cut.
    pub text: String,
    /// Whether the text was cut at [`MAX_ONE_MESSAGE_BYTES`].
    pub cut: bool,
    /// The whole joined text of a message that was cut, of which [`Self::text`] is the head. It is held for the read and never sent: `keep_linkable` asks it which words stand in a plain-prose paragraph, and [`action`] asks whether they are whole sentences of it as well as of the head, so a wrapped file whose closing line stands past the cut stays a file. A read holds at most three cut messages, since each cut entry passes [`MAX_ONE_MESSAGE_BYTES`] and a read's entries fit [`MAX_MESSAGE_BYTES`], each joined text bounded as `MAX_MESSAGE_BLOCKS` states.
    pub uncut: Option<String>,
    /// Whether an earlier pass covered the message; it is sent as context and grounds no change.
    pub covered: bool,
}

/// The whole text of `message`: its uncut text where it was cut, and none where a cut message carries none.
fn whole_text(message: &SessionMessage) -> Option<&str> {
    match message.cut {
        true => message.uncut.as_deref(),
        false => Some(message.text.as_str()),
    }
}

/// One statement the block delivers, as a pass reads it.
#[derive(Debug, Clone)]
pub struct DeliveredStatement {
    pub row: CanonicalMemory,
    pub decision: DecisionRow,
    pub work: bool,
    /// The commit that first recorded the statement.
    pub stated_seq: i64,
    /// The session and the message that stated it last (`memory_capture::newest_statement`), as the pass read them.
    pub newest: Option<(String, String)>,
}

/// The session a pass covers and what it reads of it.
#[derive(Debug)]
pub struct SessionRead {
    /// The harness whose session it is.
    pub harness: String,
    pub session: String,
    /// The user's messages, oldest first.
    pub messages: Vec<SessionMessage>,
    /// The newest block, by publication, of the messages no earlier pass covered that this pass considered: the pass's receipt names it, so the receipt covers the session through that block. It is the session's newest user block when one request's window held every such message; a longer session is covered over successive passes.
    pub newest: String,
    /// Messages left out for their sensitivity, their egress verdict, a malformed block, or the render check.
    pub withheld: usize,
    /// Messages whose egress verdict or read failed; a pass with any is tried again.
    pub unjudged: usize,
    /// Messages past the request's byte or message bound: covered ones are context the request goes without, and the others stay uncovered for a later pass.
    pub left_out: usize,
    /// When each message of the project's scanned sessions was written, by session and native message id.
    pub written: HashMap<(String, String), i64>,
}

/// How a message changes a statement. The order of the effects is part of the order a pass writes findings in (`order_findings`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Effect {
    /// A new value, choice, or rule for the same thing.
    Replaced,
    /// One part changes, or an exception or condition is added.
    Narrowed,
    /// The statement is pointless now, with no replacement.
    Moot,
    /// Work in progress is finished, cancelled, or set aside.
    Ended,
}

impl Effect {
    fn parse(text: &str) -> Option<Self> {
        match text {
            "replaced" => Some(Self::Replaced),
            "narrowed" => Some(Self::Narrowed),
            "moot" => Some(Self::Moot),
            "ended" => Some(Self::Ended),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Replaced => "replaced",
            Self::Narrowed => "narrowed",
            Self::Moot => "moot",
            Self::Ended => "ended",
        }
    }
}

/// Whose words a change cites, as the model read them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Speaker {
    /// The user's own words.
    User,
    /// Words the user passes on from another source.
    Other,
    /// The answer named no speaker, or the pass settled a `user` reading away because an overlapping finding of the same message did not read the words as the user's.
    Unknown,
}

/// One change of an answer, with its aliases resolved.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    /// The index of the statement in the pass's statements.
    pub statement: usize,
    pub effect: Effect,
    /// The index of the message in the pass's messages.
    pub message: usize,
    /// The words of the message the change cites.
    pub sentence: String,
    pub speaker: Speaker,
    /// Whether the model answered with high confidence, and the answer did not read the statement another way at the same message (`order_findings`).
    pub high: bool,
}

impl Finding {
    fn by_user(&self) -> bool {
        self.speaker == Speaker::User
    }

    /// The text of the row that a pass records of the sentence.
    fn reviewed_text(&self) -> String {
        memory_capture::reviewed_text(self.speaker.recorded(), &self.sentence)
    }
}

impl Speaker {
    /// The speaker a recorded row's rationale carries: none for [`Speaker::Unknown`].
    fn recorded(self) -> Option<memory_capture::Speaker> {
        match self {
            Self::User => Some(memory_capture::Speaker::User),
            Self::Other => Some(memory_capture::Speaker::Other),
            Self::Unknown => None,
        }
    }
}

#[derive(Deserialize)]
struct RawAnswer {
    changes: Vec<Box<serde_json::value::RawValue>>,
}

#[derive(Deserialize)]
struct RawChange {
    statement: String,
    effect: String,
    message: String,
    sentence: String,
    #[serde(default)]
    speaker: Option<String>,
    #[serde(default)]
    confidence: Option<String>,
}

/// The alias of statement `index` and of message `index` in a request.
fn statement_alias(index: usize) -> String {
    format!("s{}", index + 1)
}

fn message_alias(index: usize) -> String {
    format!("m{}", index + 1)
}

fn utc_minute(ms: i64) -> String {
    chrono::DateTime::<chrono::Utc>::from_timestamp_millis(ms).map_or_else(
        || "unknown time".to_string(),
        |at| at.format("%Y-%m-%d %H:%M").to_string(),
    )
}

fn utc_day(ms: Option<i64>) -> String {
    ms.and_then(chrono::DateTime::<chrono::Utc>::from_timestamp_millis)
        .map_or_else(
            || "unknown day".to_string(),
            |at| at.format("%Y-%m-%d").to_string(),
        )
}

/// The message a statement was taken from, as its capture rationale records it, when that message is in this session.
fn source_message(statement: &DeliveredStatement, read_session: &str) -> Option<String> {
    let source = memory_capture::capture_source(&statement.decision);
    source
        .message
        .filter(|_| source.session.as_deref() == Some(read_session))
}

/// The request's user message: the statements of `chunk` and the session's messages, as JSON in a fixed member order.
pub fn request_json(
    statements: &[DeliveredStatement],
    chunk: &[usize],
    read: &SessionRead,
    recorded_ms: &HashMap<i64, i64>,
) -> String {
    let from = |statement: &DeliveredStatement| {
        let source = source_message(statement, &read.session)?;
        read.messages
            .iter()
            .position(|message| message.message_id == source)
            .map(message_alias)
    };
    let listed: Vec<serde_json::Value> = chunk
        .iter()
        .map(|&index| {
            let statement = &statements[index];
            let mut entry = serde_json::Map::new();
            entry.insert("id".into(), statement_alias(index).into());
            entry.insert("section".into(), statement.row.category.clone().into());
            entry.insert(
                "recorded".into(),
                utc_day(recorded_ms.get(&statement.stated_seq).copied()).into(),
            );
            if statement.work {
                entry.insert("work".into(), true.into());
            }
            if let Some(alias) = from(statement) {
                entry.insert("from".into(), alias.into());
            }
            entry.insert("text".into(), statement.row.text_and_mark().into());
            serde_json::Value::Object(entry)
        })
        .collect();
    let written: Vec<serde_json::Value> = read
        .messages
        .iter()
        .enumerate()
        .map(|(index, message)| {
            serde_json::json!({
                "id": message_alias(index),
                "time": utc_minute(message.written_ms),
                "text": message.text,
            })
        })
        .collect();
    serde_json::json!({ "statements": listed, "messages": written }).to_string()
}

/// Whether the render check keeps `request` on the host. Where the scan of the whole JSON text refuses it, a refusal stands for the strings of the JSON ([`check_json`]), or for the user's messages read as one text, since a key's name can end one message and its value stand in the next. The scan cannot tell that value from a word, so a message that ends in a key's name and `=` can keep the request back for an ordinary word behind it. The statements stay out of that text, or a stored one with such an end would stop its project's review. A request that the whole-text scan passes is sent, so this check holds back no session that was sent without it: a name that no `=` follows and its value in the next message leave in one request.
fn render_refuses(request: &str, read: &SessionRead) -> bool {
    let said: Vec<&str> = (read.messages.iter())
        .map(|message| message.text.as_str())
        .collect();
    let refuses = |text: &str| check_render(text.as_bytes(), None).is_err();
    refuses(request) && (check_json(request).is_err() || refuses(&said.join("\n")))
}

/// The statements of `statements` split into requests: by section, in the block's order, each request at most [`MAX_STATEMENT_BYTES`] of statement text and at most 64 statements, and at most [`MAX_REQUESTS_PER_PASS`] requests. Returns the requests and how many statements they leave out: a statement larger than one request, and every statement past the last request.
pub fn chunks(statements: &[DeliveredStatement]) -> (Vec<Vec<usize>>, usize) {
    let mut sections: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    let mut order: Vec<&str> = Vec::new();
    for (index, statement) in statements.iter().enumerate() {
        let section = statement.row.category.as_str();
        if !sections.contains_key(section) {
            order.push(section);
        }
        sections.entry(section).or_default().push(index);
    }
    let mut out: Vec<Vec<usize>> = vec![Vec::new()];
    let mut omitted = 0;
    let mut bytes = 0;
    for section in order {
        for &index in &sections[section] {
            let size = statements[index].row.text_and_mark().len();
            if size > MAX_STATEMENT_BYTES {
                omitted += 1;
                continue;
            }
            let full = out
                .last()
                .is_some_and(|request| request.len() >= MAX_CHANGES_PER_ANSWER);
            if full || bytes + size > MAX_STATEMENT_BYTES {
                if out.len() == MAX_REQUESTS_PER_PASS {
                    omitted += 1;
                    continue;
                }
                out.push(Vec::new());
                bytes = 0;
            }
            out.last_mut().expect("one request").push(index);
            bytes += size;
        }
    }
    out.retain(|chunk| !chunk.is_empty());
    (out, omitted)
}

/// The changes `text` names, read in the closed form of [`SYSTEM_TEXT`]: an alias outside the request, an effect or speaker outside its words, an entry that is not an object, or an empty sentence drops that change. `None` for an answer that is not the object or whose `changes` holds more than 64 entries, counted before any entry drops. A fenced object reads as the object.
pub fn parse_answer(text: &str, chunk: &[usize], messages: usize) -> Option<Vec<Finding>> {
    let body = unfenced(text);
    if !body.starts_with('{') {
        return None;
    }
    let answer = serde_json::from_str::<RawAnswer>(body).ok()?;
    // An answer past the bound is read as cut short, so the pass asks again rather than settle on part of it.
    if answer.changes.len() > MAX_CHANGES_PER_ANSWER {
        return None;
    }
    let statement_of = |alias: &str| {
        chunk
            .iter()
            .copied()
            .find(|&index| statement_alias(index) == alias)
    };
    let message_of = |alias: &str| (0..messages).find(|&index| message_alias(index) == alias);
    Some(
        answer
            .changes
            .into_iter()
            .filter_map(|value| {
                if !value.get().trim_start().starts_with('{') {
                    return None;
                }
                let raw: RawChange = serde_json::from_str(value.get()).ok()?;
                let speaker = match raw.speaker.as_deref() {
                    Some("user") => Speaker::User,
                    Some("other") => Speaker::Other,
                    None => Speaker::Unknown,
                    Some(_) => return None,
                };
                let high = match raw.confidence.as_deref() {
                    Some("high") => true,
                    Some("low") | None => false,
                    Some(_) => return None,
                };
                let sentence = raw.sentence.trim().to_string();
                if sentence.is_empty() || sentence.len() > MAX_SENTENCE_BYTES {
                    return None;
                }
                Some(Finding {
                    statement: statement_of(&raw.statement)?,
                    effect: Effect::parse(&raw.effect)?,
                    message: message_of(&raw.message)?,
                    sentence,
                    speaker,
                    high,
                })
            })
            .collect(),
    )
}

/// Whether `finding` holds against the stores: the words stand in the message, no earlier pass covered the message, the message is not the one the statement was taken from and is later than the statement, and the effect fits the statement (only work in progress ends). A message is later by its own time: written after the message the statement was taken from, or after the message that stated it again where capture recorded one (`memory_capture::newest_statement`), when the scan found when that message was written, and otherwise written after the commit that first recorded the statement, whose time `recorded_ms` holds by commit. A message published late, as one of a session resumed after the statement was recorded, is ordered by when the user wrote it. Publication order decides only for a statement whose commit time the store did not give.
pub fn grounded(
    finding: &Finding,
    statements: &[DeliveredStatement],
    read: &SessionRead,
    recorded_ms: &HashMap<i64, i64>,
) -> bool {
    let statement = &statements[finding.statement];
    let message = &read.messages[finding.message];
    let source = memory_capture::capture_source(&statement.decision);
    let own = source.session.as_deref() == Some(read.session.as_str())
        && source.message.as_deref() == Some(message.message_id.as_str());
    let source_written = (statement.newest.clone())
        .or(source.session.zip(source.message))
        .and_then(|key| read.written.get(&key).copied());
    let stated_ms = source_written.or_else(|| recorded_ms.get(&statement.stated_seq).copied());
    let later = match stated_ms {
        Some(stated_ms) => message.written_ms > stated_ms,
        None => message.published_seq > statement.stated_seq,
    };
    message.text.contains(&finding.sentence)
        && !message.covered
        && !own
        && later
        && (finding.effect != Effect::Ended || statement.work)
}

/// What a grounded finding writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// The sentence is approved as the user's statement and the old statement is retired.
    Replace,
    /// The old statement stays delivered, marked contested by the sentence.
    Contest,
    /// The old statement is retired, naming the sentence.
    Retire,
    /// The work in progress ends, naming the sentence.
    End,
}

/// The action for a grounded finding: the effect, held to a contest when the model's confidence is low, when the words are not the user's own, or when they are not whole sentences both of the text the model was shown ([`SessionMessage::text`]) and, for a message that was cut, of its uncut text ([`SessionMessage::uncut`]), or end where the message was cut. A message marked cut that carries no uncut text is held to a contest. The text the model was shown is asked first, so this function parses no uncut text for a finding that text holds to a contest, nor for one that narrows. The pass asks this only of the findings that `keep_linkable` leaves, which stand in a plain-prose paragraph of the whole text.
pub fn action(finding: &Finding, message: &SessionMessage) -> Action {
    if !finding.high || !finding.by_user() {
        return Action::Contest;
    }
    let states = |text: &str| memory_capture::states_whole_sentences(text, &finding.sentence);
    let full = whole_text(message);
    let whole = || {
        states(&message.text)
            && !(message.cut && ends_at_cut(&message.text, &finding.sentence))
            && full.is_some_and(|full| !message.cut || states(full))
    };
    match finding.effect {
        Effect::Narrowed => Action::Contest,
        _ if !whole() => Action::Contest,
        Effect::Moot => Action::Retire,
        Effect::Ended => Action::End,
        Effect::Replaced => Action::Replace,
    }
}

/// Whether `words` end where `text` was cut: a stretch of them, as capture compares it ([`memory_capture::each_stretch`]), ends at the end of the trimmed text.
fn ends_at_cut(text: &str, words: &str) -> bool {
    let cut_at = text.trim_end().len();
    let mut at_cut = false;
    memory_capture::each_stretch(text, words, |_, end| {
        at_cut = end == cut_at;
        !at_cut
    });
    at_cut
}

/// Counts of one pass's outcome, for its log line, and what the worker does next.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PassOutcome {
    pub requests: usize,
    pub findings: usize,
    pub ungrounded: usize,
    pub replaced: usize,
    pub contested: usize,
    pub retired: usize,
    pub ended: usize,
    pub refused: usize,
    /// Statements past the pass's requests.
    pub omitted: usize,
    /// Requests the render check refused before they were sent.
    pub render_refused: usize,
    /// Whether the pass recorded its receipt for a session.
    pub covered: bool,
    /// A provider's rejection, which closes review for the rest of the process.
    pub rejection: Option<Rejection>,
    /// Whether the attempts at the frontier were spent before the review of its messages was complete, also behind complete answers whose changes were not written; the receipt's payload carries it.
    pub exhausted: bool,
}

/// The payload of a pass's receipt: the pass's counts, as the outcome of a pass that covered its messages. A receipt exists only for such a pass, so the payload states `covered` as true; `exhausted` tells a receipt written at the end of the attempts from one written on every answer.
fn receipt_payload(outcome: &PassOutcome) -> String {
    format!(
        "{:?}",
        PassOutcome {
            covered: true,
            ..outcome.clone()
        }
    )
}

fn intent(key: String, request: &str, cause: &str) -> CommitIntent {
    CommitIntent {
        producer: PRODUCER.to_string(),
        operation_key: key,
        request_digest: format!("{:x}", Sha256::digest(request.as_bytes())),
        actor: "memory-reviewer".to_string(),
        cause: cause.to_string(),
    }
}

/// The identity of the receipt that covers `session` through the user block `covers`.
fn pass_intent(
    project: &ProjectBinding,
    harness: &str,
    session: &str,
    covers: &str,
) -> CommitIntent {
    let key = format!("{}#pass#{harness}#{session}#{covers}", project.digest());
    intent(
        key.clone(),
        &key,
        "change detection covered a session's messages",
    )
}

/// When `project`'s session review began, in milliseconds: the time the Kernel recorded the commit of the project's first pass, which this call makes when no pass has. Every later call replays that commit's receipt, so the time is the same in every process.
fn review_began(store: &KernelStore, project: &ProjectBinding) -> Result<i64, KernelError> {
    let key = format!("{}#began", project.digest());
    let receipt = store.commit(
        intent(key.clone(), &key, "change detection began for a project"),
        |_| Ok(String::new()),
    )?;
    store
        .commits_recorded_at(&[receipt.commit_seq])?
        .get(&receipt.commit_seq)
        .copied()
        .ok_or(KernelError::NotFound)
}

fn identity_value<'a>(detail: &'a kernel::SourceDescriptorDetail, field: &str) -> Option<&'a str> {
    detail
        .identity
        .iter()
        .find(|(name, _)| name == field)
        .map(|(_, value)| value.as_str())
}

/// A message block as the scan finds it.
#[derive(Debug, Clone)]
struct Block {
    object_id: String,
    /// The harness that published the block; a session is one harness's session.
    harness: String,
    session: String,
    message_id: String,
    /// `None` for an index that does not read as one.
    block_index: Option<u64>,
    written_ms: i64,
    published_seq: i64,
    sensitivity: Sensitivity,
    handle: ArtifactHandle,
    span: Option<(u64, u64)>,
}

impl Block {
    fn candidate(&self) -> EligibilityCandidate {
        EligibilityCandidate {
            object_id: self.object_id.clone(),
            source_revision: self.written_ms,
            artifact_digest: Some(self.handle.digest.clone()),
        }
    }
}

/// A session the pass found to read: its user blocks, the newest of them by publication, the block through which earlier passes covered it, and when each message of the project's scanned sessions was written.
struct Found {
    harness: String,
    session: String,
    newest: String,
    blocks: Vec<Block>,
    /// The latest block an earlier pass's receipt names, as its place in publication order; `None` for a session no pass covered any part of.
    covered_through: Option<(i64, String)>,
    written: HashMap<(String, String), i64>,
}

impl Block {
    /// The block's place in publication order: the commit that published it, then its object id, which orders the blocks of one commit.
    fn published(&self) -> (i64, &str) {
        (self.published_seq, self.object_id.as_str())
    }
}

/// When a pass looks for a session and the limits of the look.
struct Look<'a> {
    moment: Moment,
    now_ms: i64,
    /// When the project's session review began; the loop reads no session that ended more than [`HISTORY`] before it.
    began_ms: i64,
    /// Bounds the descriptor scan: a page starts only inside it.
    budget: &'a EvalBudget,
    /// Message descriptors of the store the scan examines at most: [`MAX_EXAMINED_DESCRIPTORS`] on a pass.
    examine: usize,
}

/// A session's newest message: when it was written and the commit that published it.
type SessionSpan = (i64, i64);

/// A session the scan found: its newest message, when its first message was written, its harness and session id, and its blocks in scan order.
type ScannedSession<'a> = (SessionSpan, i64, (String, String), Vec<&'a Block>);

/// Messages one request carries at most, whatever their size.
const MAX_MESSAGES: usize = 512;
/// Text blocks one message may hold and still be read: a message with more is withheld before its verdict and before any block is read. Source capture retains a block of at most 64 KiB ([`MAX_SOURCE_UNIT_BYTES`]), and a message that holds a longer block is withheld when that block is read, so one message's joined text is at most 64 such blocks and the 63 line feeds between them, 4 MiB and 63 bytes, before its cut at [`MAX_ONE_MESSAGE_BYTES`]. A typed message holds a few text blocks; attachments and injected context are not blocks of it.
const MAX_MESSAGE_BLOCKS: usize = 64;

/// The session a pass reads, with its user messages up to [`MAX_MESSAGE_BYTES`]. A session is one harness's session. The candidates are the project's [`MAX_SESSIONS_CONSIDERED`] most recent sessions that hold a user message, by their newest message; on the worker's loop a candidate waits until it has been quiet for [`QUIET`] or a session that started after its newest message has begun, and a candidate that ended more than [`HISTORY`] before the review began is left unread; at a session's end every candidate is read at once. The oldest candidate whose newest user block no pass covered is read. [`Reading::Nothing`] when every candidate is covered or left unread; [`Reading::Waiting`] when only candidates still going are not; [`Reading::Cut`] when the scan stopped at a bound: the descriptors it may examine or hold, or the end of `look`'s budget.
fn read_session(
    store: &KernelStore,
    project: &ProjectBinding,
    look: &Look<'_>,
    allowed: &dyn Fn(&[EligibilityCandidate]) -> Option<Vec<bool>>,
) -> Result<Reading, KernelError> {
    let (moment, now_ms) = (look.moment, look.now_ms);
    let quiet_ms = i64::try_from(QUIET.as_millis()).unwrap_or(i64::MAX);
    let history_before = look
        .began_ms
        .saturating_sub(i64::try_from(HISTORY.as_millis()).unwrap_or(i64::MAX));
    let acquire_by = look
        .budget
        .deadline()
        .unwrap_or_else(|| std::time::Instant::now() + READ_DEADLINE);
    let (_, found) = store.preview(acquire_by, |preview| {
        let mut blocks: Vec<Block> = Vec::new();
        let mut after: Option<String> = None;
        let mut examined = 0;
        loop {
            // The reader is held for the whole scan, so each page starts only inside the budget.
            if look.budget.is_exhausted() {
                return Ok(None);
            }
            let page = preview.live_source_descriptors_with(
                OccurrenceClass::Messages,
                "project_id",
                &[project.digest()],
                after.as_deref(),
                DESCRIPTOR_PAGE,
            )?;
            examined += DESCRIPTOR_PAGE.get();
            for row in page.rows {
                let detail = &row.detail;
                let (Some(session), Some(message_id), Some(block)) = (
                    identity_value(detail, "session_id"),
                    identity_value(detail, "message_id"),
                    identity_value(detail, "block_index"),
                ) else {
                    continue;
                };
                let Ok(written_ms) = detail.revision.parse::<i64>() else {
                    continue;
                };
                blocks.push(Block {
                    object_id: row.object_id.clone(),
                    harness: identity_value(detail, "harness")
                        .unwrap_or_default()
                        .to_string(),
                    session: session.to_string(),
                    message_id: message_id.to_string(),
                    block_index: block.parse().ok(),
                    written_ms,
                    published_seq: row.created_commit_seq,
                    sensitivity: row.sensitivity,
                    handle: ArtifactHandle {
                        digest: detail.artifact_digest.clone(),
                        evidence_id: detail.evidence_id.clone(),
                    },
                    span: detail.span,
                });
            }
            match page.next {
                None => break,
                Some(_) if examined >= look.examine || blocks.len() >= MAX_SCANNED_DESCRIPTORS => {
                    return Ok(None);
                }
                Some(next) => after = Some(next),
            }
        }
        // When each message was written, by session and native id, for grounding a change against the message a statement came from.
        let mut written: HashMap<(String, String), i64> = HashMap::new();
        // Each session's newest message, its first, and its blocks in scan order, by harness and session.
        let mut sessions: HashMap<(String, String), (SessionSpan, i64, Vec<&Block>)> =
            HashMap::new();
        for block in &blocks {
            written
                .entry((block.session.clone(), block.message_id.clone()))
                .and_modify(|at| *at = (*at).min(block.written_ms))
                .or_insert(block.written_ms);
            let at = (block.written_ms, block.published_seq);
            let (newest, first, held) = sessions
                .entry((block.harness.clone(), block.session.clone()))
                .or_insert((at, block.written_ms, Vec::new()));
            *newest = (*newest).max(at);
            *first = (*first).min(block.written_ms);
            held.push(block);
        }
        let mut sessions: Vec<ScannedSession<'_>> = sessions
            .into_iter()
            .map(|(key, (newest, first, held))| (newest, first, key, held))
            .collect();
        sessions
            .sort_by(|left, right| (right.0, right.1, &right.2).cmp(&(left.0, left.1, &left.2)));
        let starts: Vec<i64> = sessions.iter().map(|(_, first, _, _)| *first).collect();
        // The candidates, newest first, each with its user blocks: the writer is the source class the Kernel admitted each block under. A session that holds no user block takes no place among them.
        let mut candidates: Vec<(i64, &(String, String), Vec<Block>)> = Vec::new();
        for ((newest_ms, _), _, key, held) in &sessions {
            if candidates.len() == MAX_SESSIONS_CONSIDERED {
                break;
            }
            let mut mine = Vec::new();
            for block in held {
                // Each admission is read under the scan's reader, so it starts only inside the scan's budget.
                if look.budget.is_exhausted() {
                    return Ok(None);
                }
                let user = preview
                    .subject_admission(&block.object_id)?
                    .is_some_and(|(prior, _)| prior.source_class == SourceClass::ExplicitUser);
                if user {
                    mine.push((*block).clone());
                }
            }
            if !mine.is_empty() {
                candidates.push((*newest_ms, key, mine));
            }
        }
        // On the worker's loop a session is read once it is quiet or a session that started after its newest message has begun; the earliest time a waiting one becomes quiet is when to look again.
        let mut waiting: Option<i64> = None;
        // Oldest candidate first, so a session that ended before a newer one is read before it.
        for (newest_ms, (harness, session), mut mine) in candidates.into_iter().rev() {
            if moment == Moment::Idle && newest_ms < history_before {
                continue;
            }
            let ended = now_ms.saturating_sub(newest_ms) >= quiet_ms
                || starts.iter().any(|first| *first > newest_ms);
            if moment == Moment::Idle && !ended {
                let quiet_at = newest_ms.saturating_add(quiet_ms);
                waiting = Some(waiting.map_or(quiet_at, |at| at.min(quiet_at)));
                continue;
            }
            let Some(newest) = mine
                .iter()
                .max_by_key(|block| block.published())
                .map(|block| block.object_id.clone())
            else {
                continue;
            };
            // Each receipt is read under the scan's reader, so it starts only inside the scan's budget.
            if look.budget.is_exhausted() {
                return Ok(None);
            }
            if preview
                .stored_receipt(pass_intent(project, harness, session, &newest))?
                .is_some()
            {
                continue;
            }
            // The latest block an earlier pass's receipt names: what was published up to it was considered then.
            let mut by_publication: Vec<&Block> = mine.iter().collect();
            by_publication.sort_by_key(|block| std::cmp::Reverse(block.published()));
            let mut covered_through = None;
            // The newest block holds no receipt, as the read above found.
            for block in by_publication.into_iter().skip(1) {
                if look.budget.is_exhausted() {
                    return Ok(None);
                }
                if preview
                    .stored_receipt(pass_intent(project, harness, session, &block.object_id))?
                    .is_some()
                {
                    covered_through = Some((block.published_seq, block.object_id.clone()));
                    break;
                }
            }
            // Oldest first by the harness's time; messages written at one time keep the order they were published in.
            mine.sort_by(|left, right| {
                (
                    left.written_ms,
                    left.published_seq,
                    &left.message_id,
                    left.block_index,
                )
                    .cmp(&(
                        right.written_ms,
                        right.published_seq,
                        &right.message_id,
                        right.block_index,
                    ))
            });
            return Ok(Some(Ok(Found {
                harness: harness.clone(),
                session: session.clone(),
                newest,
                blocks: mine,
                covered_through,
                written,
            })));
        }
        Ok(Some(Err(waiting)))
    })?;
    let found = match found {
        None => return Ok(Reading::Cut),
        Some(Err(Some(quiet_at))) => return Ok(Reading::Waiting(quiet_at)),
        Some(Err(None)) => return Ok(Reading::Nothing),
        Some(Ok(found)) => found,
    };
    // The scan's last read can end after the budget did. A selection with no budget left judges no message, and the read is cut as a scan that stopped at its bound is.
    let Some(picked) = messages_of(store, &found, look.budget, allowed) else {
        return Ok(Reading::Cut);
    };
    Ok(Reading::Read(SessionRead {
        harness: found.harness,
        session: found.session,
        messages: picked.messages,
        newest: picked.covers.unwrap_or(found.newest),
        withheld: picked.withheld,
        unjudged: picked.unjudged,
        left_out: picked.left_out,
        written: found.written,
    }))
}

/// What a pass found to read.
#[derive(Debug)]
enum Reading {
    Read(SessionRead),
    /// No session holds a user message the pass has not covered.
    Nothing,
    /// The sessions left to read have not ended yet; the first becomes quiet at the time given, in milliseconds.
    Waiting(i64),
    /// The scan stopped at a bound before it had read every message descriptor: the store holds more than a pass examines, the project more than a pass holds, or the scan's budget ended. A scan that leaves the selection no budget is cut too.
    Cut,
}

/// What [`messages_of`] picked and what it left out.
struct Picked {
    messages: Vec<SessionMessage>,
    withheld: usize,
    unjudged: usize,
    left_out: usize,
    /// The newest block, by publication, of the uncovered messages the selection considered; `None` when it considered none.
    covers: Option<String>,
}

/// The request entry of a message as [`request_json`] writes it, which the byte bound charges.
fn encoded_size(index: usize, text: &str, written_ms: i64) -> usize {
    serde_json::json!({ "id": message_alias(index), "time": utc_minute(written_ms), "text": text })
        .to_string()
        .len()
        + 1
}

/// The messages of `found`, oldest first. Messages no earlier pass covered are considered first, in the order they were published, then covered ones as context, newest first, while their encoded request entries fit [`MAX_MESSAGE_BYTES`] and at most [`MAX_MESSAGES`]; each text is cut at [`MAX_ONE_MESSAGE_BYTES`]. The blocks of one message are joined in block order, and a message's blocks are read only when it is considered.
///
/// The uncovered messages a full window leaves out were all published after the ones the selection considered, so [`Picked::covers`], the newest block of the considered ones, is a frontier: a receipt that names it covers what the pass considered and leaves the rest uncovered for the next pass.
///
/// A message is withheld when it holds more than [`MAX_MESSAGE_BLOCKS`] blocks, when a block of it is `Secret`, refused by the Kernel's egress verdict for the configured model, has an index or span that does not read, is longer than [`MAX_SOURCE_UNIT_BYTES`], is not UTF-8, when it fails the render check, or when its entry alone passes the window; a withheld message is considered. A message is unjudged when its verdict or a read failed, or when `budget`, the read's one budget, ended before it was judged. The selection ends at the first unjudged message: a read that holds one sends no request, so the messages after it are neither judged nor read.
///
/// `None` when `budget` is spent before the selection starts: the scan used the read's whole budget, and the read is cut.
fn messages_of(
    store: &KernelStore,
    found: &Found,
    budget: &EvalBudget,
    allowed: &dyn Fn(&[EligibilityCandidate]) -> Option<Vec<bool>>,
) -> Option<Picked> {
    if budget.is_exhausted() {
        return None;
    }
    // The message's blocks in block order, by message id in the order of each message's first block.
    let mut order: Vec<&str> = Vec::new();
    let mut grouped: HashMap<&str, Vec<&Block>> = HashMap::new();
    for block in &found.blocks {
        grouped
            .entry(block.message_id.as_str())
            .or_insert_with(|| {
                order.push(block.message_id.as_str());
                Vec::new()
            })
            .push(block);
    }
    // Each message's place in publication order: that of its last-published block.
    let published: HashMap<&str, (i64, &str)> = grouped
        .iter()
        .map(|(id, group)| {
            let last = group.iter().map(|block| block.published()).max();
            (*id, last.unwrap_or_default())
        })
        .collect();
    let through = found
        .covered_through
        .as_ref()
        .map(|(seq, object)| (*seq, object.as_str()));
    let covered = |id: &str| through.is_some_and(|through| published[id] <= through);
    // Covered context newest first; the uncovered messages before it, in publication order.
    let (context, mut picking): (Vec<&str>, Vec<&str>) =
        order.iter().rev().copied().partition(|id| covered(id));
    picking.sort_by_key(|id| published[id]);
    let uncovered = picking.len();
    picking.extend(context);
    let mut kept: Vec<(usize, SessionMessage)> = Vec::new();
    let mut picked = Picked {
        messages: Vec::new(),
        withheld: 0,
        unjudged: 0,
        left_out: 0,
        covers: None,
    };
    let mut bytes = 0;
    // The newest block of the uncovered messages considered so far. They are considered in publication order, so the last one considered is the newest.
    let mut covers: Option<&str> = None;
    for (index, id) in picking.into_iter().enumerate() {
        let group = &grouped[id];
        let pending = index < uncovered;
        if bytes >= MAX_MESSAGE_BYTES || kept.len() >= MAX_MESSAGES {
            picked.left_out += 1;
            continue;
        }
        let covered_before = covers;
        if pending {
            covers = Some(published[id].1);
        }
        // A message's joined text is bounded before its verdict is asked and before any block is read.
        if group.len() > MAX_MESSAGE_BLOCKS {
            picked.withheld += 1;
            continue;
        }
        let mut owned: Vec<Block> = group.iter().map(|block| (*block).clone()).collect();
        // A message's blocks are joined in their native order, whatever order their revisions fall in.
        owned.sort_by_key(|block| block.block_index);
        let written_ms = owned
            .iter()
            .map(|block| block.written_ms)
            .min()
            .unwrap_or_default();
        let mut indices: Vec<Option<u64>> = owned.iter().map(|block| block.block_index).collect();
        let malformed = indices.iter().any(Option::is_none) || {
            indices.sort_unstable();
            indices.windows(2).any(|pair| pair[0] == pair[1])
        };
        if malformed
            || owned
                .iter()
                .any(|block| block.sensitivity == Sensitivity::Secret)
        {
            picked.withheld += 1;
            continue;
        }
        let candidates: Vec<EligibilityCandidate> = owned.iter().map(Block::candidate).collect();
        // Each verdict starts inside the read's budget, so the selection's judgements and reads end with it however many messages the window holds.
        if budget.is_exhausted() {
            picked.unjudged += 1;
            break;
        }
        match allowed(&candidates) {
            None => {
                picked.unjudged += 1;
                break;
            }
            Some(verdicts) if !verdicts.iter().all(|permitted| *permitted) => {
                picked.withheld += 1;
                continue;
            }
            Some(_) => {}
        }
        let mut text = String::new();
        let mut failed = false;
        let mut readable = true;
        for block in &owned {
            let Ok(bytes) = store.read_artifact(&block.handle) else {
                failed = true;
                break;
            };
            let slice = match block.span {
                Some((start, end)) => match (usize::try_from(start), usize::try_from(end)) {
                    (Ok(start), Ok(end)) => bytes.get(start..end),
                    _ => None,
                },
                None => Some(bytes.as_slice()),
            };
            // A block longer than source capture retains withholds its message before the block is copied, decoded or joined.
            let Some(Ok(part)) = slice
                .filter(|part| part.len() <= MAX_SOURCE_UNIT_BYTES)
                .map(std::str::from_utf8)
            else {
                readable = false;
                break;
            };
            if !text.is_empty() {
                text.push('\n');
            }
            text.push_str(part);
        }
        if failed {
            picked.unjudged += 1;
            break;
        }
        if !readable
            || text.trim().is_empty()
            || check_whole_artifact(text.as_bytes(), None).is_err()
        {
            picked.withheld += 1;
            continue;
        }
        let cut = text.len() > MAX_ONE_MESSAGE_BYTES;
        let uncut = cut.then(|| {
            let head = text[..text.floor_char_boundary(MAX_ONE_MESSAGE_BYTES)].to_owned();
            std::mem::replace(&mut text, head)
        });
        let size = encoded_size(kept.len(), &text, written_ms);
        if size > MAX_MESSAGE_BYTES {
            // An entry no window holds, as a cut text whose escapes pass the window: no later pass could send it either.
            picked.withheld += 1;
            continue;
        }
        if bytes + size > MAX_MESSAGE_BYTES {
            // The window is full: this message, judged and read to learn its size, is left out, and every one after it is left out without being judged or read. An uncovered one is not considered, so it stays uncovered.
            bytes = MAX_MESSAGE_BYTES;
            picked.left_out += 1;
            covers = covered_before;
            continue;
        }
        bytes += size;
        let published_seq = published[id].0;
        let position = order
            .iter()
            .position(|other| *other == id)
            .unwrap_or_default();
        kept.push((
            position,
            SessionMessage {
                message_id: owned[0].message_id.clone(),
                blocks: owned.iter().map(Block::candidate).collect(),
                written_ms,
                published_seq,
                text,
                cut,
                uncut,
                covered: !pending,
            },
        ));
    }
    kept.sort_by_key(|(position, _)| *position);
    picked.messages = kept.into_iter().map(|(_, message)| message).collect();
    picked.covers = covers.map(str::to_string);
    Some(picked)
}

/// The Kernel's egress verdict for the configured model on each of `candidates`, judged inside `budget`: a block is sent only when the verdict permits it. `None` when the judgement failed or its snapshot is not one a grant may rest on, which sends none of them.
fn egress_allowed(
    store: &KernelStore,
    project: &ProjectBinding,
    candidates: &[EligibilityCandidate],
    budget: &EvalBudget,
) -> Option<Vec<bool>> {
    let scope = ProjectScope::new(project.digest()).ok()?;
    let mut permitted = Vec::with_capacity(candidates.len());
    for chunk in candidates.chunks(MAX_ELIGIBILITY_CANDIDATES) {
        let batch = store
            .judge_surface_eligibility_within_budget(
                &scope,
                ArtifactDestination::ConfiguredModel,
                Surface::ExplicitSearch,
                chunk,
                budget,
            )
            .ok()?;
        if batch.verdicts.len() != chunk.len() || batch.snapshot.classification_generation.is_none()
        {
            return None;
        }
        permitted.extend(batch.verdicts.iter().map(|verdict| verdict.permits()));
    }
    Some(permitted)
}

/// What the check before a request found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Recheck {
    /// Every block is permitted and every statement of the chunk is delivered with the line the request carries.
    Allowed,
    /// The Kernel now refuses a block, or a statement's line changed or left the block: the request stays local and the pass tries again later.
    Refused(&'static str),
    /// A verdict or the delivered block could not be read: the pass counts as unjudged.
    Unread(&'static str),
}

/// Whether every block of `messages` is still permitted to the configured model, each at its own revision, and every statement of `chunk` is still delivered with the line the request carries, a contest's excerpt included: judged again before each request and once more just before the producer receives it, so a request carries nothing the Kernel refused before that last local check.
fn still_allowed(
    store: &KernelStore,
    project: &ProjectBinding,
    messages: &[SessionMessage],
    statements: &[DeliveredStatement],
    chunk: &[usize],
    memory_budget_tokens: f64,
    row_handle: RowHandle,
) -> Recheck {
    let candidates: Vec<EligibilityCandidate> = messages
        .iter()
        .flat_map(|message| message.blocks.iter().cloned())
        .collect();
    let budget = EvalBudget::new(
        Some(std::time::Instant::now() + READ_DEADLINE),
        Arc::default(),
    );
    match egress_allowed(store, project, &candidates, &budget) {
        None => return Recheck::Unread("a block verdict"),
        Some(verdicts) if !verdicts.iter().all(|&ok| ok) => {
            return Recheck::Refused("a message block");
        }
        Some(_) => {}
    }
    let Ok(delivered) = read_statements(store, project, memory_budget_tokens, row_handle) else {
        return Recheck::Unread("the delivered block");
    };
    let lines: HashMap<&str, (&str, &str)> = delivered
        .iter()
        .map(|statement| {
            (
                statement.row.object_id.as_str(),
                (statement.row.content.as_str(), statement.row.mark.as_str()),
            )
        })
        .collect();
    if chunk.iter().all(|&index| {
        let row = &statements[index].row;
        lines.get(row.object_id.as_str()) == Some(&(row.content.as_str(), row.mark.as_str()))
    }) {
        Recheck::Allowed
    } else {
        Recheck::Refused("a statement line")
    }
}

/// The statements a block whose lines open with `row_handle` delivers now under `memory_budget_tokens` that pass the render check, each with the commit that first recorded it.
pub fn read_statements(
    store: &KernelStore,
    project: &ProjectBinding,
    memory_budget_tokens: f64,
    row_handle: RowHandle,
) -> Result<Vec<DeliveredStatement>, KernelError> {
    let delivered = delivered_rows(store, project, memory_budget_tokens, row_handle)?;
    let ids: Vec<_> = (delivered.iter())
        .map(|(_, decision)| decision.object_id.clone())
        .collect();
    let repeats = store.newest_decision_events(&ids, memory_capture::STATED_AGAIN)?;
    Ok(delivered
        .into_iter()
        .filter(|(row, _)| check_render(row.text_and_mark().as_bytes(), None).is_ok())
        .map(|(row, decision)| DeliveredStatement {
            work: row.category == CURRENT_WORK_SECTION,
            stated_seq: memory_capture::stated_commit(&decision),
            newest: memory_capture::newest_statement(&decision, repeats.get(&decision.object_id)),
            row,
            decision,
        })
        .collect())
}

/// What a pass may write beside a change: whether capture's consent lets it record the user's sentence as a row of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Writes {
    /// Whether capture's consent holds for the root (`memory_enabled`, `auto_promote` and `memory_auto_capture`, each in the user tier and in the root's own load): the pass sends the user's messages, and records a sentence of them as a row of its own, only then.
    pub record_sentences: bool,
}

/// The row a finding names as what changed its statement: a delivered row of the same session and message whose quotation holds the finding's words, or whose text does where the record masks a part of the quotation, else a row the pass records for them, approved for a replacement. Every action but a contest needs them as whole sentences of that row: `MySQL is optional.` holds the letters of `SQL is optional.` and does not say it. `None` when no row of the message holds the sentence and the user's consent leaves capture off. `renamed` maps each statement this pass rewrote to the row that superseded it, so a finding names the statement's live row: the delivered row of a statement the pass contested, and the labeled row of one it replaced, retired or ended, which explicit search serves with what changed it.
fn later_row(
    envelope: &mut kernel::Envelope<'_>,
    project: &ProjectBinding,
    (statements, renamed): (&[DeliveredStatement], &HashMap<String, String>),
    read: &SessionRead,
    finding: &Finding,
    action: Action,
    writes: Writes,
) -> Result<Option<String>, KernelError> {
    let approve = action == Action::Replace;
    let target = &statements[finding.statement];
    let message = &read.messages[finding.message];
    let holds = |text: &str| {
        if action == Action::Contest {
            return text.contains(&finding.sentence);
        }
        // Alone, a stored sentence that opens as a list item does is no prose, so the text is read behind a sentence as well, as it stood in its message. That one is in lowercase, which leaves it to the text whether its sentences open with a capital.
        [text, &format!("said. {text}")]
            .into_iter()
            .any(|text| memory_capture::states_whole_sentences(text, &finding.sentence))
    };
    let reuse = statements.iter().find(|statement| {
        source_message(statement, &read.session).as_deref() == Some(message.message_id.as_str())
            && memory_capture::capture_source(&statement.decision)
                .quote
                .is_some_and(|quote| {
                    let said = memory_capture::unattributed(&statement.decision.payload.summary);
                    holds(&quote) || contains_redaction_token(&quote) && holds(said)
                })
            && statement.decision.object_id != target.decision.object_id
    });
    // A row of the message read in the snapshot is named only while the Kernel still serves it as the action needs: delivered for a replacement, on explicit search at normal sensitivity otherwise. A row this pass rewrote is named while explicit search serves it, for a replacement too: a later message of the session changed that sentence, so the statement it replaced is retired by it and the sentence is not delivered again. One no longer served writes nothing, so its words are not recorded a second time.
    if let Some(statement) = reuse {
        let id = statement.decision.object_id.as_str();
        let rewritten = renamed.get(id);
        let id = rewritten.map_or(id, String::as_str);
        let served = envelope.served_rows_for(&[id], None)?;
        let live = envelope
            .object_state(id)?
            .is_some_and(|state| state.object.invalidated_commit_seq.is_none());
        let usable = served.get(id).is_some_and(|row| {
            if approve && rewritten.is_none() {
                row.visibility(Surface::AutoInject) == kernel::SurfaceVisibility::Visible
            } else {
                row.object.sensitivity == Sensitivity::Normal
                    && row.visibility(Surface::ExplicitSearch) != kernel::SurfaceVisibility::Hidden
            }
        });
        return Ok((live && usable).then(|| id.to_string()));
    }
    if !writes.record_sentences {
        return Ok(None);
    }
    memory_capture::record_reviewed_sentence(
        envelope,
        project,
        &ReviewedSentence {
            session: &read.session,
            message: &message.message_id,
            text: &message.text,
            sentence: &finding.sentence,
            category: &target.decision.decision_kind,
            current_work: states_work(target, finding),
            speaker: finding.speaker.recorded(),
        },
        approve,
    )
    .map(Some)
}

/// Whether the sentence of `finding` states work in progress: one that replaces or narrows such work does; one that ends it or makes it moot states that the work is over.
fn states_work(target: &DeliveredStatement, finding: &Finding) -> bool {
    target.work && !matches!(finding.effect, Effect::Ended | Effect::Moot)
}

/// What one finding came to.
enum Applied {
    /// The change was written, with the row that superseded the statement.
    Written(Action, String),
    /// The stores left the statement as it was, or an earlier attempt already wrote this change.
    Unchanged,
    /// The user rejected the words of the sentence, or the lookup of that did not reach its end. They change nothing: a replacement would deliver them again, and a contest would put them on the line of the statement in every block.
    Rejected,
}

/// Whether every block of `message` is still live, holds the bytes the pass read, and is served below `Secret` and not hidden on explicit search, checked inside the commit that writes from it: a session deleted, or a block whose evidence was reclassified `Secret`, while the request waited grounds no change.
fn message_live(
    envelope: &kernel::Envelope<'_>,
    message: &SessionMessage,
) -> Result<bool, KernelError> {
    if message.blocks.is_empty() {
        return Ok(false);
    }
    let ids: Vec<&str> = message
        .blocks
        .iter()
        .map(|block| block.object_id.as_str())
        .collect();
    // The serving rows carry the class the Kernel folds for each block now, a reclassification of its evidence included.
    let served = envelope.served_rows_for(&ids, None)?;
    for block in &message.blocks {
        let Some(state) = envelope.object_state(&block.object_id)? else {
            return Ok(false);
        };
        let Some(row) = served.get(&block.object_id) else {
            return Ok(false);
        };
        if state.object.invalidated_commit_seq.is_some()
            || state.artifact_digest != block.artifact_digest
            || row.object.sensitivity == Sensitivity::Secret
            || row.visibility(Surface::ExplicitSearch) == kernel::SurfaceVisibility::Hidden
        {
            return Ok(false);
        }
    }
    Ok(true)
}

/// The message that stated `statement` last, as the commit of `envelope` finds it.
fn stated_last(
    envelope: &kernel::Envelope<'_>,
    statement: &DecisionRow,
) -> Result<Option<(String, String)>, KernelError> {
    let id = std::slice::from_ref(&statement.object_id);
    let repeats = envelope.newest_decision_events(id, memory_capture::STATED_AGAIN)?;
    Ok(memory_capture::newest_statement(
        statement,
        repeats.get(&statement.object_id),
    ))
}

/// Writes one grounded finding in a commit of its own, keyed by the statement's lineage (the commit that first recorded it and its text, which a contest keeps) and the message, so a replayed pass writes nothing twice and a retried pass that reads the same message differently refuses its second answer. The commit first checks that the message's blocks are live and that the statement is the row the pass read and one capture wrote, which no message stated again since; it writes the later row only after those checks. A finding that writes nothing rolls back, so it holds no key.
fn apply(
    store: &KernelStore,
    project: &ProjectBinding,
    (statements, renamed): (&[DeliveredStatement], &HashMap<String, String>),
    read: &SessionRead,
    (finding, texts): (&Finding, &ReviewedTexts),
    writes: Writes,
    now: i64,
) -> Result<Applied, KernelError> {
    let target = &statements[finding.statement];
    let message = &read.messages[finding.message];
    let action = action(finding, message);
    let lineage = format!(
        "{:x}",
        Sha256::digest(
            format!(
                "{}\u{1f}{}\u{1f}{}",
                target.stated_seq, target.decision.decision_kind, target.decision.payload.summary
            )
            .as_bytes()
        )
    );
    // The message as the pass read it: its blocks in order, each by descriptor and bytes, so a block published later is new evidence.
    let evidence = format!(
        "{:x}",
        Sha256::digest(
            message
                .blocks
                .iter()
                .map(|block| {
                    format!(
                        "{}\u{1f}{}",
                        block.object_id,
                        block.artifact_digest.as_deref().unwrap_or_default()
                    )
                })
                .collect::<Vec<_>>()
                .join("\u{1e}")
                .as_bytes()
        )
    );
    let key = format!(
        "{}#change#{}#{}",
        project.digest(),
        &lineage[..32],
        &evidence[..32],
    );
    let request = format!(
        "{key}\u{1f}{}\u{1f}{action:?}\u{1f}{:?}\u{1f}{}",
        finding.effect.as_str(),
        finding.speaker,
        finding.sentence
    );
    let mut left = None;
    let receipt = store.commit(
        intent(
            key,
            &request,
            "change detection found a later user message that changes a statement",
        ),
        |envelope| {
            if !message_live(envelope, message)?
                || !memory_capture::reviewed_target(envelope, project, &target.decision)?
                || stated_last(envelope, &target.decision)? != target.newest
                || (action == Action::End && !memory_capture::states_current_work(&target.decision))
            {
                left = Some(Applied::Unchanged);
                return Err(KernelError::Conflict);
            }
            // Asked inside the commit, since the user can reject a memory between the read and the write.
            let work = states_work(target, finding);
            let said = finding.reviewed_text();
            if texts.may_be_rejected(envelope, store, project, &said, work)? {
                left = Some(Applied::Rejected);
                return Err(KernelError::Conflict);
            }
            let Some(later) = later_row(
                envelope,
                project,
                (statements, renamed),
                read,
                finding,
                action,
                writes,
            )?
            else {
                left = Some(Applied::Unchanged);
                return Err(KernelError::Conflict);
            };
            let written = match action {
                Action::Replace | Action::Retire => memory_capture::retire_reviewed_statement(
                    envelope,
                    project,
                    &target.decision,
                    Change {
                        effect: finding.effect.as_str().to_string(),
                        memory: later.clone(),
                        session: read.session.clone(),
                        message: message.message_id.clone(),
                    },
                    now,
                )?,
                Action::End => memory_capture::end_reviewed_work(
                    envelope,
                    project,
                    &target.decision,
                    &later,
                    &read.session,
                    now,
                )?,
                Action::Contest => memory_capture::contest_reviewed_statement(
                    envelope,
                    project,
                    &target.decision,
                    &later,
                    now,
                )?,
            };
            // A target the rewrite left unchanged takes no later row either: the commit rolls back what it wrote.
            match written {
                Some(written) if !written.is_empty() => Ok(written),
                _ => {
                    left = Some(Applied::Unchanged);
                    Err(KernelError::Conflict)
                }
            }
        },
    );
    match (receipt, left) {
        // A replayed receipt is a change an earlier attempt wrote; this pass counts only what it writes.
        (Ok(receipt), _) if receipt.replayed => Ok(Applied::Unchanged),
        (Ok(receipt), _) => Ok(Applied::Written(action, receipt.result)),
        (Err(KernelError::Conflict), Some(left)) => Ok(left),
        (Err(error), _) => Err(error),
    }
}

/// What one pass reads and writes for one project: when it runs, the user's memory budget it reads the block under, and whether capture's consent lets it record sentences.
#[derive(Clone, Copy)]
pub struct PassSettings<'a> {
    pub moment: Moment,
    /// The user's consent to capture, asked ahead of each request and of what the pass writes.
    pub(crate) consent: &'a UserConsent<CaptureWord>,
    pub(crate) last_restore: &'a LastRestore,
    /// The user's switch of the review, asked ahead of `consent` each time. A `consent` that is still the one that the
    /// messages were chosen by shows that the file has not changed since, so this word is of the same file.
    pub(crate) review_reads: &'a UserConsent<ReviewReads>,
    /// Where the pass counts itself, its requests, and a session it gives up.
    pub status: &'a MemoryReviewerStatus,
    pub memory_budget_tokens: f64,
    /// `DaemonConfig::memory_numbered_block`: with it, a Pi or OpenCode session's statements are those its numbered block delivers under `memory_budget_tokens`.
    pub numbered_block: bool,
    pub writes: Writes,
}

/// One pass for one project: reads one ended session's user messages and the delivered statements, asks `host` per chunk of statements, writes each grounded change, and records the pass's receipt once every request answered and every change settled, or once the attempts at its messages are spent. Returns the outcome; zero requests when nothing was left to read.
pub async fn pass(
    store: &KernelStore,
    ledger: &memory_store::MemoryStore,
    project: &ProjectBinding,
    host: &HostExecution,
    memory: &DetectionMemory,
    settings: PassSettings<'_>,
    cancel: &CancellationToken,
) -> PassOutcome {
    let mut outcome = PassOutcome::default();
    let began_ms = match memory.began(project.digest()) {
        Some(began_ms) => began_ms,
        None => match tokio::task::block_in_place(|| review_began(store, project)) {
            Ok(began_ms) => {
                memory.note_began(project.digest(), began_ms);
                began_ms
            }
            Err(error) => {
                reportln!(
                    "daemon: memory_reviewer change detection could not record when a project's review began: {error}"
                );
                return outcome;
            }
        },
    };
    let Ok(tip) = tokio::task::block_in_place(|| store.tip()) else {
        return outcome;
    };
    // The loop leaves history unread, so what it found quiet holds for the loop alone: a drain reads every candidate.
    if settings.moment == Moment::Idle && memory.quiet(project.digest(), tip) {
        return outcome;
    }
    let now_ms = crate::now_ms();
    if settings.moment == Moment::Idle && memory.still_waiting(project.digest(), tip, now_ms) {
        return outcome;
    }
    if memory.held_back(project.digest(), tip, now_ms) {
        return outcome;
    }
    // Capture's statements of the session's messages are read beside them, so a pass waits, for at most CAPTURE_WAIT, until capture has settled the project's queue.
    match tokio::task::block_in_place(|| ledger.memory_capture_status(project.digest())) {
        Ok(status) if status.pending + status.prepared == 0 => {
            memory.capture_settled(project.digest());
        }
        Ok(_) => {
            if memory.capture_holds(project.digest(), now_ms) {
                return outcome;
            }
        }
        Err(error) => {
            reportln!(
                "daemon: memory_reviewer change detection could not read capture's queue: {error}"
            );
            return outcome;
        }
    }
    let read = tokio::task::block_in_place(|| {
        // The scan and the selection's verdicts share this budget.
        let budget = EvalBudget::new(
            Some(std::time::Instant::now() + READ_DEADLINE),
            Arc::default(),
        );
        let allowed = |candidates: &[EligibilityCandidate]| {
            egress_allowed(store, project, candidates, &budget)
        };
        let look = Look {
            moment: settings.moment,
            now_ms,
            began_ms,
            budget: &budget,
            examine: MAX_EXAMINED_DESCRIPTORS,
        };
        let read = match read_session(store, project, &look, &allowed)? {
            Reading::Read(read) => read,
            Reading::Nothing => return Ok(Err(true)),
            Reading::Waiting(until) => {
                memory.note_waiting(project.digest(), tip, until);
                return Ok(Err(false));
            }
            Reading::Cut => {
                memory.note_cut_scan(project.digest(), tip);
                return Ok(Err(false));
            }
        };
        let row_handle = session_row_handle(settings.numbered_block, &read.harness);
        let statements =
            read_statements(store, project, settings.memory_budget_tokens, row_handle)?;
        let seqs: Vec<i64> = statements
            .iter()
            .map(|statement| statement.stated_seq)
            .collect();
        let recorded: HashMap<i64, i64> = store.commits_recorded_at(&seqs)?.into_iter().collect();
        Ok::<_, KernelError>(Ok((read, row_handle, statements, recorded)))
    });
    let (mut read, row_handle, statements, recorded) = match read {
        Ok(Ok(found)) => found,
        // Nothing to read at this tip; a waiting session is read once it is quiet, whatever the tip.
        Ok(Err(nothing)) => {
            if nothing {
                memory.note_quiet(project.digest(), tip);
            }
            return outcome;
        }
        Err(error) => {
            reportln!(
                "daemon: memory_reviewer change detection could not read the project: {error}"
            );
            return outcome;
        }
    };
    // The session's messages come from source capture, which has a switch of its own. What the user said while capture was off, or ahead of the last change of their file, is sent to no model and changes no statement, and the pass covers it. Where nobody knows what may be sent, nothing is, and the session stays to be read.
    // A project's file can turn capture off for its own root beside the user's. It leaves no mark, and that the pass covers these messages is what keeps them from a later one.
    let consents = || {
        archive::refuse(store, project.digest())
            .map_err(|_| "the project is archived, or the store does not say")?;
        if !settings.writes.record_sentences {
            return Ok(None);
        }
        match settings.consent.word() {
            // A restore's commit stands ahead of its time at the routes, and until they hold that nobody knows it here.
            CaptureWord::Yes { read_from, .. } => {
                let floor = settings.last_restore.floor(read_from);
                floor.map(Some).ok_or("the project is archived")
            }
            CaptureWord::No { .. } => Ok(None),
            CaptureWord::Unanswered => Err("the user's configuration did not answer"),
            CaptureWord::Failed => Err("the store does not say since when"),
        }
    };
    let read_from = match tokio::task::block_in_place(consents) {
        Ok(read_from) => read_from,
        Err(error) => {
            reportln!(
                "daemon: memory_reviewer change detection could not tell which messages may be read: {error}"
            );
            return outcome;
        }
    };
    let consent_holds =
        || settings.review_reads.word() == ReviewReads::Sessions && consents() == Ok(read_from);
    read.messages.retain(|message| {
        read_from.is_some_and(|read_from| read_from.takes(Some(message.written_ms)))
    });
    let frontier = Frontier {
        project: project.digest().to_string(),
        harness: read.harness.clone(),
        session: read.session.clone(),
        newest: read.newest.clone(),
    };
    if memory.backing_off(&frontier, now_ms) {
        memory.hold_back(project.digest(), tip, &frontier);
        return outcome;
    }
    let attempt = memory.attempts(&frontier);
    // A frontier whose attempts are spent, or one whose last pass answered and settled everything but its receipt, sends nothing more: only its receipt is left to write.
    let answered_before = memory.answered(&frontier);
    let exhausted = attempt >= MAX_ATTEMPTS;
    let mut unjudged = read.unjudged > 0;
    let mut complete = !unjudged;
    let mut sent_any = false;
    let readable = read.messages.iter().any(|message| !message.covered);
    let mut findings: Vec<Finding> = Vec::new();
    // A read that holds an unjudged message sends nothing: it is counted through `unjudged` and tried again.
    if complete && readable && !statements.is_empty() && !exhausted && !answered_before {
        let (requests, omitted) = chunks(&statements);
        outcome.omitted = omitted;
        for (index, chunk) in requests.into_iter().enumerate() {
            if cancel.is_cancelled() {
                break;
            }
            // Every request's messages and statements are judged again here and once more after the host connection is up, just before the producer receives the request, so a block or a statement the Kernel refused before that last local check stays local.
            let recheck = tokio::task::block_in_place(|| {
                still_allowed(
                    store,
                    project,
                    &read.messages,
                    &statements,
                    &chunk,
                    settings.memory_budget_tokens,
                    row_handle,
                )
            });
            match recheck {
                Recheck::Allowed => {}
                Recheck::Refused(what) | Recheck::Unread(what) => {
                    reportln!(
                        "daemon: memory_reviewer change detection held a request back: {what} changed or could not be read since the read"
                    );
                    complete = false;
                    unjudged |= matches!(recheck, Recheck::Unread(_));
                    break;
                }
            }
            let prompt = request_json(&statements, &chunk, &read, &recorded);
            if render_refuses(&prompt, &read) {
                outcome.render_refused += 1;
                continue;
            }
            let session = {
                let digest = format!(
                    "{:x}",
                    Sha256::digest(
                        format!(
                            "{}:{}:{}:{}:{index}:{attempt}",
                            project.digest(),
                            read.harness,
                            read.session,
                            read.newest
                        )
                        .as_bytes()
                    )
                );
                format!("{CHILD_SESSION_PREFIX}{}", &digest[..16])
            };
            let mut accounting = ResponseAccounting::default();
            let gated = Mutex::new(Recheck::Allowed);
            let gate = || {
                let recheck = tokio::task::block_in_place(|| {
                    if !consent_holds() {
                        return Recheck::Refused(
                            "the project's archive, or the user's consent to capture or to this review",
                        );
                    }
                    still_allowed(
                        store,
                        project,
                        &read.messages,
                        &statements,
                        &chunk,
                        settings.memory_budget_tokens,
                        row_handle,
                    )
                });
                *locked(&gated) = recheck;
                recheck == Recheck::Allowed
            };
            outcome.requests += 1;
            let answered = tokio::select! {
                biased;
                () = cancel.cancelled() => {
                    break;
                }
                answered = host.complete_resending(
                    &session,
                    (SYSTEM_TEXT, &prompt),
                    MAX_TOKENS,
                    tokio::time::Instant::now() + REQUEST_WAIT,
                    ResponseAllowance::FULL,
                    &mut accounting,
                    &gate,
                ) => answered,
            };
            // An answer of any model came, or nothing that the host said of the failure rules a model out.
            if (answered.as_ref().err()).is_none_or(|failure| failure.reached) {
                settings.status.session_review().session_requests += 1;
            }
            let (text, credit) = match answered {
                // A response the provider stopped carries no answer and no model id: the request is settled with no change.
                Ok(answer) if answer.text.stop_reason == Some(StopReason::Refusal) => {
                    sent_any = true;
                    continue;
                }
                Ok(answer) if !host.answered_by_requested(answer.text.model.as_deref()) => {
                    outcome.rejection =
                        Some(Rejection::ModelMismatch {
                            reported: answer.text.model.as_deref().map(|model| {
                                model.chars().take(MAX_REPORTED_MODEL_CHARS).collect()
                            }),
                            expected: host.expected_model().to_string(),
                        });
                    break;
                }
                Ok(HostAnswer { text, usage }) if text.stop_reason == Some(StopReason::EndTurn) => {
                    sent_any = true;
                    (text.text, usage)
                }
                Ok(answer) => {
                    if answer.text.stop_reason == Some(StopReason::MaxTokens)
                        && let Some(usage) = answer.usage
                    {
                        usage.refuse();
                    }
                    sent_any = true;
                    reportln!(
                        "daemon: memory_reviewer change detection answer ended before its end"
                    );
                    complete = false;
                    break;
                }
                Err(failure) => {
                    let rejection = match &failure.error {
                        SendError::AuthRequired => Some(Rejection::AuthRequired),
                        error => error.refused_credential().map(Rejection::Status),
                    };
                    if let Some(rejection) = rejection {
                        outcome.rejection = Some(rejection);
                        break;
                    }
                    sent_any |= failure.sent;
                    if failure.error == SendError::ContentDoubt {
                        // Remembered at once, so that nothing that comes between sends the request again.
                        memory.note_doubt(&frontier, crate::now_ms());
                        reportln!(
                            "daemon: memory_reviewer change detection request is not sent again: session={session} model={} content_doubt",
                            host.model_ref()
                        );
                    }
                    let recheck = *locked(&gated);
                    match recheck {
                        Recheck::Refused(what) | Recheck::Unread(what) if !failure.sent => {
                            reportln!(
                                "daemon: memory_reviewer change detection held a request back at the handoff: {what} changed or could not be read since the read"
                            );
                            unjudged |= matches!(recheck, Recheck::Unread(_));
                        }
                        _ => reportln!(
                            "daemon: memory_reviewer change detection request ended without an answer: {:?}",
                            failure.error
                        ),
                    }
                    complete = false;
                    break;
                }
            };
            let Some(answered) = parse_answer(&text, &chunk, read.messages.len()) else {
                if let Some(credit) = credit {
                    credit.refuse();
                }
                reportln!("daemon: memory_reviewer change detection answer is not the closed form");
                complete = false;
                break;
            };
            outcome.findings += answered.len();
            findings.extend(answered);
        }
    }
    // The model can have taken its time, and nothing of its answer is kept behind a no.
    if complete && !findings.is_empty() && !tokio::task::block_in_place(consent_holds) {
        reportln!(
            "daemon: memory_reviewer change detection dropped an answer: the project's archive, or the user's consent to capture or to this review, changed since the read"
        );
        complete = false;
    }
    // Every answer is in before any is written, so the readings of one sentence across answers settle together.
    settle_speakers(&mut findings, &read.messages);
    let mut changed: HashSet<usize> = HashSet::new();
    // Findings are written only from a complete set of answers, so a reading a missing answer would have given cannot be skipped.
    if complete && outcome.rejection.is_none() && !cancel.is_cancelled() {
        let now = crate::now_ms();
        let answered = findings.len();
        findings.retain(|finding| grounded(finding, &statements, &read, &recorded));
        // Ahead of the choice of each statement's latest change, so a finding dropped here leaves an earlier message's in its place.
        keep_linkable(&mut findings, &read.messages);
        outcome.ungrounded = answered - findings.len();
        // The latest message's change of a statement is the one written.
        order_findings(&mut findings);
        // Each statement this pass rewrote, by the id the pass read, with the row that superseded it, so a finding of an earlier message that names the statement as what changed another names the live row.
        let mut renamed: HashMap<String, String> = HashMap::new();
        // One lookup for all of them. Each commit looks at what came since.
        let said: Vec<String> = findings.iter().map(Finding::reviewed_text).collect();
        let sentences = said.iter().map(String::as_str);
        let texts = tokio::task::block_in_place(|| ReviewedTexts::read(store, project, sentences))
            .unwrap_or_else(|error| {
                reportln!(
                    "daemon: memory_reviewer change detection could not look up its sentences: {error}"
                );
                complete = false;
                ReviewedTexts::default()
            });
        if !complete {
            findings.clear();
        }
        for finding in findings {
            if !changed.insert(finding.statement) {
                continue;
            }
            if cancel.is_cancelled() {
                break;
            }
            match tokio::task::block_in_place(|| {
                apply(
                    store,
                    project,
                    (&statements, &renamed),
                    &read,
                    (&finding, &texts),
                    settings.writes,
                    now,
                )
            }) {
                Ok(Applied::Written(action, row)) => {
                    match action {
                        Action::Replace => outcome.replaced += 1,
                        Action::Contest => outcome.contested += 1,
                        Action::Retire => outcome.retired += 1,
                        Action::End => outcome.ended += 1,
                    }
                    let rewritten = &statements[finding.statement].decision.object_id;
                    renamed.insert(rewritten.clone(), row);
                }
                Ok(Applied::Unchanged) => {}
                // An earlier message's change of the statement stands in its place.
                Ok(Applied::Rejected) => {
                    changed.remove(&finding.statement);
                }
                // A statement another writer changed, or one that is gone, settles the finding.
                Err(KernelError::Conflict | KernelError::NotFound) => outcome.refused += 1,
                Err(error) => {
                    outcome.refused += 1;
                    complete = false;
                    reportln!(
                        "daemon: memory_reviewer change detection left a change unwritten: {error}"
                    );
                }
            }
        }
    }
    let settled = outcome.rejection.is_none() && !cancel.is_cancelled();
    let mut gave_up = false;
    let is_open = || archive::refuse(store, project.digest()).is_ok();
    let failed = settled && !complete && !exhausted && !answered_before;
    if failed && tokio::task::block_in_place(is_open) {
        // A failure counts toward the bound when a request left the daemon for a run or a verdict or the delivered block could not be read; a request held back because the Kernel now refuses its text, or one the host proves unsent, waits without counting, unless an earlier send of the same request was refused as transient or ended by a lost connection.
        let counted = memory.note_failure(&frontier, sent_any || unjudged, crate::now_ms());
        gave_up = counted >= MAX_ATTEMPTS;
    }
    outcome.exhausted = gave_up || exhausted;
    // A pass whose requests all answered and whose changes all settled covers the session's messages it considered, up to `read.newest`; one cut short is asked again after its wait, and one whose attempts are spent records those messages covered without completing their review.
    if settled && (complete || gave_up || exhausted || answered_before) {
        let covered = tokio::task::block_in_place(|| {
            store.commit(
                pass_intent(project, &read.harness, &read.session, &read.newest),
                |_| Ok(receipt_payload(&outcome)),
            )
        });
        match covered {
            Ok(_) => {
                outcome.covered = true;
                if outcome.exhausted {
                    let mut counts = settings.status.session_review();
                    counts.sessions_given_up += 1;
                    counts.session_given_up_at_ms = Some(crate::now_ms());
                }
                memory.clear_failures(&frontier);
            }
            Err(error) => {
                // Everything but the receipt settled: the next pass writes only the receipt, after its wait.
                memory.note_answered(&frontier, crate::now_ms());
                reportln!(
                    "daemon: memory_reviewer change detection could not record its pass: {error}"
                );
            }
        }
    }
    settings.status.session_review().session_passes += 1;
    let digest = format!("{:x}", Sha256::digest(read.session.as_bytes()));
    reportln!(
        "daemon: memory_reviewer change detection session={} messages={} withheld={} unjudged={} left_out={} statements={} omitted={} requests={} render_refused={} findings={} ungrounded={} replaced={} contested={} retired={} ended={} refused={} covered={}{}",
        &digest[..16],
        read.messages.len(),
        read.withheld,
        read.unjudged,
        read.left_out,
        statements.len(),
        outcome.omitted,
        outcome.requests,
        outcome.render_refused,
        outcome.findings,
        outcome.ungrounded,
        outcome.replaced,
        outcome.contested,
        outcome.retired,
        outcome.ended,
        outcome.refused,
        outcome.covered,
        if outcome.exhausted {
            " after its last attempt"
        } else {
            ""
        },
    );
    outcome
}

/// Puts grounded findings in the order a pass writes them, which the order of an answer's entries does not decide: the latest message first, then the order of a finding's fields (statement, effect, words, speaker, confidence), with entries that repeat one another listed once. The first finding of a statement is the one written. An answer that reads one statement two ways at one message, in effect, words, speaker, or confidence, gives no ground to choose between its readings: each of them is marked low confidence, so the one written contests the statement at most.
fn order_findings(findings: &mut Vec<Finding>) {
    findings.sort_by(|left, right| {
        right
            .message
            .cmp(&left.message)
            .then_with(|| left.cmp(right))
    });
    findings.dedup();
    for readings in findings.chunk_by_mut(|left, right| {
        (left.message, left.statement) == (right.message, right.statement)
    }) {
        if readings.len() > 1 {
            for finding in readings {
                finding.high = false;
            }
        }
    }
}

/// Drops each finding whose words stand where no quotation is linked to a stored statement, whoever is read as their speaker, as capture drops the links of its own quotations: words outside the message's plain-prose paragraphs ([`memory_capture::Prose::in_a_paragraph`]). The whole text is asked, the uncut text of a cut message, and the text the model was shown where a cut message carries none. Each text is parsed once, however many findings name its message.
fn keep_linkable(findings: &mut Vec<Finding>, messages: &[SessionMessage]) {
    let proses: Vec<memory_capture::Prose<'_>> = messages
        .iter()
        .map(|message| memory_capture::Prose::of(whole_text(message).unwrap_or(&message.text)))
        .collect();
    findings.retain(|finding| proses[finding.message].in_a_paragraph(&finding.sentence));
}

/// Settles whose words each finding cites, as capture settles its extractor's readings: a finding reads as the user's only when no finding of the same message that is not the user's cites words overlapping its own at any place they stand in the message, repeated until no reading changes.
fn settle_speakers(findings: &mut [Finding], messages: &[SessionMessage]) {
    // Every stretch of the words in the message, as capture compares them ([`memory_capture::each_stretch`]). `None` past [`MAX_PLACES`] stretches, which bounds the settlement's work.
    let places = |finding: &Finding| -> Option<Vec<(usize, usize)>> {
        let mut found = Vec::new();
        let mut crowded = false;
        memory_capture::each_stretch(
            &messages[finding.message].text,
            &finding.sentence,
            |start, end| {
                crowded = found.len() == MAX_PLACES;
                if !crowded {
                    found.push((start, end));
                }
                !crowded
            },
        );
        (!crowded).then_some(found)
    };
    let spans: Vec<Option<Vec<(usize, usize)>>> = findings.iter().map(places).collect();
    // Past the bound a reading's places are unknown: a user reading settles as unknown, and so does every user reading of a message where another reading passes the bound.
    let crowded: HashSet<usize> = findings
        .iter()
        .zip(&spans)
        .filter(|(finding, places)| places.is_none() && finding.speaker != Speaker::User)
        .map(|(finding, _)| finding.message)
        .collect();
    for (finding, places) in findings.iter_mut().zip(&spans) {
        if finding.speaker == Speaker::User
            && (places.is_none() || crowded.contains(&finding.message))
        {
            finding.speaker = Speaker::Unknown;
        }
    }
    let spans: Vec<Vec<(usize, usize)>> =
        spans.into_iter().map(Option::unwrap_or_default).collect();
    // A `User` `right` stays unmarked so a later sweep can compare the pair if its speaker changes. An overlap settles `left`, so every `compared` pair reached again has disjoint `spans`. Speaker changes preserve that result.
    let count = findings.len();
    let mut compared = vec![false; count * count];
    loop {
        let mut changed = false;
        for left in 0..count {
            if findings[left].speaker != Speaker::User {
                continue;
            }
            let disputed = (0..count).any(|right| {
                findings[right].message == findings[left].message
                    && findings[right].speaker != Speaker::User
                    && !std::mem::replace(&mut compared[left * count + right], true)
                    && spans[left].iter().any(|&(start, end)| {
                        spans[right]
                            .iter()
                            .any(|&(other_start, other_end)| start < other_end && other_start < end)
                    })
            });
            if disputed {
                findings[left].speaker = Speaker::Unknown;
                changed = true;
            }
        }
        if !changed {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn decision(object_id: &str, summary: &str, rationale: &str, seq: i64) -> DecisionRow {
        DecisionRow {
            decision_id: format!("dec_{object_id}"),
            object_id: object_id.to_string(),
            proposition_id: None,
            scope_id: None,
            anchor_id: None,
            evidence_id: None,
            decision_kind: "PROJECT_RULES".to_string(),
            payload: kernel::DecisionPayload {
                summary: summary.to_string(),
                rationale: rationale.to_string(),
            },
            attribution: Default::default(),
            created_commit_seq: seq,
            sensitivity: Sensitivity::Normal,
        }
    }

    /// A statement capture took from message `n1` of session `s`.
    fn statement(id: &str, text: &str, section: &str, seq: i64) -> DeliveredStatement {
        DeliveredStatement {
            row: CanonicalMemory {
                object_id: id.to_string(),
                category: section.to_string(),
                mark: String::new(),
                content: text.to_string(),
            },
            decision: decision(
                id,
                text,
                r#"{"source":"memory_capture","session":"s","message":"n1","quote":"Deploy from main."}"#,
                seq,
            ),
            work: section == CURRENT_WORK_SECTION,
            stated_seq: seq,
            newest: Some(("s".to_string(), "n1".to_string())),
        }
    }

    fn message(id: &str, text: &str, seq: i64) -> SessionMessage {
        SessionMessage {
            message_id: id.to_string(),
            blocks: vec![EligibilityCandidate {
                object_id: format!("srcdesc:{id}"),
                source_revision: 1_700_000_000_000 + seq,
                artifact_digest: Some("digest".to_string()),
            }],
            written_ms: 1_700_000_000_000 + seq,
            published_seq: seq,
            text: text.to_string(),
            cut: false,
            uncut: None,
            covered: false,
        }
    }

    fn read(messages: Vec<SessionMessage>) -> SessionRead {
        SessionRead {
            harness: "pi".to_string(),
            session: "s".to_string(),
            written: messages
                .iter()
                .map(|message| {
                    (
                        ("s".to_string(), message.message_id.clone()),
                        message.written_ms,
                    )
                })
                .collect(),
            messages,
            newest: "srcdesc:last".to_string(),
            withheld: 0,
            unjudged: 0,
            left_out: 0,
        }
    }

    fn finding(statement: usize, effect: Effect, message: usize, sentence: &str) -> Finding {
        Finding {
            statement,
            effect,
            message,
            sentence: sentence.to_string(),
            speaker: Speaker::User,
            high: true,
        }
    }

    #[test]
    fn an_answer_names_statements_and_messages_by_their_aliases() {
        let answer = r#"{"changes":[
            {"statement":"s2","effect":"replaced","message":"m1","sentence":"Deploy from the release branch.","speaker":"user","confidence":"high"},
            {"statement":"s9","effect":"replaced","message":"m1","sentence":"x","speaker":"user","confidence":"high"},
            {"statement":"s1","effect":"renamed","message":"m1","sentence":"x","speaker":"user","confidence":"high"},
            {"statement":"s1","effect":"narrowed","message":"m3","sentence":"x","speaker":"user","confidence":"high"},
            {"statement":"s1","effect":"moot","message":"m2","sentence":"  ","speaker":"user","confidence":"high"},
            {"statement":"s1","effect":"ended","message":"m2","sentence":"That is done.","speaker":"other","confidence":"low"},
            {"statement":"s1","effect":"narrowed","message":"m2","sentence":"Only on weekdays.","confidence":"high"}
        ]}"#;
        let found = parse_answer(answer, &[0, 1], 2).expect("the closed form");
        assert_eq!(
            found,
            vec![
                Finding {
                    speaker: Speaker::User,
                    ..finding(1, Effect::Replaced, 0, "Deploy from the release branch.")
                },
                Finding {
                    speaker: Speaker::Other,
                    high: false,
                    ..finding(0, Effect::Ended, 1, "That is done.")
                },
                Finding {
                    speaker: Speaker::Unknown,
                    ..finding(0, Effect::Narrowed, 1, "Only on weekdays.")
                },
            ],
            "an alias outside the request, an unknown effect, and an empty sentence drop their change; a missing speaker reads as unknown"
        );
        let fenced = "``` json\n{\"changes\":[{\"statement\":\"s1\",\"effect\":\"moot\",\"message\":\"m1\",\"sentence\":\"Drop it.\",\"speaker\":\"user\",\"confidence\":\"high\"}]}\n```";
        assert_eq!(
            parse_answer(fenced, &[0], 1),
            Some(vec![finding(0, Effect::Moot, 0, "Drop it.")]),
            "a fenced answer reads as the object it holds"
        );
        assert_eq!(parse_answer("{\"changes\":[]}", &[0], 1), Some(Vec::new()));
        for malformed in ["{}", "{\"change\":[]}", "[[]]", "{\"changes\":{}}"] {
            assert_eq!(
                parse_answer(malformed, &[0], 1),
                None,
                "{malformed} is not the closed form"
            );
        }
        let graded = |confidence: &str| {
            parse_answer(
                &format!("{{\"changes\":[{{\"statement\":\"s1\",\"effect\":\"moot\",\"message\":\"m1\",\"sentence\":\"Drop it.\",\"speaker\":\"user\"{confidence}}}]}}"),
                &[0],
                1,
            )
            .unwrap()
        };
        assert!(
            !graded("").first().unwrap().high,
            "a missing confidence reads as low"
        );
        assert!(!graded(",\"confidence\":null").first().unwrap().high);
        assert!(
            graded(",\"confidence\":\"certain\"").is_empty(),
            "an unknown confidence drops that change"
        );
        assert_eq!(
            parse_answer("no changes here", &[0], 1),
            None,
            "an answer that is not the object is told apart from an empty one"
        );
        let entry = r#"{"statement":"s1","effect":"moot","message":"m1","sentence":"Drop it.","speaker":"user","confidence":"high"}"#;
        let full = format!(
            "{{\"changes\":[{}]}}",
            vec![entry; MAX_CHANGES_PER_ANSWER].join(",")
        );
        assert_eq!(
            parse_answer(&full, &[0], 1).map(|found| found.len()),
            Some(MAX_CHANGES_PER_ANSWER),
            "an answer at the bound is read whole"
        );
        let over = format!(
            "{{\"changes\":[{}]}}",
            vec![entry; MAX_CHANGES_PER_ANSWER + 1].join(",")
        );
        assert_eq!(
            parse_answer(&over, &[0], 1),
            None,
            "an answer past the bound reads as cut short"
        );
        let repeated = r#"{"changes":[{"statement":"s1","effect":"moot","message":"m1","sentence":"Drop it.","speaker":"user","confidence":"low","confidence":"high"}]}"#;
        assert_eq!(
            parse_answer(repeated, &[0], 1),
            Some(Vec::new()),
            "an entry that repeats a member drops that change"
        );
        let mixed = format!(
            "{{\"changes\":[[\"s1\",\"replaced\",\"m1\",\"Keep it.\",\"user\",\"high\"],{entry}]}}"
        );
        assert_eq!(
            parse_answer(&mixed, &[0], 1),
            Some(vec![finding(0, Effect::Moot, 0, "Drop it.")]),
            "an entry that is not an object drops that change"
        );
        let invalid_among = format!(
            "{{\"changes\":[{},{{\"statement\":\"s9\"}}]}}",
            vec![entry; MAX_CHANGES_PER_ANSWER].join(",")
        );
        assert_eq!(
            parse_answer(&invalid_among, &[0], 1),
            None,
            "the bound counts entries before any drops"
        );
        for twice in [
            format!("{{\"changes\":[{entry}],\"changes\":[]}}"),
            format!("{{\"changes\":[],\"changes\":[{entry}]}}"),
        ] {
            assert_eq!(
                parse_answer(&twice, &[0], 1),
                None,
                "a repeated changes member is not the closed form"
            );
        }
        let sized = |bytes: usize| {
            let sentence = "é".repeat(bytes / 2);
            parse_answer(
                &format!("{{\"changes\":[{{\"statement\":\"s1\",\"effect\":\"moot\",\"message\":\"m1\",\"sentence\":\"{sentence}\",\"speaker\":\"user\",\"confidence\":\"high\"}}]}}"),
                &[0],
                1,
            )
            .map(|found| found.len())
        };
        assert_eq!(
            sized(MAX_SENTENCE_BYTES),
            Some(1),
            "a sentence at the byte bound is kept"
        );
        assert_eq!(
            sized(MAX_SENTENCE_BYTES + 2),
            Some(0),
            "a sentence past the byte bound drops"
        );
        let unknown = r#"{"changes":[{"statement":"s1","effect":"moot","message":"m1","sentence":"Drop it.","speaker":"assistant","confidence":"high"}]}"#;
        assert_eq!(
            parse_answer(unknown, &[0], 1),
            Some(Vec::new()),
            "a speaker outside the closed words drops that change"
        );
    }

    #[test]
    fn a_change_holds_only_on_new_words_of_a_later_message() {
        let statements = vec![
            statement(
                "mem_a",
                "User stated: Deploy from main.",
                "PROJECT_RULES",
                10,
            ),
            statement(
                "mem_w",
                "User stated: Next, add the export command.",
                CURRENT_WORK_SECTION,
                10,
            ),
        ];
        let mut covered = message("n3", "Deploy from tags.", 30);
        covered.covered = true;
        let session = read(vec![
            message("n0", "Deploy from staging.", 8),
            message("n1", "Deploy from main.", 12),
            message(
                "n2",
                "We ship from the release branch now. Deploy from the release branch.",
                20,
            ),
            covered,
        ]);
        assert!(grounded(
            &finding(0, Effect::Replaced, 2, "Deploy from the release branch."),
            &statements,
            &session,
            &HashMap::new()
        ));
        assert!(
            !grounded(
                &finding(0, Effect::Replaced, 2, "Deploy from the release branches."),
                &statements,
                &session,
                &HashMap::new()
            ),
            "words that are not in the message"
        );
        assert!(
            !grounded(
                &finding(0, Effect::Replaced, 0, "Deploy from staging."),
                &statements,
                &session,
                &HashMap::new()
            ),
            "a message published and written before the statement's own message"
        );
        assert!(
            !grounded(
                &finding(0, Effect::Replaced, 1, "Deploy from main."),
                &statements,
                &session,
                &HashMap::new()
            ),
            "the message the statement was taken from, published after the statement's commit"
        );
        assert!(
            !grounded(
                &finding(0, Effect::Replaced, 3, "Deploy from tags."),
                &statements,
                &session,
                &HashMap::new()
            ),
            "a message an earlier pass covered"
        );
        assert!(
            !grounded(
                &finding(0, Effect::Ended, 2, "Deploy from the release branch."),
                &statements,
                &session,
                &HashMap::new()
            ),
            "only work in progress ends"
        );
        assert!(grounded(
            &finding(1, Effect::Ended, 2, "We ship from the release branch now."),
            &statements,
            &session,
            &HashMap::new()
        ));
        // A correction capture published before the statement's commit, written after the statement's message.
        let early = read(vec![
            message("n1", "Deploy from main.", 3),
            message("n5", "Deploy from tags.", 5),
        ]);
        assert!(
            grounded(
                &finding(0, Effect::Replaced, 1, "Deploy from tags."),
                &statements,
                &early,
                &HashMap::new()
            ),
            "a message written after the statement's own message"
        );
        // Written and published orders apart: written before the source, published after the statement's commit.
        let mut late = message("n6", "Deploy from staging.", 30);
        late.written_ms = 1_700_000_000_000 + 5;
        let late_published = read(vec![message("n1", "Deploy from main.", 12), late]);
        assert!(
            !grounded(
                &finding(0, Effect::Replaced, 1, "Deploy from staging."),
                &statements,
                &late_published,
                &HashMap::new()
            ),
            "a message written before the statement's own message, whenever it was published"
        );
        // The source lives in another scanned session: its time still decides.
        let mut elsewhere = read(vec![message("n7", "Deploy from tags.", 5)]);
        elsewhere.session = "s9".to_string();
        elsewhere.written =
            HashMap::from([(("s".to_string(), "n1".to_string()), 1_700_000_000_000 + 4)]);
        assert!(
            grounded(
                &finding(0, Effect::Replaced, 0, "Deploy from tags."),
                &statements,
                &elsewhere,
                &HashMap::new()
            ),
            "a later-written message of another session, published before the statement's commit"
        );
        // With no source time the publication order decides, both ways.
        elsewhere.written.clear();
        assert!(
            !grounded(
                &finding(0, Effect::Replaced, 0, "Deploy from tags."),
                &statements,
                &elsewhere,
                &HashMap::new()
            ),
            "published before the statement's commit, with no source time"
        );
        let mut after = read(vec![message("n8", "Deploy from tags.", 40)]);
        after.session = "s9".to_string();
        after.written.clear();
        assert!(grounded(
            &finding(0, Effect::Replaced, 0, "Deploy from tags."),
            &statements,
            &after,
            &HashMap::new()
        ));
        // A quote of the wrong type leaves the source's session and message as recorded.
        let mut odd = statements.clone();
        odd[0].decision.payload.rationale =
            r#"{"source":"memory_capture","session":"s","message":"n1","quote":7}"#.to_string();
        let own = read(vec![message(
            "n1",
            "Deploy from main. Deploy from tags.",
            30,
        )]);
        assert!(
            !grounded(
                &finding(0, Effect::Replaced, 0, "Deploy from tags."),
                &odd,
                &own,
                &HashMap::new()
            ),
            "the statement's own message, named by a rationale with a numeric quote"
        );
    }

    #[test]
    fn a_replacement_is_written_only_on_the_users_own_whole_sentences_with_high_confidence() {
        let text = "We ship from the release branch now. A reviewer wrote: \"deploy from tags\".";
        let whole = message("n1", text, 1);
        let with = |sentence: &str, speaker, high, effect| Finding {
            speaker,
            high,
            ..finding(0, effect, 0, sentence)
        };
        let rule = "We ship from the release branch now.";
        assert_eq!(
            action(&with(rule, Speaker::User, true, Effect::Replaced), &whole),
            Action::Replace
        );
        for speaker in [Speaker::Other, Speaker::Unknown] {
            for (effect, label) in [
                (Effect::Replaced, "replaced"),
                (Effect::Moot, "moot"),
                (Effect::Ended, "ended"),
            ] {
                assert_eq!(
                    action(&with(rule, speaker, true, effect), &whole),
                    Action::Contest,
                    "{label} on words not read as the user's own ({speaker:?})"
                );
            }
        }
        assert_eq!(
            action(
                &with(
                    "ship from the release branch",
                    Speaker::User,
                    true,
                    Effect::Replaced
                ),
                &whole
            ),
            Action::Contest,
            "part of a sentence"
        );
        for (effect, label) in [
            (Effect::Replaced, "replaced"),
            (Effect::Moot, "moot"),
            (Effect::Ended, "ended"),
            (Effect::Narrowed, "narrowed"),
        ] {
            assert_eq!(
                action(&with(rule, Speaker::User, false, effect), &whole),
                Action::Contest,
                "{label} at low confidence"
            );
        }
        assert_eq!(
            action(&with(rule, Speaker::User, true, Effect::Narrowed), &whole),
            Action::Contest
        );
        assert_eq!(
            action(&with(rule, Speaker::User, true, Effect::Moot), &whole),
            Action::Retire
        );
        assert_eq!(
            action(&with(rule, Speaker::User, true, Effect::Ended), &whole),
            Action::End
        );
        for effect in [Effect::Moot, Effect::Ended] {
            assert_eq!(
                action(
                    &with("ship from the release branch", Speaker::User, true, effect),
                    &whole
                ),
                Action::Contest,
                "{effect:?} on part of a sentence"
            );
        }
        // The message was cut where the cited words end, so they may continue past the cut.
        let mut cut = message("n2", "Use the release branch. Deploy from tags.", 2);
        cut.cut = true;
        cut.uncut = Some("Use the release branch. Deploy from tags. Only for hotfixes.".to_owned());
        assert_eq!(
            action(
                &with("Deploy from tags.", Speaker::User, true, Effect::Replaced),
                &cut
            ),
            Action::Contest,
            "words that end at the cut"
        );
        for effect in [Effect::Replaced, Effect::Moot] {
            assert_eq!(
                action(&with("Deploy from tags", Speaker::User, true, effect), &cut),
                Action::Contest,
                "{effect:?} on words that end at the cut with their closing period left off"
            );
        }
        assert!(ends_at_cut("Use tabs. Deploy.", "Deploy"));
        assert!(!ends_at_cut("Use tabs. Deploy.", "Use tabs"));
        assert!(
            !ends_at_cut("Deploy now!.", "Deploy now"),
            "one closing mark, as capture's span takes in"
        );
        assert_eq!(
            action(
                &with(
                    "Use the release branch.",
                    Speaker::User,
                    true,
                    Effect::Replaced
                ),
                &cut
            ),
            Action::Replace,
            "a whole sentence before the cut"
        );
        for (effect, whole_action) in [(Effect::Moot, Action::Retire), (Effect::Ended, Action::End)]
        {
            assert_eq!(
                action(
                    &with("Deploy from tags.", Speaker::User, true, effect),
                    &cut
                ),
                Action::Contest,
                "{effect:?} on words that end at the cut"
            );
            assert_eq!(
                action(
                    &with("Use the release branch.", Speaker::User, true, effect),
                    &cut
                ),
                whole_action,
                "{effect:?} on a whole sentence before the cut"
            );
        }
        // Of Japanese text, and of a sentence that opens with code, the paragraph is the statement, so a sentence cut from it contests.
        let cut_from = "了解。今後はタグから出す。";
        for (text, sentence, expected) in [
            (cut_from, "今後はタグから出す。", Action::Contest),
            (cut_from, cut_from, Action::Replace),
            (
                "Thanks. `main` is protected now.",
                "`main` is protected now.",
                Action::Contest,
            ),
            ("`dev` is open now.", "`dev` is open now.", Action::Replace),
        ] {
            assert_eq!(
                action(
                    &with(sentence, Speaker::User, true, Effect::Replaced),
                    &message("n3", text, 3)
                ),
                expected,
                "{sentence}"
            );
        }
        assert!(
            ends_at_cut(cut_from, "今後はタグから出す"),
            "the closing mark takes three bytes"
        );
    }

    /// The cut text of a cut message is what the model read: words that end at the cut are held to a contest although the uncut text holds them as a whole sentence, words past the cut ground no change, and a finding's speaker settles on the places its words stand in the cut text, however many more the uncut text holds.
    #[test]
    fn the_cut_text_holds_words_that_end_at_the_cut_to_a_contest() {
        let mut cut = message("n2", "Use the release branch. Deploy from tags.", 1);
        cut.cut = true;
        cut.uncut = Some(format!(
            "Use the release branch. Deploy from tags. Only for hotfixes.{}",
            " Use the release branch.".repeat(MAX_PLACES)
        ));
        let replaced = |sentence: &str| finding(0, Effect::Replaced, 0, sentence);
        assert_eq!(
            action(&replaced("Deploy from tags."), &cut),
            Action::Contest
        );
        assert_eq!(
            action(&replaced("Use the release branch."), &cut),
            Action::Replace
        );
        let statements = vec![statement(
            "mem_a",
            "User stated: Deploy from main.",
            "PROJECT_RULES",
            0,
        )];
        let session = read(vec![cut]);
        let holds =
            |sentence| grounded(&replaced(sentence), &statements, &session, &HashMap::new());
        assert!(holds("Deploy from tags."));
        assert!(!holds("Only for hotfixes."), "words past the cut");
        let mut findings = vec![replaced("Use the release branch.")];
        settle_speakers(&mut findings, &session.messages);
        assert_eq!(
            findings[0].speaker,
            Speaker::User,
            "the words stand once in the cut text"
        );
    }

    /// A sentence of a plain paragraph replaces, retires or ends whatever other blocks the message holds, also blocks that stand past the cut. The uncut text of a cut message says where the paragraph ends as well: a wrapped file that touches it past the cut makes the sentence ahead of it a contest, where the cut text alone reads as plain prose.
    #[test]
    fn a_sentence_of_a_plain_paragraph_acts_whatever_blocks_stand_beside_it() {
        let head = "Ship from main.\nMore notes.";
        let whole = |text: &str| message("n2", text, 1);
        let cut_at = |shown: &str| SessionMessage {
            cut: true,
            ..whole(shown)
        };
        let cut = |tail: &str| SessionMessage {
            uncut: Some(format!("{head}{tail}")),
            ..cut_at(head)
        };
        for (case, message, acts) in [
            ("one block", whole(head), true),
            (
                "two paragraphs",
                whole("Ship from main.\n\nMore notes."),
                true,
            ),
            ("one block past the cut", cut("\nStill more."), true),
            (
                "a line the cut splits behind a tag element",
                SessionMessage {
                    uncut: Some(format!("{head}\n<note>x</note> names the rest.")),
                    ..cut_at(&format!("{head}\n<note>x</note>"))
                },
                true,
            ),
            (
                "a fence",
                whole("Ship from main.\n\n```\nmake release\n```"),
                true,
            ),
            (
                "a file past the cut behind a blank line",
                cut("\n\n<file name=\"/work/notes.md\">\nDeploy from tags.\n</file>"),
                true,
            ),
            (
                "a paragraph past the cut",
                cut("\n\nDeploy from tags."),
                true,
            ),
            (
                "a file past the cut",
                cut("\n<file name=\"/work/notes.md\">\nDeploy from tags.\n</file>"),
                false,
            ),
        ] {
            for (effect, own) in [
                (Effect::Replaced, Action::Replace),
                (Effect::Moot, Action::Retire),
                (Effect::Ended, Action::End),
            ] {
                assert_eq!(
                    action(&finding(0, effect, 0, "Ship from main."), &message),
                    if acts { own } else { Action::Contest },
                    "{effect:?}, {case}"
                );
            }
        }
    }

    /// [`action`] asks that the words read as whole sentences in the text the model was shown as well: a cut that falls inside a line can leave a last line that sets the shown lines apart as a heading, and the finding is held to a contest, although the uncut text reads the sentence as the user's. The pass writes that contest, since the words stand in a paragraph of the uncut text.
    #[test]
    fn words_the_shown_text_reads_otherwise_are_a_contest_though_the_uncut_text_reads_them() {
        let head = "Deploy from tags.\n--";
        let uncut = format!("{head}Force stays off.");
        let mut cut = message("n2", head, 1);
        cut.cut = true;
        cut.uncut = Some(uncut.clone());
        for (effect, own) in [
            (Effect::Replaced, Action::Replace),
            (Effect::Moot, Action::Retire),
            (Effect::Ended, Action::End),
        ] {
            let cited = finding(0, effect, 0, "Deploy from tags.");
            assert_eq!(action(&cited, &message("n2", &uncut, 1)), own, "{effect:?}");
            assert_eq!(action(&cited, &cut), Action::Contest, "{effect:?}");
        }
    }

    /// What [`action`] answers by itself for a sentence that the uncut text takes out of the plain-prose paragraphs. A pass writes nothing for it: [`keep_linkable`] drops the finding first. A sentence typed at the head is held to a contest where the text past the cut makes its block of lines a list, or closes a file joined to a line of that block. The head alone, as a whole message, reads the sentence as the user's in both, and a head marked cut with no uncut text is held to a contest.
    #[test]
    fn text_past_the_cut_holds_a_sentence_typed_at_the_head_to_a_contest() {
        for (head, rest) in [
            (
                "Deploy from tags.\nThe steps follow",
                ".\n- tag the release\n",
            ),
            (
                "Deploy from tags.\nApply the fix.<file name=\"/work/a.md\">\nNotes.",
                "\n</file>\nok go",
            ),
        ] {
            let mut cut = message("n2", head, 1);
            let replaced = finding(0, Effect::Replaced, 0, "Deploy from tags.");
            assert_eq!(action(&replaced, &cut), Action::Replace, "{head}");
            cut.cut = true;
            for effect in [Effect::Replaced, Effect::Moot, Effect::Ended] {
                let cited = finding(0, effect, 0, "Deploy from tags.");
                assert_eq!(action(&cited, &cut), Action::Contest, "{effect:?}, {head}");
            }
            cut.uncut = Some(format!("{head}{rest}"));
            assert_eq!(action(&replaced, &cut), Action::Contest, "{rest}");
        }
    }

    /// A finding on words outside the plain paragraphs is dropped whoever is read as their speaker, also where a list is the whole message, and one on a paragraph stays. The uncut text of a cut message is asked: a file whose closing line stands past the cut keeps its sentence out, where the cut text ends the file ahead of it. A cut message that carries no uncut text is judged by the text the model was shown. One message's answer does not carry to another's.
    #[test]
    fn a_finding_on_words_outside_plain_prose_links_nothing() {
        let file = "<file name=\"/work/notes.md\">\nNotes.\n</file>\n\nShip on Fridays.";
        let cut = |id: &str, uncut: Option<String>| SessionMessage {
            cut: true,
            uncut,
            ..message(id, file, 3)
        };
        let messages = vec![
            message("n1", "The team wrote this.\n\nShip on Fridays.", 1),
            message("n2", "The team wrote this.\n\n- Ship on Fridays.", 1),
            message("n3", "The team wrote this.\n\n> Ship on Fridays.", 1),
            message("n4", "See the log.\n\n```\nShip on Fridays.\n```", 1),
            message("n5", "- Ship on Fridays.\n- Tag from main.", 1),
            cut("n6", Some(format!("{file}\n\nMore.\n</file>\nok go"))),
            cut("n7", None),
        ];
        let mut findings = Vec::new();
        for speaker in [Speaker::User, Speaker::Other, Speaker::Unknown] {
            findings.extend((0..messages.len()).map(|at| Finding {
                speaker,
                ..finding(0, Effect::Replaced, at, "Ship on Fridays.")
            }));
        }
        keep_linkable(&mut findings, &messages);
        let kept: Vec<usize> = findings.iter().map(|finding| finding.message).collect();
        assert_eq!(kept, [0, 6].repeat(3));
    }

    #[test]
    fn overlapping_readings_of_one_message_settle_as_not_the_users() {
        let messages = vec![
            message("n1", "Ship on Fridays. The team said ship on Mondays.", 1),
            message("n2", "Ship on Fridays.", 2),
        ];
        let reading = |message, sentence: &str, speaker| Finding {
            speaker,
            ..finding(0, Effect::Replaced, message, sentence)
        };
        let mut findings = vec![
            reading(0, "Ship on Fridays. The team", Speaker::User),
            reading(0, "The team said ship on Mondays.", Speaker::Other),
            reading(0, "Ship on Fridays.", Speaker::User),
            reading(1, "Ship on Fridays.", Speaker::User),
        ];
        settle_speakers(&mut findings, &messages);
        assert_eq!(
            findings
                .iter()
                .map(|finding| finding.speaker)
                .collect::<Vec<_>>(),
            vec![
                Speaker::Unknown,
                Speaker::Other,
                Speaker::Unknown,
                Speaker::User
            ],
            "a partly overlapping reading settles, chains settle, another message is left alone"
        );
        let mut against = vec![
            reading(0, "Ship on Fridays.", Speaker::User),
            reading(0, "Ship on Fridays. The team", Speaker::User),
            reading(0, "The team said ship on Mondays.", Speaker::Other),
        ];
        settle_speakers(&mut against, &messages);
        assert_eq!(
            against
                .iter()
                .map(|finding| finding.speaker)
                .collect::<Vec<_>>(),
            vec![Speaker::Unknown, Speaker::Unknown, Speaker::Other],
            "a chain settles when each reading is listed before the one that disputes it"
        );
        let closing = vec![message("n3", "Use tabs.Spaces are fine too.", 3)];
        let mut touching = vec![
            Finding {
                speaker: Speaker::User,
                ..finding(0, Effect::Replaced, 0, "Use tabs")
            },
            Finding {
                speaker: Speaker::Other,
                ..finding(0, Effect::Replaced, 0, ".Spaces")
            },
        ];
        settle_speakers(&mut touching, &closing);
        assert_eq!(
            touching[0].speaker,
            Speaker::Unknown,
            "a place takes in its closing period, so words that start at that period overlap it"
        );
        let doubled = vec![message("n4", "Use tabs.. Spaces too.", 4)];
        let mut marked = vec![
            Finding {
                speaker: Speaker::User,
                ..finding(0, Effect::Replaced, 0, "Use tabs.")
            },
            Finding {
                speaker: Speaker::Other,
                ..finding(0, Effect::Replaced, 0, ". Spaces")
            },
        ];
        settle_speakers(&mut marked, &doubled);
        assert_eq!(
            marked[0].speaker,
            Speaker::User,
            "words that end in a mark take in no second mark"
        );
        let repeated = format!("{}Keep it short. Ship it.", "Ship it. ".repeat(MAX_PLACES));
        let crowded = vec![message("n5", &repeated, 5)];
        let mut many = vec![
            Finding {
                speaker: Speaker::User,
                ..finding(0, Effect::Replaced, 0, "Ship it.")
            },
            Finding {
                speaker: Speaker::User,
                ..finding(0, Effect::Replaced, 0, "Keep it short.")
            },
        ];
        settle_speakers(&mut many, &crowded);
        assert_eq!(
            many.iter()
                .map(|finding| finding.speaker)
                .collect::<Vec<_>>(),
            vec![Speaker::Unknown, Speaker::User],
            "a user reading past the place bound settles as unknown; one within it stays"
        );
        // A reading that is not the user's and passes the place bound stands at places the settlement does not hold, so every user reading of its message settles as unknown.
        let two = vec![
            message("n5", &repeated, 5),
            message("n6", "Keep it short.", 6),
        ];
        let mut beside = vec![
            Finding {
                speaker: Speaker::Other,
                ..finding(0, Effect::Replaced, 0, "Ship it.")
            },
            Finding {
                speaker: Speaker::User,
                ..finding(0, Effect::Replaced, 0, "Keep it short.")
            },
            Finding {
                speaker: Speaker::User,
                ..finding(0, Effect::Replaced, 1, "Keep it short.")
            },
        ];
        settle_speakers(&mut beside, &two);
        assert_eq!(
            beside
                .iter()
                .map(|finding| finding.speaker)
                .collect::<Vec<_>>(),
            vec![Speaker::Other, Speaker::Unknown, Speaker::User],
            "a crowded reading of another speaker settles the user readings of its message alone"
        );
    }

    /// The message a statement was taken from changes nothing by its identity alone, and a message written at the same time as that one is not later than it.
    #[test]
    fn the_source_message_and_a_message_of_its_time_ground_no_change() {
        let statements = vec![statement(
            "mem_a",
            "User stated: Deploy from main.",
            "PROJECT_RULES",
            10,
        )];
        let own = finding(0, Effect::Replaced, 0, "Deploy from main.");
        // The scan holds no time for the source message, so the commit order alone would read it as later than the statement.
        let mut unscanned = read(vec![message("n1", "Deploy from main.", 12)]);
        unscanned.written.clear();
        assert!(
            !grounded(&own, &statements, &unscanned, &HashMap::new()),
            "the statement's own message"
        );
        let mut another = read(vec![message("n2", "Deploy from main.", 12)]);
        another.written.clear();
        assert!(
            grounded(&own, &statements, &another, &HashMap::new()),
            "another message published after the statement, with the same words"
        );
        let twin = |written_ms| {
            let mut twin = message("n2", "Deploy from tags.", 30);
            twin.written_ms = written_ms;
            read(vec![message("n1", "Deploy from main.", 12), twin])
        };
        let tags = finding(0, Effect::Replaced, 1, "Deploy from tags.");
        assert!(
            !grounded(
                &tags,
                &statements,
                &twin(1_700_000_000_012),
                &HashMap::new()
            ),
            "a message written when the statement's own message was"
        );
        assert!(
            grounded(
                &tags,
                &statements,
                &twin(1_700_000_000_013),
                &HashMap::new()
            ),
            "a message written one millisecond after it"
        );
    }

    /// The case of a rule stated again, for the session review. The rule was stored from a message of another session and stated again in a third one, and capture recorded the repeat. The pass reads the session in which the user typed another value between the two. That message was written before the repeat, so it grounds no change of the rule; a message written behind the repeat grounds one, and so does the message between where no repeat is recorded. A pass that orders each message against the rule's first message retires the rule that the user stated last.
    #[test]
    fn a_message_written_before_a_recorded_repeat_grounds_no_change() {
        let rule = "User stated: Use port 5000 for the staging server.";
        let stated = |kept: &str, beside: Option<&str>| {
            let record = format!(
                r#"{{"source":"memory_capture","session":"pi","message":"m10","quote":"Use port 5000 for the staging server."{kept}}}"#
            );
            let mut stated = statement("mem_a", rule, "PROJECT_RULES", 10);
            stated.decision = decision("mem_a", rule, &record, 10);
            let event = beside.map(|repeat| kernel::NewestDecisionEvent {
                commit_seq: 30,
                summary: repeat.to_string(),
            });
            stated.newest = memory_capture::newest_statement(&stated.decision, event.as_ref());
            vec![stated]
        };
        let (other, newer) = (
            "Use port 4321 for the staging server.",
            "Use port 6000 for the staging server.",
        );
        let mut session_read = read(vec![message("n20", other, 20), message("n40", newer, 40)]);
        for (message, written) in [("m10", 10), ("m15", 15), ("m30", 30)] {
            let session = if message == "m10" { "pi" } else { "other" };
            let key = (session.to_string(), message.to_string());
            session_read
                .written
                .insert(key, 1_700_000_000_000 + written);
        }
        let between = finding(0, Effect::Replaced, 0, other);
        let behind = finding(0, Effect::Replaced, 1, newer);
        let repeat = r#"{"session":"other","message":"m30"}"#;
        let kept = format!(r#","stated_again":{repeat}"#);
        let older = kept.replace("m30", "m15");
        let holds = |finding, (kept, beside): (&str, Option<&str>)| {
            grounded(
                finding,
                &stated(kept, beside),
                &session_read,
                &HashMap::new(),
            )
        };
        // The repeat stands beside the row, or in the row that a rewrite wrote behind it, or beside one that kept an older
        // repeat.
        for again in [("", Some(repeat)), (&*kept, None), (&*older, Some(repeat))] {
            assert!(
                !holds(&between, again),
                "typed between the rule and its repeat: {again:?}"
            );
            assert!(holds(&behind, again), "typed behind the repeat: {again:?}");
        }
        assert!(
            holds(&between, ("", None)),
            "typed behind a rule that no message stated again"
        );
    }

    /// The instructions tell the model to leave out a change whose sentence holds what capture's instructions exclude, in capture's words, so the two writers of capture rows state one exclusion.
    #[test]
    fn the_instructions_exclude_what_captures_instructions_exclude() {
        let excluded = "credentials, personal data, or a request not to retain something";
        assert!(SYSTEM_TEXT.contains(excluded), "{SYSTEM_TEXT}");
        assert!(memory_capture::CAPTURE_SYSTEM_PROMPT.contains(excluded));
    }

    /// The order a pass writes findings in does not follow the answer's: entries that repeat one another count once and keep their confidence, readings of one statement that differ at one message are all held to low confidence, and a statement's latest message comes first.
    #[test]
    fn findings_are_ordered_and_held_whatever_order_the_answer_lists_them_in() {
        let listed = vec![
            finding(0, Effect::Narrowed, 1, "Only on weekdays."),
            finding(1, Effect::Replaced, 0, "Deploy from main."),
            finding(0, Effect::Replaced, 1, "Deploy on Tuesdays."),
            finding(1, Effect::Replaced, 0, "Deploy from main."),
            finding(0, Effect::Moot, 0, "Drop it."),
        ];
        let low = |finding: Finding| Finding {
            high: false,
            ..finding
        };
        let ordered = vec![
            low(finding(0, Effect::Replaced, 1, "Deploy on Tuesdays.")),
            low(finding(0, Effect::Narrowed, 1, "Only on weekdays.")),
            finding(0, Effect::Moot, 0, "Drop it."),
            finding(1, Effect::Replaced, 0, "Deploy from main."),
        ];
        let mut forward = listed.clone();
        order_findings(&mut forward);
        assert_eq!(forward, ordered);
        let mut backward: Vec<Finding> = listed.into_iter().rev().collect();
        order_findings(&mut backward);
        assert_eq!(backward, ordered);
    }

    #[test]
    fn statements_past_the_requests_are_counted_out() {
        let big = "x".repeat(MAX_STATEMENT_BYTES / 2 + 1);
        let mut statements = vec![
            statement("mem_1", &big, "PROJECT_RULES", 1),
            statement("mem_2", "short", "NAMING", 1),
            statement("mem_3", &big, "PROJECT_RULES", 1),
        ];
        assert_eq!(chunks(&statements), (vec![vec![0], vec![2, 1]], 0));
        // The request shows a mark behind the text, so a mark counts as the text does.
        let third = &mut statements[2].row;
        std::mem::swap(&mut third.content, &mut third.mark);
        assert_eq!(chunks(&statements), (vec![vec![0], vec![2, 1]], 0));
        let small = vec![
            statement("mem_1", "a", "PROJECT_RULES", 1),
            statement("mem_2", "b", "NAMING", 1),
        ];
        assert_eq!(chunks(&small), (vec![vec![0, 1]], 0));
        let numerous: Vec<DeliveredStatement> = (0..MAX_CHANGES_PER_ANSWER + 1)
            .map(|index| statement(&format!("mem_n{index}"), "n", "NAMING", 1))
            .collect();
        let (split, _) = chunks(&numerous);
        assert_eq!(
            split.iter().map(Vec::len).collect::<Vec<_>>(),
            vec![MAX_CHANGES_PER_ANSWER, 1],
            "a request lists at most as many statements as an answer may change"
        );
        let oversized = "y".repeat(MAX_STATEMENT_BYTES + 1);
        let mut many: Vec<DeliveredStatement> = (0..MAX_REQUESTS_PER_PASS + 1)
            .map(|index| statement(&format!("mem_{index}"), &big, "PROJECT_RULES", 1))
            .collect();
        many.insert(1, statement("mem_huge", &oversized, "PROJECT_RULES", 1));
        many.push(statement("mem_tail", "short", "PROJECT_RULES", 1));
        let (requests, omitted) = chunks(&many);
        assert_eq!(requests.len(), MAX_REQUESTS_PER_PASS);
        assert!(
            requests.iter().flatten().all(|&index| index != 1),
            "a statement larger than one request is left out"
        );
        assert!(
            requests.last().unwrap().contains(&(many.len() - 1)),
            "a statement that fits the last request still goes in it"
        );
        assert_eq!(
            omitted, 2,
            "the oversized statement and the one past the last request"
        );
    }

    /// A request that quotes a rule on where a key comes from is sent, also where a statement ahead of the rule ends in a key's name or in a quote left open. One with a text that holds a key or a redaction's mark is not, and neither is one whose key stands in two texts.
    #[test]
    fn a_request_is_refused_for_a_value_in_its_texts_and_not_for_its_escaped_quotes() {
        let rule = r#"User stated: Keep UPLOAD_PASSWORD = "" in the committed settings."#;
        let value = ["Qd6Gj5", "Cc3Ly4"].concat();
        let held = format!("Set UPLOAD_PASSWORD = \"{value}\" first.");
        let empty = "End the sample with UPLOAD_PASSWORD=";
        let block = |edge: &str| format!("-----{edge} {} PRIVATE KEY-----", "RSA");
        let body = "MIIEowIBAAKCAQEAx3Jq1v0kq9bN8Yd2Hk5mT7uVwXyZaBcDeFgHiJkLmNoPqRsT";
        let tail = format!("{body}\n{body}\n{}", block("END"));
        for (case, stated, said, passes) in [
            (
                "a rule",
                empty,
                [
                    r#"It reads UPLOAD_API_TOKEN = "${UPLOAD_VAR}" now."#,
                    "Thanks.",
                ],
                true,
            ),
            (
                "an open quote",
                "Write UPLOAD_PASSWORD=\"",
                ["Thanks.", "Bye."],
                true,
            ),
            ("a statement", &held, ["Thanks.", "Bye."], false),
            ("a message", empty, [&held, "Thanks."], false),
            (
                "a mark",
                "Ask <REDACTED:secret> first.",
                ["Thanks.", "Bye."],
                false,
            ),
            ("a key block", &tail, ["Thanks.", &block("BEGIN")], false),
            ("two messages", "Use tabs.", [empty, &value], false),
            ("a word", "Use tabs.", [empty, "Thanks for that."], false),
            ("no name", "Use tabs.", ["Look at this:", &value], true),
        ] {
            let statements = vec![
                statement("mem_a", stated, "PROJECT_RULES", 10),
                statement("mem_b", rule, "PROJECT_RULES", 11),
            ];
            let messages = said.map(|text| message(text, text, 20));
            let session = read(messages.into());
            let request = request_json(&statements, &[0, 1], &session, &HashMap::new());
            assert!(check_render(request.as_bytes(), None).is_err(), "{case}");
            assert_eq!(render_refuses(&request, &session), !passes, "{case}");
        }
    }

    #[test]
    fn a_request_lists_each_statement_with_its_section_day_and_source_message() {
        let statements = vec![
            statement(
                "mem_a",
                "User stated: Deploy from main.",
                "PROJECT_RULES",
                10,
            ),
            statement(
                "mem_w",
                "User stated: Next, add the export command.",
                CURRENT_WORK_SECTION,
                11,
            ),
        ];
        let session = read(vec![
            message("n1", "Deploy from main.", 9),
            message("n2", "Use tags.", 20),
        ]);
        let recorded = HashMap::from([(10, 1_700_000_000_000), (11, i64::MAX)]);
        let json: serde_json::Value =
            serde_json::from_str(&request_json(&statements, &[0, 1], &session, &recorded)).unwrap();
        assert_eq!(
            json,
            serde_json::json!({
                "statements": [
                    {"id": "s1", "section": "PROJECT_RULES", "recorded": "2023-11-14", "from": "m1",
                     "text": "User stated: Deploy from main."},
                    {"id": "s2", "section": CURRENT_WORK_SECTION, "recorded": "unknown day", "work": true, "from": "m1",
                     "text": "User stated: Next, add the export command."}
                ],
                "messages": [
                    {"id": "m1", "time": "2023-11-14 22:13", "text": "Deploy from main."},
                    {"id": "m2", "time": "2023-11-14 22:13", "text": "Use tags."}
                ]
            })
        );
        let other = SessionRead {
            session: "another".to_string(),
            ..read(vec![message("n1", "Deploy from main.", 9)])
        };
        let json: serde_json::Value =
            serde_json::from_str(&request_json(&statements, &[0], &other, &recorded)).unwrap();
        assert!(
            json["statements"][0].get("from").is_none(),
            "a message of another session with the same native id is not the statement's source"
        );
    }

    #[test]
    fn a_failed_attempt_waits_and_doubles_its_wait() {
        let memory = DetectionMemory::default();
        let frontier = |newest: &str| Frontier {
            project: "p".to_string(),
            harness: "pi".to_string(),
            session: "s".to_string(),
            newest: newest.to_string(),
        };
        let now = 1_000_000;
        assert!(!memory.backing_off(&frontier("n"), now));
        assert_eq!(memory.note_failure(&frontier("n"), true, now), 1);
        let first = i64::try_from(RETRY_AFTER.as_millis()).unwrap();
        assert!(memory.backing_off(&frontier("n"), now + first - 1));
        assert!(!memory.backing_off(&frontier("n"), now + first));
        assert!(
            !memory.backing_off(&frontier("newer"), now + 1),
            "a newer message is read at once"
        );
        assert_eq!(
            memory.note_failure(&frontier("n"), false, now + 5 * first),
            1,
            "a request that did not leave the daemon waits without counting"
        );
        assert!(
            memory.backing_off(&frontier("n"), now + 7 * first - 1),
            "the second failure waits twice as long from when it was observed"
        );
        assert_eq!(memory.attempts(&frontier("n")), 1);
        memory.clear_failures(&frontier("n"));
        assert_eq!(memory.attempts(&frontier("n")), 0);
    }

    /// The failure map holds at most [`DetectionMemory::MAX_ENTRIES`] frontiers, counted ones included: a frontier that fails while the map is full takes the place of the one whose wait ended longest ago.
    #[test]
    fn the_failure_map_stays_within_its_bound() {
        let memory = DetectionMemory::default();
        let frontier = |index: usize| Frontier {
            project: "p".to_string(),
            harness: "pi".to_string(),
            session: format!("s{index}"),
            newest: "n".to_string(),
        };
        let failed = DetectionMemory::MAX_ENTRIES + 8;
        for index in 0..failed {
            memory.note_failure(&frontier(index), true, i64::try_from(index).unwrap());
        }
        assert_eq!(
            locked(&memory.retries).len(),
            DetectionMemory::MAX_ENTRIES,
            "counted frontiers that are never read again leave the map at its bound"
        );
        assert_eq!(
            memory.attempts(&frontier(failed - 1)),
            1,
            "the newest failure is kept"
        );
        assert_eq!(
            memory.attempts(&frontier(0)),
            0,
            "the frontier whose wait ended longest ago is dropped"
        );
    }

    #[test]
    fn capture_holds_a_pass_back_once_per_unsettled_stretch() {
        let memory = DetectionMemory::default();
        let wait = i64::try_from(CAPTURE_WAIT.as_millis()).unwrap();
        assert!(memory.capture_holds("p", 0));
        assert!(memory.capture_holds("p", wait - 1));
        assert!(!memory.capture_holds("p", wait));
        assert!(
            !memory.capture_holds("p", wait + 1),
            "the same unsettled queue holds the pass back no longer"
        );
        memory.capture_settled("p");
        assert!(
            memory.capture_holds("p", wait + 2),
            "a queue unsettled again waits from its own start"
        );
    }

    #[test]
    fn a_waiting_session_is_looked_at_again_when_it_turns_quiet_or_the_tip_moves() {
        let memory = DetectionMemory::default();
        memory.note_waiting("p", 7, 1_000);
        assert!(memory.still_waiting("p", 7, 999));
        assert!(!memory.still_waiting("p", 7, 1_000));
        assert!(!memory.still_waiting("p", 8, 999));
    }

    /// The Kernel recorded the statement's commit at a known time and the scan holds no message the statement was taken from, as after the source expired or in a session resumed later.
    #[test]
    fn without_a_source_time_the_time_the_statement_was_recorded_decides() {
        let statements = vec![statement(
            "mem_a",
            "User stated: Deploy from main.",
            "PROJECT_RULES",
            10,
        )];
        let recorded = HashMap::from([(10, 1_700_000_000_000 + 20)]);
        let mut resumed = read(vec![message("n9", "Deploy from tags.", 40)]);
        resumed.session = "s9".to_string();
        resumed.written.clear();
        let replaced = finding(0, Effect::Replaced, 0, "Deploy from tags.");
        resumed.messages[0].written_ms = 1_700_000_000_000 + 15;
        assert!(
            !grounded(&replaced, &statements, &resumed, &recorded),
            "a message written before the statement was recorded, published after its commit"
        );
        resumed.messages[0].written_ms = 1_700_000_000_000 + 25;
        assert!(
            grounded(&replaced, &statements, &resumed, &recorded),
            "a message written after the statement was recorded"
        );
    }

    #[test]
    fn a_receipt_states_that_its_pass_covered_the_session() {
        let payload = receipt_payload(&PassOutcome {
            exhausted: true,
            ..PassOutcome::default()
        });
        assert!(payload.contains("covered: true"), "{payload}");
        assert!(payload.contains("exhausted: true"), "{payload}");
    }

    fn block(message_id: &str, seq: i64) -> Block {
        Block {
            object_id: format!("srcdesc:{message_id}"),
            harness: "pi".to_string(),
            session: "s".to_string(),
            message_id: message_id.to_string(),
            block_index: Some(0),
            written_ms: 1_700_000_000_000 + seq,
            published_seq: seq,
            sensitivity: Sensitivity::Normal,
            handle: ArtifactHandle {
                digest: "0".repeat(64),
                evidence_id: format!("evidence:{message_id}"),
            },
            span: None,
        }
    }

    fn found(blocks: Vec<Block>) -> Found {
        Found {
            harness: "pi".to_string(),
            session: "s".to_string(),
            newest: blocks.last().unwrap().object_id.clone(),
            blocks,
            covered_through: None,
            written: HashMap::new(),
        }
    }

    fn empty_store() -> (tempfile::TempDir, KernelStore) {
        let dir = tempfile::tempdir().unwrap();
        let store = KernelStore::open(dir.path().join("kernel")).unwrap();
        (dir, store)
    }

    /// A read that holds an unjudged message sends nothing, so judging the messages after it is work for no request.
    #[test]
    fn a_selection_stops_at_its_first_unjudged_message() {
        let (_dir, store) = empty_store();
        let found = found(vec![block("n1", 1), block("n2", 2), block("n3", 3)]);
        let asked = std::cell::Cell::new(0);
        let picked = messages_of(&store, &found, &EvalBudget::unbounded(), &|_| {
            asked.set(asked.get() + 1);
            None
        })
        .expect("a selection inside its budget");
        assert_eq!(
            (asked.get(), picked.unjudged, picked.messages.len()),
            (1, 1, 0),
            "one verdict is asked for and the selection ends"
        );
    }

    /// A selection that starts with the read's budget spent judges no message: the scan used the budget, so the read is cut and no message is counted unjudged.
    #[test]
    fn a_selection_with_no_budget_left_cuts_the_read() {
        let (_dir, store) = empty_store();
        let found = found(vec![block("n1", 1)]);
        let spent = EvalBudget::unbounded();
        spent.cancel();
        let asked = std::cell::Cell::new(0);
        let picked = messages_of(&store, &found, &spent, &|_| {
            asked.set(asked.get() + 1);
            None
        });
        assert!(
            picked.is_none() && asked.get() == 0,
            "no verdict is asked and no message is counted unjudged"
        );
    }

    /// A message that holds a `Secret` block is withheld before its verdict is asked, and one the Kernel's verdict refuses is withheld before any block is read; the selection goes on to the next message.
    #[test]
    fn a_secret_block_and_a_refused_verdict_withhold_their_messages() {
        let (_dir, store) = empty_store();
        let secret = Block {
            sensitivity: Sensitivity::Secret,
            ..block("secret", 1)
        };
        let found = found(vec![secret, block("refused", 2), block("read", 3)]);
        let judged = std::cell::RefCell::new(Vec::new());
        let picked = messages_of(&store, &found, &EvalBudget::unbounded(), &|candidates| {
            judged.borrow_mut().push(candidates[0].object_id.clone());
            Some(vec![candidates[0].object_id != "srcdesc:refused"])
        })
        .expect("a selection inside its budget");
        assert_eq!(
            *judged.borrow(),
            ["srcdesc:refused", "srcdesc:read"],
            "the secret message's verdict is not asked"
        );
        assert_eq!(
            (picked.withheld, picked.unjudged, picked.messages.len()),
            (2, 1, 0),
            "both are withheld; the permitted message is read, which an empty store fails"
        );
    }

    /// A message whose text holds a redaction marker fails the render check and is withheld; the messages beside it are sent.
    #[test]
    fn a_message_that_fails_the_render_check_is_withheld() {
        let messages = [
            (
                "s",
                format!("m1 {}", kernel::OPERATOR_REDACTION_PLACEHOLDER),
                "user",
                0,
            ),
            ("s", "m2".to_string(), "user", 1),
        ];
        let (dir, store) = store_holding(
            |root| ProjectBinding::new(root).digest().to_string(),
            &messages,
        );
        let project = ProjectBinding::new(dir.path());
        let budget = EvalBudget::unbounded();
        let look = Look {
            moment: Moment::SessionEnd,
            now_ms: crate::now_ms(),
            began_ms: crate::now_ms(),
            budget: &budget,
            examine: MAX_EXAMINED_DESCRIPTORS,
        };
        let reading = read_session(&store, &project, &look, &|candidates| {
            Some(vec![true; candidates.len()])
        })
        .unwrap();
        let Reading::Read(read) = reading else {
            panic!("the session is left unread: {reading:?}");
        };
        let sent: Vec<&str> = read
            .messages
            .iter()
            .map(|message| message.text.as_str())
            .collect();
        assert_eq!((read.withheld, sent), (1, vec!["message m2"]), "{read:?}");
    }

    /// A message that holds a block longer than source capture retains ([`MAX_SOURCE_UNIT_BYTES`]) is withheld, so the text a read joins for one message, and keeps uncut, stays within [`MAX_MESSAGE_BLOCKS`] blocks of that size. A message whose block is at the bound is read and cut. The blocks are stored past the screen of source capture, which admits none over the bound.
    #[test]
    fn a_message_with_a_block_longer_than_capture_retains_is_withheld() {
        let unit = MAX_SOURCE_UNIT_BYTES;
        let (_dir, store) = store_holding(|_| "a".repeat(64), &[]);
        let stored = |id: &str, bytes: usize, seq: i64| {
            let mut text = "lo ".repeat(bytes / 3 + 1);
            text.truncate(bytes);
            let handle = store
                .ingest_exact_artifact(kernel::ArtifactIngestRequest {
                    intent: intent(format!("evidence-{id}"), &text, "a test's block"),
                    payload: text.into_bytes(),
                    evidence_id: format!("evidence:{id}"),
                    object_id: format!("evidence-object:{id}"),
                    object_kind: "evidence".to_owned(),
                    domain_id: "domain".to_owned(),
                    source_kind: "messages".to_owned(),
                    source_id: format!("native/{id}"),
                    source_revision: 1,
                    media_type: "text/plain".to_owned(),
                    retention_class: "canonical".to_owned(),
                    retain_until: None,
                    asserted_sensitivity: Sensitivity::Normal,
                    provider_egress: kernel::ProviderEgress::LocalOnly,
                    provenance: None,
                })
                .unwrap();
            Block {
                handle,
                ..block(id, seq)
            }
        };
        let blocks = vec![stored("over", unit + 1, 1), stored("at", unit, 2)];
        let picked = messages_of(
            &store,
            &found(blocks),
            &EvalBudget::unbounded(),
            &|blocks| Some(vec![true; blocks.len()]),
        )
        .expect("a selection inside its budget");
        let read: Vec<(&str, usize, Option<usize>)> = picked
            .messages
            .iter()
            .map(|message| {
                (
                    message.message_id.as_str(),
                    message.text.len(),
                    message.uncut.as_ref().map(String::len),
                )
            })
            .collect();
        assert_eq!(
            (picked.withheld, picked.unjudged, read),
            (1, 0, vec![("at", MAX_ONE_MESSAGE_BYTES, Some(unit))])
        );
    }

    /// A message of more than [`MAX_MESSAGE_BLOCKS`] blocks is withheld before its verdict is asked and before any block is read, so one message's joined text is bounded; the selection goes on to the next message, and a message at the bound is judged and read.
    #[test]
    fn a_message_of_too_many_blocks_is_withheld_unread() {
        let (_dir, store) = empty_store();
        let message = |id: &str, blocks: usize, seq: i64| -> Vec<Block> {
            (0..blocks)
                .map(|index| Block {
                    object_id: format!("srcdesc:{id}:{index:03}"),
                    block_index: Some(index as u64),
                    ..block(id, seq)
                })
                .collect()
        };
        let judged = std::cell::RefCell::new(Vec::new());
        let allow = |candidates: &[EligibilityCandidate]| {
            judged.borrow_mut().push(candidates.len());
            Some(vec![true; candidates.len()])
        };
        let mut blocks = message("over", MAX_MESSAGE_BLOCKS + 1, 1);
        blocks.extend(message("at", MAX_MESSAGE_BLOCKS, 2));
        let picked = messages_of(&store, &found(blocks), &EvalBudget::unbounded(), &allow)
            .expect("a selection inside its budget");
        assert_eq!(
            *judged.borrow(),
            vec![MAX_MESSAGE_BLOCKS],
            "only the message at the bound is judged"
        );
        assert_eq!(
            (picked.withheld, picked.unjudged),
            (1, 1),
            "the message past the bound is withheld; the one at it is read, which an empty store fails"
        );
        assert_eq!(
            picked.covers.as_deref(),
            Some(format!("srcdesc:at:{:03}", MAX_MESSAGE_BLOCKS - 1).as_str()),
            "both messages are considered"
        );
    }

    /// The scan starts a page only inside its budget: a spent budget reads no page and the pass reports the scan cut at its bound.
    #[test]
    fn a_scan_out_of_budget_reads_no_page_and_is_cut() {
        let (dir, store) = empty_store();
        let project = ProjectBinding::new(dir.path());
        let scan = |budget: &EvalBudget| {
            let look = Look {
                moment: Moment::SessionEnd,
                now_ms: crate::now_ms(),
                began_ms: crate::now_ms(),
                budget,
                examine: MAX_EXAMINED_DESCRIPTORS,
            };
            read_session(&store, &project, &look, &|_| None).unwrap()
        };
        assert!(matches!(scan(&EvalBudget::unbounded()), Reading::Nothing));
        let spent = EvalBudget::unbounded();
        spent.cancel();
        assert!(matches!(scan(&spent), Reading::Cut));
    }

    /// A store that holds `count` user message blocks of one project, published as source capture publishes them.
    fn store_of_another_project(count: usize) -> (tempfile::TempDir, KernelStore) {
        let messages: Vec<_> = (0..count)
            .map(|index| ("another", format!("n{index}"), "user", index as u64))
            .collect();
        store_holding(|_| "a".repeat(64), &messages)
    }

    /// A store that holds one text block for each of `messages` (session, native id, role, and milliseconds after a fixed time), published as source capture publishes a Pi session's messages under the project `project_of` names for the store's directory.
    fn store_holding(
        project_of: impl FnOnce(&std::path::Path) -> String,
        messages: &[(&str, String, &str, u64)],
    ) -> (tempfile::TempDir, KernelStore) {
        store_publishing(project_of, messages, 256)
    }

    /// [`store_holding`], with the messages published `batch` to a commit, in the order given.
    fn store_publishing(
        project_of: impl FnOnce(&std::path::Path) -> String,
        messages: &[(&str, String, &str, u64)],
        batch: usize,
    ) -> (tempfile::TempDir, KernelStore) {
        use crate::harness_sources::{
            Harness, SessionIdentity, SourcePublisher, pi_units, publish_batch,
        };
        let (dir, store) = empty_store();
        let other = project_of(dir.path());
        store
            .commit(
                intent("seed".to_string(), "seed", "a test's domain"),
                |envelope| {
                    envelope.insert_domain(kernel::DomainSpec {
                        domain_id: "domain".to_owned(),
                        object_id: "domain-object".to_owned(),
                        name: "domain".to_owned(),
                        source_kind: "test".to_owned(),
                        source_id: "domain".to_owned(),
                        source_revision: 1,
                        sensitivity: Sensitivity::Normal,
                    })?;
                    envelope.insert_scope(kernel::ScopeSpec {
                        scope_id: "project:a".to_owned(),
                        object_id: "project:a".to_owned(),
                        source_id: "project:a".to_owned(),
                        domain_id: "domain".to_owned(),
                        source_kind: "kernel_route".to_owned(),
                        source_revision: 1,
                        sensitivity: Sensitivity::Normal,
                        terms: vec![kernel::ScopeTermSpec {
                            dimension: kernel::Dimension::Project.as_str().to_owned(),
                            operator: "exact".to_owned(),
                            exact_value: Some(other.clone()),
                            ..kernel::ScopeTermSpec::default()
                        }],
                    })?;
                    Ok(String::new())
                },
            )
            .unwrap();
        let units: Vec<_> = messages
            .iter()
            .flat_map(|(session, id, role, after_ms)| {
                let session = SessionIdentity {
                    harness: Harness::Pi,
                    project_id: other.clone(),
                    session_id: (*session).to_owned(),
                };
                let entry = serde_json::json!({
                    "type": "message", "id": id, "parentId": null,
                    "message": { "role": role, "content": format!("message {id}"), "timestamp": 1_700_000_000_000_u64 + after_ms },
                });
                pi_units(&session, &entry).unwrap()
            })
            .collect();
        let publisher = SourcePublisher {
            kernel: &store,
            domain_id: "domain",
            scope_id: Some("project:a"),
            egress: kernel::ProviderEgress::LocalOnly,
            sensitivity: Sensitivity::Normal,
        };
        for batch in units.chunks(batch) {
            let batch: Vec<_> = batch.iter().map(|unit| (&publisher, unit)).collect();
            publish_batch(&store, Vec::new(), &batch, 1_700_000_000_000, None).unwrap();
        }
        (dir, store)
    }

    /// The Kernel examines a page of the store's message descriptors whichever project each names, so the scan charges every page it reads: a store that holds more of another project's descriptors than the scan examines cuts it, though no row it read is the project's own.
    #[test]
    fn a_scan_charges_every_page_it_reads_whichever_project_its_rows_name() {
        let page = DESCRIPTOR_PAGE.get();
        let (dir, store) = store_of_another_project(page + 1);
        let project = ProjectBinding::new(dir.path());
        let budget = EvalBudget::unbounded();
        let scan = |examine: usize| {
            let look = Look {
                moment: Moment::SessionEnd,
                now_ms: crate::now_ms(),
                began_ms: crate::now_ms(),
                budget: &budget,
                examine,
            };
            read_session(&store, &project, &look, &|_| None).unwrap()
        };
        assert!(
            matches!(scan(page), Reading::Cut),
            "one page examined and the store holds more"
        );
        assert!(
            matches!(scan(2 * page), Reading::Nothing),
            "the whole store examined, and none of it the project's"
        );
    }

    /// The sessions a pass considers are the newest that hold a user message: newer sessions of assistant text alone take none of the [`MAX_SESSIONS_CONSIDERED`] places, so an older session's uncovered user message is read.
    #[test]
    fn a_session_without_a_user_message_takes_no_place_among_the_sessions_considered() {
        let mut messages = vec![("older", "u1".to_string(), "user", 0)];
        let newer: Vec<String> = (0..MAX_SESSIONS_CONSIDERED)
            .map(|index| format!("newer{index}"))
            .collect();
        for (index, session) in newer.iter().enumerate() {
            messages.push((session, format!("a{index}"), "assistant", 1 + index as u64));
        }
        let (dir, store) = store_holding(
            |root| ProjectBinding::new(root).digest().to_string(),
            &messages,
        );
        let project = ProjectBinding::new(dir.path());
        let budget = EvalBudget::unbounded();
        let look = Look {
            moment: Moment::SessionEnd,
            now_ms: crate::now_ms(),
            began_ms: crate::now_ms(),
            budget: &budget,
            examine: MAX_EXAMINED_DESCRIPTORS,
        };
        let reading = read_session(&store, &project, &look, &|candidates| {
            Some(vec![true; candidates.len()])
        })
        .unwrap();
        let Reading::Read(read) = reading else {
            panic!("the older session's user message is left unread: {reading:?}");
        };
        assert_eq!(
            (read.session.as_str(), read.messages.len()),
            ("older", 1),
            "{read:?}"
        );
    }

    /// Two user messages with one harness timestamp are listed in the order they were published, whatever order their native ids sort in: the request lists messages oldest first, and the later of two changes of a statement is the one written.
    #[test]
    fn messages_written_at_one_time_are_listed_in_publication_order() {
        let messages = [
            ("s", "b-first".to_string(), "user", 0),
            ("s", "a-second".to_string(), "user", 0),
        ];
        let (dir, store) = store_publishing(
            |root| ProjectBinding::new(root).digest().to_string(),
            &messages,
            1,
        );
        let project = ProjectBinding::new(dir.path());
        let budget = EvalBudget::unbounded();
        let look = Look {
            moment: Moment::SessionEnd,
            now_ms: crate::now_ms(),
            began_ms: crate::now_ms(),
            budget: &budget,
            examine: MAX_EXAMINED_DESCRIPTORS,
        };
        let reading = read_session(&store, &project, &look, &|candidates| {
            Some(vec![true; candidates.len()])
        })
        .unwrap();
        let Reading::Read(read) = reading else {
            panic!("the session is left unread: {reading:?}");
        };
        let listed: Vec<(&str, i64)> = read
            .messages
            .iter()
            .map(|message| (message.message_id.as_str(), message.published_seq))
            .collect();
        assert_eq!(listed.len(), 2, "{read:?}");
        let published = |id: &str| listed.iter().find(|(listed, _)| *listed == id).unwrap().1;
        assert!(
            published("b-first") < published("a-second"),
            "each message has a commit of its own: {listed:?}"
        );
        assert_eq!(
            [listed[0].0, listed[1].0],
            ["b-first", "a-second"],
            "the message published first is listed first"
        );
    }

    /// The selection judges and reads messages inside the read's one budget: once it is spent, no further message is judged, and the read holds an unjudged message, so the pass sends nothing and tries again.
    #[test]
    fn a_selection_out_of_budget_judges_no_further_message() {
        let messages = [
            ("s", "m1".to_string(), "user", 0),
            ("s", "m2".to_string(), "user", 1),
        ];
        let (dir, store) = store_holding(
            |root| ProjectBinding::new(root).digest().to_string(),
            &messages,
        );
        let project = ProjectBinding::new(dir.path());
        let budget = EvalBudget::unbounded();
        let look = Look {
            moment: Moment::SessionEnd,
            now_ms: crate::now_ms(),
            began_ms: crate::now_ms(),
            budget: &budget,
            examine: MAX_EXAMINED_DESCRIPTORS,
        };
        let asked = std::cell::Cell::new(0);
        // The budget ends while the first message is judged.
        let reading = read_session(&store, &project, &look, &|candidates| {
            asked.set(asked.get() + 1);
            budget.cancel();
            Some(vec![true; candidates.len()])
        })
        .unwrap();
        let Reading::Read(read) = reading else {
            panic!("the session is left unread: {reading:?}");
        };
        assert_eq!(
            (asked.get(), read.unjudged, read.messages.len()),
            (1, 1, 1),
            "the message judged inside the budget is kept and the next one is left unjudged: {read:?}"
        );
    }

    /// The time a project's review began is the time of one Kernel commit, which every later call replays.
    #[test]
    fn a_projects_review_begins_once() {
        let (dir, store) = empty_store();
        let project = ProjectBinding::new(dir.path());
        let before = crate::now_ms();
        let began = review_began(&store, &project).unwrap();
        assert!(began >= before && began <= crate::now_ms(), "{began}");
        let tip = store.tip().unwrap();
        assert_eq!(review_began(&store, &project).unwrap(), began);
        assert_eq!(store.tip().unwrap(), tip, "the second call commits nothing");
    }

    /// A request shows a contested statement with its contest behind the text. The check ahead of it refuses the statement
    /// once the contest is gone, although the statement reads as before, and one whose text reads otherwise under the same
    /// contest. A contest that quotes a masked text keeps its
    /// statement out of the request, as such a text of its own does.
    #[test]
    fn a_request_shows_the_contest_of_a_statement_and_is_refused_once_it_changed() {
        use crate::kernel_route_fixtures::{
            MEMORY_DOMAIN, admission, ensure_domain, intent, memory_decision_spec, verify_decision,
        };
        use crate::tests::pi_native_serving_tests;
        use kernel::{EventKind, SourceClass, TaintClass};
        let classes = (SourceClass::TrustedLocalCode, TaintClass::CurrentCode);
        let (dir, store) = empty_store();
        let project = ProjectBinding::new(dir.path());
        let commit =
            |name: &str, write: &dyn Fn(&mut kernel::Envelope<'_>) -> Result<(), KernelError>| {
                let written = store.commit(intent(name), |envelope| {
                    write(envelope).map(|()| String::new())
                });
                written.unwrap();
                store.tip().unwrap()
            };
        commit("project", &|envelope| {
            ensure_domain(envelope, MEMORY_DOMAIN)?;
            let (mut ready, mut domains, mut refused) = (false, HashSet::new(), None);
            let scope = crate::kernel_routes::commit::ensure_scope;
            scope(envelope, &project, &mut ready, &mut domains, &mut refused).map(drop)
        });
        let contested = |statement: &str, revision: i64, report: &str, reported: &str| {
            commit(statement, &|envelope| {
                let scope = project.scope_id();
                let spec =
                    |id: &str, text: &str| memory_decision_spec(id, &scope, "PROJECT_RULES", text);
                envelope.insert_decision(spec(report, reported))?;
                verify_decision(envelope, report)?;
                let mut stated = pi_native_serving_tests::statement(&scope, statement, revision);
                let by = serde_json::json!({"memory": report, "stated_seq": 1});
                stated.payload.rationale = serde_json::json!({"contested_by": by}).to_string();
                let lineage = ("assistant", memory_capture::CAPTURE_SOURCE_ID, revision);
                envelope.insert_decision(stated)?;
                pi_native_serving_tests::verify_on(envelope, statement, lineage)
            })
        };
        let written = contested("mem-stated", 1, "mem-report", "The file holds 500.");
        contested("mem-masked", 2, "mem-key", "The key is <REDACTED:token>.");

        let delivered = || read_statements(&store, &project, 4_000.0, RowHandle::ObjectId).unwrap();
        let statements = delivered();
        let listed = |statements: &[DeliveredStatement]| {
            let ids = statements.iter().map(|sent| sent.row.object_id.clone());
            let mut ids: Vec<String> = ids.collect();
            ids.sort();
            ids
        };
        let whole = delivered_rows(&store, &project, 4_000.0, RowHandle::ObjectId).unwrap();
        assert_eq!(whole.len(), 4, "{whole:?}");
        assert_eq!(listed(&statements), ["mem-report", "mem-stated"]);
        let index = statements
            .iter()
            .position(|sent| sent.row.object_id == "mem-stated")
            .unwrap();
        let session = read(Vec::new());
        let request = request_json(&statements, &[index], &session, &HashMap::new());
        let request: serde_json::Value = serde_json::from_str(&request).unwrap();
        let day = |commit_seq: i64| utc_day(store.commit_recorded_at(commit_seq).unwrap());
        assert_eq!(
            request["statements"][0]["text"],
            format!(
                "User stated: The limit is 300. (stated {}; contested {} by mem-report: \"The file holds 500.\")",
                day(1),
                day(written)
            )
        );

        let check = |sent: &[DeliveredStatement]| {
            still_allowed(
                &store,
                &project,
                &[],
                sent,
                &[index],
                4_000.0,
                RowHandle::ObjectId,
            )
        };
        assert_eq!(check(&statements), Recheck::Allowed);
        let mut reworded = delivered();
        reworded[index].row.content.push_str(" Not one more.");
        assert_eq!(check(&reworded), Recheck::Refused("a statement line"));
        commit("stale-report", &|envelope| {
            let stale = admission("mem-report", EventKind::MarkStale, None, classes);
            envelope.record_admission(stale).map(drop)
        });
        assert_eq!(listed(&delivered()), ["mem-stated"]);
        assert_eq!(check(&statements), Recheck::Refused("a statement line"));
    }

    /// A session review reads the statements of the block its session receives. With the block numbering on, a Pi or OpenCode session receives a numbered block, which under a budget that trims it holds more of the project's rules than the object-id block, so a rule that only the numbered block holds reaches the review request. A session of another harness, and every session while the numbering is off, is reviewed on the object-id block.
    #[test]
    fn a_numbered_session_is_reviewed_on_the_rules_its_numbered_block_delivers() {
        use crate::kernel_route_fixtures::{
            MEMORY_DOMAIN, ensure_domain, intent, memory_decision_spec, verify_decision,
        };
        const RULES: usize = 60;
        let (dir, store) = empty_store();
        let project = ProjectBinding::new(dir.path());
        store
            .commit(intent("rules"), |envelope| {
                ensure_domain(envelope, MEMORY_DOMAIN)?;
                let (mut ready, mut domains, mut refused) = (false, HashSet::new(), None);
                crate::kernel_routes::commit::ensure_scope(
                    envelope,
                    &project,
                    &mut ready,
                    &mut domains,
                    &mut refused,
                )?;
                for n in 0..RULES {
                    let id = format!("mem_{n:032x}");
                    let rule = format!("User stated: keep rule {n} of the release checklist.");
                    envelope.insert_decision(memory_decision_spec(
                        &id,
                        &project.scope_id(),
                        "PROJECT_RULES",
                        &rule,
                    ))?;
                    verify_decision(envelope, &id)?;
                }
                Ok(String::new())
            })
            .unwrap();
        let reviewed = |budget: f64, numbered_block: bool, harness: &str| {
            let handle = session_row_handle(numbered_block, harness);
            read_statements(&store, &project, budget, handle).unwrap()
        };
        let ids = |statements: &[DeliveredStatement]| {
            statements
                .iter()
                .map(|statement| statement.row.object_id.clone())
                .collect::<Vec<_>>()
        };
        for numbered_block in [true, false] {
            assert_eq!(reviewed(1_000_000.0, numbered_block, "pi").len(), RULES);
        }

        let frame = crate::memory_render::delivered_memory_frame();
        let tight = crate::token_cache::cached_estimate_tokens(frame) as f64 + 353.0;
        let numbered = reviewed(tight, true, "pi");
        let by_id = reviewed(tight, true, "claude-code");
        assert_eq!(ids(&reviewed(tight, true, "opencode")), ids(&numbered));
        assert_eq!(ids(&reviewed(tight, false, "pi")), ids(&by_id));
        assert_eq!(ids(&reviewed(tight, false, "opencode")), ids(&by_id));
        assert!(
            by_id.len() < numbered.len() && numbered.len() < RULES,
            "{} by id, {} numbered, of {RULES}",
            by_id.len(),
            numbered.len()
        );
        let held = numbered
            .iter()
            .find(|statement| !ids(&by_id).contains(&statement.row.object_id))
            .unwrap();
        let rule = &held.row.content;
        let session = read(vec![message("n1", "Cut the branch on Thursday.", 9)]);
        let asked = |statements: &[DeliveredStatement]| {
            let chunk: Vec<usize> = (0..statements.len()).collect();
            request_json(statements, &chunk, &session, &HashMap::new())
        };
        assert!(asked(&numbered).contains(rule.as_str()), "{rule}");
        assert!(!asked(&by_id).contains(rule.as_str()), "{rule}");
    }
}
