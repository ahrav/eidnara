//! Project files a user's message named and the agent then used.
//!
//! A message the user sent names a file of the project, and a tool call of
//! the same turn then reads the file or names it in a command it runs. A
//! later session is delivered the file's path, in the `NAMED_FILES` element
//! of its `<project-memory>` block, when the file exists as the block is
//! composed. A session whose route names a person writes its records for
//! that person, whose sessions alone are delivered them. A record with no
//! person, which a session that names nobody writes and an earlier build
//! wrote for every session, is the project's and is delivered to each
//! session, but to none of a person where it comes from another person's.
//! A record holds the path,
//! the session, the time of the pass that showed the use, and the name of the
//! person where the route names one, and holds none
//! of the file's content. A delivered line also gives the time the file last
//! changed ([`changes`]), and the `User stated` lines of a read that finds a
//! file to list give the time memory recorded each ([`date_statements`]),
//! so a reader can compare a statement and a file that disagree.
//!
//! Each admitted transform pass of a primary Pi session at the project root
//! shows the turn in progress: the last message of the user and the tool
//! calls after it. A message of the user is a row that Pi gives the user
//! role, the daemon's own synthetic and summary rows left out: a
//! prompt the user types, a template the user invokes, or a prompt an
//! extension sends in the user's name. A text part of it names files when it
//! is text someone typed ([`crate::chunk_text::is_typed_text`]), one of the
//! tests of the summarizer's lift evidence, which also reads the adapters'
//! marks and the message's prose layout.
//! The daemon reads the paths the message names and the calls use from that
//! window alone, keeps no state of the turn, and records each such path once
//! for the session when the path names a regular file of the project.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::os::fd::{AsFd as _, BorrowedFd, OwnedFd};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use kernel::{SourceClass, Surface, SurfaceVisibility, TaintClass};
use memory_store::{BlockKind, OutputKind};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

use crate::canonical_memory::{CanonicalMemory, Capped, read_caps};
use crate::kernel_routes::read::RowSelection;
use crate::kernel_routes::{self, KernelOpenCoordinator, ProjectBinding};
use crate::memory_capture::switch::CaptureWord;
use crate::memory_render::NAMED_FILES_SECTION;
use crate::tool_vocabulary::{self, PiOperand};
use crate::transient::TransientAnswers;
use crate::{HandlerCore, SessionBinding};

pub(crate) mod changes;

/// How long a pass waits for the history reader's answer about its listed
/// files, for the test that fits the wait inside the plugins' transform
/// deadline.
#[cfg(test)]
pub(crate) const HISTORY_WAIT: std::time::Duration = changes::WAIT;
#[cfg(test)]
pub(crate) use changes::fixtures as change_fixtures;

/// The domain of the use records. The daemon alone writes and changes its
/// rows: `kernel.commit` refuses an operation that names the domain, one of
/// its rows, or a reserved id ([`is_reserved_id`]), and artifact ingest
/// refuses an artifact whose object id is reserved, or that names the
/// domain or the recorder's source kind. The daemon's memory reads select
/// the `memory` domain and the search projection publishes none of these
/// rows, so the capture extractor and `eidnara_search` see none of them.
pub(crate) const DOMAIN_ID: &str = "named-files";
/// The prefixes of a record's object id and decision id.
const ID_PREFIXES: [&str; 2] = ["nfu_", "dnf_"];
/// The prefix of the ids the domain's own row takes when another row holds
/// `domain:named-files` ([`kernel_routes::commit::ensure_writer_domain`]).
const DOMAIN_ROW_PREFIX: &str = "nfd_";
const SOURCE_ID: &str = "named_file_use";
/// The recorder's own source kind. `kernel.commit` derives a caller's
/// classes from a closed list of source kinds that holds no such value, and
/// artifact ingest refuses it, so a row that carries it was written here.
pub(crate) const SOURCE_KIND: &str = "named_file_recorder";

/// Whether `id` is an id the recorder derives: a record's object id or
/// decision id, or an object id its domain's row takes beside
/// `domain:named-files`, which is reserved with every domain's row.
/// `kernel.commit` and artifact ingest refuse a caller's row under one, which
/// would keep the recorder's own write of that id from committing.
pub(crate) fn is_reserved_id(id: &str) -> bool {
    id.starts_with(DOMAIN_ROW_PREFIX) || ID_PREFIXES.iter().any(|prefix| id.starts_with(prefix))
}
const DECISION_KIND: &str = "named_file_use";

/// Paths one pass hands to a record.
const MAX_PASS_FILES: usize = 8;
/// Distinct path words of one user message that are matched against calls.
const MAX_NAMES_CHECKED: usize = 32;
/// Bytes of text a user message holds at most when it is read for path words.
const MAX_MESSAGE_BYTES: usize = 64 * 1024;
/// A recorded path, in bytes.
const MAX_PATH_BYTES: usize = 256;
/// Path words of one command line that are read.
const MAX_COMMAND_WORDS: usize = 256;
/// Sessions whose recorded paths the memo holds.
const MEMO_SESSIONS: usize = 256;
/// Distinct paths one session records while the memo holds it.
const MAX_SESSION_FILES: usize = 64;
/// Passes whose records are being written at once.
const WRITE_SLOTS: usize = 4;
/// Lines the block's element holds.
pub(crate) const MAX_DELIVERED: usize = 8;
/// Recorded paths whose files one delivery looks for.
const MAX_CHECKED: usize = 32;
/// The time one pass's records wait for the Kernel's writer, together.
const COMMIT_WAIT: std::time::Duration = std::time::Duration::from_secs(5);
/// How long a list waits for the connection of the store that says whose session a note comes from.
const STORE_WAIT: std::time::Duration = std::time::Duration::from_secs(2);

/// The resident bytes the memo and the write slots hold at their bounds: for
/// each of [`MEMO_SESSIONS`] sessions its ids and [`MAX_SESSION_FILES`] path
/// digests; for each of [`WRITE_SLOTS`] records its project, its session,
/// and [`MAX_PASS_FILES`] paths; and the memo of the files' last changes.
pub(crate) const RETAINED_BYTES_BOUND: u64 = (MEMO_SESSIONS as u64) * 4 * 1024
    + (WRITE_SLOTS as u64) * 16 * 1024
    + (MAX_MET * (4 * std::mem::size_of::<(u64, (FirstReader, bool))>() + PERSON_TERM_BYTES))
        as u64
    + changes::RETAINED_BYTES_BOUND;

/// The project's [`ProjectBinding::reader_key`] and the session's id.
type Owner = (String, String);

/// The paths each session recorded, for the [`MEMO_SESSIONS`] sessions that
/// recorded a path last, and the count of session deletions.
#[derive(Default)]
struct NamedFileMemo {
    /// A digest of each path the session recorded.
    sessions: HashMap<Owner, HashSet<u64>>,
    /// The held sessions, the one that recorded a path longest ago first.
    order: VecDeque<Owner>,
    /// `session.delete` advances `deletes` before either store changes and
    /// again after both store deletions succeed. A record of a pass observed
    /// before a deletion fails the writer's `deletes` check.
    deletes: u64,
    /// The first reader of each of the newest messages of the user that passes have shown, by [`met_key`], and whether the
    /// store has said whose it holds the message to be. A deletion of their session takes none: what it deletes can be shown
    /// again on another reader's route.
    met: HashMap<u64, (FirstReader, bool)>,
    /// The keys of those messages, the one first shown longest ago first.
    met_order: VecDeque<u64>,
}

/// Whom the route names whose pass showed a message of the user first.
#[derive(Debug, Clone, PartialEq)]
enum FirstReader {
    /// The term of a person.
    Person(String),
    Nobody,
    /// The store holds the message as several persons', or does not say.
    Unknown,
}

impl FirstReader {
    fn of(reader: &ProjectBinding) -> Self {
        let person = reader.principal_term();
        person.map_or(Self::Nobody, |term| Self::Person(term.to_owned()))
    }
}

/// How many messages a daemon remembers the first reader of.
const MAX_MET: usize = 1_024;

/// The bytes of a person's term: `principal:` and a SHA-256 in hexadecimal digits.
const PERSON_TERM_BYTES: usize = 74;

impl NamedFileMemo {
    fn recorded(&self, owner: &Owner, path: &str) -> bool {
        self.sessions
            .get(owner)
            .is_some_and(|paths| paths.contains(&short_digest(path)))
    }

    /// How many more distinct paths the session may record.
    fn room(&self, owner: &Owner) -> usize {
        MAX_SESSION_FILES.saturating_sub(self.sessions.get(owner).map_or(0, HashSet::len))
    }

    /// Holds that the session recorded `path`, and makes the session the
    /// one that recorded a path last.
    fn record(&mut self, owner: &Owner, path: &str) {
        self.order.retain(|held| held != owner);
        if self.order.len() == MEMO_SESSIONS
            && let Some(oldest) = self.order.pop_front()
        {
            self.sessions.remove(&oldest);
        }
        self.order.push_back(owner.clone());
        self.sessions
            .entry(owner.clone())
            .or_default()
            .insert(short_digest(path));
    }

    /// The first reader of a message that a pass of `reader` shows. Of one that no pass before has shown, it is the one
    /// person of `held`, whose the store holds it to be, and else `reader`. `None` is a store that does not say: that is no
    /// proof that the message is new, so the next pass with it asks again.
    fn meet(
        &mut self,
        key: u64,
        reader: &ProjectBinding,
        held: Option<Option<&BTreeSet<String>>>,
    ) -> FirstReader {
        let shown_by = match self.met.get(&key) {
            Some((by, true)) => return by.clone(),
            Some((by, false)) => by.clone(),
            None => {
                if self.met_order.len() == MAX_MET
                    && let Some(oldest) = self.met_order.pop_front()
                {
                    self.met.remove(&oldest);
                }
                self.met_order.push_back(key);
                FirstReader::of(reader)
            }
        };
        let by = match held.flatten() {
            Some(persons) => match persons.first().filter(|_| persons.len() == 1) {
                Some(person) => FirstReader::Person(person.clone()),
                None => FirstReader::Unknown,
            },
            None => shown_by,
        };
        self.met.insert(key, (by.clone(), held.is_some()));
        held.map_or(FirstReader::Unknown, |_| by)
    }

    fn delete_session(&mut self, session: &str) {
        self.deletes += 1;
        self.sessions.retain(|owner, _| owner.1 != session);
        self.order.retain(|owner| owner.1 != session);
    }
}

/// The sessions' recorded paths and the slots of the records being written.
pub(crate) struct NamedFiles {
    memo: Mutex<NamedFileMemo>,
    slots: Arc<Semaphore>,
    /// The session whose rows a `session.delete` is taking, while that delete holds it: one at a time, by the capture gate.
    /// A reader looks at it inside its hold of the session's roots, which the delete takes ahead of letting go of this, and
    /// nothing takes the roots while it holds this lock.
    pub(crate) deleting: Mutex<std::sync::Weak<String>>,
}

impl Default for NamedFiles {
    fn default() -> Self {
        Self {
            memo: Mutex::default(),
            slots: Arc::new(Semaphore::new(WRITE_SLOTS)),
            deleting: Mutex::default(),
        }
    }
}

/// What one submitted window shows: the project paths that the last message
/// of the user names and that a tool call after it used, which the session
/// has not recorded, in the order the calls show them.
#[derive(Debug)]
pub(crate) struct Observed {
    paths: Vec<String>,
    /// When the user's message was said, as its harness has it, or typed, where the plugin sent it later.
    said_at_ms: Option<i64>,
    /// The message's own time. It was said no later, so it can speak against the message where `said_at_ms` is not known.
    made_at_ms: Option<i64>,
    /// The memo's deletion count before the window was read.
    deletes: u64,
}

#[cfg(test)]
impl Observed {
    pub(crate) fn paths(&self) -> &[String] {
        &self.paths
    }
}

