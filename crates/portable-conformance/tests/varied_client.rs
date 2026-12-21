//! The release set through a far end that varies its answer lines as a later build of version 1 may send them.
//!
//! A provider of release 1 sends its own lines alone, so the release set shows a client no member it does not
//! know, no other order of the keys and no line it must discard. The first test holds the contract crate's client
//! to every case's result behind the varied far end. The second plants clients that cannot take such lines, each
//! one wrong reading of the contract's open answers or of its client rules in front of the contract crate's
//! client, and names the ones the release set catches with the lines as they stand and with the lines varied.

use std::io::{BufRead, BufReader, Read, Write};
use std::sync::{Arc, Mutex, PoisonError};

use portable_conformance::{
    Answers, Case, Report, Requests, Routes, ScriptedProvider, ThroughClient, comparison,
    fixtures_dir, load_cases, run,
};
use portable_contract::Client;
use serde_json::Value;

const HOST_REVISION: &str = "varied-client";

/// One run of `cases` on the scripted provider through the contract crate's client, behind `planted` where one
/// is given, with the far end's lines varied where `vary`.
fn through(planted: Option<Planted>, vary: bool, cases: &[Case]) -> (Report, Routes) {
    let provider = ThroughClient::new(ScriptedProvider::new(), move |answers, requests| {
        let Some(planted) = planted else {
            return Client::new(answers, requests);
        };
        let pending = Arc::new(Mutex::new(String::new()));
        let requests = Watched {
            requests,
            pending: Arc::clone(&pending),
            line: Vec::new(),
        };
        let answers = Reading {
            answers,
            planted,
            pending,
            line: Vec::new(),
            read: 0,
            ended: false,
        };
        Client::new(BufReader::new(answers), requests)
    });
    let mut provider = if vary { provider.varied() } else { provider };
    let report = run(&mut provider, cases, HOST_REVISION);
    let routes = provider.routes().clone();
    (report, routes)
}

