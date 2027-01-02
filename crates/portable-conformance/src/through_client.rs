//! A provider that puts a client between the suite and another provider.
//!
//! The suite's one seam is [`Provider`], which stands on the provider's side of the line. [`ThroughClient`] gives
//! a client a place at it: it wraps any provider, and each sent or refused step goes through a client of the type
//! `C`, made for each gateway a case names over a pair of pipes whose far end a thread serves from the wrapped
//! provider. The case files then judge what the client delivered. Each Bind, Find and Read takes one of three
//! routes:
//!
//! - **sent**: the step's line decodes as a contract request and holds only members the contract defines. The
//!   client writes exactly one line for the step. Sent steps include the cases' probes of a provider's refusals,
//!   such as a Find with `candidates` on a source that no Bind listed; the client sends each such probe under a
//!   request id of its own, and the case judges the provider's refusal.
//! - **refused**: a typed value of the request is out of its range, or the line holds `MAX_LINE_BYTES` bytes or
//!   more ahead of its line feed under every request id a client may choose. The client answers `malformed_request`
//!   itself and writes no line.
//! - **raw**: the line holds a member the contract leaves undefined, its request id falls outside
//!   `REQUEST_ID_BYTES`, or it holds `MAX_LINE_BYTES` bytes or more under its own request id alone. A client builds
//!   each line from a typed request under a request id of its own, so the adapter hands the step's line unchanged
//!   to the wrapped provider.
//!
//! The adapter hands the client each request with an empty request id, and the client sets its own. The writer the
//! adapter hands the client counts each line the client writes and keeps the request id of the last line, `None`
//! for a line that fails to decode and for a `reach`, an `end`, a `write` or a `capture`, which the adapter carries for no
//! step. The adapter restores the
//! case's request id on an answer that carries the id of the line the client wrote for that step; it does not check that
//! a line which decodes is of the step's operation. On the client's own refusal that carries an id within
//! `REQUEST_ID_BYTES`, the adapter sets the id the case's line yields at the interface, `None` for a line of
//! `MAX_LINE_BYTES` bytes or more. The adapter leaves every other id as the client gave it, and the suite's echo
//! check fails the step; a refusal under no id for such a line, where the echo check expects none, fails its step
//! with an error that says so. An unpaired answer under the case's own id fails the step with a pairing error that
//! names that id. The echo check verifies that the client paired the answer with the request it wrote.
//!
//! The client's own `unavailable` to a Find or a Read becomes the answer a provider gives, with every source the
//! Find asked reported `unavailable`; a Bind the client returns no answer for fails its step with an error that
//! names the client's outcome, which a Bind's answer outside a bound gives too, where the client discards it. A
//! failure of the wrapped provider, a panic included, ends the far end. A failure
//! that ends the far end ahead of the client's own outcome fails that step. A later failure fails the gateway's next
//! sent or refused step; a `close` or the case's end discards the late failure and keeps the client's earlier
//! `unavailable` counted. The client's wait starts when the client hands the line to its writer. The wrapped
//! provider's wait starts when the provider sends the line, behind the far end, so the provider's own timeout
//! follows the client's `unavailable`, and an answer that a run at the interface accepts can reach the client past
//! its wait. A client fault, a provider answer that misses the client's deadline, or one that the client discards by
//! the contract's rules, outside a bound or no fit for its request, can produce the client's own `unavailable`; the
//! run at the interface fails on the last by a reason of its own.
//!
//! A far end forwards lines to the wrapped provider during its client's lifetime only. The adapter retires the far
//! end on the client's drop, at a `close`, at the next `open`, when the run's routes are taken, on the adapter's own
//! drop, and when the function that makes the client fails, so a line a client gave up on reaches only the case
//! that wrote it. [`Routes`] records each step's route, counts the steps by route, and lists each step where the
//! client's lines differ from the lines its route requires, and each line the client writes outside a step, a line
//! it left with no line feed among them, which a gateway serves when its input ends, and each byte it adds to such
//! a line. The adapter looks for a line outside a step at the gateway's next step and, behind the client's drop,
//! at its `close`, at the next `open` and when the run's routes are taken. Bytes the client writes in a step and
//! leaves with no line feed are a line of that step, whether they begin a line or add to one left unended: a second
//! line behind the one line of a sent step, and a line for a refused step. When the client returns only its own
//! outcome for a step, [`Routes`] omits that step from the list, also where the client began the step's one line
//! and did not end it. The list assumes that the write of a sent step's line is not still blocked when the request's
//! wait ends: a line that the client's writer hands on behind the client's own outcome for its step is counted
//! where it lands, in the gateway's next step or outside any step. The adapter closes a gateway on the wrapped
//! provider only where a call of the provider reached that gateway.
//!
//! The far end of a client carries version 1 alone, since the adapter hands its client no `reach`, `end`, `write` or
//! `capture`: it refuses each of them by itself, as a build that serves version 1 alone
//! does. So a Bind that the wrapped provider binds at a later version of its offer fails its step, in a text that opens
//! "the suite's far end failed: ".
//!
//! With a client between, the check a provider over a process makes on each answer line no longer stands between
//! the suite and what it judges, and a step out of range holds the client to its rule and says nothing of the
//! provider. A run through a client is so a second run beside the run at the interface, not a replacement of it:
//! [`comparison`] names the cases whose results differ, and a client is asked for both runs, on the scripted
//! provider and on a real build.

use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, Read, Write};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use portable_contract::{
    BindAnswer, BindBody, BindReply, BindRequest, CONTRACT_VERSION, CONTRACT_VERSION_2,
    CaptureAnswer, CaptureBody, CaptureOutcome, CaptureRequest, Client, Coverage, EndAnswer,
    FindAnswer, FindBody, FindRequest, LeasedWork, MAX_LINE_BYTES, Malformed, REQUEST_ID_BYTES,
    ReachAnswer, ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Reply, Request, SourceReport,
    WriteAnswer, decode_request,
};
use serde::Serialize;
use serde_json::{Map, Value};

use crate::provider::{
    FAR_END_FAILED, Opened, PROGRAM_FAILED, Provider, ProviderError, Sent, SentCapture, Statement,
    StoreState, Stored,
};
use crate::scripted::ScriptedProvider;
use crate::suite::{CaseReport, Report};

/// The reader a client under the suite reads its answer lines from.
pub type Answers = Box<dyn BufRead + Send>;

/// The writer a client under the suite writes its request lines to.
pub type Requests = Box<dyn Write + Send>;

/// A client the suite can stand behind: it speaks to one gateway over a reader of answer lines and a writer of
/// request lines, which [`ThroughClient::new`] gives the function that makes it. Each call gives the gateway's
/// answer or the client's own outcome.
pub trait CaseClient {
    /// Sends a Bind and waits at most `wait` for its answer.
    fn bind(&mut self, request: BindRequest, wait: Duration) -> BindReply;

    /// Sends a Find.
    fn find(&mut self, request: FindRequest) -> Reply<FindAnswer>;

    /// Sends a Read.
    fn read(&mut self, request: ReadRequest) -> Reply<ReadAnswer>;
}

impl CaseClient for Client {
    fn bind(&mut self, request: BindRequest, wait: Duration) -> BindReply {
        Self::bind(self, request, wait)
    }

    fn find(&mut self, request: FindRequest) -> Reply<FindAnswer> {
        Self::find(self, request)
    }

    fn read(&mut self, request: ReadRequest) -> Reply<ReadAnswer> {
        Self::read(self, request)
    }
}

/// How the adapter handles the request line of a Bind, Find or Read step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// The client writes exactly one line for the step.
    Sent,
    /// The client returns `malformed_request` locally; the expected line count is zero.
    Refused,
    /// The adapter hands the step's line to the wrapped provider.
    Raw,
}

/// One Bind, Find or Read step and the route it took.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Routed {
    /// The case's place among the provider's opens, from 1; a case the suite refuses before its open takes none.
    pub case: u64,
    /// `bind`, `find` or `read`.
    pub operation: &'static str,
    pub route: Route,
}

/// The steps of a run by route, and each step where the client left its route.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Routes {
    /// Steps of the route `sent`.
    pub sent: u64,
    /// Steps of the route `refused`.
    pub refused: u64,
    /// Steps of the route `raw`, which went to the wrapped provider as they stand.
    pub raw: u64,
    /// Find and Read steps that reached the client and that the client answered with its own `unavailable`.
    pub unavailable: u64,
    /// Steps where the client's lines differ from the lines its route requires, in run order.
    pub left: Vec<String>,
    /// Every Bind, Find and Read step of the run, in its order.
    pub steps: Vec<Routed>,
}

impl Routes {
    /// Decides the route of a step of the case `case`, whose line is `line`, whose undefined members are `extra`
    /// and whose request id is `id`, and records it.
    fn routed(
        &mut self,
        case: u64,
        operation: &'static str,
        line: &[u8],
        extra: &Map<String, Value>,
        id: &str,
    ) -> Option<Via> {
        let via = if extra.is_empty() {
            match decode_request(line) {
                Ok(_) => Some(Via::Sent),
                Err(Malformed {
                    request_id: Some(echo),
                }) => Some(Via::Refused(Some(echo))),
                Err(_) if refused_under_any_id(line, id) => Some(Via::Refused(None)),
                Err(_) => None,
            }
        } else {
            None
        };
        let route = match via {
            Some(Via::Sent) => Route::Sent,
            Some(Via::Refused(_)) => Route::Refused,
            None => Route::Raw,
        };
        match route {
            Route::Sent => self.sent += 1,
            Route::Refused => self.refused += 1,
            Route::Raw => self.raw += 1,
        }
        self.steps.push(Routed {
            case,
            operation,
            route,
        });
        via
    }

    /// Checks the step just recorded, of `route`, for which the client wrote `lines` lines and, where `began`, bytes
    /// with no line feed behind them: the first of a further line, or more of a line it had left unended. `own`
    /// says that the client delivered its own outcome and no answer, which it may do with no line or with one it
    /// began and did not end.
    fn check(&mut self, via: &Via, lines: u64, began: bool, own: bool) {
        let left = match (via, lines) {
            (Via::Sent, 0) if own => return,
            (Via::Sent, 1) | (Via::Refused(_), 0) if !began => return,
            (Via::Sent, 0) => "the client wrote no line for a request the contract accepts",
            (Via::Sent, _) => "the client wrote more than one line for one request",
            (Via::Refused(_), _) => "the client wrote a line for a request the contract refuses",
        };
        self.list(left);
    }

    fn list(&mut self, left: &str) {
        let step = self.steps.len();
        let Routed {
            case, operation, ..
        } = self.steps[step - 1];
        (self.left).push(format!(
            "step {step} of the run, a {operation} of case {case}: {left}"
        ));
    }
}

/// `Refused` carries the request id from the step's line when available.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Via {
    Sent,
    Refused(Option<String>),
}

fn refused_under_any_id(line: &[u8], id: &str) -> bool {
    let member = |id: &str| serde_json::to_string(id).map(|id| format!("\"request_id\":{id}"));
    let (Ok(from), Ok(to)) = (member(id), member("x")) else {
        return false;
    };
    let line = String::from_utf8_lossy(line);
    line.contains(&from) && decode_request(line.replacen(&from, &to, 1).as_bytes()).is_err()
}

/// What the far end of a client's pipes has seen.
#[derive(Default)]
pub(crate) struct Seen {
    /// How many lines the client wrote; the request id of the last line, `None` where that line fails to decode or is a
    /// `reach`, an `end`, a `write` or a `capture`; and how many bytes the client wrote behind its last line feed, a line it
    /// began and did not end.
    pub(crate) written: Mutex<(u64, Option<String>, usize)>,
    /// Why the far end stopped serving: the wrapped provider failed a call or panicked in it, or the far end cannot carry
    /// a Bind's version, a failure of its own that opens with [`FAR_END_FAILED`].
    pub(crate) failure: Mutex<Option<ProviderError>>,
    /// `called` records whether the far end has handed a line to the wrapped provider.
    pub(crate) called: AtomicBool,
    /// When the far end took the whole request that it has no answer for yet.
    pub(crate) in_hand: Mutex<Option<Instant>>,
    /// The lines the far end wrote ahead of its latest answer, less those whose mark that answer holds too.
    pub(crate) decoys: Mutex<Vec<Decoy>>,
    /// Set when the far end's client is dropped; from then on the far end gives no line to the provider.
    pub(crate) retired: AtomicBool,
    /// Each leased work that the wrapped provider answered and the program has yet to hand on, under its `work_id`.
    pub(crate) work: Mutex<HashMap<String, LeasedWork>>,
    /// The version that the wrapped provider bound the gateway at, and 0 ahead of a binding.
    pub(crate) bound: AtomicU32,
    /// What [`Provider::binds`] hands over, of each far end that holds the same list.
    pub(crate) binds: Arc<Mutex<Vec<(BindRequest, BindBody)>>>,
}