/// SHA-256 over `parts`, each framed by its length.
fn digest(parts: &[&str]) -> String {
    let mut hasher = Sha256::new();
    for part in parts {
        hasher.update((part.len() as u64).to_le_bytes());
        hasher.update(part.as_bytes());
    }
    format!("{:x}", hasher.finalize())
}

/// The key of a message in the memo: its id and its text, since an edit keeps the id. `session` is the harness's id.
fn met_key(session: &str, message: &crate::wire::IngressMessage) -> u64 {
    let texts = message
        .ck
        .content()
        .iter()
        .filter_map(|block| match block.kind() {
            BlockKind::Text { text } => Some(text.as_str()),
            _ => None,
        });
    let parts = [session, &message.mid].into_iter().chain(texts);
    short_digest(&digest(&Vec::from_iter(parts)))
}

fn short_digest(text: &str) -> u64 {
    u64::from_le_bytes(
        Sha256::digest(text.as_bytes())[..8]
            .try_into()
            .expect("eight bytes"),
    )
}

fn is_path_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-' | '/' | '+' | '@')
}

/// Whether `path` is a project-relative path the recorder writes and the
/// element lists: at most [`MAX_PATH_BYTES`] of ASCII letters, digits, and
/// `._-/+@`, which the confined-path check admits. The check admits no `.`
/// or `..` component, so a recordable path is its own lexical form.
pub(crate) fn is_recordable(path: &str) -> bool {
    !path.is_empty()
        && path.len() <= MAX_PATH_BYTES
        && path.chars().all(is_path_char)
        && crate::confined_path::check(path).is_ok()
}

/// `raw` as a recordable path of the project, for a session whose working
/// directory is the project root: a relative path without its leading `./`
/// marks, or an absolute path that opens with `root` as the daemon spells
/// it and one `/`, which a root that ends with `/`, as the root `/` does,
/// supplies itself. `raw` holds path characters alone, so a root spelled
/// with another character admits no absolute path, and nothing is
/// normalized: a `.` or `..` component past the leading marks names no file
/// here.
fn project_path<'a>(root: &Path, raw: &'a str) -> Option<&'a str> {
    if !raw.chars().all(is_path_char) {
        return None;
    }
    let rest = if raw.starts_with('/') {
        let root = root.to_str()?;
        let rest = raw.strip_prefix(root)?;
        if root.ends_with('/') {
            rest
        } else {
            rest.strip_prefix('/')?
        }
    } else {
        raw.trim_start_matches("./")
    };
    is_recordable(rest).then_some(rest)
}

/// The runs of path characters in `text`.
fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|ch| !is_path_char(ch))
}

/// Whether `word` holds a `.` or a `/`, as a path does.
fn is_path_word(word: &&str) -> bool {
    word.contains(['.', '/'])
}

/// Where the sender's own text of a part ends: at the first `<` that an
/// ASCII letter or a `/` follows, where a tag opens. A block another writer
/// adds to a message, such as an attached file or a hint, opens with a tag,
/// on a line of its own or at the end of the sender's line.
fn own_text(part: &str) -> &str {
    let tag = part.match_indices('<').find(|(at, _)| {
        part[at + 1..].starts_with(|next: char| next.is_ascii_alphabetic() || next == '/')
    });
    tag.map_or(part, |(at, _)| &part[..at])
}

/// The project paths a message names. The message's text parts are read
/// when they hold at most [`MAX_MESSAGE_BYTES`] together, each as far as
/// its own text runs ([`own_text`]); a part that is no typed text
/// ([`crate::chunk_text::is_typed_text`]), such as one that opens with a
/// marker of plugin-injected text, names nothing and counts toward the
/// bound. A path word is a run of path characters
/// that holds a `.` or a `/` once the periods that end it are dropped. Each
/// of the first [`MAX_NAMES_CHECKED`] distinct path words names one path: the
/// word as written, or, for a word that opens with Pi's file-reference mark
/// `@`, the word without that one character, as Pi's `read` opens it. So
/// `@docs/a.md` names `docs/a.md`, and `@@scope/pkg.json` and
/// `./@scope/pkg.json` name the file `@scope/pkg.json`.
fn named_paths(root: &Path, message: &crate::wire::IngressMessage) -> Vec<String> {
    let parts: Vec<(&crate::wire::WireBlock, &str)> = message
        .ck
        .content()
        .iter()
        .filter_map(|block| match block.kind() {
            BlockKind::Text { text } => Some((block, text.as_str())),
            _ => None,
        })
        .collect();
    if parts.iter().map(|(_, part)| part.len()).sum::<usize>() > MAX_MESSAGE_BYTES {
        return Vec::new();
    }
    let typed = parts
        .iter()
        .filter(|(block, part)| crate::chunk_text::is_typed_text(block, part));
    let path_words = typed.flat_map(|(_, part)| {
        words(own_text(part))
            .map(|word| word.trim_end_matches('.'))
            .filter(is_path_word)
    });
    let mut seen: HashSet<&str> = HashSet::new();
    let mut named: Vec<String> = Vec::new();
    for word in path_words {
        if seen.len() == MAX_NAMES_CHECKED {
            break;
        }
        if !seen.insert(word) {
            continue;
        }
        if let Some(path) = project_path(root, word.strip_prefix('@').unwrap_or(word))
            && !named.iter().any(|held| held == path)
        {
            named.push(path.to_owned());
        }
    }
    named
}

/// What the observed rows hold for one call id.
#[derive(Default, PartialEq)]
struct Answers {
    calls: usize,
    results: usize,
    /// The id's last result is text, JSON, or content that carries no error.
    succeeded: bool,
    /// A result of the id precedes every call of it, so it answers a call
    /// before the observed rows.
    result_first: bool,
}

impl Answers {
    /// One call, answered after it by one result, which succeeded.
    fn is_one_answered_call(&self) -> bool {
        *self
            == Self {
                calls: 1,
                results: 1,
                succeeded: true,
                result_first: false,
            }
    }
}

/// `message_member` treats `key` literally, including `/` and `~`.
fn message_member<'r>(row: &'r Value, key: &str) -> Option<&'r Value> {
    row.get("message")?.get(key)
}

/// The ids Pi wrote on the tool calls of an assistant row, in the order of
/// its `toolCall` parts: a part's string `id`, else its string `callId`, as
/// the codec reads them. `None` for a part that holds neither: the codec
/// gives such a call an id of its own making, which pairs it with nothing
/// here.
fn call_ids(row: &Value) -> Vec<Option<&str>> {
    let parts = message_member(row, "content").and_then(Value::as_array);
    parts
        .into_iter()
        .flatten()
        .filter(|part| part.get("type").and_then(Value::as_str) == Some("toolCall"))
        .map(|part| {
            let id = |key| part.get(key).and_then(Value::as_str);
            id("id").or_else(|| id("callId"))
        })
        .collect()
}

/// The calls and results of `messages`, each with the id Pi wrote on its
/// row: a call's own id, item suffix included, and a result's `toolCallId`.
/// A call or a result whose row holds no such string, and the calls of a
/// row whose `toolCall` parts are not one for each decoded call, are left
/// out. `native` holds the Pi row of each message, in order.
fn identified<'m>(
    messages: &'m [Arc<crate::wire::IngressMessage>],
    native: &'m [Arc<Value>],
) -> Vec<(&'m str, &'m Value, &'m BlockKind)> {
    let mut found = Vec::new();
    for (message, row) in messages.iter().zip(native) {
        let kinds = || message.ck.content().iter().map(|block| block.kind());
        let calls = kinds().filter(|kind| matches!(kind, BlockKind::ToolCall { .. }));
        let ids = call_ids(row);
        if ids.len() == calls.clone().count() {
            for (kind, id) in calls.zip(ids) {
                found.extend(id.map(|id| (id, &**row, kind)));
            }
        }
        let result = message_member(row, "toolCallId").and_then(Value::as_str);
        for kind in kinds().filter(|kind| matches!(kind, BlockKind::ToolResult { .. })) {
            found.extend(result.map(|id| (id, &**row, kind)));
        }
    }
    found
}

/// Whether the Pi row of a tool result states that its call succeeded: its
/// `isError` is the boolean `false` and its `content` is an array. The Pi
/// codec reads a result without the flag as a success so that the window
/// still renders; the recorder takes such a result as one whose outcome is
/// unknown, and it shows no use.
fn states_success(row: &Value) -> bool {
    message_member(row, "isError") == Some(&Value::Bool(false))
        && message_member(row, "content").is_some_and(Value::is_array)
}

/// The files of `named` that the calls of `messages` used. A call of Pi's
/// `read` uses the file its path argument names, which Pi opens without
/// one leading `@`; a call of Pi's `bash` uses the files that the first
/// [`MAX_COMMAND_WORDS`] runs of path characters with a `.` or a `/` in its
/// command line name as written.
/// A call counts when the id Pi wrote on it ([`identified`]) is the id of
/// no other call of `messages` and of one result, which follows the call,
/// is text, JSON, or content that carries no error, and whose Pi row states
/// its success ([`states_success`]). `native` holds the Pi row of each
/// message of `messages`, in order. Of a call that stands in a `transient` answer
/// no argument is read.
fn used_by_calls(
    root: &Path,
    messages: &[Arc<crate::wire::IngressMessage>],
    native: &[Arc<Value>],
    named: &[String],
    transient: &TransientAnswers,
) -> Vec<String> {
    if native.len() != messages.len() {
        return Vec::new();
    }
    let identified = identified(messages, native);
    let mut ids: HashMap<&str, Answers> = HashMap::new();
    for (id, row, kind) in &identified {
        let answers = ids.entry(id).or_default();
        match kind {
            BlockKind::ToolCall { .. } => answers.calls += 1,
            BlockKind::ToolResult { output, .. } => {
                answers.result_first |= answers.calls == 0;
                answers.results += 1;
                answers.succeeded = states_success(row)
                    && matches!(
                        output.kind,
                        OutputKind::Text { .. }
                            | OutputKind::Json { .. }
                            | OutputKind::Content { .. }
                    );
            }
            _ => {}
        }
    }
    let named_file = |raw: &str| {
        let path = project_path(root, raw)?;
        named.iter().find(|file| *file == path)
    };
    let mut used: Vec<&String> = Vec::new();
    for (id, row, kind) in &identified {
        let BlockKind::ToolCall { name, input, .. } = kind else {
            continue;
        };
        let is_withheld = crate::codec::pi::row_id(row).is_some_and(|mid| transient.include(mid));
        if is_withheld || !ids.get(id).is_some_and(Answers::is_one_answered_call) {
            continue;
        }
        let files: Vec<&String> = match tool_vocabulary::pi_operand(name, input) {
            Some(PiOperand::Read(path)) => named_file(path.strip_prefix('@').unwrap_or(path))
                .into_iter()
                .collect(),
            Some(PiOperand::Command(line)) => words(line)
                .filter(is_path_word)
                .take(MAX_COMMAND_WORDS)
                .filter_map(named_file)
                .collect(),
            None => Vec::new(),
        };
        for file in files {
            if !used.contains(&file) {
                used.push(file);
            }
        }
    }
    used.into_iter().cloned().collect()
}