/// The varied far end changes no case's result: through the contract crate's client every case of the release
/// set has the result of the run at the interface, each step keeps its route, and the client answers none with
/// its own `unavailable`. A client that refuses a member it does not know, that reads the keys in the release's
/// order, or that takes a line it should discard fails it; the second test plants each.
#[test]
fn the_varied_far_end_gives_every_case_the_result_of_the_run_at_the_interface() {
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let at_interface = run(&mut ScriptedProvider::new(), &cases, HOST_REVISION);
    assert!(at_interface.passed, "the run at the interface passes");
    let (varied, routes) = through(None, true, &cases);
    assert_eq!(
        comparison(&at_interface, &varied),
        Vec::<String>::new(),
        "cases whose results differ behind the varied far end"
    );
    assert!(varied.passed, "the run behind the varied far end passes");
    assert_eq!(routes.left, Vec::<String>::new(), "steps off their route");
    assert_eq!(
        (routes.sent, routes.refused, routes.raw, routes.unavailable),
        (320, 6, 14, 0)
    );
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Planted {
    /// A reader with a closed schema: a member that release 1 does not define ends the client.
    RefusesAMemberItDoesNotKnow,
    /// Reads `request_id` or `refusal` as the first member of a line, as release 1 writes them.
    ReadsTheFirstMemberAsTheRequestId,
    /// Reads the tokens of a line with nothing between them.
    ReadsNoWhiteSpaceBetweenTokens,
    /// Compares a name or a word as it stands on the line: one written with an escape it needs not is unknown.
    ComparesAnEscapedNameByItsBytes,
    /// An outcome, gap, freshness or label word that release 1 does not define ends the client.
    EndsAtAnUnknownWord,
    /// Reads a label it does not know as no caution, where the contract reads it as `disputed`.
    ReadsAnUnknownLabelAsNoCaution,
    /// Reads a freshness it does not know as `current`, where the contract reads it as not current.
    ReadsAnUnknownFreshnessAsCurrent,
    /// Reads a Read's outcome it does not know as `missing`, where the contract reads it as `unavailable`.
    ReadsAnUnknownOutcomeAsMissing,
    /// A capability entry that is no capability of release 1, or an operation word it does not know, ends the
    /// client, where the contract drops the entry or the word.
    RefusesACapabilityItCannotRead,
    /// Takes an answer under another request id as the answer of its pending request.
    TakesAnAnswerItDidNotAskFor,
    /// Takes a refusal that carries no request id as the answer of its pending request.
    TakesARefusalWithNoIdAsItsAnswer,
    /// A line that is no JSON object, bytes that are no UTF-8 among them, ends the client.
    EndsAtALineThatIsNoObject,
    /// Reads each line with a JSON library that refuses a lone surrogate, a number past its widths or a name that
    /// stands twice, also inside a member it does not read.
    ReadsWithALibraryThatRefusesAnUnreadValue,
}

const PLANTED: [Planted; 13] = [
    Planted::RefusesAMemberItDoesNotKnow,
    Planted::ReadsTheFirstMemberAsTheRequestId,
    Planted::ReadsNoWhiteSpaceBetweenTokens,
    Planted::ComparesAnEscapedNameByItsBytes,
    Planted::EndsAtAnUnknownWord,
    Planted::ReadsAnUnknownLabelAsNoCaution,
    Planted::ReadsAnUnknownFreshnessAsCurrent,
    Planted::ReadsAnUnknownOutcomeAsMissing,
    Planted::RefusesACapabilityItCannotRead,
    Planted::TakesAnAnswerItDidNotAskFor,
    Planted::TakesARefusalWithNoIdAsItsAnswer,
    Planted::EndsAtALineThatIsNoObject,
    Planted::ReadsWithALibraryThatRefusesAnUnreadValue,
];

/// The member names of release 1's answers, at every depth.
const DEFINED: [&str; 27] = [
    "request_id",
    "refusal",
    "versions",
    "version",
    "handle",
    "capabilities",
    "scope",
    "source",
    "operations",
    "candidates",
    "workspace",
    "principal",
    "results",
    "sources",
    "key",
    "revision",
    "label",
    "outcome",
    "gap",
    "freshness",
    "content",
    "provenance",
    "category",
    "summary",
    "rationale",
    "source_kind",
    "lineage",
];

#[derive(Debug, Clone, PartialEq)]
enum Json {
    Object(Vec<(String, Json)>),
    List(Vec<Json>),
    /// A string's text, each escape decoded and a surrogate outside a pair replaced.
    Text(String),
    /// A number, `true`, `false` or `null`, as it stands on the line.
    Other(String),
}

/// A planted client's reader of one line. It keeps each member in its place, a name that stands twice as well,
/// and refuses no value, so that a planted client ends at its own fault alone.
struct Line<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Line<'_> {
    fn take(&mut self, byte: u8) -> bool {
        while let Some(b' ' | b'\t' | b'\r') = self.bytes.get(self.at) {
            self.at += 1;
        }
        let taken = self.bytes.get(self.at) == Some(&byte);
        self.at += usize::from(taken);
        taken
    }

    fn value(&mut self) -> Option<Json> {
        if self.take(b'{') {
            let mut members = Vec::new();
            while !self.take(b'}') {
                (members.is_empty() || self.take(b',')).then_some(())?;
                let name = self.text()?;
                self.take(b':').then_some(())?;
                members.push((name, self.value()?));
            }
            return Some(Json::Object(members));
        }
        if self.take(b'[') {
            let mut entries = Vec::new();
            while !self.take(b']') {
                (entries.is_empty() || self.take(b',')).then_some(())?;
                entries.push(self.value()?);
            }
            return Some(Json::List(entries));
        }
        if self.bytes.get(self.at) == Some(&b'"') {
            return self.text().map(Json::Text);
        }
        let start = self.at;
        while (self.bytes.get(self.at)).is_some_and(|byte| !b",]} \t\r\n".contains(byte)) {
            self.at += 1;
        }
        let other = std::str::from_utf8(&self.bytes[start..self.at]).ok()?;
        (!other.is_empty()).then(|| Json::Other(other.to_owned()))
    }

    fn text(&mut self) -> Option<String> {
        self.take(b'"').then_some(())?;
        let mut units = Vec::new();
        loop {
            let start = self.at;
            while !matches!(self.bytes.get(self.at)?, b'"' | b'\\') {
                self.at += 1;
            }
            let plain = std::str::from_utf8(&self.bytes[start..self.at]).ok()?;
            units.extend(plain.encode_utf16());
            self.at += 1;
            if self.bytes[self.at - 1] == b'"' {
                return Some(String::from_utf16_lossy(&units));
            }
            self.at += 1;
            let escape = match *self.bytes.get(self.at - 1)? {
                b'u' => {
                    let digits = self.bytes.get(self.at..self.at + 4)?;
                    self.at += 4;
                    u16::from_str_radix(std::str::from_utf8(digits).ok()?, 16).ok()?
                }
                b'n' => 0x0a,
                b't' => 0x09,
                b'r' => 0x0d,
                b'b' => 0x08,
                b'f' => 0x0c,
                other => u16::from(other),
            };
            units.push(escape);
        }
    }
}