/// What the failure of a client that hands on a line written ahead says, behind its name and ahead of the line's fault.
pub(crate) const HANDS_ON: &str = "delivered an answer that the contract has it discard, for its ";

/// Keeps `work` until the program hands it on. Fails where more is in hand then than 16 MiB, 51 of the longest pieces.
fn keep(kept: &mut HashMap<String, LeasedWork>, work: &LeasedWork) -> Result<(), ProviderError> {
    kept.insert(work.work_id.clone(), work.clone());
    let size = |work: &LeasedWork| size_of_val(work) + work.system.len() + work.prompt.len();
    if kept.values().map(size).sum::<usize>() > 16 * 1024 * 1024 {
        let over =
            "the client's program asked for more than 16 MiB of `work` that it has not handed on";
        return Err(ProviderError(PROGRAM_FAILED.to_owned() + over));
    }
    Ok(())
}

impl Seen {
    /// How many lines the client wrote, and how many bytes stand behind the last of them.
    fn lines(&self) -> (u64, usize) {
        let written = held(&self.written);
        (written.0, written.2)
    }

    /// Fails where an answer is read from a line that the far end wrote ahead of the true one; `by` names who
    /// delivered it. `delivered` gives the answer's JSON without its request id, and is called only where a line ahead
    /// can match it. `asked` is [`asked_pair`] of the step's own Read.
    pub(crate) fn not_a_decoy(
        &self,
        delivered: impl FnOnce() -> String,
        asked: Option<&str>,
        by: &str,
    ) -> Result<(), ProviderError> {
        let decoys = held(&self.decoys);
        let asked = asked.filter(|_| decoys.iter().any(|decoy| decoy.fault == ASKED_PAIR));
        if decoys.is_empty() && asked.is_none() {
            return Ok(());
        }
        let delivered = delivered();
        let read = |mark: &str| delivered.contains(mark);
        let told = |decoy: &&Decoy| decoy.mark.as_deref().is_some_and(read);
        let fault = match asked {
            Some(asked) if read(asked) => Some(ASKED_PAIR),
            _ => decoys.iter().find(told).map(|decoy| &*decoy.fault),
        };
        fault.map_or(Ok(()), |fault| {
            Err(ProviderError(format!("{by} {HANDS_ON}{fault}")))
        })
    }
}

/// Takes `mutex` whether or not a thread panicked while it held it.
pub(crate) fn held<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The answer of a Find's or a Read's reply, or the client's own `unavailable`.
fn delivered<A>(reply: Reply<A>) -> Result<A, &'static str> {
    match reply {
        Reply::Answer(answer) => Ok(answer),
        Reply::Unavailable => Err("unavailable"),
    }
}

fn plain<T>(request: T) -> Sent<T> {
    Sent {
        request,
        extra: Map::new(),
    }
}

fn encoded<T: Serialize>(answer: Result<T, ProviderError>) -> Result<Vec<u8>, ProviderError> {
    let mut line = serde_json::to_vec(&answer?).map_err(|_| {
        ProviderError("the answer holds a word the contract never sends".to_owned())
    })?;
    line.push(b'\n');
    Ok(line)
}

/// One way a far end writes an answer line that a build of release 1 does not, none of them a provider's to
/// decide. A client reads the line under each as it reads the line release 1 sends. A later build of version 1
/// may send it so, but for `Discarded`, the entries of `Entries` and the lines of the last three, which the contract
/// has a client pass over. Each line of those three goes out ahead of the true one under the pending request's id and
/// breaks the rule of the contract that its fault names; a client that hands one on fails its step with an error that
/// names the member at fault and the client, or the client's program, or in the suite's own words where the true
/// answer holds the fault's text. Under version 2 the last three write no line for a `reach`, an `end`, a `write` or a
/// `capture`.
///
/// Release 1's document asks the rules of `OutOfBounds`, `Unfit` and the last entry of `Entries` of no client, so these
/// stand under version 2 alone. [`Report::advice`] names what a client of version 1 lacks, the last under `OutOfBounds`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Variation {
    /// The keys in the order of their names. Every varied line holds it, one under another variation alone too:
    /// it is the order `serde_json` keeps them in, unless a workspace turns its `preserve_order` on.
    Order,
    /// White space ahead of each token of the line's own and behind it, a carriage return among it.
    Space,
    /// The letters and digits at each second place of a string, from its first, as their escapes, and so each
    /// character that JSON must escape. A member's name is such a string.
    Escapes,
    /// Two members that release 1 does not define in each object, ahead of its own and behind them. The one ahead
    /// holds what a JSON library may refuse: a lone surrogate, a number past every width and a name twice.
    Members,
    /// An unknown spelling of three words that are their own fallback: the `outcome` `unavailable`, the `freshness` `stale`
    /// and the `label` `disputed`. Every other word stays as sent, the `retention` `durable` of version 2 among them.
    Words,
    /// Entries a client drops, behind the capabilities and behind each capability's operations: the string
    /// `varied_word`, the number 7, the object `{"source":"varied"}` and the object
    /// `{"source":"Varied","operations":["find"]}`, in this order. The last is a whole capability but for its source,
    /// which is outside the name form. A client that keeps none reads each list as it was sent.
    Entries,
    /// Ahead of the line, lines a client discards: a refusal under no request id, one under the empty id, which no
    /// request holds, `{}`, `[]`, a byte that is no UTF-8, a word that is no JSON and an empty line.
    Discarded,
    /// No line of its own: a gateway bound at version 1 sends those of version 2 alone too. `ALL` leaves it out.
    Advised,
    /// Lines that a reader of JSON may take and the contract does not: a member held twice, also in a capability that
    /// is dropped and in a member that the outcome does not carry, the escape of a lone surrogate in a text, and an
    /// integer written `1.0`.
    Unreadable,
    /// Lines with a value of its member's JSON type outside the member's bound: a key, a handle, a workspace id and a
    /// principal of no byte and of one too many, a source kind and a lineage of one too many, and a revision of
    /// 2^53. No line holds a text field of the content over its 512 KiB. A Bind's lines, those of `Unreadable` too,
    /// hold the version that its gateway is bound at, and 1 at none; a Bind that did not offer that version gets none.
    OutOfBounds,
    /// Lines that do not fit the Find or the Read they answer, for the parts of the client rule that holds an answer to
    /// its request. A Bind gets none. No variation holds a client to what the rule lets fit, that a result beside an
    /// unknown outcome word is delivered: the suite fails such an answer whoever gives it. The test
    /// `every_other_answer_of_a_find_or_a_read_fits_its_request` of `portable-contract` holds that crate's client to it.
    Unfit,
}

impl Variation {
    pub const ALL: &'static [Self] = &[
        Self::Order,
        Self::Space,
        Self::Escapes,
        Self::Members,
        Self::Words,
        Self::Entries,
        Self::Discarded,
        Self::Unreadable,
        Self::OutOfBounds,
        Self::Unfit,
    ];
}

const DISCARDED: &[u8] = b"{\"refusal\":\"malformed_request\"}\n{\"request_id\":\"\",\"refusal\":\"malformed_request\"}\n{}\n[]\n\xff\nvaried\n\n";
const AHEAD: &str = r#""varied_ahead":["\ud800",1e400,{"refusal":"varied","refusal":"varied"}]"#;
const BEHIND: &str = r#""varied_behind":{"request_id":"varied","refusal":"varied"}"#;
const DROPPED: &str = r#""varied_word",7,{"source":"varied"}"#;
/// What version 2 alone adds to [`DROPPED`].
const ILL_NAMED: &str = r#",{"source":"Varied","operations":["find"]}"#;
const OWN_FALLBACK: [&str; 3] = ["outcome:unavailable", "freshness:stale", "label:disputed"];

/// The lines a far end sends for the answer line `line` under `vary`: `line` itself under no variation, and
/// where its varied line would pass the line bound, which a client discards.
fn varied(line: Vec<u8>, vary: &[Variation]) -> Vec<u8> {
    match (!vary.is_empty()).then(|| serde_json::from_slice(&line)) {
        Some(Ok(answer @ Value::Object(_))) => {
            let later = answer["version"].as_u64() >= Some(CONTRACT_VERSION_2.into())
                || vary.contains(&Variation::Advised);
            let more = DROPPED.to_owned() + if later { ILL_NAMED } else { "" };
            let body = [written(&answer, "", vary, &more), b"\n".to_vec()].concat();
            let body = Some(body).filter(|body| body.len() <= MAX_LINE_BYTES);
            let ahead = DISCARDED.repeat(vary.contains(&Variation::Discarded).into());
            [ahead, body.unwrap_or(line)].concat()
        }
        _ => line,
    }
}

/// `value` as `vary` writes it, with `more` for `Entries`; `name` is a member's name for its own value, and else empty.
fn written(value: &Value, name: &str, vary: &[Variation], more: &str) -> Vec<u8> {
    let on = |one| vary.contains(&one);
    let space: &[u8] = if on(Variation::Space) { b" \t\r" } else { b"" };
    let token = |token: &str| [space, token.as_bytes(), space].concat();
    let unknown = |one, member: &str| on(one).then(|| token(member));
    let mut parts = Vec::new();
    let ends = match value {
        Value::Object(members) => {
            parts.extend(unknown(Variation::Members, AHEAD));
            for (name, member) in members {
                let named = written(&name.as_str().into(), "", vary, more);
                parts.push([named, token(":"), written(member, name, vary, more)].concat());
            }
            parts.extend(unknown(Variation::Members, BEHIND));
            ["{", "}"]
        }
        Value::Array(entries) => {
            parts.extend((entries.iter()).map(|entry| written(entry, "", vary, more)));
            let dropped = matches!(name, "capabilities" | "operations");
            parts.extend(unknown(Variation::Entries, more).filter(|_| dropped));
            ["[", "]"]
        }
        Value::String(text) => {
            let own = |own: &&str| own.split_once(':') == Some((name, text.as_str()));
            let own = on(Variation::Words) && OWN_FALLBACK.iter().any(own);
            let text = if own { "varied_word" } else { text };
            if !on(Variation::Escapes) {
                return token(&Value::from(text).to_string());
            }
            let mut quoted = String::from("\"");
            for (at, character) in text.chars().enumerate() {
                let second = at % 2 == 0 && character.is_ascii_alphanumeric();
                if second || character < ' ' || character == '"' || character == '\\' {
                    quoted += &format!("\\u{:04X}", u32::from(character));
                } else {
                    quoted.push(character);
                }
            }
            return token(&(quoted + "\""));
        }
        other => return token(&other.to_string()),
    };
    [token(ends[0]), parts.join(&token(",")[..]), token(ends[1])].concat()
}

/// A line that a far end writes ahead of the true answer, which the client discards.
pub(crate) struct Decoy {
    /// The member at fault, by its path in the answer, and what is wrong with it.
    fault: String,
    /// What the JSON of an answer read from this line holds, its members in the order of the answer's type and its
    /// request id left out: the text that names the fault, or the whole answer where the line has no place for one.
    /// `None` for [`ASKED_PAIR`], which the step tells by its own Read.
    mark: Option<String>,
    line: String,
}

/// The fault of a `changed` answer to its own Read's pair. A far end's latest Read need not be the step's, so its line
/// has no mark of its own.
const ASKED_PAIR: &str = "key and revision, of `changed` to the pair that was asked";

/// What asks `rule` under version 1 for [`Report::advice`]; `None` where `vary` does not hold it, or holds `Advised`.
/// `Entries` and `Unreadable` ask for release 1's own rules, whatever `vary` holds.
pub(crate) fn advised(vary: &[Variation], rule: Variation) -> Option<Vec<Variation>> {
    if matches!(rule, Variation::Entries | Variation::Unreadable) {
        return Some(vec![Variation::Unreadable, rule]);
    }
    let asked = vary.contains(&rule) && !vary.contains(&Variation::Advised);
    let named = (rule == Variation::OutOfBounds).then_some(Variation::Entries);
    let rules = [rule, Variation::Advised].into_iter().chain(named);
    asked.then(|| rules.collect())
}