/// The project's root directory, opened once for a batch of file probes.
pub(crate) fn open_root(root: &Path) -> Option<OwnedFd> {
    use rustix::fs::{Mode, OFlags};
    rustix::fs::open(
        root,
        OFlags::PATH | OFlags::DIRECTORY | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .ok()
}

/// Whether `relative` names a regular file beneath `root`, reached through
/// no symbolic link.
fn is_project_file(root: BorrowedFd<'_>, relative: &str) -> bool {
    use crate::confined_path::{NamedFileAccess, open_named_file};
    use rustix::fs::FileType;
    open_named_file(root, relative, NamedFileAccess::Metadata)
        .and_then(rustix::fs::fstat)
        .is_ok_and(|stat| FileType::from_raw_mode(stat.st_mode) == FileType::RegularFile)
}

/// Whether the Kernel stores `text` as written: its durable-text redaction
/// finds nothing to replace in it.
pub(crate) fn is_stored_as_written(text: &str) -> bool {
    context_core::redaction::redact_durable_text(text)
        .detections
        .is_empty()
}

/// The files one pass showed in use, to be written off the reply's path.
/// The record holds its write slot until it drops.
pub(crate) struct NamedFileRecord {
    _slot: OwnedSemaphorePermit,
    project: ProjectBinding,
    session: String,
    paths: Vec<String>,
    /// The time of the pass that showed the use.
    used_ms: i64,
    /// The memo's deletion count before the pass was observed.
    deletes: u64,
}

impl NamedFileRecord {
    /// Writes a use record for each path, under the gate session deletion
    /// holds, when no session was deleted since the pass was observed. The
    /// gate orders the writers, so each path is written while the session
    /// has a place for it and holds none for it, and is then held as
    /// recorded. A store that does not open writes nothing. Once the gate
    /// is held, one deadline of [`COMMIT_WAIT`] bounds the wait for the
    /// Kernel's writer over all the paths: a path whose commit the Kernel
    /// refuses or that deadline ends stays unrecorded, and the paths after
    /// it are tried under the same deadline. Nothing is written where `is_read`,
    /// asked under the gate, says no. Returns how many it wrote.
    pub(crate) fn write(
        self,
        kernel: &KernelOpenCoordinator,
        gate: &crate::memory_capture::CommitGate,
        files: &NamedFiles,
        is_read: impl FnOnce() -> bool,
    ) -> usize {
        let Ok(store) = kernel.kernel_store() else {
            reportln!("daemon: named file records dropped: the Kernel is unavailable");
            return 0;
        };
        let owner = NamedFiles::owner(&self.project, &self.session);
        let (mut written, mut failed) = (0, 0);
        {
            let _gate = gate
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if files.memo().deletes != self.deletes || !is_read() {
                return 0;
            }
            let deadline = Instant::now() + COMMIT_WAIT;
            for path in &self.paths {
                {
                    let memo = files.memo();
                    if memo.recorded(&owner, path) || memo.room(&owner) == 0 {
                        continue;
                    }
                }
                let stored = record(
                    &store,
                    &self.project,
                    &self.session,
                    path,
                    self.used_ms,
                    deadline,
                );
                if stored.is_ok() {
                    files.memo().record(&owner, path);
                    written += 1;
                } else {
                    failed += 1;
                }
            }
        }
        // The job reports failures after it releases `gate`, which orders the
        // deletion check, the commits and the memo with other jobs.
        if failed > 0 {
            reportln!("daemon: named file records: {failed} writes failed");
        }
        written
    }
}

/// The rationale of a record: its source, the session, and the time of the
/// pass that showed the use.
fn rationale(session: &str, used_ms: i64) -> String {
    json!({"source": SOURCE_ID, "session": session, "used_ms": used_ms}).to_string()
}

/// Writes the record that `session` used `path`. Where `project` is read by a
/// person, the record stands in that person's scope, with the person as its
/// author and as whom it applies to. The record's id derives from the
/// project's [`ProjectBinding::reader_key`], the session, and the path, so a
/// session's second use of a path replays the first commit and leaves the
/// first record as it is.
pub(crate) fn record(
    kernel: &kernel::KernelStore,
    project: &ProjectBinding,
    session: &str,
    path: &str,
    used_ms: i64,
    deadline: Instant,
) -> Result<(), kernel::KernelError> {
    record_as(
        kernel,
        project,
        session,
        path,
        used_ms,
        deadline,
        RowKind::USE,
    )
}

/// The kind of named-file row [`record_as`] writes, bundled so the writer
/// keeps within the argument limit.
struct RowKind<'a> {
    source_kind: &'a str,
    decision_kind: &'a str,
    actor: &'a str,
    cause: &'a str,
}

impl RowKind<'static> {
    const USE: Self = Self {
        source_kind: SOURCE_KIND,
        decision_kind: DECISION_KIND,
        actor: "agent:named_file_use",
        cause: "a project file the user named and the agent used",
    };
}

/// [`record`] with the row's source kind as a parameter, so a test can
/// place a row of another writer's kind in the domain.
fn record_as(
    kernel: &kernel::KernelStore,
    project: &ProjectBinding,
    session: &str,
    path: &str,
    used_ms: i64,
    deadline: Instant,
    kind: RowKind<'_>,
) -> Result<(), kernel::KernelError> {
    let RowKind {
        source_kind,
        decision_kind,
        actor,
        cause,
    } = kind;
    let identity = digest(&[&project.reader_key(), session, path]);
    let object_id = format!("{}{}", ID_PREFIXES[0], &identity[..32]);
    let intent = kernel::CommitIntent {
        producer: SOURCE_ID.into(),
        operation_key: project
            .operation_key(SOURCE_ID, &object_id)
            .ok_or(kernel::KernelError::InvalidInput)?,
        request_digest: identity.clone(),
        actor: actor.into(),
        cause: cause.into(),
    };
    kernel.commit_before(deadline, intent, |envelope| {
        let mut domains = HashSet::new();
        let mut ready = [false; 2];
        let mut refusal = None;
        kernel_routes::commit::ensure_writer_domain(envelope, DOMAIN_ID, DOMAIN_ROW_PREFIX)?;
        let (scope_id, attribution) = kernel_routes::commit::decision_scope(
            envelope,
            project,
            project.principal().is_some(),
            &mut ready,
            &mut domains,
            &mut refusal,
        )?;
        let spec = kernel::DecisionSpec {
            decision_id: format!("{}{}", ID_PREFIXES[1], &identity[..32]),
            object_id: object_id.clone(),
            domain_id: DOMAIN_ID.into(),
            proposition_id: None,
            scope_id: Some(scope_id),
            anchor_id: None,
            evidence_id: None,
            decision_kind: decision_kind.into(),
            payload: kernel::DecisionPayload {
                summary: path.to_owned(),
                rationale: rationale(session, used_ms),
            },
            source_kind: source_kind.into(),
            source_id: SOURCE_ID.into(),
            source_revision: 1,
            sensitivity: kernel::Sensitivity::Normal,
        };
        envelope.insert_attributed_decision(spec, attribution)?;
        kernel_routes::commit::admit(
            envelope,
            &object_id,
            (SourceClass::ModelInference, TaintClass::AssistantInference),
        )?;
        Ok("1".to_owned())
    })?;
    Ok(())
}

impl NamedFiles {
    fn memo(&self) -> std::sync::MutexGuard<'_, NamedFileMemo> {
        self.memo.lock().expect("named file memo mutex")
    }

    fn owner(project: &ProjectBinding, session: &str) -> Owner {
        (project.reader_key(), session.to_owned())
    }

    /// The first reader of the newest of `shown`, messages of the harness's session `session` that a pass of `reader` shows, the oldest first, by
    /// [`NamedFileMemo::meet`]. `persons` gives those whose the store holds messages to be.
    fn meet(
        &self,
        session: &str,
        shown: &[&crate::wire::IngressMessage],
        reader: &ProjectBinding,
        persons: impl FnOnce(&[&str]) -> Option<BTreeMap<String, BTreeSet<String>>>,
    ) -> Option<FirstReader> {
        let keyed = shown.iter().map(|shown| (met_key(session, shown), *shown));
        let keyed: Vec<_> = keyed.collect();
        let (newest, _) = *keyed.last()?;
        let (mut first, new): (_, Vec<_>) = {
            let memo = self.memo();
            let known = |key: &u64| memo.met.get(key).filter(|(_, is_settled)| *is_settled);
            let first = known(&newest).map(|(by, _)| by.clone());
            let new = keyed.into_iter().filter(|(key, _)| known(key).is_none());
            (first, new.collect())
        };
        if !new.is_empty() {
            let mids: Vec<&str> = new.iter().map(|(_, message)| &*message.mid).collect();
            let persons = persons(&mids);
            let mut memo = self.memo();
            for (key, message) in new {
                let held = persons.as_ref().map(|persons| persons.get(&message.mid));
                let by = memo.meet(key, reader, held);
                if key == newest {
                    first = Some(by);
                }
            }
        }
        first
    }

    /// Writes the record that `session` used `path` as a row of another
    /// writer's source kind.
    #[cfg(test)]
    pub(crate) fn record_of_another_kind_for_test(
        kernel: &kernel::KernelStore,
        project: &ProjectBinding,
        session: &str,
        path: &str,
    ) {
        let deadline = Instant::now() + COMMIT_WAIT;
        record_as(
            kernel,
            project,
            session,
            path,
            1_000,
            deadline,
            RowKind {
                source_kind: "repository",
                ..RowKind::USE
            },
        )
        .unwrap();
    }

    /// Leaves the memo as a holder that panics under it leaves it.
    #[cfg(test)]
    pub(crate) fn poison_for_test(&self) {
        std::thread::scope(|scope| {
            let holder = scope.spawn(|| {
                let _held = self.memo.lock();
                panic!("a holder of the memo panics in this test");
            });
            assert!(holder.join().is_err());
        });
    }

    /// Takes every place `session` has in `project`.
    #[cfg(test)]
    pub(crate) fn fill_session_for_test(&self, project: &ProjectBinding, session: &str) {
        let owner = Self::owner(project, session);
        for index in 0..MAX_SESSION_FILES {
            self.memo().record(&owner, &format!("filled/{index}.rs"));
        }
    }

    /// Forgets the paths `session` recorded and advances the deletion count.
    /// The caller holds the gate the record writes take. `session.delete` calls
    /// this ahead of either store's change, which fences earlier passes also
    /// where the memory store's delete is then refused, and again once the store
    /// has committed. A delete refused at the gate comes to neither.
    /// Both calls advance past a poisoned memo, which every other user reports.
    pub(crate) fn delete_session(&self, session: &str) {
        self.memo
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .delete_session(session);
    }

    /// The deletion count, past a poisoned memo as the calls that advance it. A delete advances it ahead of its first change
    /// of a store too, and the compares of `lib.rs` (`is_overtaken`) go by that.
    pub(crate) fn deletes(&self) -> u64 {
        let memo = self.memo.lock();
        memo.unwrap_or_else(std::sync::PoisonError::into_inner)
            .deletes
    }

    /// The record of what an admitted pass showed: the first
    /// [`MAX_PASS_FILES`] observed paths, within the places the session has
    /// left, that name regular files of the project now and that the Kernel
    /// stores as written. `None` when it holds no path, when the Kernel
    /// would rewrite the record's rationale or refuse the person's name,
    /// when the project root does not open, when every write slot is taken,
    /// and when a session was deleted since the pass was observed. The
    /// caller runs on the blocking pool: the files are looked for.
    pub(crate) fn keep(
        &self,
        project: &ProjectBinding,
        session: &str,
        observed: &Observed,
        used_ms: i64,
    ) -> Option<NamedFileRecord> {
        if !is_stored_as_written(&rationale(session, used_ms))
            || (project.principal()).is_some_and(|name| !kernel::is_clean_identity(name))
        {
            return None;
        }
        let owner = Self::owner(project, session);
        // The paths another pass recorded since the observation take none
        // of the session's places.
        let (room, unrecorded) = {
            let memo = self.memo();
            if memo.deletes != observed.deletes {
                return None;
            }
            let unrecorded: Vec<&String> = observed
                .paths
                .iter()
                .filter(|path| !memo.recorded(&owner, path))
                .collect();
            (memo.room(&owner).min(MAX_PASS_FILES), unrecorded)
        };
        let root = open_root(project.root())?;
        let paths: Vec<String> = unrecorded
            .into_iter()
            .filter(|path| is_stored_as_written(path) && is_project_file(root.as_fd(), path))
            .take(room)
            .cloned()
            .collect();
        if paths.is_empty() {
            return None;
        }
        let Ok(slot) = Arc::clone(&self.slots).try_acquire_owned() else {
            reportln!("daemon: named file records dropped: every write slot is taken");
            return None;
        };
        Some(NamedFileRecord {
            _slot: slot,
            project: project.clone(),
            session: session.to_owned(),
            paths,
            used_ms,
            deletes: observed.deletes,
        })
    }
}