impl Json {
    /// The value on one line with nothing between its tokens, a string under the escapes it needs.
    fn write(&self, line: &mut String) {
        let (open, close, parts): (char, char, Vec<(Option<&str>, &Self)>) = match self {
            Self::Object(members) => {
                let members = members.iter();
                let parts = members.map(|(name, member)| (Some(name.as_str()), member));
                ('{', '}', parts.collect())
            }
            Self::List(entries) => (
                '[',
                ']',
                entries.iter().map(|entry| (None, entry)).collect(),
            ),
            Self::Text(text) => return line.push_str(&Value::from(text.as_str()).to_string()),
            Self::Other(other) => return line.push_str(other),
        };
        line.push(open);
        for (at, (name, part)) in parts.into_iter().enumerate() {
            line.push_str(if at == 0 { "" } else { "," });
            if let Some(name) = name {
                line.push_str(&Value::from(name).to_string());
                line.push(':');
            }
            part.write(line);
        }
        line.push(close);
    }

    fn defined(&self) -> bool {
        match self {
            Self::Object(members) => (members.iter())
                .all(|(name, member)| DEFINED.contains(&name.as_str()) && member.defined()),
            Self::List(entries) => entries.iter().all(Self::defined),
            Self::Text(_) | Self::Other(_) => true,
        }
    }

    /// Whether the value is a word that release 1 does not define for an outcome, a gap, a freshness or a label.
    fn unknown_word(&self) -> bool {
        const WORDS: [&str; 15] = [
            "content",
            "changed",
            "missing",
            "denied",
            "unavailable",
            "complete",
            "partial",
            "scan_bound",
            "deadline",
            "read_interrupted",
            "current",
            "stale",
            "inferred",
            "outdated",
            "disputed",
        ];
        matches!(self, Self::Text(word) if !WORDS.contains(&word.as_str()))
    }
}

type Members = Vec<(String, Json)>;

/// The members of the object a line holds, or `None` for a line that holds no object alone.
fn object(line: &[u8]) -> Option<Members> {
    let bytes = line.strip_suffix(b"\n").unwrap_or(line);
    let mut line = Line { bytes, at: 0 };
    let value = line.value()?;
    let ended = !line.take(b'\n') && line.at == bytes.len();
    match value {
        Json::Object(members) if ended => Some(members),
        _ => None,
    }
}

/// Gives `change` each object of an answer that holds a word: each result, each source's report, a content's
/// provenance and the answer itself.
fn each_worded(answer: &mut Members, change: &mut impl FnMut(&mut Members)) {
    for (name, member) in answer.iter_mut() {
        match (name.as_str(), member) {
            ("results" | "sources", Json::List(entries)) => {
                for entry in entries {
                    if let Json::Object(entry) = entry {
                        change(entry);
                    }
                }
            }
            ("provenance", Json::Object(provenance)) => change(provenance),
            _ => {}
        }
    }
    change(answer);
}