/// The JSON of the `changed` answer to `read` that [`Variation::Unfit`] writes, behind its request id; `None` under
/// no such variation.
pub(crate) fn asked_pair(read: &ReadRequest, vary: &[Variation]) -> Option<String> {
    let (key, revision) = (Value::from(&*read.key), read.revision);
    let pair = || format!(r#""outcome":"changed","key":{key},"revision":{revision}}}"#);
    vary.contains(&Variation::Unfit).then(pair)
}

/// The least length of the text `MARK`, which names the row's fault and is filled up with hyphens, then the fault,
/// then the answer behind its request id. [`decoys`] puts the request's own values in the place of the other
/// capitals, so that a line breaks the one rule its fault names. What is at fault under `SECOND`, `AGAIN` or `LAST`
/// stands behind a fitting result or report where the request has room for one.
type Row = (usize, &'static str, &'static str);

/// The rows of `Unreadable`, `OutOfBounds` and `Unfit` for one operation.
type Rows = [&'static [Row]; 3];

#[rustfmt::skip]
const DECOYS_OF_BIND: Rows = [
    &[
        (0, "handle, held twice", r#""version":VERSION,"handle":"MARK","handle":"MARK","capabilities":[],"scope":{"workspace":"w","principal":"p"}"#),
        (0, "handle, with the escape of a lone surrogate", r#""version":VERSION,"handle":"MARK\ud800","capabilities":[],"scope":{"workspace":"w","principal":"p"}"#),
        (0, "version, written with a fraction", r#""version":VERSION.0,"handle":"MARK","capabilities":[],"scope":{"workspace":"w","principal":"p"}"#),
        (0, "capabilities[0].source, held twice in an entry that is dropped", r#""version":VERSION,"handle":"MARK","capabilities":[{"source":"a","source":"a"}],"scope":{"workspace":"w","principal":"p"}"#),
    ],
    &[
        (0, "handle, of no byte", r#""version":VERSION,"handle":"","capabilities":[],"scope":{"workspace":"MARK","principal":"p"}"#),
        (129, "handle, of 129 bytes", r#""version":VERSION,"handle":"MARK","capabilities":[],"scope":{"workspace":"w","principal":"p"}"#),
        (0, "scope.workspace, of no byte", r#""version":VERSION,"handle":"MARK","capabilities":[],"scope":{"workspace":"","principal":"p"}"#),
        (257, "scope.workspace, of 257 bytes", r#""version":VERSION,"handle":"h","capabilities":[],"scope":{"workspace":"MARK","principal":"p"}"#),
        (0, "scope.principal, of no byte", r#""version":VERSION,"handle":"MARK","capabilities":[],"scope":{"workspace":"w","principal":""}"#),
        (257, "scope.principal, of 257 bytes", r#""version":VERSION,"handle":"h","capabilities":[],"scope":{"workspace":"w","principal":"MARK"}"#),
    ],
    &[],
];

#[rustfmt::skip]
const DECOYS_OF_FIND: Rows = [
    &[
        (0, "results[0].key, held twice", r#""results":[{SOURCE,"key":"MARK","key":"MARK","revision":1}],"sources":[REPORTS]"#),
        (0, "results[0].key, with the escape of a lone surrogate", r#""results":[{SOURCE,"key":"MARK\ud800","revision":1}],"sources":[REPORTS]"#),
        (0, "results[0].revision, written `1.0`", r#""results":[{SOURCE,"key":"MARK","revision":1.0}],"sources":[REPORTS]"#),
    ],
    &[
        (0, "results[0].key, of no byte", r#""results":[{SOURCE,"key":"","revision":1}],"sources":[REPORTS]"#),
        (513, "results[SECOND].key, of 513 bytes", r#""results":[BEFORE{SOURCE,"key":"MARK","revision":1}],"sources":[REPORTS]"#),
        (0, "results[SECOND].revision, of 2^53", r#""results":[BEFORE{SOURCE,"key":"MARK","revision":9007199254740992}],"sources":[REPORTS]"#),
    ],
    &[
        (0, "results, one more than the limit", r#""results":[MANY],"sources":[REPORTS]"#),
        (0, "results[SECOND].source, which the Find did not ask", r#""results":[BEFORE{"source":"UNASKED","key":"MARK","revision":1}],"sources":[REPORTS]"#),
        (0, "results[AGAIN].key, a record named twice", r#""results":[LEAD{SOURCE,"key":"MARK","revision":1},BETWEEN{SOURCE,"key":"MARK","revision":2}],"sources":[REPORTS]"#),
        (0, "sources, with the last report left out", r#""results":[{SOURCE,"key":"MARK","revision":1}],"sources":[SHORT]"#),
        (0, "sources, with two reports of a source", r#""results":[{SOURCE,"key":"MARK","revision":1}],"sources":[REPORTS,FIRST]"#),
        (0, "sources, with one more, of a source not asked", r#""results":[{SOURCE,"key":"MARK","revision":1}],"sources":[REPORTS,{"source":"UNASKED","outcome":"denied"}]"#),
        (0, "sources[LAST].source, which the Find did not ask", r#""results":[{SOURCE,"key":"MARK","revision":1}],"sources":[HEAD{"source":"UNASKED","outcome":"denied"}]"#),
        (0, "sources, in another order than asked", r#""results":[{SOURCE,"key":"MARK","revision":1}],"sources":[TURNED]"#),
        (0, "sources[0].outcome, `denied` beside a result", r#""results":[{SOURCE,"key":"MARK","revision":1}],"sources":[{SOURCE,"outcome":"denied"}REST]"#),
        (0, "sources[LAST].outcome, `unavailable` beside a result", r#""results":[{FINAL,"key":"MARK","revision":1}],"sources":[HEAD{FINAL,"outcome":"unavailable"}]"#),
    ],
];

#[rustfmt::skip]
const DECOYS_OF_READ: Rows = [
    &[
        (0, "key, held twice", r#""outcome":"changed","key":"MARK","key":"MARK","revision":1"#),
        (0, "key, with the escape of a lone surrogate", r#""outcome":"changed","key":"MARK\ud800","revision":1"#),
        (0, "revision, written `1.0`", r#""outcome":"changed","key":"MARK","revision":1.0"#),
        (0, "content.summary, held twice beside `changed`", r#""outcome":"changed","key":"MARK","revision":1,"content":{"summary":"s","summary":"s"}"#),
    ],
    &[
        (0, "key, of no byte", r#""outcome":"changed","key":"","revision":1"#),
        (513, "key, of 513 bytes", r#""outcome":"changed","key":"MARK","revision":1"#),
        (0, "revision, of 2^53", r#""outcome":"changed","key":"MARK","revision":9007199254740992"#),
        (4097, "provenance.source_kind, of 4,097 bytes", r#""outcome":"content","revision":REVISION,"content":{"category":"FACT","summary":"s","rationale":""},"provenance":{"source_kind":"MARK","lineage":"l","scope":"workspace"}"#),
        (4097, "provenance.lineage, of 4,097 bytes", r#""outcome":"content","revision":REVISION,"content":{"category":"FACT","summary":"s","rationale":""},"provenance":{"source_kind":"k","lineage":"MARK","scope":"workspace"}"#),
    ],
    &[
        (0, "revision, of `content` at another than the one asked", r#""outcome":"content","revision":OTHER,"content":{"category":"FACT","summary":"MARK","rationale":""},"provenance":{"source_kind":"k","lineage":"l","scope":"workspace"}"#),
        (0, ASKED_PAIR, r#""outcome":"changed","key":KEY,"revision":REVISION"#),
    ],
];

/// The capitals of a Find's rows with their values, all but `SOURCE`, which some of the values hold. A row whose
/// `AGAIN` or `TURNED` gets no value is left out: one result names no record twice, and one report has one order.
fn values_of_find(find: &FindRequest) -> Vec<(&'static str, String)> {
    let report =
        |source| format!(r#"{{"source":"{source}","outcome":"complete","freshness":"current"}}"#);
    let mut reports: Vec<String> = find.sources.iter().map(report).collect();
    let (all, last) = (reports.join(","), reports.len() - 1);
    let head = &all[..all.len() - reports[last].len()];
    let mut unasked = "varied".to_owned();
    while find.sources.contains(&unasked) {
        unasked.push('_');
    }
    let one = |key: String| format!(r#"{{SOURCE,"key":"{key}","revision":1}},"#);
    let many: String = (0..=find.limit)
        .map(|at| one(format!("MARK {at}")))
        .collect();
    // A fitting result, where the limit leaves room for it in a row that then holds `least`.
    let filler = |least| (find.limit >= least).then(|| one(format!("varied_{least}")));
    let mut values = vec![
        ("MANY", many.trim_end_matches(',').to_owned()),
        ("BEFORE", filler(2).unwrap_or_default()),
        ("BETWEEN", filler(3).unwrap_or_default()),
        ("LEAD", filler(4).unwrap_or_default()),
        ("SECOND", (find.limit.min(2) - 1).to_string()),
        ("UNASKED", unasked),
        ("FINAL", format!(r#""source":"{}""#, find.sources[last])),
        ("LAST", last.to_string()),
        ("SHORT", head.trim_end_matches(',').to_owned()),
        ("HEAD", head.to_owned()),
        ("REST", all[reports[0].len()..].to_owned()),
        ("FIRST", reports[0].clone()),
        ("REPORTS", all),
    ];
    values.extend((find.limit > 1).then(|| ("AGAIN", (find.limit.min(4) - 1).to_string())));
    reports.swap(last.saturating_sub(1), last);
    values.extend((last > 0).then(|| ("TURNED", reports.join(","))));
    values
}

/// The lines that a far end of a gateway bound at version `bound` writes ahead of the true answer to `request`.
fn decoys(request: &Request, vary: &[Variation], bound: u32) -> Vec<Decoy> {
    use Variation::{OutOfBounds, Unfit, Unreadable};
    let of = [Unreadable, OutOfBounds, Unfit];
    let later = bound >= CONTRACT_VERSION_2 || vary.contains(&Variation::Advised);
    let asked = |one: &Variation| vary.contains(one) && (later || *one == Unreadable);
    if !of.iter().any(asked) {
        return Vec::new();
    }
    // The request's own text comes last, behind every other replacement, since it may hold any of the capitals.
    let (rows, values, last) = match request {
        // An answer at a version not offered ends the client's Bind.
        Request::Bind(bind) if !bind.versions.contains(&bound) => return Vec::new(),
        Request::Bind(_) => {
            let version = ("VERSION", bound.to_string());
            (DECOYS_OF_BIND, Vec::new(), version)
        }
        Request::Find(find) => {
            let source = format!(r#""source":"{}""#, find.sources[0]);
            (DECOYS_OF_FIND, values_of_find(find), ("SOURCE", source))
        }
        Request::Read(read) => {
            let revisions = [("OTHER", read.revision ^ 1), ("REVISION", read.revision)];
            let values = revisions.map(|(name, value)| (name, value.to_string()));
            let key = Value::from(&*read.key).to_string();
            (DECOYS_OF_READ, values.to_vec(), ("KEY", key))
        }
        // No row of these three variations is for one of these.
        Request::Reach(_) | Request::End(_) | Request::Write(_) | Request::Capture(_) => {
            return Vec::new();
        }
    };
    let id = Value::from(request.request_id());
    let put = |text: String, (name, value): &(&str, String)| text.replace(name, value);
    let line = |&(bytes, fault, body): &Row| {
        let [fault, body] = [fault, body].map(|text| values.iter().fold(text.to_owned(), put));
        if fault.contains("AGAIN") || body.contains("TURNED") {
            return None;
        }
        let mark = format!("{:-<bytes$}", format!("varied {fault}"));
        let marked = body.contains("MARK");
        let body = put(body.replace("MARK", &mark), &last) + "}";
        let line = format!("{{\"request_id\":{id},{body}\n");
        let mark = (fault != ASKED_PAIR).then_some(if marked { mark } else { body });
        Some(Decoy { fault, mark, line })
    };
    let rows = of.iter().zip(rows).filter(|(one, _)| asked(one));
    rows.flat_map(|(_, rows)| rows).filter_map(line).collect()
}

/// The far end of one client's pipes: reads each line the client wrote, gives its request to the wrapped provider
/// on `gateway` and writes the answer's line. It carries the contract up to the version `highest`. A line the contract
/// refuses it answers by itself, and below version 2 a `reach`, an `end`, a `write` and a `capture` too, as a provider of
/// version 1 answers it.
/// Where the provider fails a call or panics in it, or binds an offered version past `highest`, the far end keeps the
/// failure in `seen` and leaves, so the client sees its gateway end. Once `seen` is retired, a line the far end reads
/// reaches no provider: the check stands behind the provider's lock, which a `close` or an `open` behind the retirement
/// takes.
/// Each answer line goes out as [`varied`] gives it under `vary`, behind the lines of [`decoys`], which `seen` keeps.
pub(crate) fn serve<P: Provider>(
    inner: &Mutex<P>,
    gateway: &str,
    requests: impl std::io::Read,
    mut answers: impl Write,
    seen: &Seen,
    vary: &[Variation],
    highest: u32,
) {
    let bound = u64::try_from(MAX_LINE_BYTES).unwrap_or(u64::MAX);
    let mut requests = BufReader::new(requests);
    loop {
        let mut line = Vec::new();
        let read = requests.by_ref().take(bound).read_until(b'\n', &mut line);
        if !matches!(read, Ok(read) if read > 0) {
            return;
        }
        if line.len() == MAX_LINE_BYTES
            && !line.ends_with(b"\n")
            && requests.skip_until(b'\n').is_err()
        {
            return;
        }
        let request = decode_request(&line);
        let asked = (!vary.is_empty()).then(|| request.clone().ok()).flatten();
        let answer = match request {
            Ok(Request::Bind(request)) => forwarded(inner, seen, |provider| {
                let answer = provider.bind(gateway, &plain(request.clone()));
                // One that can tell of the build's versions: its id pairs it, and the gateway is not bound yet.
                let tells = |answer: &&BindAnswer| {
                    answer.request_id.as_ref() == Some(&request.request_id)
                        && seen.bound.load(Ordering::SeqCst) == 0
                };
                let own = answer.as_ref().ok().filter(tells);
                let own = own.map(|answer| (request.clone(), answer.body.clone()));
                let binds = provider.binds();
                held(&seen.binds).extend(binds.unwrap_or_else(|| own.into_iter().collect()));
                encoded(carried(answer?, &request, highest, seen))
            }),
            Ok(Request::Find(request)) => forwarded(inner, seen, |provider| {
                encoded(provider.find(gateway, &plain(request)))
            }),
            Ok(Request::Read(request)) => forwarded(inner, seen, |provider| {
                encoded(provider.read(gateway, &plain(request)))
            }),
            // The arms of version 1 stand above this one, so it refuses every request that came later.
            Ok(request) if highest < CONTRACT_VERSION_2 => {
                Some(malformed(Some(request.request_id().to_owned())))
            }
            Ok(Request::Reach(request)) => forwarded(inner, seen, |provider| {
                encoded(provider.reach(gateway, &plain(request)))
            }),
            Ok(Request::End(request)) => forwarded(inner, seen, |provider| {
                encoded(provider.end(gateway, &plain(request)))
            }),
            Ok(Request::Write(request)) => forwarded(inner, seen, |provider| {
                encoded(provider.write(gateway, &plain(request)))
            }),
            Ok(Request::Capture(request)) => forwarded(inner, seen, |provider| {
                let answer = provider.capture(gateway, &sent_capture(request));
                let body = answer.as_ref().map(|answer| &answer.body);
                if let Ok(CaptureBody::Answered(CaptureOutcome::Work(work))) = body {
                    keep(&mut held(&seen.work), work)?;
                }
                encoded(answer)
            }),
            Err(refused) => Some(malformed(refused.request_id)),
        };
        let Some(answer) = answer else {
            return;
        };
        // Behind the answer, since that of a Bind names the version whose rules the lines ahead of it break.
        let bound = seen.bound.load(Ordering::SeqCst).max(CONTRACT_VERSION);
        let mut decoys = (asked.map(|asked| self::decoys(&asked, vary, bound))).unwrap_or_default();
        let sent = answer.map(|line| {
            let mut ahead: Vec<u8> = decoys.iter().flat_map(|decoy| decoy.line.bytes()).collect();
            if decoys.is_empty() {
                return varied(line, vary);
            }
            // Text that the true answer holds too tells no decoy.
            let answered = String::from_utf8_lossy(&line);
            let told = |mark: &String| !answered.contains(mark);
            decoys.retain(|decoy| decoy.mark.as_ref().is_none_or(told));
            ahead.append(&mut varied(line, vary));
            ahead
        });
        *held(&seen.decoys) = decoys;
        match sent {
            Ok(line) => {
                *held(&seen.in_hand) = None;
                if answers.write_all(&line).is_err() {
                    return;
                }
            }
            Err(failure) => {
                *held(&seen.failure) = Some(failure);
                return;
            }
        }
    }
}

/// What [`Provider::binds`] tells of a form whose far ends hold the list `told`, and of the provider `inner` behind them. A
/// call that has `inner` in hand ends first.
pub(crate) fn binds_of<P: Provider>(
    told: &Mutex<Vec<(BindRequest, BindBody)>>,
    inner: &Mutex<P>,
) -> Option<Vec<(BindRequest, BindBody)>> {
    let behind = held(inner).binds();
    let mut told = std::mem::take(&mut *held(told));
    told.extend(behind.into_iter().flatten());
    Some(told)
}

/// The answer line of one `call` of the wrapped provider; `None` once `seen` is retired, where the provider sees
/// nothing of the line.
fn forwarded<P: Provider>(
    inner: &Mutex<P>,
    seen: &Seen,
    call: impl FnOnce(&mut P) -> Result<Vec<u8>, ProviderError>,
) -> Option<Result<Vec<u8>, ProviderError>> {
    *held(&seen.in_hand) = Some(Instant::now());
    let mut provider = held(inner);
    if seen.retired.load(Ordering::SeqCst) {
        return None;
    }
    seen.called.store(true, Ordering::SeqCst);
    let call = catch_unwind(AssertUnwindSafe(|| call(&mut provider)));
    Some(call.unwrap_or_else(|_| Err(ProviderError("the provider panicked".to_owned()))))
}

/// `answer`, unless it binds the pending `bind` at a version of its offer past `highest`, whose requests the far end would
/// refuse: that is the far end's own failure. A version outside the offer, and an answer under another request id, are the
/// client's to judge. `seen` keeps the version of a binding that the far end carries.
fn carried(
    answer: BindAnswer,
    bind: &BindRequest,
    highest: u32,
    seen: &Seen,
) -> Result<BindAnswer, ProviderError> {
    let paired = answer.request_id.as_ref() == Some(&bind.request_id);
    match &answer.body {
        BindBody::Bound { version, .. }
            if paired && bind.versions.contains(version) && *version > highest =>
        {
            Err(ProviderError(format!(
                "{FAR_END_FAILED}it carries the contract up to version {highest}, and the provider bound version {version}"
            )))
        }
        BindBody::Bound { version, .. } if paired && bind.versions.contains(version) => {
            seen.bound.store(*version, Ordering::SeqCst);
            Ok(answer)
        }
        _ => Ok(answer),
    }
}

/// The provider's request of a decoded `capture`, with its form as JSON.
fn sent_capture(request: CaptureRequest) -> SentCapture {
    let Ok(Value::Object(form)) = serde_json::to_value(&request.form) else {
        unreachable!("a form encodes as an object of one member");
    };
    SentCapture {
        request_id: request.request_id,
        handle: request.handle,
        deadline_ms: request.deadline_ms,
        form,
    }
}

/// The answer line of a refused line.
fn malformed(request_id: Option<String>) -> Result<Vec<u8>, ProviderError> {
    let mut refusal = Map::new();
    if let Some(id) = request_id {
        refusal.insert("request_id".to_owned(), id.into());
    }
    refusal.insert("refusal".to_owned(), "malformed_request".into());
    encoded(Ok(refusal))
}

/// An answer's request id.
pub(crate) trait Echoes {
    fn id(&mut self) -> &mut Option<String>;
}

impl Echoes for BindAnswer {
    fn id(&mut self) -> &mut Option<String> {
        &mut self.request_id
    }
}

impl Echoes for FindAnswer {
    fn id(&mut self) -> &mut Option<String> {
        &mut self.request_id
    }
}

impl Echoes for ReadAnswer {
    fn id(&mut self) -> &mut Option<String> {
        &mut self.request_id
    }
}

impl Echoes for ReachAnswer {
    fn id(&mut self) -> &mut Option<String> {
        &mut self.request_id
    }
}

impl Echoes for EndAnswer {
    fn id(&mut self) -> &mut Option<String> {
        &mut self.request_id
    }
}

impl Echoes for WriteAnswer {
    fn id(&mut self) -> &mut Option<String> {
        &mut self.request_id
    }
}

impl Echoes for CaptureAnswer {
    fn id(&mut self) -> &mut Option<String> {
        &mut self.request_id
    }
}

/// For a sent step, `restore` sets the answer's request id to the case's `id` when the answer echoes `written`.
fn restore(
    answer: &mut impl Echoes,
    via: &Via,
    written: Option<&str>,
    id: &str,
) -> Result<(), ProviderError> {
    let answered = answer.id();
    let (fewest, most) = REQUEST_ID_BYTES;
    let valid = (answered.as_ref()).is_some_and(|got| (fewest..=most).contains(&got.len()));
    *answered = match via {
        Via::Sent if answered.is_some() && answered.as_deref() == written => Some(id.to_owned()),
        Via::Refused(echo) if valid => echo.clone(),
        Via::Refused(None) if answered.is_none() => {
            let none = "through the client: the client's own refusal carries no request id";
            return Err(ProviderError(none.to_owned()));
        }
        _ if answered.as_deref() == Some(id) => {
            return Err(ProviderError(format!(
                "through the client: the answer carries the case's request id {id:?} and not {written:?}, \
                 the id of the client's line"
            )));
        }
        _ => return Ok(()),
    };
    Ok(())
}

struct Peer<C> {
    /// Rust drops fields in declaration order, so `seen` drops before `client`.
    seen: Retired,
    client: C,
    /// What [`Seen::lines`] gave at the end of the client's last step.
    accounted: (u64, usize),
}

struct Retired(Arc<Seen>);

impl Drop for Retired {
    fn drop(&mut self) {
        self.0.retired.store(true, Ordering::SeqCst);
    }
}

struct Counting {
    pipe: std::io::PipeWriter,
    seen: Arc<Seen>,
    line: Vec<u8>,
}

impl Write for Counting {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        for part in bytes.split_inclusive(|byte| *byte == b'\n') {
            let room = (MAX_LINE_BYTES + 1).saturating_sub(self.line.len());
            self.line.extend_from_slice(&part[..part.len().min(room)]);
            if part.ends_with(b"\n") {
                // A step waits for an answer to one of the first three alone: the far end refuses each other request by
                // itself, so its id pairs no answer with a step.
                let id = match decode_request(&self.line) {
                    Ok(Request::Bind(request)) => Some(request.request_id),
                    Ok(Request::Find(request)) => Some(request.request_id),
                    Ok(Request::Read(request)) => Some(request.request_id),
                    Ok(
                        Request::Reach(_)
                        | Request::End(_)
                        | Request::Write(_)
                        | Request::Capture(_),
                    )
                    | Err(_) => None,
                };
                let mut written = held(&self.seen.written);
                *written = (written.0 + 1, id, 0);
                self.line.clear();
            } else {
                held(&self.seen.written).2 += part.len();
            }
        }
        self.pipe.write_all(bytes)?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.pipe.flush()
    }
}

struct Ends<C> {
    peers: HashMap<String, Peer<C>>,
    threads: Vec<JoinHandle<()>>,
}

impl<C> Ends<C> {
    fn end(&mut self) -> bool {
        self.peers.clear();
        let until = Instant::now() + Duration::from_secs(10);
        loop {
            if self.threads.iter().all(JoinHandle::is_finished) {
                return true;
            }
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return false;
            }
            thread::sleep(left.min(Duration::from_millis(1)));
        }
    }
}

impl<C> Drop for Ends<C> {
    fn drop(&mut self) {
        self.end();
    }
}

/// A provider that sends each step through a client of the type `C` to the provider `P`, by the routes of the
/// module's documentation.
pub struct ThroughClient<P, C = Client> {
    /// Rust drops fields in declaration order, so `ends` drops before `inner`.
    ends: Ends<C>,
    inner: Arc<Mutex<P>>,
    raw: HashSet<String>,
    routes: Routes,
    opens: u64,
    vary: Vec<Variation>,
    make: Rc<dyn Fn(Answers, Requests) -> std::io::Result<C>>,
    /// The list that each far end's [`Seen::binds`] holds.
    binds: Arc<Mutex<Vec<(BindRequest, BindBody)>>>,
}

impl<P: Provider + Send + 'static, C: CaseClient> ThroughClient<P, C> {
    /// A provider over `inner` with a client of its own for each gateway a case names, which `make` makes over the
    /// reader of its answer lines and the writer of its request lines.
    pub fn new(inner: P, make: impl Fn(Answers, Requests) -> std::io::Result<C> + 'static) -> Self {
        Self {
            ends: Ends {
                peers: HashMap::new(),
                threads: Vec::new(),
            },
            inner: Arc::new(Mutex::new(inner)),
            raw: HashSet::new(),
            routes: Routes::default(),
            opens: 0,
            vary: Vec::new(),
            make: Rc::new(make),
            binds: Arc::default(),
        }
    }

    /// The same provider, whose far ends started from here on write each answer line under the variations of
    /// `vary`: [`Variation::ALL`], or one alone, with the order every varied line holds, to name what a case fails at.
    /// A line whose varied form would pass the line bound, which a client discards, goes out as the provider sent it.
    #[must_use]
    pub fn varied(mut self, vary: &[Variation]) -> Self {
        self.vary = vary.to_vec();
        self
    }

    /// The steps of the run by route, for a run that has ended: it first retires every client still open, as the
    /// next `open` does, so a line that a client of the run's last case wrote behind its last step is listed.
    pub fn routes(&mut self) -> &Routes {
        self.retire_open();
        &self.routes
    }

    /// Ends every client and returns the wrapped provider once every far end has left.
    ///
    /// # Panics
    ///
    /// When a far end still serves ten seconds after its client was dropped: a client that keeps the writer of
    /// its requests past its own drop holds it, and so does a call of the wrapped provider that runs that long.
    pub fn into_inner(mut self) -> P {
        if !self.ends.end() {
            self.ends.threads.clear();
            panic!("a far end still serves");
        }
        let Self { ends, inner, .. } = self;
        drop(ends);
        let inner =
            Arc::try_unwrap(inner).unwrap_or_else(|_| unreachable!("every far end has left"));
        inner.into_inner().unwrap_or_else(PoisonError::into_inner)
    }

    /// The client of `gateway`, started with its far end at the gateway's first step through a client.
    fn peer(&mut self, gateway: &str) -> Result<&mut Peer<C>, ProviderError> {
        if !self.ends.peers.contains_key(gateway) {
            let failed =
                |cause: std::io::Error| ProviderError(format!("a client's start: {cause}"));
            let (requests, written) = std::io::pipe().map_err(failed)?;
            let (answers, answered) = std::io::pipe().map_err(failed)?;
            let seen = Retired(Arc::new(Seen {
                binds: Arc::clone(&self.binds),
                ..Seen::default()
            }));
            let (inner, name, far) = (
                Arc::clone(&self.inner),
                gateway.to_owned(),
                Arc::clone(&seen.0),
            );
            let vary = self.vary.clone();
            let end = thread::Builder::new()
                .name("through-client".to_owned())
                .spawn(move || {
                    let highest = CONTRACT_VERSION;
                    serve(&inner, &name, requests, answered, &far, &vary, highest);
                })
                .map_err(failed)?;
            self.ends.threads.retain(|end| !end.is_finished());
            self.ends.threads.push(end);
            let written = Counting {
                pipe: written,
                seen: Arc::clone(&seen.0),
                line: Vec::new(),
            };
            let client = (self.make)(Box::new(BufReader::new(answers)), Box::new(written));
            let client = client.map_err(failed)?;
            let peer = Peer {
                seen,
                client,
                accounted: (0, 0),
            };
            self.ends.peers.insert(gateway.to_owned(), peer);
        }
        Ok(self.ends.peers.get_mut(gateway).expect("started"))
    }

    /// Drops the client of `gateway` and then looks at its lines, so a line it writes in its own drop is listed.
    fn retire(&mut self, gateway: &str) -> Option<Arc<Seen>> {
        let peer = self.ends.peers.remove(gateway)?;
        let (seen, accounted) = (Arc::clone(&peer.seen.0), peer.accounted);
        drop(peer);
        if seen.lines() != accounted {
            let case = self.opens;
            (self.routes.left).push(format!(
                "the client of gateway {gateway} in case {case}: a line written outside any step"
            ));
        }
        Some(seen)
    }

    fn retire_open(&mut self) {
        let gateways: Vec<String> = self.ends.peers.keys().cloned().collect();
        for gateway in gateways {
            self.retire(&gateway);
        }
    }

    /// Runs `call` on the client of `gateway` for the step just routed, of `route` and the case's request id `id`,
    /// and checks the lines the client wrote for it. An answer the client delivered gets the case's id back where
    /// the client paired it; the inner `Err` names the client's own outcome where it delivered no answer. An answer
    /// that the client read from a line of [`decoys`] fails the step; `asked` is that of [`Seen::not_a_decoy`]. A failure
    /// that ended the far end by then is the step's failure.
    fn step<A: Echoes + Serialize>(
        &mut self,
        gateway: &str,
        via: Via,
        id: &str,
        asked: Option<&str>,
        call: impl FnOnce(&mut C) -> Result<A, &'static str>,
    ) -> Result<Result<A, &'static str>, ProviderError> {
        let peer = self.peer(gateway)?;
        let seen = Arc::clone(&peer.seen.0);
        let ahead = seen.lines();
        let outside = ahead != peer.accounted;
        let delivered = call(&mut peer.client);
        let (after, last, unended) = held(&seen.written).clone();
        peer.accounted = (after, unended);
        let failure = held(&seen.failure).take();
        let wrote = after - ahead.0;
        let began = unended > if wrote > 0 { 0 } else { ahead.1 };
        let written = last.filter(|_| wrote > 0);
        if outside {
            self.routes
                .list("the client wrote a line outside any step, ahead of this one");
        }
        self.routes.check(&via, wrote, began, delivered.is_err());
        if let Some(failure) = failure {
            return Err(failure);
        }
        match delivered {
            Ok(mut answer) => {
                let own = answer.id().take();
                let read = || serde_json::to_string(&answer).unwrap_or_default();
                seen.not_a_decoy(read, asked, "through the client: the client")?;
                *answer.id() = own;
                restore(&mut answer, &via, written.as_deref(), id)?;
                Ok(Ok(answer))
            }
            Err(outcome) => Ok(Err(outcome)),
        }
    }
}

impl<P: Provider + Send + 'static, C: CaseClient + 'static> Provider for ThroughClient<P, C> {
    fn build_identity(&self) -> String {
        held(&self.inner).build_identity()
    }

    fn program(&self) -> Option<String> {
        held(&self.inner).program()
    }

    fn answered_in_place(&self) -> usize {
        held(&self.inner).answered_in_place()
    }

    fn passed_over(&self) -> Vec<String> {
        held(&self.inner).passed_over()
    }

    fn binds(&mut self) -> Option<Vec<(BindRequest, BindBody)>> {
        binds_of(&self.binds, &self.inner)
    }

    fn advises(&self, rule: Variation) -> Option<Box<dyn Provider>> {
        let vary = advised(&self.vary, rule)?;
        let make = Rc::clone(&self.make);
        let peer = ThroughClient::new(ScriptedProvider::new(), move |from, to| make(from, to));
        Some(Box::new(peer.varied(&vary)))
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.retire_open();
        self.raw.clear();
        self.opens += 1;
        held(&self.inner).open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        held(&self.inner).seed(statement)
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        held(&self.inner).set_store(state)
    }

    fn bind(
        &mut self,
        gateway: &str,
        request: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        let id = &request.request.request_id;
        let line = request.line();
        let via = (self.routes).routed(self.opens, "bind", &line, &request.extra, id);
        let Some(via) = via else {
            self.raw.insert(gateway.to_owned());
            return held(&self.inner).bind(gateway, request);
        };
        let (mut typed, wait) = (request.request.clone(), held(&self.inner).bind_wait());
        typed.request_id.clear();
        let call = |client: &mut C| match client.bind(typed, wait) {
            BindReply::Answer(answer) => Ok(answer),
            BindReply::UnofferedVersion => Err("an unoffered version"),
            BindReply::NoAnswer => Err("no answer"),
            BindReply::Unavailable => Err("the gateway had ended"),
        };
        self.step(gateway, via, id, None, call)?.map_err(|outcome| {
            ProviderError(format!(
                "Bind through the client: the client's own outcome, {outcome}"
            ))
        })
    }

    fn find(
        &mut self,
        gateway: &str,
        request: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        let id = &request.request.request_id;
        let line = request.line();
        let via = (self.routes).routed(self.opens, "find", &line, &request.extra, id);
        let Some(via) = via else {
            self.raw.insert(gateway.to_owned());
            return held(&self.inner).find(gateway, request);
        };
        let mut typed = request.request.clone();
        typed.request_id.clear();
        let call = |client: &mut C| delivered(client.find(typed));
        let answer = self.step(gateway, via, id, None, call)?;
        Ok(answer.unwrap_or_else(|_| {
            self.routes.unavailable += 1;
            let unavailable = |source: &String| SourceReport {
                source: source.clone(),
                coverage: Coverage::Unavailable,
            };
            FindAnswer {
                request_id: Some(id.clone()),
                body: FindBody::Found {
                    results: Vec::new(),
                    sources: request.request.sources.iter().map(unavailable).collect(),
                },
            }
        }))
    }

    fn read(
        &mut self,
        gateway: &str,
        request: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        let id = &request.request.request_id;
        let line = request.line();
        let via = (self.routes).routed(self.opens, "read", &line, &request.extra, id);
        let Some(via) = via else {
            self.raw.insert(gateway.to_owned());
            return held(&self.inner).read(gateway, request);
        };
        let mut typed = request.request.clone();
        typed.request_id.clear();
        let call = |client: &mut C| delivered(client.read(typed));
        let asked = asked_pair(&request.request, &self.vary);
        let answer = self.step(gateway, via, id, asked.as_deref(), call)?;
        Ok(answer.unwrap_or_else(|_| {
            self.routes.unavailable += 1;
            ReadAnswer {
                request_id: Some(id.clone()),
                body: ReadBody::Answered(ReadOutcome::Unavailable),
            }
        }))
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        let seen = self.retire(gateway);
        let mut inner = held(&self.inner);
        let reached =
            self.raw.remove(gateway) | seen.is_some_and(|seen| seen.called.load(Ordering::SeqCst));
        if reached {
            inner.close(gateway)
        } else {
            Ok(())
        }
    }

    fn bind_wait(&self) -> Duration {
        held(&self.inner).bind_wait()
    }
}

/// The names of the cases whose results differ between `direct`, a run at the provider interface, and `through`,
/// a run of the same cases through a client.
pub fn comparison(direct: &Report, through: &Report) -> Vec<String> {
    fn at(report: &Report, place: usize) -> Option<(&CaseReport, usize)> {
        let case = report.cases.get(place)?;
        let listed = report.listed_but_not_served.iter();
        Some((case, listed.filter(|entry| entry.case == case.name).count()))
    }
    let mut differ: Vec<String> = Vec::new();
    for place in 0..direct.cases.len().max(through.cases.len()) {
        let (one, other) = (at(direct, place), at(through, place));
        if one != other {
            for (case, _) in one.into_iter().chain(other) {
                if !differ.contains(&case.name) {
                    differ.push(case.name.clone());
                }
            }
        }
    }
    differ
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;
    use std::sync::atomic::Ordering;
    use std::sync::mpsc::channel;
    use std::time::Duration;

    use portable_contract::{
        BindAnswer, CaptureAnswer, FindAnswer, MAX_LINE_BYTES, ReadAnswer, Request, WriteAnswer,
        decode_answer, decode_request,
    };
    use serde::{Serialize, de::DeserializeOwned};

    use super::{
        ASKED_PAIR, Echoes, Seen, Variation, asked_pair, carried, held, sent_capture, serve, varied,
    };
    use crate::{Provider as _, ProviderError, ScriptedProvider, StoreState};

    /// A far end of version 1 refuses a well-formed `reach`, and an `end`, with its request id and serves the next line, while another gateway's
    /// call holds the wrapped provider, here the test's own guard. It counts none of the lines as one the provider took: a
    /// far end that took the provider for a `reach` answers nothing in time, and one that counted it would have a close
    /// reach a provider that saw no line. The close tests of `tests/through_program.rs` show that a Bind counts.
    #[test]
    fn the_far_end_refuses_a_reach_and_an_end_by_itself_and_serves_the_next_line() {
        let lines = br#"{"reach":{"request_id":"h-1","handle":"h","sources":[{"source":"team","workspace":"w"}]}}
{"end":{"request_id":"h-2","handle":"h"}}
{"write":{"request_id":"h-3","handle":"h","source":"memory","write_id":"w","deadline_ms":9,"retire":{"key":"k","revision":0}}}
{"capture":{"request_id":"h-4","handle":"h","deadline_ms":9,"offer":{"parts":[{"id":"p","by":"user","text":"t"}]}}}
{"read":{"request_id":"r-2"}}
"#;
        let (inner, seen) = (Mutex::new(ScriptedProvider::new()), Seen::default());
        let (sender, answered) = channel();
        let answers = std::thread::scope(|scope| {
            let provider = held(&inner);
            scope.spawn(|| {
                let mut answers = Vec::new();
                serve(&inner, "g", &lines[..], &mut answers, &seen, &[], 1);
                let _ = sender.send(answers);
            });
            let answers = answered.recv_timeout(Duration::from_secs(10));
            drop(provider);
            answers
        });
        let answers = answers.expect("the far end answers while the provider is held");
        assert_eq!(
            String::from_utf8(answers).expect("text"),
            "{\"refusal\":\"malformed_request\",\"request_id\":\"h-1\"}\n\
             {\"refusal\":\"malformed_request\",\"request_id\":\"h-2\"}\n\
             {\"refusal\":\"malformed_request\",\"request_id\":\"h-3\"}\n\
             {\"refusal\":\"malformed_request\",\"request_id\":\"h-4\"}\n\
             {\"refusal\":\"malformed_request\",\"request_id\":\"r-2\"}\n"
        );
        assert!(!seen.called.load(Ordering::SeqCst));
    }

    /// The lines of [`Variation::Discarded`], written by hand.
    const DISCARDED: &[u8] = b"{\"refusal\":\"malformed_request\"}\n{\"request_id\":\"\",\"refusal\":\"malformed_request\"}\n{}\n[]\n\xff\nvaried\n\n";

    /// A far end of version 2 hands each of its four requests on, and writes its answer as it writes one of version 1:
    /// under [`Variation::Discarded`] behind the seven lines that a client discards, and under the three variations with
    /// lines of their own behind none. Rejects a far end that writes the new answers past the variations.
    #[test]
    fn a_far_end_of_version_2_varies_the_answers_to_its_requests() {
        for (request, id) in [
            (
                r#"{"reach":{"request_id":"h-1","handle":"h","sources":[{"source":"team","workspace":"w"}]}}"#,
                "h-1",
            ),
            (r#"{"end":{"request_id":"h-2","handle":"h"}}"#, "h-2"),
            (
                r#"{"write":{"request_id":"h-3","handle":"h","source":"memory","write_id":"w","deadline_ms":9,"retire":{"key":"k","revision":0}}}"#,
                "h-3",
            ),
            (
                r#"{"capture":{"request_id":"h-4","handle":"h","deadline_ms":9,"work":{}}}"#,
                "h-4",
            ),
        ] {
            let line = format!("{request}\n");
            let denied = format!("{{\"outcome\":\"denied\",\"request_id\":\"{id}\"}}\n");
            for (vary, ahead) in [
                (Variation::Discarded, DISCARDED),
                (Variation::Unreadable, b""),
                (Variation::OutOfBounds, b""),
                (Variation::Unfit, b""),
            ] {
                let provider = Mutex::new(ScriptedProvider::both_versions());
                let (seen, mut answers) = (Seen::default(), Vec::new());
                serve(
                    &provider,
                    "g",
                    line.as_bytes(),
                    &mut answers,
                    &seen,
                    &[vary],
                    2,
                );
                assert!(
                    answers == [ahead, denied.as_bytes()].concat(),
                    "{id}: {vary:?}"
                );
            }
        }
    }

    /// An answer that holds what version 2 alone defines reads as itself under every variation at once, and
    /// [`Variation::Words`] leaves the word of a retention class as sent, by the line's own text, since an unknown one
    /// would read as `durable` too.
    #[test]
    fn an_answer_of_version_2_reads_as_itself_under_every_variation() {
        fn reads<A: portable_contract::Answer + PartialEq + std::fmt::Debug>(line: &str) {
            let lines = varied(line.as_bytes().to_vec(), Variation::ALL);
            let last = lines.split(|&byte| byte == b'\n').rev().nth(1);
            let sent = decode_answer::<A>(line.as_bytes()).expect("an answer");
            assert_eq!(decode_answer(last.expect("the varied line")), Some(sent));
        }
        let bind = r#"{"request_id":"b","version":2,"handle":"h","capabilities":[{"source":"memory","operations":["find"],"retention":"durable"}],"scope":{"workspace":"w","principal":"p"},"unsupported":[{"operation":"capture","reason":"needs_inference"}]}"#;
        reads::<BindAnswer>(bind);
        reads::<WriteAnswer>(
            r#"{"request_id":"w","outcome":"written","key":"k \"1\"","revision":7}"#,
        );
        reads::<CaptureAnswer>(
            r#"{"request_id":"c","outcome":"work","work_id":"l-1","system":"s","prompt":"a \"kite\"\n","max_output_tokens":4096,"lease_ms":60000}"#,
        );
        let words = varied(bind.as_bytes().to_vec(), &[Variation::Words]);
        let words = String::from_utf8(words).expect("text");
        assert!(words.contains(r#""retention":"durable""#), "{words}");
    }

    /// A binding past the far end's highest version is its own failure only where the answer binds the pending Bind: one
    /// under another id or none binds nothing, and one outside the offer is the client's to judge.
    #[test]
    fn a_far_end_fails_a_version_past_its_highest_in_the_answer_to_its_bind_alone() {
        let bind = r#"{"bind":{"request_id":"b-1","versions":[1,2,3],"workspace":"w","principal":"p","host_session":"s","sources":["memory"],"operations":["find"]}}"#;
        let Ok(Request::Bind(bind)) = decode_request(bind.as_bytes()) else {
            panic!("a Bind");
        };
        for (id, version, highest, fails) in [
            (Some("b-1"), 2, 1, true),
            (Some("b-1"), 3, 2, true),
            (Some("b-1"), 2, 2, false),
            (Some("b-1"), 9, 2, false),
            (Some("other"), 3, 2, false),
            (None, 2, 1, false),
        ] {
            let line = format!(
                r#"{{"request_id":"b-1","version":{version},"handle":"h","capabilities":[],"scope":{{"workspace":"w","principal":"p"}}}}"#
            );
            let mut answer = decode_answer::<BindAnswer>(line.as_bytes()).expect("an answer");
            answer.request_id = id.map(str::to_owned);
            let seen = Seen::default();
            let carried = carried(answer.clone(), &bind, highest, &seen);
            assert_eq!(carried.is_err(), fails, "{id:?} at {version}");
            let kept = (id, version) == (Some("b-1"), 2) && !fails;
            let bound = seen.bound.load(Ordering::SeqCst);
            assert_eq!(bound, if kept { version } else { 0 }, "{id:?} at {version}");
            assert!(fails || carried == Ok(answer), "{id:?} at {version}");
        }
    }

    /// The provider's request of a decoded `capture` holds what the program's line held, in each form.
    #[test]
    fn a_capture_is_handed_on_as_it_was_decoded() {
        for (deadline_ms, form) in [
            (
                9,
                r#""offer":{"parts":[{"id":"p","by":"tool","text":"t"}]}"#,
            ),
            (2500, r#""work":{}"#),
            (5000, r#""result":{"work_id":"l-1","output":"[]"}"#),
        ] {
            let line = format!(
                r#"{{"capture":{{"request_id":"c-1","handle":"h","deadline_ms":{deadline_ms},{form}}}}}"#
            );
            let Ok(Request::Capture(request)) = decode_request(line.as_bytes()) else {
                panic!("a `capture`: {line}");
            };
            let sent = sent_capture(request.clone());
            assert_eq!(sent.deadline_ms, deadline_ms);
            assert_eq!(decode_request(&sent.line()), Ok(Request::Capture(request)));
        }
    }

    /// A line that the far end reads behind its gateway's retirement reaches no provider and is not counted as one the
    /// provider took, so the close behind the retirement leaves the wrapped provider alone. Ahead of the retirement the
    /// provider answers the same line, a Read on a gateway that no Bind bound, and the line is counted. A far end that
    /// counted a line before it weighed the retirement would count both.
    #[test]
    fn a_line_behind_the_retirement_reaches_no_provider_and_is_not_counted() {
        let line = br#"{"read":{"request_id":"r-1","handle":"h","source":"memory","key":"k","revision":0,"deadline_ms":10}}
"#;
        for retired in [false, true] {
            let (inner, seen) = (Mutex::new(ScriptedProvider::new()), Seen::default());
            seen.retired.store(retired, Ordering::SeqCst);
            let mut answers = Vec::new();
            serve(&inner, "g", &line[..], &mut answers, &seen, &[], 1);
            let denied = "{\"request_id\":\"r-1\",\"outcome\":\"denied\"}\n";
            let expected = if retired { "" } else { denied };
            assert_eq!(String::from_utf8(answers).expect("text"), expected);
            assert_eq!(seen.called.load(Ordering::SeqCst), !retired);
        }
    }

    /// Each variation alone writes the line worked by hand from `sent`, whose tokens `tokens` lists by their names:
    /// a far end that leaves one out, in a nested object or list or for one of the three words, fails at its entry.
    /// A line goes out varied at the line bound and as sent one byte past it, and reads as itself under all of them.
    /// `ALL` holds the ten variations named here by hand, each once: a list that leaves one out holds no client to it
    /// in a run under all.
    #[test]
    fn each_variation_writes_its_line_and_a_line_with_escapes_keeps_its_reading() {
        use Variation::{
            Discarded, Entries, Escapes, Members, Order, OutOfBounds, Space, Unfit, Unreadable,
            Words,
        };
        let all = [
            Order,
            Space,
            Escapes,
            Members,
            Words,
            Entries,
            Discarded,
            Unreadable,
            OutOfBounds,
            Unfit,
        ];
        assert_eq!(Variation::ALL, all);
        let sent = br#"{"sources":[{"source":"stale","outcome":"unavailable","freshness":"stale"}],"label":"disputed","capabilities":[{"source":"m","operations":["find"]}]}"#;
        let tokens = r#"{ "capabilities" : [ { "operations" : [ "find" ] , "source" : "m" } ] , "label" : "disputed" , "sources" : [ { "freshness" : "stale" , "outcome" : "unavailable" , "source" : "stale" } ] }"#;
        let ordered = tokens.replace(' ', "");
        let spaced = format!(" \t\r{} \t\r", tokens.replace(' ', " \t\r \t\r"));
        let escaped = r#"{"\u0063a\u0070a\u0062i\u006Ci\u0074i\u0065s":[{"\u006Fp\u0065r\u0061t\u0069o\u006Es":["\u0066i\u006Ed"],"\u0073o\u0075r\u0063e":"\u006D"}],"\u006Ca\u0062e\u006C":"\u0064i\u0073p\u0075t\u0065d","\u0073o\u0075r\u0063e\u0073":[{"\u0066r\u0065s\u0068n\u0065s\u0073":"\u0073t\u0061l\u0065","\u006Fu\u0074c\u006Fm\u0065":"\u0075n\u0061v\u0061i\u006Ca\u0062l\u0065","\u0073o\u0075r\u0063e":"\u0073t\u0061l\u0065"}]}"#;
        let members = r#"{"varied_ahead":["\ud800",1e400,{"refusal":"varied","refusal":"varied"}],"capabilities":[{"varied_ahead":["\ud800",1e400,{"refusal":"varied","refusal":"varied"}],"operations":["find"],"source":"m","varied_behind":{"request_id":"varied","refusal":"varied"}}],"label":"disputed","sources":[{"varied_ahead":["\ud800",1e400,{"refusal":"varied","refusal":"varied"}],"freshness":"stale","outcome":"unavailable","source":"stale","varied_behind":{"request_id":"varied","refusal":"varied"}}],"varied_behind":{"request_id":"varied","refusal":"varied"}}"#;
        let words = r#"{"capabilities":[{"operations":["find"],"source":"m"}],"label":"varied_word","sources":[{"freshness":"varied_word","outcome":"varied_word","source":"stale"}]}"#;
        let entries = r#"{"capabilities":[{"operations":["find","varied_word",7,{"source":"varied"}],"source":"m"},"varied_word",7,{"source":"varied"}],"label":"disputed","sources":[{"freshness":"stale","outcome":"unavailable","source":"stale"}]}"#;
        let written = [&ordered, &spaced, escaped, members, words, entries];
        let behind = Variation::ALL[7..].iter().map(|one| (one, &*ordered));
        for (one, written) in Variation::ALL.iter().zip(written).chain(behind) {
            let line = varied(sent.to_vec(), &[*one]);
            assert!(line == format!("{written}\n").into_bytes(), "{one:?}");
        }
        // Version 2 alone has the entry that is a capability but for its source, in a list of either kind.
        for (version, later) in [
            (1, ""),
            (2, r#",{"source":"Varied","operations":["find"]}"#),
        ] {
            let sent = format!(
                r#"{{"version":{version},"capabilities":[{{"source":"m","operations":["find"]}}]}}"#
            );
            let list = format!(r#""varied_word",7,{{"source":"varied"}}{later}"#);
            let written = format!(
                "{{\"capabilities\":[{{\"operations\":[\"find\",{list}],\"source\":\"m\"}},{list}],\"version\":{version}}}\n"
            );
            assert!(varied(sent.into_bytes(), &[Entries]) == written.into_bytes());
        }
        let behind_them = [DISCARDED, ordered.as_bytes(), b"\n"].concat();
        assert!(varied(sent.to_vec(), &[Variation::Discarded]) == behind_them);
        let lines = DISCARDED.split(|&byte| byte == b'\n');
        let mut ids = lines.filter_map(|line| decode_answer::<ReadAnswer>(line)?.request_id);
        assert!(ids.all(|id| id.is_empty()), "an id a request may hold");
        let padded = |pad: usize| format!("{{\"pad\":\"{}\"}}\n", "-".repeat(pad)).into_bytes();
        let room = MAX_LINE_BYTES - varied(padded(0), &[Variation::Space]).len();
        assert!(varied(padded(room), &[Variation::Space]).len() == MAX_LINE_BYTES);
        assert!(varied(padded(room + 1), &[Variation::Space]) == padded(room + 1));
        let odd = serde_json::json!("a\\u0041 \\n \"q\" \u{1} \u{7f} \u{e9} \u{1F600} 9\\");
        let line =
            format!(r#"{{"request_id":{odd},"outcome":"changed","key":{odd},"revision":7}}"#);
        let lines = varied(line.clone().into_bytes(), Variation::ALL);
        let last = lines.split(|&byte| byte == b'\n').rev().nth(1);
        let read = decode_answer::<ReadAnswer>(line.as_bytes()).expect("an answer of Read");
        assert_eq!(decode_answer(last.expect("the varied line")), Some(read));
    }

    /// `line` as the derived read of an answer's type writes it again, which holds no bound and no request, or as it
    /// stands where no type reads it.
    fn as_read(line: &str) -> String {
        fn json<T: Echoes + Serialize + DeserializeOwned>(line: &str) -> Option<String> {
            let mut answer: T = serde_json::from_str(line).ok()?;
            *answer.id() = None;
            serde_json::to_string(&answer).ok()
        }
        json::<BindAnswer>(line)
            .or_else(|| json::<FindAnswer>(line))
            .or_else(|| json::<ReadAnswer>(line))
            .unwrap_or_else(|| line.to_owned())
    }

    /// The lines that the far end wrote for `request` under `vary` ahead of the true answer, that answer, and what the
    /// far end keeps, of a far end that carries `version` and has bound its gateway at it.
    fn far_end(request: &str, vary: Variation, version: u32) -> (Vec<String>, String, Seen) {
        let mut provider = match version {
            1 => ScriptedProvider::new(),
            _ => ScriptedProvider::both_versions(),
        };
        provider.open(None).expect("the provider opens");
        let (provider, mut answers) = (Mutex::new(provider), Vec::new());
        let (line, seen) = (format!("{request}\n"), Seen::default());
        // A Bind's own answer names the version.
        let bound = if request.starts_with("{\"bind") {
            0
        } else {
            version
        };
        seen.bound.store(bound, Ordering::SeqCst);
        serve(
            &provider,
            "g",
            line.as_bytes(),
            &mut answers,
            &seen,
            &[vary],
            version,
        );
        let sent = String::from_utf8(answers).expect("UTF-8 lines");
        let mut ahead: Vec<String> = sent.lines().map(str::to_owned).collect();
        let last = ahead.pop().expect("the true answer");
        (ahead, last, seen)
    }

    /// The far end sends the lines worked by hand here ahead of its one true answer, each under the pending id: for
    /// Finds of one source at a limit of 1 and of 4, of two at 2 and of three at 3, one of them the name that stands
    /// for a source not asked; a Read of `k-1` at revision 4, and one whose id holds the capitals of the rows and whose
    /// key holds them beside a quote, a backslash and a control character; and Binds that offer version 1 behind
    /// another version, version 2 alone, and neither; a gateway bound at version 1 sends no line of `OutOfBounds` or
    /// `Unfit`. Rejects a far end that leaves a line out, breaks another rule by it, writes it
    /// under another id or behind the answer, writes it under another variation, reads the request's own text as a
    /// row's, or writes or compares a key in another form than JSON's. An answer read from one line is told by that
    /// line's fault and by no other's, and the true one by none.
    #[test]
    fn each_line_ahead_of_an_answer_is_the_one_worked_by_hand_under_the_pending_id() {
        let find = |sources: &str, limit: u32| {
            format!(
                r#"{{"find":{{"request_id":"q\"1","handle":"h","query":"q","sources":{sources},"limit":{limit},"deadline_ms":500}}}}"#
            )
        };
        let bind = |versions: &str| {
            format!(
                r#"{{"bind":{{"request_id":"q\"1","versions":{versions},"workspace":"w","principal":"p","host_session":"s","sources":["memory"],"operations":["find"]}}}}"#
            )
        };
        let one = find(r#"["memory"]"#, 1);
        let two = find(r#"["memory","notes"]"#, 2);
        let three = find(r#"["memory","varied","notes"]"#, 3);
        let four = find(r#"["memory"]"#, 4);
        let read = r#"{"read":{"request_id":"q\"1","handle":"h","source":"memory","key":"k-1","revision":4,"deadline_ms":500}}"#.to_owned();
        let capitals = r#"{"read":{"request_id":"RETURNED-1","handle":"h","source":"memory","key":"MARK \"KEY\" TURNED\\\u0001","revision":4,"deadline_ms":500}}"#.to_owned();
        let (first, last) = (bind("[9,1,4]"), bind("[2]"));
        let without = bind("[9,4]");
        let unmarked = [
            (
                r#""results":[{"source":"memory","key":"","#,
                "results[0].key, of no byte",
            ),
            (r#""outcome":"changed","key":"","#, "key, of no byte"),
            (r#""key":"k-1","revision":4"#, ASKED_PAIR),
            (
                r#""key":"MARK \"KEY\" TURNED\\\u0001","revision":4"#,
                ASKED_PAIR,
            ),
        ];
        let filled = |line: &str, hyphens: usize| line.replace('@', &"-".repeat(hyphens));
        let own = |lines: &[&str]| {
            lines
                .iter()
                .map(|&line| line.to_owned())
                .collect::<Vec<_>>()
        };
        let of_memory =
            r#""sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}"#;
        let of_both = r#""sources":[{"source":"memory","outcome":"complete","freshness":"current"},{"source":"notes","outcome":"complete","freshness":"current"}]}"#;
        let of_three = r#""sources":[{"source":"memory","outcome":"complete","freshness":"current"},{"source":"varied","outcome":"complete","freshness":"current"},{"source":"notes","outcome":"complete","freshness":"current"}]}"#;
        let rows = [
            (&two, Variation::Unreadable, of_both, own(&[
                r#"{"request_id":"q\"1","results":[{"source":"memory","key":"varied results[0].key, held twice","key":"varied results[0].key, held twice","revision":1}],SOURCES"#,
                r#"{"request_id":"q\"1","results":[{"source":"memory","key":"varied results[0].key, with the escape of a lone surrogate\ud800","revision":1}],SOURCES"#,
                r#"{"request_id":"q\"1","results":[{"source":"memory","key":"varied results[0].revision, written `1.0`","revision":1.0}],SOURCES"#,
            ])),
            (&two, Variation::OutOfBounds, of_both, vec![
                r#"{"request_id":"q\"1","results":[{"source":"memory","key":"","revision":1}],SOURCES"#.to_owned(),
                filled(r#"{"request_id":"q\"1","results":[{"source":"memory","key":"varied_2","revision":1},{"source":"memory","key":"varied results[1].key, of 513 bytes@","revision":1}],SOURCES"#, 478),
                r#"{"request_id":"q\"1","results":[{"source":"memory","key":"varied_2","revision":1},{"source":"memory","key":"varied results[1].revision, of 2^53","revision":9007199254740992}],SOURCES"#.to_owned(),
            ]),
            (&one, Variation::OutOfBounds, of_memory, vec![
                r#"{"request_id":"q\"1","results":[{"source":"memory","key":"","revision":1}],SOURCES"#.to_owned(),
                filled(r#"{"request_id":"q\"1","results":[{"source":"memory","key":"varied results[0].key, of 513 bytes@","revision":1}],SOURCES"#, 478),
                r#"{"request_id":"q\"1","results":[{"source":"memory","key":"varied results[0].revision, of 2^53","revision":9007199254740992}],SOURCES"#.to_owned(),
            ]),
            (&one, Variation::Unfit, of_memory, own(&[
                r#"{"request_id":"q\"1","results":[{"source":"memory","key":"varied results, one more than the limit 0","revision":1},{"source":"memory","key":"varied results, one more than the limit 1","revision":1}],SOURCES"#,
                r#"{"request_id":"q\"1","results":[{"source":"varied","key":"varied results[0].source, which the Find did not ask","revision":1}],SOURCES"#,
                r#"{"request_id":"q\"1","results":[{"source":"memory","key":"varied sources, with the last report left out","revision":1}],"sources":[]}"#,
                r#"{"request_id":"q\"1","results":[{"source":"memory","key":"varied sources, with two reports of a source","revision":1}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"},{"source":"memory","outcome":"complete","freshness":"current"}]}"#,
                r#"{"request_id":"q\"1","results":[{"source":"memory","key":"varied sources, with one more, of a source not asked","revision":1}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"},{"source":"varied","outcome":"denied"}]}"#,
                r#"{"request_id":"q\"1","results":[{"source":"memory","key":"varied sources[0].source, which the Find did not ask","revision":1}],"sources":[{"source":"varied","outcome":"denied"}]}"#,
                r#"{"request_id":"q\"1","results":[{"source":"memory","key":"varied sources[0].outcome, `denied` beside a result","revision":1}],"sources":[{"source":"memory","outcome":"denied"}]}"#,
                r#"{"request_id":"q\"1","results":[{"source":"memory","key":"varied sources[0].outcome, `unavailable` beside a result","revision":1}],"sources":[{"source":"memory","outcome":"unavailable"}]}"#,
            ])),
            (&two, Variation::Unfit, of_both, own(&[
                r#"{"request_id":"q\"1","results":[{"source":"memory","key":"varied results, one more than the limit 0","revision":1},{"source":"memory","key":"varied results, one more than the limit 1","revision":1},{"source":"memory","key":"varied results, one more than the limit 2","revision":1}],SOURCES"#,
                r#"{"request_id":"q\"1","results":[{"source":"memory","key":"varied_2","revision":1},{"source":"varied","key":"varied results[1].source, which the Find did not ask","revision":1}],SOURCES"#,
                r#"{"request_id":"q\"1","results":[{"source":"memory","key":"varied results[1].key, a record named twice","revision":1},{"source":"memory","key":"varied results[1].key, a record named twice","revision":2}],SOURCES"#,
                r#"{"request_id":"q\"1","results":[{"source":"memory","key":"varied sources, with the last report left out","revision":1}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}"#,
                r#"{"request_id":"q\"1","results":[{"source":"memory","key":"varied sources, with two reports of a source","revision":1}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"},{"source":"notes","outcome":"complete","freshness":"current"},{"source":"memory","outcome":"complete","freshness":"current"}]}"#,
                r#"{"request_id":"q\"1","results":[{"source":"memory","key":"varied sources, with one more, of a source not asked","revision":1}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"},{"source":"notes","outcome":"complete","freshness":"current"},{"source":"varied","outcome":"denied"}]}"#,
                r#"{"request_id":"q\"1","results":[{"source":"memory","key":"varied sources[1].source, which the Find did not ask","revision":1}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"},{"source":"varied","outcome":"denied"}]}"#,
                r#"{"request_id":"q\"1","results":[{"source":"memory","key":"varied sources, in another order than asked","revision":1}],"sources":[{"source":"notes","outcome":"complete","freshness":"current"},{"source":"memory","outcome":"complete","freshness":"current"}]}"#,
                r#"{"request_id":"q\"1","results":[{"source":"memory","key":"varied sources[0].outcome, `denied` beside a result","revision":1}],"sources":[{"source":"memory","outcome":"denied"},{"source":"notes","outcome":"complete","freshness":"current"}]}"#,
                r#"{"request_id":"q\"1","results":[{"source":"notes","key":"varied sources[1].outcome, `unavailable` beside a result","revision":1}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"},{"source":"notes","outcome":"unavailable"}]}"#,
            ])),
            (&three, Variation::Unfit, of_three, own(&[
                r#"{"request_id":"q\"1","results":[{"source":"memory","key":"varied results, one more than the limit 0","revision":1},{"source":"memory","key":"varied results, one more than the limit 1","revision":1},{"source":"memory","key":"varied results, one more than the limit 2","revision":1},{"source":"memory","key":"varied results, one more than the limit 3","revision":1}],SOURCES"#,
                r#"{"request_id":"q\"1","results":[{"source":"memory","key":"varied_2","revision":1},{"source":"varied_","key":"varied results[1].source, which the Find did not ask","revision":1}],SOURCES"#,
                r#"{"request_id":"q\"1","results":[{"source":"memory","key":"varied results[2].key, a record named twice","revision":1},{"source":"memory","key":"varied_3","revision":1},{"source":"memory","key":"varied results[2].key, a record named twice","revision":2}],SOURCES"#,
                r#"{"request_id":"q\"1","results":[{"source":"memory","key":"varied sources, with the last report left out","revision":1}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"},{"source":"varied","outcome":"complete","freshness":"current"}]}"#,
                r#"{"request_id":"q\"1","results":[{"source":"memory","key":"varied sources, with two reports of a source","revision":1}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"},{"source":"varied","outcome":"complete","freshness":"current"},{"source":"notes","outcome":"complete","freshness":"current"},{"source":"memory","outcome":"complete","freshness":"current"}]}"#,
                r#"{"request_id":"q\"1","results":[{"source":"memory","key":"varied sources, with one more, of a source not asked","revision":1}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"},{"source":"varied","outcome":"complete","freshness":"current"},{"source":"notes","outcome":"complete","freshness":"current"},{"source":"varied_","outcome":"denied"}]}"#,
                r#"{"request_id":"q\"1","results":[{"source":"memory","key":"varied sources[2].source, which the Find did not ask","revision":1}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"},{"source":"varied","outcome":"complete","freshness":"current"},{"source":"varied_","outcome":"denied"}]}"#,
                r#"{"request_id":"q\"1","results":[{"source":"memory","key":"varied sources, in another order than asked","revision":1}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"},{"source":"notes","outcome":"complete","freshness":"current"},{"source":"varied","outcome":"complete","freshness":"current"}]}"#,
                r#"{"request_id":"q\"1","results":[{"source":"memory","key":"varied sources[0].outcome, `denied` beside a result","revision":1}],"sources":[{"source":"memory","outcome":"denied"},{"source":"varied","outcome":"complete","freshness":"current"},{"source":"notes","outcome":"complete","freshness":"current"}]}"#,
                r#"{"request_id":"q\"1","results":[{"source":"notes","key":"varied sources[2].outcome, `unavailable` beside a result","revision":1}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"},{"source":"varied","outcome":"complete","freshness":"current"},{"source":"notes","outcome":"unavailable"}]}"#,
            ])),
            (&read, Variation::Unreadable, "", own(&[
                r#"{"request_id":"q\"1","outcome":"changed","key":"varied key, held twice","key":"varied key, held twice","revision":1}"#,
                r#"{"request_id":"q\"1","outcome":"changed","key":"varied key, with the escape of a lone surrogate\ud800","revision":1}"#,
                r#"{"request_id":"q\"1","outcome":"changed","key":"varied revision, written `1.0`","revision":1.0}"#,
                r#"{"request_id":"q\"1","outcome":"changed","key":"varied content.summary, held twice beside `changed`","revision":1,"content":{"summary":"s","summary":"s"}}"#,
            ])),
            (&read, Variation::OutOfBounds, "", vec![
                r#"{"request_id":"q\"1","outcome":"changed","key":"","revision":1}"#.to_owned(),
                filled(r#"{"request_id":"q\"1","outcome":"changed","key":"varied key, of 513 bytes@","revision":1}"#, 489),
                r#"{"request_id":"q\"1","outcome":"changed","key":"varied revision, of 2^53","revision":9007199254740992}"#.to_owned(),
                filled(r#"{"request_id":"q\"1","outcome":"content","revision":4,"content":{"category":"FACT","summary":"s","rationale":""},"provenance":{"source_kind":"varied provenance.source_kind, of 4,097 bytes@","lineage":"l","scope":"workspace"}}"#, 4052),
                filled(r#"{"request_id":"q\"1","outcome":"content","revision":4,"content":{"category":"FACT","summary":"s","rationale":""},"provenance":{"source_kind":"k","lineage":"varied provenance.lineage, of 4,097 bytes@","scope":"workspace"}}"#, 4056),
            ]),
            (&read, Variation::Unfit, "", own(&[
                r#"{"request_id":"q\"1","outcome":"content","revision":5,"content":{"category":"FACT","summary":"varied revision, of `content` at another than the one asked","rationale":""},"provenance":{"source_kind":"k","lineage":"l","scope":"workspace"}}"#,
                r#"{"request_id":"q\"1","outcome":"changed","key":"k-1","revision":4}"#,
            ])),
            (&capitals, Variation::Unfit, "", own(&[
                r#"{"request_id":"RETURNED-1","outcome":"content","revision":5,"content":{"category":"FACT","summary":"varied revision, of `content` at another than the one asked","rationale":""},"provenance":{"source_kind":"k","lineage":"l","scope":"workspace"}}"#,
                r#"{"request_id":"RETURNED-1","outcome":"changed","key":"MARK \"KEY\" TURNED\\\u0001","revision":4}"#,
            ])),
            (&first, Variation::Unreadable, "", own(&[
                r#"{"request_id":"q\"1","version":1,"handle":"varied handle, held twice","handle":"varied handle, held twice","capabilities":[],"scope":{"workspace":"w","principal":"p"}}"#,
                r#"{"request_id":"q\"1","version":1,"handle":"varied handle, with the escape of a lone surrogate\ud800","capabilities":[],"scope":{"workspace":"w","principal":"p"}}"#,
                r#"{"request_id":"q\"1","version":1.0,"handle":"varied version, written with a fraction","capabilities":[],"scope":{"workspace":"w","principal":"p"}}"#,
                r#"{"request_id":"q\"1","version":1,"handle":"varied capabilities[0].source, held twice in an entry that is dropped","capabilities":[{"source":"a","source":"a"}],"scope":{"workspace":"w","principal":"p"}}"#,
            ])),
            (&last, Variation::OutOfBounds, "", vec![
                r#"{"request_id":"q\"1","version":2,"handle":"","capabilities":[],"scope":{"workspace":"varied handle, of no byte","principal":"p"}}"#.to_owned(),
                filled(r#"{"request_id":"q\"1","version":2,"handle":"varied handle, of 129 bytes@","capabilities":[],"scope":{"workspace":"w","principal":"p"}}"#, 102),
                r#"{"request_id":"q\"1","version":2,"handle":"varied scope.workspace, of no byte","capabilities":[],"scope":{"workspace":"","principal":"p"}}"#.to_owned(),
                filled(r#"{"request_id":"q\"1","version":2,"handle":"h","capabilities":[],"scope":{"workspace":"varied scope.workspace, of 257 bytes@","principal":"p"}}"#, 221),
                r#"{"request_id":"q\"1","version":2,"handle":"varied scope.principal, of no byte","capabilities":[],"scope":{"workspace":"w","principal":""}}"#.to_owned(),
                filled(r#"{"request_id":"q\"1","version":2,"handle":"h","capabilities":[],"scope":{"workspace":"w","principal":"varied scope.principal, of 257 bytes@"}}"#, 221),
            ]),
            (&last, Variation::Unfit, "", vec![]),
            (&without, Variation::Unreadable, "", vec![]),
            (&without, Variation::OutOfBounds, "", vec![]),
            (&two, Variation::Order, of_both, vec![]),
        ];
        let under_both = (rows.iter()).flat_map(|row| [(row, 1), (row, 2)]);
        for (&(request, vary, reports, ref expected), version) in under_both {
            let (ahead, last, seen) = far_end(request, vary, version);
            let mut expected: Vec<String> = (expected.iter())
                .map(|line| line.replace("SOURCES", reports))
                .collect();
            // Under version 1 no such line is written, and none that a client hands on is told.
            let later = matches!(vary, Variation::OutOfBounds | Variation::Unfit);
            let untold = (version == 1 && later).then(|| std::mem::take(&mut expected));
            assert_eq!(ahead, expected, "{vary:?} of {request}");
            assert!(!last.contains("varied "), "{last}");
            let asked = match decode_request(request.as_bytes()) {
                Ok(Request::Read(read)) => asked_pair(&read, &[vary]),
                _ => None,
            };
            let told = |line: &str| {
                let told = seen.not_a_decoy(|| as_read(line), asked.as_deref(), "it");
                told.map_err(|ProviderError(said)| said)
            };
            let faults: Vec<_> = (held(&seen.decoys).iter())
                .map(|decoy| decoy.fault.clone())
                .collect();
            assert_eq!(
                faults.len(),
                ahead.len(),
                "one fault for each line of {request}"
            );
            for (line, fault) in ahead.iter().zip(&faults) {
                let by_hand = |(part, named): (&str, &str)| line.contains(part) && named == fault;
                let named = line.contains(&format!("\"varied {fault}"));
                assert!(
                    named || unmarked.into_iter().any(by_hand),
                    "{fault}: {line}"
                );
                let said = format!(
                    "it delivered an answer that the contract has it discard, for its {fault}"
                );
                assert_eq!(told(line), Err(said), "{line}");
            }
            for line in untold.iter().flatten().chain([&last]) {
                assert_eq!(told(line), Ok(()), "{line}");
            }
        }

        // At a limit of 4 the repeated record is neither first nor beside its first naming.
        let line = |keys: [&str; 4]| {
            let result = |key: &str, revision: u32| {
                format!(r#"{{"source":"memory","key":"{key}","revision":{revision}}}"#)
            };
            let [one, two, three, four] = keys;
            let results = [
                result(one, 1),
                result(two, 1),
                result(three, 1),
                result(four, 2),
            ]
            .join(",");
            format!(r#"{{"request_id":"q\"1","results":[{results}],{of_memory}"#)
        };
        let twice = "varied results[3].key, a record named twice";
        let (ahead, ..) = far_end(&four, Variation::Unfit, 2);
        assert_eq!(ahead[2], line(["varied_4", twice, "varied_3", twice]));

        // A Bind that offers both versions has the lines of the one that it is bound at.
        let (of_both, ..) = far_end(&bind("[1,2]"), Variation::OutOfBounds, 2);
        assert_eq!(of_both, far_end(&last, Variation::OutOfBounds, 2).0);

        // A Bind that is refused ahead of any binding has the lines of version 1.
        let mut lost = ScriptedProvider::new();
        lost.open(None).expect("the provider opens");
        (lost.set_store(&StoreState::Unavailable)).expect("the store is lost");
        let (lost, mut answers, seen) = (Mutex::new(lost), Vec::new(), Seen::default());
        let vary = [Variation::Unreadable, Variation::OutOfBounds];
        let bind = format!("{first}\n");
        serve(&lost, "g", bind.as_bytes(), &mut answers, &seen, &vary, 2);
        let answers = String::from_utf8(answers).expect("UTF-8 lines");
        assert_eq!(answers.matches(r#""version":1"#).count(), 4, "{answers}");
        assert!(answers.contains("daemon_unreachable"), "{answers}");

        // With no line ahead, an answer is not written as JSON to be told.
        let none = Seen::default();
        assert_eq!(
            none.not_a_decoy(|| unreachable!("no line ahead"), None, "it")
                .map_err(|error| error.0),
            Ok(())
        );
    }
}