impl HandlerCore {
    /// What the submitted window of a primary Pi session whose
    /// configuration permits memory capture and whose working directory is
    /// the project root shows: the project paths that the last message of
    /// the user names and that a call after it used, except the paths the
    /// session has recorded. The rows before that message can be another
    /// session's, which a fork copies, so they show nothing. Neither does a
    /// window that a suffix follows: its last message of the user is not the
    /// session's, and can be one of those. The pass also meets each message
    /// of the user in the window here ([`NamedFiles::meet`]), whatever it
    /// then shows. A route that names nobody shows nothing in a session that
    /// a person's has served: who takes her name out is promised that.
    pub(crate) fn observe_named_files(
        &self,
        binding: &SessionBinding,
        request: &crate::transform::TransformRequest,
    ) -> Option<Observed> {
        if request.is_subagent || binding.harness != "pi" {
            return None;
        }
        let native = request.native_messages.as_deref().filter(|rows| {
            request.serializer_profile == "pi" && rows.len() == request.messages.len()
        })?;
        let project = &binding.kernel_project;
        // Read before the window, so a deletion that lands while the pass
        // runs is seen when the record is taken and when it is written.
        let deletes = self.named_files.memo().deletes;
        let users = (0..request.messages.len()).rev().filter(|index| {
            let message = &request.messages[*index].ck;
            message.role == "user"
                && message_member(&native[*index], "role").and_then(Value::as_str) == Some("user")
                && !message.meta.synthetic
                && !message.meta.summary
        });
        let users: Vec<usize> = users.take(MAX_MET).collect();
        let opener = *users.first()?;
        // Ahead of each return below: the pass that shows a message first shows no call behind it, can fail with nothing
        // stored, and can be of a reader whose own route records none.
        let (reader, session) = (binding.reader(), &binding.session);
        let shown = users.iter().rev().map(|index| &*request.messages[*index]);
        // By the harness's id: a person can go on in another one's conversation, in a session of their own.
        let id = binding.harness_session();
        let persons = |mids: &[&str]| self.store()?.persons_of_messages(id, mids).ok();
        let met_by = (self.named_files).meet(id, &Vec::from_iter(shown), &reader, persons)?;
        // A message of nobody's is every reader's.
        let is_readers = [FirstReader::of(&reader), FirstReader::Nobody].contains(&met_by);
        let calls = &request.messages[opener + 1..];
        if !is_readers
            || request.suffix_follows
            || calls.is_empty()
            || !crate::memory_capture::capture_enabled(binding)
            || request.working_directory.as_deref() != Some("")
        {
            return None;
        }
        let mut named = named_paths(project.root(), &request.messages[opener]);
        if !named.is_empty() {
            let owner = NamedFiles::owner(&reader, session);
            let memo = self.named_files.memo();
            named.retain(|path| !memo.recorded(&owner, path));
        }
        if named.is_empty() {
            return None;
        }
        let paths = used_by_calls(
            project.root(),
            calls,
            &native[opener + 1..],
            &named,
            &request.transient_answers,
        );
        let went_by_a_name = || {
            let marks = (self.store()).and_then(|store| store.session_lineage(session, []).ok());
            marks.is_none_or(|(_, marks)| !marks.is_empty())
        };
        if paths.is_empty() || (reader.principal().is_none() && went_by_a_name()) {
            return None;
        }
        let made_at_ms = request.messages[opener].ck.meta.created_at_ms;
        Some(Observed {
            paths,
            said_at_ms: said_at(&native[opener], made_at_ms),
            made_at_ms,
            deletes,
        })
    }

    /// Starts the write of what an admitted pass showed, as a tracked job on
    /// the blocking pool. Runs on the pass's blocking thread once the pass's
    /// transform has succeeded; a daemon that is shutting down drops the
    /// record.
    pub(crate) fn keep_named_files(
        &self,
        binding: &SessionBinding,
        observed: &Observed,
        used_ms: i64,
    ) {
        let Some(record) =
            self.named_files
                .keep(&binding.reader(), &binding.session, observed, used_ms)
        else {
            return;
        };
        let kernel = Arc::clone(&self.kernel);
        let gate = Arc::clone(&self.capture_commit_gate);
        let files = Arc::clone(&self.named_files);
        let consent = self
            .capture_consent
            .for_session(&binding.config.session_keys);
        let last_restore = self.last_restore(binding);
        let (said_at_ms, made_at_ms) = (observed.said_at_ms, observed.made_at_ms);
        let _ = self
            .admission()
            .spawn_blocking(move || match consent.word() {
                CaptureWord::Yes { read_from, .. } => record.write(&kernel, &gate, &files, || {
                    last_restore.floor(read_from).is_some_and(|floor| {
                        floor.takes(said_at_ms) && (made_at_ms.is_none() || floor.takes(made_at_ms))
                    })
                }),
                _ => 0,
            });
    }
}

/// When the message of the Pi user row `row`, which Pi stamped `made_at_ms`, was
/// said, and `None` where nothing sure says it. Pi stamps a prompt behind its
/// input, so the plugin sends the input's time where it is the earlier one. A
/// row without its entry's `type` was changed, or its entry could not be read,
/// and brings no such time. Neither does one whose text the plugin does not
/// offer as the user's and could not lay to an input. A `typedAt` that is no
/// time says nothing either.
fn said_at(row: &Value, made_at_ms: Option<i64>) -> Option<i64> {
    if !crate::memory_capture::is_entry_row(row) {
        return None;
    }
    match crate::harness_sources::pi_typed_at(row, "user").ok()? {
        None if row.get("userTyped").is_some() => None,
        typed_at_ms => typed_at_ms.into_iter().chain(made_at_ms).min(),
    }
}

fn day(at_ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(at_ms).map_or_else(
        || "an unknown date".to_owned(),
        |at| at.format("%Y-%m-%d").to_string(),
    )
}

/// The lines of the block's `NAMED_FILES` element for a pass of `session`,
/// and whether the read's bounds cut the records short: the files other
/// sessions recorded for the project and for the person that the route names,
/// that are regular files of the project now, the file
/// more sessions used first, then the one used last, then the lesser path,
/// at most [`MAX_DELIVERED`]. Each line holds the path, how many sessions
/// used the file, the day of the last use, and when the file last changed
/// ([`changes::last_changes`]). The read holds the newest of those
/// records under the read's row and byte bounds, counts the rows this
/// recorder wrote, and looks for the files of the first [`MAX_CHECKED`]
/// paths. A record of the project that an earlier build wrote can come from a
/// named person's session. So on a route that names a person, one from a
/// session that `sessions` holds as another person's is left out, and each of
/// them where it does not say. It also returns the paths that pass those checks after the first
/// [`MAX_DELIVERED`] lines.
pub(crate) fn delivered(
    store: &kernel::KernelStore,
    sessions: Option<&memory_store::MemoryStore>,
    project: &ProjectBinding,
    session: &str,
    tip: i64,
    wait: &changes::PassWait,
) -> Result<(Vec<CanonicalMemory>, Vec<String>, bool), kernel::KernelError> {
    #[derive(serde::Deserialize)]
    struct Use {
        session: String,
        used_ms: i64,
    }
    struct File {
        id: String,
        sessions: HashSet<String>,
        last_ms: i64,
    }
    let read = kernel_routes::read::read_visible_within(
        store,
        project,
        Surface::ExplicitSearch,
        Some(tip),
        RowSelection::DomainDecisions(DOMAIN_ID),
        read_caps(Capped::NamedFiles, project),
    )?;
    let of_project = Some(project.scope_id());
    let mut uses = Vec::new();
    for row in &read.rows {
        if row.visibility == SurfaceVisibility::Hidden
            || row.object.sensitivity != kernel::Sensitivity::Normal
            || row.object.source_id != SOURCE_ID
            || row.object.source_kind != SOURCE_KIND
        {
            continue;
        }
        let Some(decision) = read.decisions.get(&row.object.object_id) else {
            continue;
        };
        let Ok(used) = serde_json::from_str::<Use>(&decision.payload.rationale) else {
            continue;
        };
        if decision.decision_kind == DECISION_KIND && used.session != session {
            uses.push((row.scope_id == of_project, decision, used));
        }
    }
    if project.principal().is_some() {
        let shared = uses.iter().filter(|(is_projects, ..)| *is_projects);
        let asked = BTreeSet::from_iter(shared.map(|(.., used)| used.session.as_str()));
        let ask = |store: &memory_store::MemoryStore| {
            let by = Instant::now() + STORE_WAIT;
            (store.sessions_of_others(&asked, project.root(), &project.reader_key(), by)).ok()
        };
        let others = (!asked.is_empty()).then(|| ask(sessions?)).flatten();
        uses.retain(|(is_projects, _, used)| {
            !is_projects || (others.as_ref()).is_some_and(|others| !others.contains(&used.session))
        });
    }
    let mut files: HashMap<&str, File> = HashMap::new();
    for (_, decision, used) in uses {
        let file = files
            .entry(decision.payload.summary.as_str())
            .or_insert_with(|| File {
                id: decision.object_id.clone(),
                sessions: HashSet::new(),
                last_ms: i64::MIN,
            });
        if used.used_ms > file.last_ms {
            file.last_ms = used.used_ms;
            file.id.clone_from(&decision.object_id);
        }
        file.sessions.insert(used.session);
    }
    if files.is_empty() {
        return Ok((Vec::new(), Vec::new(), read.truncated));
    }
    let mut ordered: Vec<(&str, File)> = files.into_iter().collect();
    ordered.sort_by(|(left_path, left), (right_path, right)| {
        right
            .sessions
            .len()
            .cmp(&left.sessions.len())
            .then_with(|| right.last_ms.cmp(&left.last_ms))
            .then_with(|| left_path.cmp(right_path))
    });
    let Some(root) = open_root(project.root()) else {
        return Ok((Vec::new(), Vec::new(), read.truncated));
    };
    let mut listed: Vec<(&str, File)> = ordered
        .into_iter()
        .take(MAX_CHECKED)
        .filter(|(path, _)| is_recordable(path) && is_project_file(root.as_fd(), path))
        .collect();
    let past = listed.split_off(listed.len().min(MAX_DELIVERED));
    let unlisted = past.into_iter().map(|(path, _)| path.to_owned()).collect();
    let paths: Vec<&str> = listed.iter().map(|(path, _)| *path).collect();
    let changed = changes::last_changes(
        changes::History::shared,
        project.root(),
        root.as_fd(),
        &paths,
        wait,
    );
    // A file that left between the two looks at it has no line: each
    // change stays with its own path.
    let lines = listed
        .into_iter()
        .zip(changed)
        .filter_map(|((path, file), change)| {
            Some(CanonicalMemory {
                object_id: file.id,
                category: NAMED_FILES_SECTION.to_owned(),
                mark: String::new(),
                content: format!(
                    "{} (the agent used it in {} earlier session{}, last on {}{LAST_CHANGE_CLAUSE}{})",
                    crate::served_text::served(path),
                    file.sessions.len(),
                    if file.sessions.len() == 1 { "" } else { "s" },
                    day(file.last_ms),
                    last_change(change?)
                ),
            })
        })
        .collect();
    Ok((lines, unlisted, read.truncated))
}

/// What opens the clause of a `NAMED_FILES` line that says when the file
/// last changed. A path holds neither `;` nor a space, so the first
/// occurrence in a line opens the clause.
const LAST_CHANGE_CLAUSE: &str = "; last changed ";