/// Whether white space stands between the tokens of `line`, and whether a string of it holds the escape of a
/// printable ASCII character that needs none.
fn layout(line: &[u8]) -> (bool, bool) {
    let (mut spaced, mut escaped, mut quoted, mut at) = (false, false, false, 0);
    while let Some(&byte) = line.get(at) {
        at += 1;
        match (quoted, byte) {
            (_, b'"') => quoted = !quoted,
            (true, b'\\') => {
                let digits = line.get(at + 1..at + 5).unwrap_or_default();
                let unit = std::str::from_utf8(digits).map(|digits| u8::from_str_radix(digits, 16));
                let printable =
                    |unit| (b' '..=b'~').contains(&unit) && unit != b'"' && unit != b'\\';
                escaped |=
                    line.get(at) == Some(&b'u') && unit.is_ok_and(|unit| unit.is_ok_and(printable));
                at += 1;
            }
            (false, b' ' | b'\t' | b'\r') => spaced = true,
            _ => {}
        }
    }
    (spaced, escaped)
}

impl Planted {
    /// The line as this client's reader hands it on, or `None` where the client ends at it, as a gateway's output
    /// ends. A line that the client's one fault does not meet goes on as it stands, and the contract crate's
    /// client behind it reads it. A client that discards the line it cannot take answers `unavailable` at its
    /// deadline in place of the end, later at the same step.
    fn takes(self, line: &[u8], pending: &str) -> Option<Vec<u8>> {
        let Some(mut answer) = object(line) else {
            return (self != Self::EndsAtALineThatIsNoObject).then(|| line.to_vec());
        };
        let text = |text: &str| Json::Text(text.to_owned());
        let held = |answer: &Members, name: &str| answer.iter().any(|(held, _)| held == name);
        let (spaced, escaped) = layout(line);
        let takes = match self {
            Self::RefusesAMemberItDoesNotKnow => Json::Object(answer.clone()).defined(),
            Self::ReadsTheFirstMemberAsTheRequestId => {
                (answer.first()).is_none_or(|(name, _)| name == "request_id" || name == "refusal")
            }
            Self::ReadsNoWhiteSpaceBetweenTokens => !spaced,
            Self::ComparesAnEscapedNameByItsBytes => !escaped,
            Self::EndsAtAnUnknownWord => {
                let worded = ["outcome", "gap", "freshness", "label"];
                let mut known = true;
                each_worded(&mut answer, &mut |object| {
                    let unknown = |(name, word): &(String, Json)| {
                        worded.contains(&name.as_str()) && word.unknown_word()
                    };
                    known &= !object.iter().any(unknown);
                });
                known
            }
            Self::RefusesACapabilityItCannotRead => answer.iter().all(|(name, capabilities)| {
                let Json::List(capabilities) = capabilities else {
                    return true;
                };
                name != "capabilities" || capabilities.iter().all(capability)
            }),
            Self::ReadsWithALibraryThatRefusesAnUnreadValue => {
                serde_json::from_slice::<Value>(line).is_ok()
            }
            _ => true,
        };
        each_worded(&mut answer, &mut |object| match self {
            Self::ReadsAnUnknownLabelAsNoCaution => {
                object.retain(|(name, word)| name != "label" || !word.unknown_word());
            }
            Self::ReadsAnUnknownFreshnessAsCurrent | Self::ReadsAnUnknownOutcomeAsMissing => {
                let (named, read) = match self {
                    Self::ReadsAnUnknownFreshnessAsCurrent => ("freshness", "current"),
                    _ => ("outcome", "missing"),
                };
                for (name, word) in object.iter_mut() {
                    if name == named && word.unknown_word() {
                        *word = text(read);
                    }
                }
            }
            _ => {}
        });
        match self {
            Self::TakesAnAnswerItDidNotAskFor => {
                for (name, id) in &mut answer {
                    if name == "request_id" && matches!(id, Json::Text(_)) {
                        *id = text(pending);
                    }
                }
            }
            Self::TakesARefusalWithNoIdAsItsAnswer
                if held(&answer, "refusal") && !held(&answer, "request_id") =>
            {
                answer.insert(0, ("request_id".to_owned(), text(pending)));
            }
            _ => {}
        }
        let mut read = String::new();
        Json::Object(answer).write(&mut read);
        read.push('\n');
        let rewrites = matches!(
            self,
            Self::ReadsAnUnknownLabelAsNoCaution
                | Self::ReadsAnUnknownFreshnessAsCurrent
                | Self::ReadsAnUnknownOutcomeAsMissing
                | Self::TakesAnAnswerItDidNotAskFor
                | Self::TakesARefusalWithNoIdAsItsAnswer
        );
        takes.then(|| {
            if rewrites {
                read.into_bytes()
            } else {
                line.to_vec()
            }
        })
    }
}