/// The part of a `NAMED_FILES` line the block's revision reads: the line up
/// to its last-change clause. The clause is a reading of the work tree when
/// the block was composed, and an edit of a listed file leaves what memory
/// holds, and so the revision, as it was.
pub(crate) fn revised_part(line: &str) -> &str {
    line.split_once(LAST_CHANGE_CLAUSE)
        .map_or(line, |(revised, _)| revised)
}

/// The path a `NAMED_FILES` line lists: the line up to its first space, since a recordable path
/// holds none.
pub(crate) fn listed_path(line: &str) -> &str {
    line.split_once(' ').map_or(line, |(path, _)| path)
}

/// The UTC minute of `at_ms`, as `2026-03-01T09:30Z`, for a time in the
/// years 0000 to 9999, which that form writes with four digits. Any other
/// time is [`UNDATED`].
fn minute(at_ms: i64) -> String {
    use chrono::Datelike as _;
    chrono::DateTime::from_timestamp_millis(at_ms)
        .filter(|at| (0..=9999).contains(&at.year()))
        .map_or_else(
            || UNDATED.to_owned(),
            |at| at.format(MINUTE_FORM).to_string(),
        )
}

/// The form of the UTC minute [`minute`] writes.
const MINUTE_FORM: &str = "%Y-%m-%dT%H:%MZ";

/// What stands for a time no four-digit year holds.
const UNDATED: &str = "at an unknown time";

/// Whether `text` is a minute as [`minute`] writes it.
pub(crate) fn is_recorded_minute(text: &str) -> bool {
    text == UNDATED || chrono::NaiveDateTime::parse_from_str(text, MINUTE_FORM).is_ok()
}

/// The words of a line's last-change clause after [`LAST_CHANGE_CLAUSE`]:
/// the minute of the commit that gave the file its bytes; no time for a
/// history the read did not follow to that commit; the minute of the
/// file's modification time and `on disk` for every other file.
fn last_change(change: changes::LastChange) -> String {
    use changes::LastChange;
    match change {
        LastChange::Committed(at_ms) => minute(at_ms),
        LastChange::HistoryUnread => HISTORY_UNREAD.to_owned(),
        LastChange::OnDisk(at_ms) => format!("{} on disk", minute(at_ms)),
    }
}

/// What a line's last-change clause says of a file whose history the read
/// did not follow to the commit that gave the file its bytes.
const HISTORY_UNREAD: &str = "at a time the read history does not show";

/// The clause the packer charges for every `NAMED_FILES` line, whatever
/// the line's own clause holds: the form of the most tokens. The block's
/// selection, and so its revision, then stays as it is when a file's last
/// change moves. `a_clause_costs_at_most_its_charge` checks that no clause
/// [`last_change`] writes costs more, for minutes sampled over the years
/// 0000 to 9999 and for the forms without a minute.
pub(crate) const CHARGED_CLAUSE: &str = "; last changed 2888-08-28T18:58Z on disk)";

/// A statement of the user that a read serves: its id, the commit that
/// first recorded it, and the commit that wrote its row.
pub(crate) struct UserStatement {
    id: String,
    stated_seq: i64,
    row_seq: i64,
}

/// The user's statements `response` serves: the visible rows capture wrote
/// whose text opens with the label capture gives the user's words and `: `.
pub(crate) fn user_statements(response: &kernel_routes::read::ReadResponse) -> Vec<UserStatement> {
    response
        .rows
        .iter()
        .filter(|row| {
            row.visibility == SurfaceVisibility::Visible
                && crate::memory_capture::is_capture_memory(&row.object)
        })
        .filter_map(|row| {
            let decision = response.decisions.get(&row.object.object_id)?;
            let summary = &decision.payload.summary;
            crate::memory_capture::after_label(summary, crate::memory_capture::USER_STATED)
                .is_some()
                .then(|| UserStatement {
                    id: decision.object_id.clone(),
                    stated_seq: crate::memory_capture::stated_commit(decision),
                    row_seq: row.object.created_commit_seq,
                })
        })
        .collect()
}

/// Marks each of `statements` in `response` with ` [<minute>]`: the UTC
/// minute of the commit that first recorded the statement, read from the
/// store in one statement for the pass. Capture
/// records a statement after the user made it, so the statement was made at
/// that minute or before it. A failed read fails the pass. The marks are
/// on the lines wherever the pass's read serves them: in the
/// block, and in the summarizer prompt of a firing that read serves, as a
/// contest mark is.
pub(crate) fn date_statements(
    store: &kernel::KernelStore,
    response: &mut kernel_routes::read::ReadResponse,
    statements: &[UserStatement],
) -> Result<(), kernel::KernelError> {
    if statements.is_empty() {
        return Ok(());
    }
    let mut sequences: Vec<i64> = statements
        .iter()
        .map(|statement| statement.stated_seq)
        .collect();
    sequences.sort_unstable();
    sequences.dedup();
    let times = store.commits_recorded_at(&sequences)?;
    mark_recorded(response, statements, &times);
    Ok(())
}

/// Marks each of `statements` with the minute `recorded_ms`
/// holds for the commit that first recorded it. A statement with a mark
/// keeps that one alone: the mark of a contest or of a replaced
/// value dates its statement itself. A statement
/// whose commit `recorded_ms` holds no time for, or whose commit is later
/// than the one that wrote its row, takes no minute.
pub(crate) fn mark_recorded(
    response: &mut kernel_routes::read::ReadResponse,
    statements: &[UserStatement],
    recorded_ms: &HashMap<i64, i64>,
) {
    for statement in statements {
        let recorded = recorded_ms
            .get(&statement.stated_seq)
            .filter(|_| statement.stated_seq <= statement.row_seq);
        if let Some(at_ms) = recorded {
            let entry = response.line_marks.entry(statement.id.clone());
            entry.or_insert_with(|| format!(" [{}]", minute(*at_ms)));
        }
    }
}
#[cfg(test)]
mod bounds_tests {
    use super::*;