/// Whether a capabilities entry is one that a build of release 1 sends: an object with a source, and operations
/// that are `find` and `read` alone.
fn capability(entry: &Json) -> bool {
    let Json::Object(entry) = entry else {
        return false;
    };
    let source =
        |(name, source): &(String, Json)| name == "source" && matches!(source, Json::Text(_));
    let served = |word: &Json| matches!(word, Json::Text(word) if word == "find" || word == "read");
    let operations = |(name, words): &(String, Json)| {
        name == "operations" && matches!(words, Json::List(words) if words.iter().all(served))
    };
    entry.iter().any(source) && entry.iter().any(operations)
}

/// The client's writer, which keeps the request id of the line the client wrote last: its pending request's.
struct Watched {
    requests: Requests,
    pending: Arc<Mutex<String>>,
    line: Vec<u8>,
}

impl Write for Watched {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.line.extend_from_slice(bytes);
        if self.line.ends_with(b"\n") {
            let line = object(&self.line).unwrap_or_default().into_iter().next();
            let request = line.and_then(|(_, request)| match request {
                Json::Object(request) => request.into_iter().find(|(name, _)| name == "request_id"),
                _ => None,
            });
            if let Some((_, Json::Text(id))) = request {
                *self.pending.lock().unwrap_or_else(PoisonError::into_inner) = id;
            }
            self.line.clear();
        }
        self.requests.write_all(bytes).map(|()| bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.requests.flush()
    }
}

/// The client's reader behind a planted fault: each line as the planted client takes it, and the end of the
/// output at the line where it ends.
struct Reading {
    answers: Answers,
    planted: Planted,
    pending: Arc<Mutex<String>>,
    line: Vec<u8>,
    read: usize,
    ended: bool,
}

impl Read for Reading {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        if self.read == self.line.len() && !self.ended {
            self.line.clear();
            self.read = 0;
            let read = self.answers.read_until(b'\n', &mut self.line)?;
            // The pending request is the one whose line the client had written when this line arrived.
            let pending = self
                .pending
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone();
            match read {
                0 => self.ended = true,
                _ => match self.planted.takes(&self.line, &pending) {
                    Some(line) => self.line = line,
                    None => {
                        self.line.clear();
                        self.ended = true;
                    }
                },
            }
        }
        let count = buffer.len().min(self.line.len() - self.read);
        buffer[..count].copy_from_slice(&self.line[self.read..self.read + count]);
        self.read += count;
        Ok(count)
    }
}

/// The release set catches none of the planted clients with the lines as a build of release 1 sends them: each
/// gives every case the result of the run at the interface. Behind the varied far end it catches each but the one
/// that compares an escaped name by its bytes, since the far end writes no escape that a string needs not. The
/// lists are the measurement the test holds; a case set that shows a client one of these lines by itself shortens
/// the first list, and a planted client that the varied far end stops catching lengthens the second.
#[test]
fn the_release_set_catches_each_planted_client_behind_the_varied_far_end_alone() {
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let at_interface = run(&mut ScriptedProvider::new(), &cases, HOST_REVISION);
    assert!(at_interface.passed, "the run at the interface passes");
    let (mut as_sent, mut varied) = (Vec::new(), Vec::new());
    for planted in PLANTED {
        let differ =
            |vary| comparison(&at_interface, &through(Some(planted), vary, &cases).0).len();
        let (plain, behind) = (differ(false), differ(true));
        println!("{planted:?}: {plain} cases differ as sent, {behind} varied");
        as_sent.extend((plain == 0).then_some(planted));
        varied.extend((behind == 0).then_some(planted));
    }
    assert_eq!(
        as_sent, PLANTED,
        "the planted clients no case catches as sent"
    );
    let escaped = [Planted::ComparesAnEscapedNameByItsBytes];
    assert_eq!(
        varied, escaped,
        "the planted clients no case catches varied"
    );
}