    fn project(files: &[&str]) -> (tempfile::TempDir, ProjectBinding) {
        let dir = tempfile::tempdir().unwrap();
        for file in files {
            let path = dir.path().join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, "text\n").unwrap();
        }
        let project = ProjectBinding::new(dir.path());
        (dir, project)
    }

    fn owner(session: &str) -> Owner {
        ("project".to_owned(), session.to_owned())
    }

    fn message(role: &str, blocks: Vec<BlockKind>) -> crate::wire::IngressMessage {
        use crate::wire::{HarnessMeta, ProviderExtras, WireBlock, WireMessage};
        crate::wire::IngressMessage {
            mid: "m".to_owned(),
            ordinal: 1,
            ck: WireMessage::from_parts(
                role,
                blocks.into_iter().map(WireBlock::bare).collect(),
                None,
                ProviderExtras::new(),
                HarnessMeta::default(),
            ),
        }
    }

    fn user(text: &str) -> crate::wire::IngressMessage {
        message("user", vec![BlockKind::Text { text: text.into() }])
    }

    /// A row of a window: a message and the Pi row it was decoded from.
    type Row = (Arc<crate::wire::IngressMessage>, Arc<Value>);

    fn pi_row(message: Value) -> Arc<Value> {
        Arc::new(json!({ "message": message }))
    }

    /// A call of `name` under `id`, which its Pi row holds as the id of its
    /// one `toolCall` part.
    fn call_row(id: &str, name: &str, input: Value) -> Row {
        let part = json!({ "type": "toolCall", "id": id, "name": name, "arguments": input });
        let block = BlockKind::ToolCall {
            id: id.to_owned(),
            name: name.to_owned(),
            input,
            provider_executed: false,
        };
        (
            Arc::new(message("assistant", vec![block])),
            pi_row(json!({ "role": "assistant", "content": [part] })),
        )
    }

    /// A result under `id` whose Pi row is `row`, which names the id as
    /// its `toolCallId` unless it names one itself.
    fn result_row(id: &str, output: OutputKind, mut row: Value) -> Row {
        let block = BlockKind::ToolResult {
            id: id.to_owned(),
            tool_name: "tool".to_owned(),
            output: memory_store::ToolOutput::bare(output),
            provider_executed: false,
        };
        if row.get("toolCallId").is_none() {
            row["toolCallId"] = json!(id);
        }
        (Arc::new(message("tool", vec![block])), pi_row(row))
    }

    /// The Pi row of a result that states `is_error`.
    fn stated(is_error: bool) -> Value {
        json!({ "role": "toolResult", "content": [], "isError": is_error })
    }

    /// A call of `name` under `id` and the result the tool answered it
    /// with, whose Pi row states an error for an error kind of `output`.
    fn answered_as(id: &str, name: &str, input: Value, output: OutputKind) -> Vec<Row> {
        let succeeded = matches!(
            output,
            OutputKind::Text { .. } | OutputKind::Json { .. } | OutputKind::Content { .. }
        );
        vec![
            call_row(id, name, input),
            result_row(id, output, stated(!succeeded)),
        ]
    }

    fn answered(name: &str, input: Value, output: OutputKind) -> Vec<Row> {
        answered_as("call-1", name, input, output)
    }

    fn call(name: &str, input: Value) -> Vec<Row> {
        answered(name, input, OutputKind::Text { text: "ok".into() })
    }

    /// The files of `named` that the calls of `rows` used.
    fn used(rows: &[Row], named: &[String]) -> Vec<String> {
        let (messages, native): (Vec<_>, Vec<_>) = rows.iter().cloned().unzip();
        used_by_calls(
            root(),
            &messages,
            &native,
            named,
            &TransientAnswers::default(),
        )
    }

    const ROOT: &str = "/work/project";

    fn root() -> &'static Path {
        Path::new(ROOT)
    }

    /// A path is held relative to the project root: a relative path without
    /// its leading `./` marks, or an absolute path that opens with the root
    /// as the daemon spells it. Nothing is normalized: a path with a `.` or
    /// `..` component past those marks, an absolute path with a repeated
    /// separator, a path of the Git store, a path past 256 bytes, and a
    /// word with another character name no file. A root spelled with
    /// another character admits relative paths alone.
    #[test]
    fn a_path_is_a_plain_path_beneath_the_root_within_256_bytes() {
        fn path(raw: &str) -> Option<&str> {
            project_path(root(), raw)
        }
        assert_eq!(path("docs/a.md"), Some("docs/a.md"));
        assert_eq!(path("./docs/a.md"), Some("docs/a.md"));
        assert_eq!(path("././tools/check.sh"), Some("tools/check.sh"));
        assert_eq!(path("/work/project/docs/a.md"), Some("docs/a.md"));
        for refused in [
            "docs/./a.md",
            "docs/../README.md",
            "../project/docs/a.md",
            "/work/other/docs/a.md",
            "/work/projects/docs/a.md",
            "/work/project/../project/docs/a.md",
            "/work/project/./docs/a.md",
            "/work/project//docs/a.md",
            "//work/project/docs/a.md",
            "/work/project",
            "/work/project/",
            ".git/config",
            "docs/a b.md",
            "\"docs/a.md\"",
            "docs//a.md",
            "docs/",
            ".",
            "./",
            "",
        ] {
            assert_eq!(path(refused), None, "{refused:?}");
        }
        let longest = format!("{}/{}.md", "a".repeat(100), "b".repeat(152));
        assert_eq!(longest.len(), 256);
        assert_eq!(path(&longest), Some(longest.as_str()));
        assert_eq!(path(&format!("./{longest}")), Some(longest.as_str()));
        assert_eq!(path(&format!("{ROOT}/{longest}")), Some(longest.as_str()));
        assert_eq!(path(&format!("{longest}x")), None);

        // Pi's `read` rewrites a no-break space of an absolute path to a
        // space before it opens the file, so the operand names another root.
        for spaced in ["/work/my project", "/work/my\u{a0}project"] {
            let spaced_root = Path::new(spaced);
            assert_eq!(
                project_path(spaced_root, &format!("{spaced}/docs/a.md")),
                None
            );
            assert_eq!(project_path(spaced_root, "docs/a.md"), Some("docs/a.md"));
        }

        // A root that ends with `/`, as the root `/` does, supplies the
        // separator itself, and the rest of the path is read as written.
        let top = Path::new("/");
        assert_eq!(project_path(top, "/docs/a.md"), Some("docs/a.md"));
        assert_eq!(project_path(top, "docs/a.md"), Some("docs/a.md"));
        assert_eq!(project_path(top, "//docs/a.md"), None);
        assert_eq!(project_path(top, "/"), None);
        assert_eq!(project_path(top, "/docs/../a.md"), None);
        let slashed = Path::new("/work/project/");
        assert_eq!(
            project_path(slashed, "/work/project/docs/a.md"),
            Some("docs/a.md")
        );
        assert_eq!(project_path(slashed, "/work/project//docs/a.md"), None);
        assert_eq!(project_path(slashed, "/work/projectdocs/a.md"), None);
        // The same rule reads a message's word and a call's operand.
        assert_eq!(
            named_paths(top, &user("Follow /docs/a.md and //docs/b.md.")),
            ["docs/a.md"]
        );
        let (messages, native): (Vec<_>, Vec<_>) = call("read", json!({"path": "/docs/a.md"}))
            .into_iter()
            .unzip();
        assert_eq!(
            used_by_calls(
                top,
                &messages,
                &native,
                &["docs/a.md".to_owned()],
                &TransientAnswers::default()
            ),
            ["docs/a.md"]
        );
    }

    /// A message's path words are its runs of path characters that hold a
    /// `.` or a `/` once the periods that end them are dropped. The first
    /// 32 distinct words are read, whatever they name; a repeated word
    /// takes no second place.
    #[test]
    fn the_first_32_distinct_path_words_of_a_message_are_read() {
        assert_eq!(
            named_paths(
                root(),
                &user("Read docs/a.md. Then run `./tools/check.sh`, twice... v1.2 is out.")
            ),
            ["docs/a.md", "tools/check.sh", "v1.2"]
        );
        let refused: Vec<String> = (0..30).map(|index| format!("../out-{index}.md")).collect();
        // Thirty refused words, one of them twice, then docs/a.md as the
        // 31st distinct word, docs/b.md as the 32nd, and docs/c.md past the
        // bound.
        let text = format!(
            "{} ../out-0.md docs/a.md docs/b.md docs/c.md",
            refused.join(" ")
        );
        assert_eq!(
            named_paths(root(), &user(&text)),
            ["docs/a.md", "docs/b.md"]
        );
    }

    /// Each text part of a message is read as far as the sender's own text
    /// runs: to the first `<` that a letter or a `/` follows, where a block
    /// another writer added opens, on its own line or at the end of the
    /// sender's line. A `<` that anything else follows is the sender's.
    #[test]
    fn a_text_part_is_read_up_to_its_first_tag() {
        let names = |text: &str| named_paths(root(), &user(text));
        assert_eq!(
            names(
                "Follow docs/a.md.\n```\ntools/check.sh < in.txt && a <= b\n```\n\
                 <context-hint>\nSee docs/hinted.md.\n</context-hint>\nThen docs/after.md."
            ),
            ["docs/a.md", "tools/check.sh", "in.txt"]
        );
        // Pi joins an attached file's block to piped input with no line
        // break, and the attached path can hold a `>`.
        assert_eq!(
            names("Apply docs/a.md<file name=\"/work/project/docs/g>h.md\">\ndocs/b.md\n</file>"),
            ["docs/a.md"]
        );
        assert_eq!(
            names("<skill name=\"x\" location=\"a>b\">\ndocs/b.md\n</skill>\ndocs/c.md"),
            [""; 0]
        );
        assert_eq!(names("docs/a.md\n</stray>\ndocs/b.md"), ["docs/a.md"]);
        // An open code fence holds a later block no longer than its tag.
        assert_eq!(
            names("docs/a.md\n```\ndocs/c.md\n<aug>\ndocs/d.md"),
            ["docs/a.md", "docs/c.md"]
        );
        assert_eq!(names("Fix <b>docs/b.md</b> and docs/c.md."), [""; 0]);
        // A tag opens with a letter of either case. A `<` that a digit, a
        // space, `=`, `-`, or the text's end follows is the sender's.
        assert_eq!(names("docs/a.md <File>\ndocs/b.md"), ["docs/a.md"]);
        assert_eq!(names("docs/a.md </B> docs/b.md"), ["docs/a.md"]);
        assert_eq!(
            names("a.txt <3 b.txt <- c.txt <= d.txt < e.txt <"),
            ["a.txt", "b.txt", "c.txt", "d.txt", "e.txt"]
        );
        // A letter outside ASCII opens no tag.
        assert_eq!(names("a.txt <\u{e9}t\u{e9}> b.txt"), ["a.txt", "b.txt"]);
        // Each part is read on its own: a block that ends the first part
        // leaves the second part's text the sender's.
        let parts = message(
            "user",
            vec![
                BlockKind::Text {
                    text: "Follow docs/a.md.\n<context-hint>\ndocs/hinted.md".into(),
                },
                BlockKind::Text {
                    text: "Then docs/b.md.".into(),
                },
            ],
        );
        assert_eq!(named_paths(root(), &parts), ["docs/a.md", "docs/b.md"]);
    }

    /// A message whose text parts hold more than 65,536 bytes together
    /// names no file; one of exactly that many bytes is read whole. The
    /// bound counts bytes, and the parts alone.
    #[test]
    fn a_message_past_64_kib_of_text_names_no_file() {
        let filler = "x ".repeat(32_763);
        let whole = format!("{filler}docs/a.md ");
        assert_eq!(whole.len(), 65_536);
        assert_eq!(named_paths(root(), &user(&whole)), ["docs/a.md"]);
        assert!(named_paths(root(), &user(&format!("{whole} "))).is_empty());
        // Two-byte characters: 65,536 bytes in 32,773 characters, and one
        // byte more with a further letter.
        let accented = format!("docs/a.md {}", "\u{e9}".repeat(32_763));
        assert_eq!((accented.len(), accented.chars().count()), (65_536, 32_773));
        assert_eq!(named_paths(root(), &user(&accented)), ["docs/a.md"]);
        assert!(named_paths(root(), &user(&format!("{accented}x"))).is_empty());
        // Parts of 65,535 bytes and 1 byte are read; a third part of one
        // more byte passes the bound.
        let parts = |last: &str| {
            message(
                "user",
                vec![
                    BlockKind::Text {
                        text: whole[..65_535].to_owned(),
                    },
                    BlockKind::Text {
                        text: String::new(),
                    },
                    BlockKind::Text { text: last.into() },
                ],
            )
        };
        assert_eq!(named_paths(root(), &parts("x")), ["docs/a.md"]);
        assert!(named_paths(root(), &parts("xy")).is_empty());
        // The bytes after a part's first tag count too: the same path
        // before a block of 65,536 bytes in all, and of one byte more.
        let before = "docs/a.md\n<file>\n";
        let tagged = |bytes: usize| format!("{before}{}", "y".repeat(bytes - before.len()));
        assert_eq!(named_paths(root(), &user(&tagged(65_536))), ["docs/a.md"]);
        assert!(named_paths(root(), &user(&tagged(65_537))).is_empty());
    }

    /// A word that opens with Pi's `@` names the path without that one
    /// character, as Pi's `read` opens its path argument, and a command
    /// line names a path as written, periods included. A second `@`, and a
    /// leading `./`, keep an `@` that belongs to the path.
    #[test]
    fn a_pi_file_reference_names_the_file_pi_opens() {
        let named = named_paths(
            root(),
            &user("See @docs/a.md, @@scope/pkg.json and ./@types/x.d.ts."),
        );
        assert_eq!(named, ["docs/a.md", "@scope/pkg.json", "@types/x.d.ts"]);
        let used = |rows: Vec<Row>| used(&rows, &named);
        assert_eq!(
            used(call("read", json!({"path": "@docs/a.md"}))),
            ["docs/a.md"]
        );
        assert_eq!(
            used(call("read", json!({"path": "@@scope/pkg.json"}))),
            ["@scope/pkg.json"]
        );
        assert_eq!(
            used(call("bash", json!({"command": "cat @scope/pkg.json"}))),
            ["@scope/pkg.json"]
        );
        // A single mark names the unmarked path alone: the marked path is
        // another file, which this message did not name.
        assert!(used(call("read", json!({"path": "@@docs/a.md"}))).is_empty());
        assert!(used(call("bash", json!({"command": "cat @docs/a.md"}))).is_empty());
        assert!(used(call("bash", json!({"command": "cat docs/a.md."}))).is_empty());
        assert!(used(call("bash", json!({"command": "cat x/../docs/a.md"}))).is_empty());
    }

    /// A call and a result pair by the id Pi wrote. The codec shortens an
    /// id with an item suffix to the part before its `|`: two calls that
    /// share that part and differ in the suffix are two calls, each paired
    /// with the result of its own id, and a result whose suffix differs
    /// from its call's answers no call.
    #[test]
    fn a_call_and_a_result_pair_by_the_id_pi_wrote() {
        let named = ["docs/a.md".to_owned(), "docs/b.md".to_owned()];
        let read = |row: &str, id: &str, path: &str| {
            json!({ "id": row, "message": {
                "role": "assistant",
                "content": [{
                    "type": "toolCall", "id": id, "name": "read", "arguments": { "path": path }
                }],
                "usage": {}, "stopReason": "toolUse", "timestamp": 1
            } })
        };
        let result = |row: &str, id: &str, is_error: bool| {
            json!({ "id": row, "message": {
                "role": "toolResult", "toolCallId": id, "toolName": "read",
                "content": [{ "type": "text", "text": "text" }], "isError": is_error,
                "timestamp": 2
            } })
        };
        let used = |rows: Vec<Value>| {
            let rows: Vec<Arc<Value>> = rows.into_iter().map(Arc::new).collect();
            let messages: Vec<_> = crate::codec::pi::decode_pi_rows(&rows)
                .unwrap()
                .messages
                .into_iter()
                .map(Arc::new)
                .collect();
            used_by_calls(
                root(),
                &messages,
                &rows,
                &named,
                &TransientAnswers::default(),
            )
        };
        assert_eq!(
            used(vec![
                read("00000001", "call-1|item-a", "docs/a.md"),
                result("00000002", "call-1|item-a", false),
                read("00000003", "call-1|item-b", "docs/b.md"),
                result("00000004", "call-1|item-b", false),
            ]),
            ["docs/a.md", "docs/b.md"]
        );
        assert_eq!(
            used(vec![
                read("00000001", "call-1|item-a", "docs/a.md"),
                result("00000002", "call-1|item-a", true),
                read("00000003", "call-1|item-b", "docs/b.md"),
                result("00000004", "call-1|item-b", false),
            ]),
            ["docs/b.md"]
        );
        assert!(
            used(vec![
                read("00000001", "call-1|item-a", "docs/a.md"),
                result("00000002", "call-1|item-b", false),
            ])
            .is_empty()
        );
        assert_eq!(
            used(vec![
                read("00000001", "call-1", "docs/a.md"),
                result("00000002", "call-1", false),
            ]),
            ["docs/a.md"]
        );

        // A row that holds no id gets one of the codec's making, and that
        // id pairs nothing: a result without a `toolCallId` decodes under
        // the id `tool`, as a call Pi named `tool` does, and a call without
        // an id decodes under an id the codec derives.
        let without = |mut row: Value, key: &str| {
            let message = row["message"].as_object_mut().unwrap();
            match message
                .get_mut("content")
                .and_then(|parts| parts.get_mut(0))
            {
                Some(part) if key == "id" => {
                    part.as_object_mut().unwrap().remove("id");
                }
                _ => {
                    message.remove(key);
                }
            }
            row
        };
        assert_eq!(
            used(vec![
                read("00000001", "tool", "docs/a.md"),
                result("00000002", "tool", false),
            ]),
            ["docs/a.md"]
        );
        assert!(
            used(vec![
                read("00000001", "tool", "docs/a.md"),
                without(result("00000002", "tool", false), "toolCallId"),
            ])
            .is_empty()
        );
        let mut numbered = result("00000002", "tool", false);
        numbered["message"]["toolCallId"] = json!(7);
        assert!(used(vec![read("00000001", "tool", "docs/a.md"), numbered]).is_empty());
        let unnamed = without(read("00000001", "call-1", "docs/a.md"), "id");
        let derived = {
            let rows = vec![Arc::new(unnamed.clone())];
            let decoded = crate::codec::pi::decode_pi_rows(&rows).unwrap().messages;
            let Some(BlockKind::ToolCall { id, .. }) =
                decoded[0].ck.content().first().map(|block| block.kind())
            else {
                panic!("the row decodes to a call");
            };
            id.clone()
        };
        assert!(used(vec![unnamed, result("00000002", &derived, false)]).is_empty());
        // A `callId` names a call that holds no `id`.
        let mut called = without(read("00000001", "call-1", "docs/a.md"), "id");
        called["message"]["content"][0]["callId"] = json!("call-9");
        assert_eq!(
            used(vec![called, result("00000002", "call-9", false)]),
            ["docs/a.md"]
        );
    }

    /// Pi's `read` uses the file its path names, and Pi's `bash` the files
    /// the first 256 path words of its command line name. A call of another
    /// tool, a call whose result is an error of any kind, and a call with
    /// no result in the window use nothing.
    #[test]
    fn a_read_or_a_command_that_was_answered_uses_a_file() {
        let named = ["docs/a.md".to_owned(), "docs/b.md".to_owned()];
        let command = |filler: usize| {
            let words: Vec<String> = (0..filler).map(|index| format!("f{index}.txt")).collect();
            call(
                "bash",
                json!({"command": format!("cat {} docs/a.md", words.join(" "))}),
            )
        };
        assert_eq!(used(&command(255), &named), ["docs/a.md"]);
        assert!(used(&command(256), &named).is_empty());
        let both: Vec<Row> = [
            answered_as(
                "call-1",
                "read",
                json!({"path": "docs/b.md"}),
                OutputKind::Json { value: json!({}) },
            ),
            answered_as(
                "call-2",
                "read",
                json!({"path": "./docs/a.md", "filePath": "docs/c.md"}),
                OutputKind::Content { blocks: Vec::new() },
            ),
        ]
        .concat();
        assert_eq!(used(&both, &named), ["docs/b.md", "docs/a.md"]);
        let failed = |output: OutputKind| answered("read", json!({"path": "docs/a.md"}), output);
        for unused in [
            call(
                "edit",
                json!({"path": "docs/a.md", "oldText": "a", "newText": "b"}),
            ),
            call("ls", json!({"path": "docs/a.md"})),
            call("Read", json!({"path": "docs/a.md"})),
            call("read", json!({"filePath": "docs/a.md"})),
            failed(OutputKind::ErrorText {
                text: "no such file".into(),
            }),
            failed(OutputKind::ErrorJson { value: json!({}) }),
            failed(OutputKind::ErrorContent { blocks: Vec::new() }),
            failed(OutputKind::ExecutionDenied { reason: None }),
            vec![call_row("call-9", "read", json!({"path": "docs/a.md"}))],
        ] {
            assert!(used(&unused, &named).is_empty(), "{unused:?}");
        }
        // A window whose Pi rows are not one for each message shows no use.
        let (messages, native): (Vec<_>, Vec<_>) = call("read", json!({"path": "docs/a.md"}))
            .into_iter()
            .unzip();
        assert!(
            used_by_calls(
                root(),
                &messages,
                &native[..1],
                &named,
                &TransientAnswers::default()
            )
            .is_empty()
        );
    }

    /// A result shows its call's success when its Pi row states it: the
    /// row's `isError` is the boolean `false` and its `content` is an
    /// array. A row without the flag, with a flag of another type, or
    /// without a content array leaves the outcome unknown, and the call
    /// uses nothing, for `read` and for `bash`. Such a result still counts
    /// as a result of its id, and leaves another id's call as it is.
    #[test]
    fn a_result_shows_success_when_its_pi_row_states_it() {
        let named = ["docs/a.md".to_owned(), "docs/b.md".to_owned()];
        let ok = || OutputKind::Text { text: "ok".into() };
        let with = |name: &str, input: Value, row: Value| {
            vec![
                call_row("call-1", name, input),
                result_row("call-1", ok(), row),
            ]
        };
        let read = |row: Value| with("read", json!({"path": "docs/a.md"}), row);
        let ran = |row: Value| with("bash", json!({"command": "cat docs/a.md"}), row);
        let text = json!([{"type": "text", "text": "ok"}]);
        for stating in [
            json!({"role": "toolResult", "content": [], "isError": false}),
            json!({"role": "toolResult", "content": text, "isError": false}),
            json!({"role": "toolResult", "content": [{"type": "image"}], "isError": false}),
        ] {
            assert_eq!(
                used(&read(stating.clone()), &named),
                ["docs/a.md"],
                "{stating}"
            );
            assert_eq!(
                used(&ran(stating.clone()), &named),
                ["docs/a.md"],
                "{stating}"
            );
        }
        for unknown in [
            json!({"role": "toolResult", "content": text}),
            json!({"role": "toolResult", "content": text, "isError": null}),
            json!({"role": "toolResult", "content": text, "isError": "false"}),
            json!({"role": "toolResult", "content": text, "isError": 0}),
            json!({"role": "toolResult", "content": text, "isError": true}),
            json!({"role": "toolResult", "isError": false}),
            json!({"role": "toolResult", "content": "ok", "isError": false}),
            json!({"role": "toolResult", "content": {"0": "ok"}, "isError": false}),
            json!({}),
        ] {
            assert!(used(&read(unknown.clone()), &named).is_empty(), "{unknown}");
            assert!(used(&ran(unknown.clone()), &named).is_empty(), "{unknown}");
        }
        // A result of unknown outcome beside a stated success of the same
        // id leaves the id with two results; another id's pair counts.
        let mut rows = read(json!({"role": "toolResult", "content": []}));
        rows.push(result_row("call-1", ok(), stated(false)));
        rows.extend(answered_as(
            "call-2",
            "read",
            json!({"path": "docs/b.md"}),
            ok(),
        ));
        assert_eq!(used(&rows, &named), ["docs/b.md"]);
    }

    /// A call counts when its id is one call's and one result's, and the
    /// result follows the call. Two calls under one id, a call with two
    /// results, and a call whose id an earlier result carries use nothing:
    /// the rows do not say which result answers which call.
    #[test]
    fn a_call_counts_when_its_id_pairs_it_with_one_later_result() {
        let named = ["docs/a.md".to_owned(), "docs/b.md".to_owned()];
        let read = |id: &str, path: &str| call_row(id, "read", json!({ "path": path }));
        let ok = |id: &str| result_row(id, OutputKind::Text { text: "ok".into() }, stated(false));
        let failed = |id: &str| {
            result_row(
                id,
                OutputKind::ErrorText {
                    text: "no such file".into(),
                },
                stated(true),
            )
        };
        let used = |rows: &[Row]| used(rows, &named);
        let (a, b) = (read("call-1", "docs/a.md"), read("call-1", "docs/b.md"));
        assert_eq!(used(&[a.clone(), ok("call-1")]), ["docs/a.md"]);
        // Two calls under one id, in either order of their results.
        assert!(used(&[a.clone(), failed("call-1"), b.clone(), ok("call-1")]).is_empty());
        assert!(used(&[b.clone(), ok("call-1"), a.clone(), failed("call-1")]).is_empty());
        assert!(used(&[a.clone(), b.clone(), ok("call-1")]).is_empty());
        // One call with two results.
        assert!(used(&[a.clone(), ok("call-1"), ok("call-1")]).is_empty());
        assert!(used(&[a.clone(), failed("call-1"), ok("call-1")]).is_empty());
        // A result before the call answers a call before the observed rows.
        assert!(used(&[ok("call-1"), a.clone()]).is_empty());
        // Another id's rows leave the pair as it is.
        assert_eq!(
            used(&[
                a,
                failed("call-1"),
                read("call-2", "docs/b.md"),
                ok("call-2")
            ]),
            ["docs/b.md"]
        );
    }

    /// A text part names files when it is text someone typed. A part that
    /// opens with a marker of plugin-injected text, and the text the Pi
    /// codec gives a bash execution, name nothing, and the typed parts
    /// beside them are read.
    #[test]
    fn a_part_that_is_no_typed_text_names_no_file() {
        let parts = |texts: &[&str]| {
            message(
                "user",
                texts
                    .iter()
                    .map(|text| BlockKind::Text {
                        text: (*text).to_owned(),
                    })
                    .collect(),
            )
        };
        assert_eq!(
            named_paths(root(), &parts(&["Follow docs/a.md."])),
            ["docs/a.md"]
        );
        for injected in [
            "[SYSTEM DIRECTIVE: REVIEW] Open docs/a.md and report.",
            "Ran `cat docs/a.md`\n```\nthe text of the file\n```",
            "Ran `ls docs/a.md`\n(no output)",
        ] {
            assert!(
                named_paths(root(), &parts(&[injected])).is_empty(),
                "{injected:?}"
            );
            assert_eq!(
                named_paths(root(), &parts(&[injected, "Then read docs/b.md."])),
                ["docs/b.md"],
                "{injected:?}"
            );
        }
        // A part that names nothing counts toward the 65,536 bytes: with a
        // typed part of 15 bytes, an injected part of 65,521 bytes fills
        // the bound and one byte more passes it.
        let typed = "Read docs/b.md.";
        let marker = "[SYSTEM DIRECTIVE: REVIEW] ";
        let injected = |bytes: usize| format!("{marker}{}", "x".repeat(bytes - marker.len()));
        assert_eq!(typed.len(), 15);
        assert_eq!(
            named_paths(root(), &parts(&[&injected(65_521), typed])),
            ["docs/b.md"]
        );
        assert!(named_paths(root(), &parts(&[&injected(65_522), typed])).is_empty());
    }

    /// A member of a Pi row's `message` is the value the JSON pointer
    /// `/message/<key>` reads, for each key the recorder reads and for
    /// rows and messages of every JSON kind.
    #[test]
    fn a_member_of_a_rows_message_is_the_value_its_json_pointer_reads() {
        let rows = [
            json!({"message": {"role": "user", "content": [], "isError": false}}),
            json!({"message": {"toolCallId": "c1", "content": "text", "isError": null}}),
            json!({"message": ["role", {"role": "user"}]}),
            json!({"message": "role"}),
            json!({"message": null}),
            json!({"role": "user"}),
            json!([{"message": {"role": "user"}}]),
            json!("message"),
            Value::Null,
        ];
        for row in &rows {
            for key in ["role", "content", "toolCallId", "isError", "absent"] {
                assert_eq!(
                    message_member(row, key),
                    row.pointer(&format!("/message/{key}")),
                    "{key} of {row}"
                );
            }
        }
        assert_eq!(message_member(&rows[0], "role"), Some(&json!("user")));
        assert_eq!(message_member(&rows[1], "toolCallId"), Some(&json!("c1")));
    }

    /// The memo holds the 256 sessions that recorded a path last, and a
    /// session has room for 64 distinct paths.
    #[test]
    fn the_memo_holds_256_sessions_and_64_paths_of_each() {
        let mut memo = NamedFileMemo::default();
        for index in 0..256 {
            memo.record(&owner(&format!("s{index}")), "docs/a.md");
        }
        memo.record(&owner("s0"), "docs/b.md");
        memo.record(&owner("s256"), "docs/a.md");
        assert_eq!((memo.sessions.len(), memo.order.len()), (256, 256));
        assert!(memo.recorded(&owner("s0"), "docs/a.md"));
        assert!(!memo.recorded(&owner("s1"), "docs/a.md"));
        assert!(memo.recorded(&owner("s256"), "docs/a.md"));
        assert_eq!(memo.room(&owner("s0")), 62);
        assert_eq!(memo.room(&owner("s1")), 64);
        // A session past its places has none left.
        for index in 0..70 {
            memo.record(&owner("s0"), &format!("src/{index}.rs"));
        }
        assert_eq!(memo.room(&owner("s0")), 0);
    }

    /// A session's paths are held for each project, and a deletion forgets
    /// the session's paths in every project and no other session's.
    #[test]
    fn recorded_paths_belong_to_a_project_and_a_deletion_forgets_the_session() {
        let mut memo = NamedFileMemo::default();
        let here = ("here".to_owned(), "s".to_owned());
        let there = ("there".to_owned(), "s".to_owned());
        // The paths that a named person recorded under the session's id are held by her reader's key.
        let hers = NamedFiles::owner(&project(&[]).1.read_by(Some("alice")), "s");
        memo.record(&hers, "docs/a.md");
        memo.record(&here, "docs/a.md");
        memo.record(&owner("other"), "docs/a.md");
        assert!(memo.recorded(&here, "docs/a.md"));
        assert!(!memo.recorded(&there, "docs/a.md"));
        memo.record(&there, "docs/a.md");
        memo.delete_session("s");
        assert_eq!(memo.deletes, 1);
        assert!(!memo.recorded(&here, "docs/a.md"));
        assert!(!memo.recorded(&there, "docs/a.md"));
        assert!(!memo.recorded(&hers, "docs/a.md"));
        assert!(memo.recorded(&owner("other"), "docs/a.md"));
    }

    /// The daemon remembers the first readers of 1,024 messages, by the session's id, the message's and its text: the one first
    /// shown longest ago goes for a new one, and is then one that no pass has shown. Of a window the newest is first shown
    /// last. Rejects a memo that goes by the message alone, and one that forgets a window's newest message first.
    #[test]
    fn a_message_has_its_first_reader_until_1024_others_are_shown() {
        let (_dir, project) = project(&[]);
        let hers = project.clone().read_by(Some("alice"));
        let files = NamedFiles::default();
        let said = |mid: &str, text: &str| {
            let mut message = user(text);
            message.mid = mid.to_owned();
            message
        };
        let meets =
            |session: &str, shown: &[&crate::wire::IngressMessage], reader: &ProjectBinding| {
                files
                    .meet(session, shown, reader, |_| Some(BTreeMap::new()))
                    .unwrap()
            };
        let (of_hers, nobody) = (FirstReader::of(&hers), FirstReader::Nobody);
        let (older, newer) = (said("older", "a"), said("newer", "b"));
        assert_eq!(meets("s", &[&older, &newer], &hers), of_hers);
        for (session, message) in [("another", &newer), ("s", &said("newer", "c"))] {
            assert_eq!(meets(session, &[message], &project), nobody);
        }
        for at in 4..MAX_MET {
            meets("s", &[&said(&at.to_string(), "d")], &project);
        }
        assert_eq!(meets("s", &[&older, &newer], &project), of_hers);
        meets("s", &[&said("last", "d")], &project);
        assert_eq!(files.memo().met.len(), MAX_MET);
        assert_eq!(meets("s", &[&newer], &project), of_hers);
        assert_eq!(meets("s", &[&older], &project), nobody);
    }

    /// A message that no pass has shown is of the person whose the store holds it to be, of no reader where that is several, and
    /// else of the reader who shows it. Where the store does not say, it is of no reader until a later pass asks again, and
    /// then of alice where nobody else is said, who showed it first. Rejects a question that fails taken for no, one whose
    /// failure stands, and one that is asked again behind an answer.
    #[test]
    fn a_message_that_the_store_holds_is_of_the_one_person_there() {
        let (_dir, project) = project(&[]);
        let held_by = |persons: &[&str]| {
            let persons = persons.iter().map(|person| (*person).to_owned());
            BTreeMap::from([("m".to_owned(), persons.collect())])
        };
        for (persons, by) in [
            (Some(BTreeMap::new()), FirstReader::Nobody),
            (
                Some(held_by(&["alice"])),
                FirstReader::Person("alice".to_owned()),
            ),
            (Some(held_by(&["alice", "bob"])), FirstReader::Unknown),
        ] {
            let files = NamedFiles::default();
            let mut message = user("said");
            message.mid = "m".to_owned();
            let persons_again = persons.clone();
            let met = files.meet("s", &[&message], &project, |_| persons);
            assert_eq!(met, Some(by.clone()));
            let again = files.meet("s", &[&message], &project, |_| Some(BTreeMap::new()));
            assert_eq!(again, Some(by.clone()));

            let files = NamedFiles::default();
            let hers = project.clone().read_by(Some("alice"));
            let failed = files.meet("s", &[&message], &hers, |_| None);
            assert_eq!(failed, Some(FirstReader::Unknown));
            let by = match by {
                FirstReader::Nobody => FirstReader::of(&hers),
                by => by,
            };
            for persons in [persons_again, Some(BTreeMap::new())] {
                let met = files.meet("s", &[&message], &project, |_| persons);
                assert_eq!(met, Some(by.clone()));
            }
        }
    }

    /// Four passes' records are written at once. A pass that finds every
    /// slot taken is dropped, and a slot is free again once its record
    /// drops. A record holds the first eight observed paths that are
    /// regular files and that the Kernel stores as written, within the
    /// places the session has left.
    #[test]
    fn a_pass_takes_one_of_four_write_slots_and_eight_paths() {
        let names: Vec<String> = (0..10).map(|index| format!("docs/g{index}.md")).collect();
        let on_disk: Vec<&str> = names.iter().map(String::as_str).collect();
        let secret = "keys/sk-ant-api03-abcdefghijklmnopqrstuvwxyzABCDEFGH12345678.txt".to_owned();
        let mut on_disk: Vec<&str> = on_disk;
        on_disk.push(&secret);
        let (dir, project) = project(&on_disk);
        assert!(dir.path().join(&secret).is_file());
        let files = NamedFiles::default();
        assert!(!is_stored_as_written(&secret));
        let flagged = project.clone().read_by(Some(&secret));
        let shown = Observed {
            paths: names.clone(),
            said_at_ms: None,
            made_at_ms: None,
            deletes: 0,
        };
        assert!(
            files.keep(&project, &secret, &shown, 7).is_none(),
            "a session id the Kernel would rewrite records nothing"
        );
        assert!(
            files.keep(&flagged, "s", &shown, 7).is_none(),
            "a person's name the Kernel would refuse records nothing"
        );
        let mut paths = vec!["docs/absent.md".to_owned(), secret];
        paths.extend(names.iter().cloned());
        let observed = Observed {
            paths,
            said_at_ms: None,
            made_at_ms: None,
            deletes: 0,
        };
        let taken: Vec<_> = (0..4)
            .map(|_| Arc::clone(&files.slots).try_acquire_owned().unwrap())
            .collect();
        assert!(Arc::clone(&files.slots).try_acquire_owned().is_err());
        assert!(files.keep(&project, "s", &observed, 7).is_none());
        drop(taken);
        let record = files
            .keep(&project, "s", &observed, 7)
            .expect("a slot is free");
        assert_eq!(record.paths, names[..8]);
        assert_eq!(record.used_ms, 7);
        assert_eq!(files.slots.available_permits(), 3);
        assert!(files.memo().sessions.is_empty());
        drop(record);
        assert_eq!(files.slots.available_permits(), 4);

        // A session with two places left hands two paths.
        let session_owner = NamedFiles::owner(&project, "s");
        for index in 0..62 {
            files
                .memo()
                .record(&session_owner, &format!("src/{index}.rs"));
        }
        let record = files.keep(&project, "s", &observed, 7).unwrap();
        assert_eq!(record.paths, names[..2]);
        drop(record);
        // A path another pass recorded since the observation takes none of
        // the places.
        files.memo().record(&session_owner, &names[0]);
        let record = files.keep(&project, "s", &observed, 7).unwrap();
        assert_eq!(record.paths, names[1..2]);
    }

    /// The packer charges every `NAMED_FILES` line for one fixed clause.
    /// Under the estimator the budget uses, a line with any clause the
    /// renderer writes costs at most the same line with the charged clause:
    /// a commit time and the same time on disk, for minutes spread over the
    /// years 0000 to 9999, a time outside those years in both forms, and
    /// the clause of a history the read did not follow.
    #[test]
    fn a_clause_costs_at_most_its_charge() {
        use changes::LastChange;
        let tokens = |line: &str| crate::token_cache::cached_estimate_tokens(&format!("{line}\n"));
        // The first minute of the year 0000 and the minute after the last
        // of the year 9999.
        let (first_ms, end_ms) = (-62_167_219_200_000, 253_402_300_800_000);
        assert_eq!(minute(first_ms), "0000-01-01T00:00Z");
        assert_eq!(minute(end_ms - 1), "9999-12-31T23:59Z");
        // A prime number of minutes between samples walks every minute,
        // hour, day, and month digit: 100,003 minutes over the years 0000
        // to 9999, and 20,011 over the three centuries from 1970.
        for (prefix, years, step_minutes) in [
            (
                "docs/guide.md (the agent used it in 1 earlier session, last on 2026-03-01",
                first_ms..end_ms,
                100_003,
            ),
            (
                "tools/lint/check_style.sh (the agent used it in 12 earlier sessions, last on 1999-12-31",
                0..9_500_000_000_000,
                20_011,
            ),
        ] {
            let charge = tokens(&format!("{prefix}{CHARGED_CLAUSE}"));
            let costs = |change: LastChange| {
                tokens(&format!(
                    "{prefix}{LAST_CHANGE_CLAUSE}{})",
                    last_change(change)
                ))
            };
            for undated in [
                LastChange::HistoryUnread,
                LastChange::Committed(first_ms - 1),
                LastChange::OnDisk(first_ms - 1),
                LastChange::Committed(end_ms),
                LastChange::OnDisk(end_ms),
                LastChange::OnDisk(i64::MIN),
                LastChange::OnDisk(i64::MAX),
            ] {
                assert!(costs(undated) <= charge, "{undated:?}");
            }
            let step = step_minutes * 60_000;
            let mut at_ms = years.start;
            while at_ms < years.end {
                for change in [LastChange::Committed(at_ms), LastChange::OnDisk(at_ms)] {
                    assert!(
                        costs(change) <= charge,
                        "{change:?}: {} tokens against a charge of {charge}",
                        costs(change)
                    );
                }
                at_ms += step;
            }
        }
        assert_eq!(
            revised_part(&format!("docs/a.md (used{CHARGED_CLAUSE}")),
            "docs/a.md (used"
        );
    }

    /// A line's last-change clause is the UTC minute of the commit that
    /// gave the file its bytes, the same form with `on disk` for a time the
    /// file system holds, and words with no time for a history the read
    /// did not follow to that commit and for a time outside the years 0000
    /// to 9999.
    #[test]
    fn a_last_change_clause_has_three_forms() {
        use changes::LastChange;
        // 2026-03-01T09:30:59.999Z.
        let at_ms = 1_772_357_459_999;
        assert_eq!(
            last_change(LastChange::Committed(at_ms)),
            "2026-03-01T09:30Z"
        );
        assert_eq!(
            last_change(LastChange::OnDisk(at_ms)),
            "2026-03-01T09:30Z on disk"
        );
        assert_eq!(
            last_change(LastChange::HistoryUnread),
            "at a time the read history does not show"
        );
        // The minute after 9999-12-31T23:59Z, and a time no calendar holds.
        assert_eq!(
            last_change(LastChange::Committed(253_402_300_800_000)),
            "at an unknown time"
        );
        assert_eq!(
            last_change(LastChange::OnDisk(i64::MAX)),
            "at an unknown time on disk"
        );
    }
}
