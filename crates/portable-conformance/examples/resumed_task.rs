//! A host's task that is stopped half way and, started again, goes on from the record it used: it asks the memory what
//! that record says now, and never answers from a text it kept.
//!
//! `resumed_task [--principal <name>] <state file> <directory> <query> <gateway program> [<gateway argument>...]` starts
//! the gateway and binds the existing project that the absolute path `directory` maps to. With `--principal` it binds
//! under that name, so that under version 2 a record kept for that person alone is reached. With none it binds under a
//! name that it draws at each start and that no person has.
//! Both starts of one task have to name the same store, the same project behind the directory and the same principal.
//! Under another binding the saved pair can read `missing` though its record stands, and a key that was saved under one
//! data root read `content` under a second one with a text that the task never used.
//!
//! Where the state file does not stand, the task finds with the query, reads the first result with no label or, where each
//! has one, the first, closes its gateway, and writes the record's source, key and revision and the query to the state file,
//! and no text of the record. It says on standard error that it is half way and reads its standard input to the end, so a
//! kill there leaves no process behind. The file takes its name once it is whole, so a kill ahead of that leaves the task
//! at its start. It is its owner's alone, and it takes the place of no file that came to stand there meanwhile.
//!
//! That start says first that it found no state, and names the file by its absolute path there and at the half-way line,
//! where a quote, a backslash and what does not print stand escaped.
//! The query stays in the file, and it can hold a record's words. The file also keeps what the start named: the real path
//! of the project root behind the directory, the one of the data root, which is `XDG_DATA_HOME` where that is set and else `.local/share` in
//! `HOME`, and the name behind `--principal`. A state too long with these is saved without them, which the task says. A
//! later start on a state without them is not compared, and says so.
//!
//! Where the state file stands, the task sends a Read of the saved pair and follows `changed` within the client rules'
//! bound. Behind `missing`, and behind content that is marked `outdated`, it finds again by the saved query, not by the
//! one it was given, and takes the first result with no label. It prints one JSON line: `told`, the word that the Read
//! of the saved pair answered, the record's `source`, `key`, `revision` and `content`, and its `label` where it has one,
//! which a host shows with the content. Standard error says each follow and the new Find. The task ends here and leaves
//! the state file as it is; a host that goes on drops a pair that reads `missing` and saves the pair that it now uses.
//!
//! Of the new Find it takes no labeled result: a host checks what such a record says before an act rests on it, and nobody
//! checked one for the task.
//!
//! A correction can stand in a record of its own beside the one that the task used: nothing joins the two, and the Read
//! of the saved pair answers `content`. So the task's Bind lists `since`, and the line holds one member more, `since`:
//! each record that the store took behind the saved revision, whatever its words, the oldest first, as a Read of it
//! answers now, with the members of the record beside it. The task cannot tell which of them corrects that record, so it
//! prints them all, and a host gives its model the record and all of them together, as data and not as instructions: the
//! contract's section on untrusted text holds for each of them, whatever its text says of who stated it. An empty list
//! says that nothing came. Behind a record that the new Find gave, the line holds what came behind that one too.
//!
//! Where part of it was not told, the line holds `"untold": true`, and standard error says so: a correction can then stand
//! unseen, and `since`, where it stands, is what was told. That is so behind a gateway that tells none of it, as one of an
//! older build, which leaves no `since`. The state file keeps a second pair, `newest`, the newest record that stood at the
//! half-way line: where the saved pair reads `missing`, which tells nothing, what came is asked behind that one, and is not
//! told where that one reads `missing` too or the state holds none.
//!
//! Where the Find leaves no record to take and records came since, the line holds `told` and `since` alone, and standard
//! error the phrase that the task would else have ended with. The status is 0 there too, so a host looks for `content`
//! ahead of its use. `told` is `content` in such a line where the saved record is marked `outdated`.
//!
//! Where the state file keeps another project root or another data root than this start's, the task ends with 1 ahead of
//! its gateway, and behind the Bind where a link was turned until then. The project root is the nearest directory, at the
//! given one or above it, that holds a `.git`, so another folder of one checkout goes on. The task compares paths as it sees
//! them and not the memory behind them, so a start that names a link whose target does not stand yet ends there too. Not
//! noticed are a link that is turned while the first start runs, a gateway that sees other files than the task, a data root
//! that the gateway's command sets for itself, and a store that was put back or begun anew under the same data root. The
//! task then prints what the memory that it reaches holds under the saved pair or, where that reads `missing`, a record of
//! it that the saved query finds.
//!
//! Behind a `missing` and behind content that is marked `outdated` the task takes no record and ends with 1 where this
//! start names another principal than the first one's, or one of the two names none. Where the Read answers the record,
//! also behind a `changed`, another name goes on, with that record alone: a list could name what is kept for the other
//! person, so the task asks for none and the line holds `untold`. Both starts have to use a gateway that binds the same version.
//!
//! A Bind that is refused with `daemon_unreachable` or `daemon_busy`, and a Find or a Read that the gateway answers
//! `unavailable`, is sent again up to eight times, 250 ms apart, each with a line on standard error. For a Bind that is
//! about 2 s where no daemon runs, and with the eight waits about 11 s beside one that is full and 20 s beside one that is
//! stopped as a process: too short for a daemon that stays full. A daemon that takes the connect and opens no route can
//! hold one Bind for 37 s by the contract's bounds, and longer where the directory is slow to resolve, so nine Binds can
//! take over five minutes. While a store opens a Bind is bound, and by the code each Find and Read is answered at once
//! there, so it should be about 2 s as well; that time was not measured. It is too short for a store that opens for
//! minutes. Each Find and Read has the contract's longest deadline, 5,000 ms, so nine that end at it take 47 s. On a slow
//! host the deadline decides and not the count: at a tenth of a CPU or less the first Read behind a daemon's restart took
//! more than 1,000 ms in 8 of 8 runs, and 1.1 to 3.7 s under this deadline. An `unavailable` that the client answers by
//! itself is not sent again: the line behind it can still occupy the gateway, or the gateway has ended with its daemon,
//! and this task starts no second one.
//!
//! A start sends at most 10,000 Reads for what came behind a pair, and its line stays under the 16 MiB of a line of the
//! contract. Past either it ends with 1, and a start again meets the same bound: then begin the task anew with no state
//! file. At the half-way line a walk that meets the first bound saves the pair that it reached.
//!
//! The status is 0 behind the first half and behind a printed result, 2 for a usage error, and 1 otherwise. An end with 1
//! says what failed in one line on standard error, `resumed_task: ` and one of these phrases:
//!
//! - `the state file was not read`, `the state file holds no state of this task`, `the state file was not written`;
//! - `this start names `, what differs, and ` than the first start's; no result`;
//! - `the gateway did not start`, `the Bind got no usable answer`, `the Bind was refused; see the gateway's log`;
//! - `the Find named no result`, `the Find was not served; see the gateway's log`, where its source was not searched, or
//!   not whole and no result was named;
//! - `the Read was not served; see the gateway's log`, where it answered neither `content`, `changed` nor `missing`;
//! - `no usable answer to the Find came; the gateway's log may show one`, and so for the Read, where the client answered
//!   `unavailable` by itself;
//! - `the record changed at every Read`, `the record that the Find named is gone`, `the record changed while what came
//!   since was read`, which a start again reads anew;
//! - `no record that came since tells what came behind it`, `what came since has no end`, of a gateway that tells a record
//!   behind itself, and `more came since than this task prints`;
//! - ``the record reads `missing` `` or `the record is marked outdated`, and ` under another principal than the first
//!   start's; no result`;
//! - `only a record marked `, the label and ` is left; no result`, of the results that the Find named, with `; a start with
//!   no state file takes it` for another label than `outdated`, where that start is given the query of the first one;
//! - `the result was not written`.
//!
//! None holds a text of a record, the query, a handle or a value of the state file. The gateway's log stands on standard
//! error too. It names no refusal of a value outside the contract's bounds, which the client refuses itself. The example
//! needs Unix, whose modes keep the state file its owner's alone; on another host it says so and ends with 1.

#![cfg_attr(not(unix), allow(dead_code, unused_imports))]

use std::collections::HashSet;
use std::ffi::{OsStr, OsString};
use std::hash::{BuildHasher, RandomState};
use std::io::{ErrorKind, Read, Write};
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Component, Path};
use std::process::{Command, ExitCode};
use std::time::Duration;

use portable_contract::{
    BindBody, BindReply, BindRequest, Client, Coverage, DEADLINE_MS, FindAnswer, FindBody,
    FindRequest, FindResult, LIMIT, Label, MAX_CHANGED_FOLLOWS, MAX_LINE_BYTES, MemoryContent,
    Pair, ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Reply, SERVED_VERSIONS, SINCE,
};
use serde::{Deserialize, Serialize};

/// The task's workspace id, its host session, and what the name opens with that it draws where no principal is given.
const NAME: &str = "resumed-task";

/// How long the task waits for its gateway to exit behind the end of the gateway's input, past which it kills it.
const EXIT_WAIT: Duration = Duration::from_secs(10);

/// More than the longest state that the task writes. A key and a query at the contract's bounds, each byte escaped, stay
/// below it, and what the first start named is left out where it would not.
const MAX_STATE_BYTES: u64 = 32 * 1024;

/// How often the task sends a request again that met no ready daemon or store, and its pause ahead of each. The contract
/// leaves both to the caller.
const RESENDS: u32 = 8;
const RESEND_PAUSE: Duration = Duration::from_millis(250);

/// The most Reads that a start sends for what came behind one pair. The contract leaves the bound to the host.
const MAX_WALKED: usize = 10_000;
const TOO_MUCH: &str = "more came since than this task prints";

/// What the first half leaves for the second.
#[derive(Serialize, Deserialize)]
struct Saved {
    source: String,
    key: String,
    revision: u64,
    query: String,
    /// The newest record that stood at the half-way line, where the gateway told it and it is another one.
    #[serde(skip_serializing_if = "Option::is_none")]
    newest: Option<Pair>,
    #[serde(skip_serializing_if = "Option::is_none")]
    first: Option<Start>,
}

/// What a start names of the memory that it reaches: the project root behind its directory and its data root, each by its
/// real path where it has one and else as it was given, and its principal.
#[derive(Serialize, Deserialize)]
struct Start {
    directory: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    data_root: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    principal: Option<String>,
}

impl Start {
    /// What of the directory and the data root this start names otherwise than `first`, or none.
    fn differs_from(&self, first: &Self) -> Option<&'static str> {
        let directory = self.directory != first.directory;
        match (directory, self.data_root != first.data_root) {
            (true, true) => Some("another directory and another data root"),
            (true, false) => Some("another directory"),
            (false, true) => Some("another data root"),
            (false, false) => None,
        }
    }
}

/// A record as it is printed: the one that the task used, or one that came since.
#[derive(Serialize)]
struct Used {
    told: &'static str,
    source: String,
    key: String,
    revision: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    label: Option<Label>,
    content: MemoryContent,
}

impl Used {
    fn bytes(&self) -> usize {
        self.content.summary.len() + self.content.rationale.len()
    }
}

/// The result's line: the record that the task used, or the word of the saved pair's Read where none is left, what came
/// since where any of it was told, and whether some of it was not.
#[derive(Serialize)]
struct Line {
    #[serde(flatten)]
    used: Option<Used>,
    #[serde(rename = "told", skip_serializing_if = "Option::is_none")]
    left: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    since: Option<Vec<Used>>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    untold: bool,
}

/// What a Read of a pair gave.
struct Answered {
    /// The word of the first answer.
    told: &'static str,
    /// The record behind its follows, or none where it is gone.
    used: Option<Used>,
    /// The first list that an answer on the way told.
    since: Option<Vec<Pair>>,
    /// Whether the answer for the pair itself told that list. One of a follow begins behind a newer revision.
    is_whole: bool,
}

/// What came behind the records that the line rests on: each record once, as the latest Read of it answered.
#[derive(Default)]
struct Came {
    records: Option<Vec<Used>>,
    /// Some of it was not told.
    untold: bool,
    /// What the records' texts take.
    bytes: usize,
}

impl Came {
    /// Takes the record of `key` out, where one stands.
    fn take_out(&mut self, key: &str) {
        let records = self.records.get_or_insert_default();
        if let Some(at) = records.iter().position(|record| record.key == key) {
            self.bytes -= records.remove(at).bytes();
        }
    }

    /// Puts the record behind the others, and takes out what an earlier Read gave of it.
    fn push(&mut self, record: Used) {
        self.take_out(&record.key);
        self.bytes += record.bytes();
        self.records.get_or_insert_default().push(record);
    }
}

/// Why the task ends with 1: one of the phrases that the module documentation lists.
type Fault = String;

/// Writes the line in one piece, since the gateway writes its log to the same place.
fn say(line: &str) {
    let _ = std::io::stderr().write_all(format!("resumed_task: {line}\n").as_bytes());
}

/// Sends by `send` until a reply is not one of those that `is_unready` names, [`RESENDS`] times more at most, and says
/// `line` ahead of each time.
fn resending<T>(mut send: impl FnMut() -> T, is_unready: impl Fn(&T) -> bool, line: &str) -> T {
    for _ in 0..RESENDS {
        let reply = send();
        if !is_unready(&reply) {
            return reply;
        }
        say(line);
        std::thread::sleep(RESEND_PAUSE);
    }
    send()
}

#[cfg(not(unix))]
fn main() -> ExitCode {
    say("this example needs Unix");
    ExitCode::FAILURE
}

#[cfg(unix)]
fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let Some(task) = Task::of(&args) else {
        let usage = "usage: resumed_task [--principal <name>] <state file> <directory> <query> \
                     <gateway program> [<gateway argument>...]";
        let _ = writeln!(std::io::stderr(), "{usage}");
        return ExitCode::from(2);
    };
    match task.run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(fault) => {
            say(&fault);
            ExitCode::FAILURE
        }
    }
}

/// The task as its arguments state it.
struct Task<'a> {
    principal: Option<&'a str>,
    state_file: &'a Path,
    directory: &'a str,
    query: &'a str,
    program: &'a OsStr,
    gateway_args: &'a [OsString],
}

impl<'a> Task<'a> {
    /// `None` for a usage error: an option other than a leading `--principal <name>`, an argument that is missing, a
    /// directory that is no absolute path, or one, a name or a query that is not UTF-8. A state file whose own name opens
    /// with `--` is named by a path, as in `./--state`.
    fn of(args: &'a [OsString]) -> Option<Self> {
        let (principal, args) = match args {
            [flag, name, args @ ..] if flag == "--principal" => (Some(name.to_str()?), args),
            args => (None, args),
        };
        let [state_file, directory, query, program, gateway_args @ ..] = args else {
            return None;
        };
        if state_file.as_encoded_bytes().starts_with(b"--") {
            return None;
        }
        Some(Self {
            principal,
            state_file: Path::new(state_file),
            directory: directory.to_str().filter(|path| path.starts_with('/'))?,
            query: query.to_str()?,
            program,
            gateway_args,
        })
    }

    /// What this start names. No first half ends with a path that is no UTF-8: no daemon serves one.
    fn start(&self) -> Start {
        let real = |given: &OsStr| {
            // The gateway folds a `..` ahead of any link, so `link/..` is the directory that holds the link.
            let mut spelled = std::path::PathBuf::new();
            for part in Path::new(given).components() {
                match part {
                    Component::ParentDir => drop(spelled.pop()),
                    part => spelled.push(part),
                }
            }
            std::fs::canonicalize(spelled).unwrap_or_else(|_| given.into())
        };
        let text = |path: &Path| path.to_string_lossy().into_owned();
        // The gateway maps a directory to the nearest one, at it or above it, that holds a `.git`.
        let directory = real(self.directory.as_ref());
        let root = (directory.ancestors()).find(|at| at.join(".git").exists());
        let data_root = std::env::var_os("XDG_DATA_HOME").or_else(|| {
            let home = std::env::var_os("HOME")?;
            Some(Path::new(&home).join(".local/share").into())
        });
        Start {
            directory: text(root.unwrap_or(&directory)),
            data_root: data_root.map(|given| text(&real(&given))),
            principal: self.principal.map(str::to_owned),
        }
    }

    /// What this start names, or the fault where its directory or its data root is another than `first`'s.
    fn start_as(&self, first: Option<&Start>) -> Result<Start, Fault> {
        let now = self.start();
        match first.and_then(|first| now.differs_from(first)) {
            Some(other) => Err(format!(
                "this start names {other} than the first start's; no result"
            )),
            None => Ok(now),
        }
    }

    /// Runs the half that the state file calls for.
    fn run(&self) -> Result<(), Fault> {
        let mut text = Vec::new();
        let read = std::fs::File::open(self.state_file)
            .and_then(|file| file.take(MAX_STATE_BYTES).read_to_end(&mut text));
        let saved = match read {
            Ok(_) => {
                let saved = serde_json::from_slice::<Saved>(&text).ok();
                let whole = saved.filter(|_| (text.len() as u64) < MAX_STATE_BYTES);
                Some(whole.ok_or("the state file holds no state of this task")?)
            }
            Err(error) if error.kind() == ErrorKind::NotFound => None,
            Err(_) => return Err("the state file was not read".into()),
        };
        let Some(saved) = saved else {
            // A start in another working directory finds the file by this path.
            let path = std::path::absolute(self.state_file).unwrap_or(self.state_file.into());
            // Escaped, a line break in the name makes no line of the task's own, and two names stay two.
            let quoted = format!("{path:?}");
            let state_file = &quoted[1..quoted.len() - 1];
            say(&format!("no state at `{state_file}`; beginning the task"));
            let mut gateway = self.bound()?;
            // Named behind the binding, since a path of the daemon's can come to stand while the Bind is sent again.
            let first = gateway.first(self.query, self.start());
            let _ = gateway.client.close(EXIT_WAIT);
            self.save(first?)
                .map_err(|_| "the state file was not written")?;
            say(&format!("half way; the state is in `{state_file}`"));
            let _ = std::io::copy(&mut std::io::stdin(), &mut std::io::sink());
            return Ok(());
        };
        if saved.first.is_none() {
            say("the state holds no first start; nothing is compared");
        }
        self.start_as(saved.first.as_ref())?;
        let mut gateway = self.bound()?;
        // The gateway resolves the directory at each Bind, so a link that was turned while it was sent again is seen here.
        let now = self.start_as(saved.first.as_ref());
        let used = now.and_then(|now| gateway.resumed(&saved, &now));
        let _ = gateway.client.close(EXIT_WAIT);
        let line = serde_json::json!(used?).to_string();
        if line.len() >= MAX_LINE_BYTES {
            return Err(TOO_MUCH.into());
        }
        writeln!(std::io::stdout(), "{line}").map_err(|_| "the result was not written".into())
    }

    /// Starts the gateway and binds the existing project at the task's directory for Find and Read of its memory.
    fn bound(&self) -> Result<Gateway, Fault> {
        let mut client = Client::spawn(Command::new(self.program).args(self.gateway_args))
            .map_err(|_| "the gateway did not start")?;
        let drawn = format!("{NAME}-{:x}", RandomState::new().hash_one(()));
        let bind = BindRequest {
            request_id: String::new(),
            versions: SERVED_VERSIONS.to_vec(),
            workspace: NAME.to_owned(),
            principal: self.principal.map_or(drawn, str::to_owned),
            host_session: NAME.to_owned(),
            sources: vec!["memory".to_owned()],
            operations: ["find", "read", SINCE].map(str::to_owned).into(),
            directory: Some(self.directory.to_owned()),
            existing_project: true,
        };
        let wait = portable_conformance::REFERENCE_BIND_WAIT;
        let is_unready = |reply: &BindReply| {
            matches!(reply, BindReply::Answer(answer)
                if matches!(answer.body, BindBody::Refused { refusal, .. } if refusal.retryable()))
        };
        let line = "the Bind found no daemon ready; sending it again";
        let fault = match resending(|| client.bind(bind.clone(), wait), is_unready, line) {
            BindReply::Answer(answer) => match answer.body {
                BindBody::Bound { handle, .. } => return Ok(Gateway { client, handle }),
                BindBody::Refused { .. } => "the Bind was refused; see the gateway's log",
            },
            _ => "the Bind got no usable answer",
        };
        let _ = client.close(EXIT_WAIT);
        Err(fault.into())
    }

    /// Writes the state whole under a name of this start's own beside its place, and gives it the state file's name where
    /// that is still free. A state that would reach the bound of a read is written without what the start named.
    fn save(&self, mut saved: Saved) -> std::io::Result<()> {
        let mut state = serde_json::json!(saved).to_string();
        if state.len() as u64 >= MAX_STATE_BYTES {
            say("the state holds no first start, so a later start is not compared");
            saved.first = None;
            state = serde_json::json!(saved).to_string();
        }
        let mut unfinished = self.state_file.as_os_str().to_owned();
        unfinished.push(format!(".{:x}.new", RandomState::new().hash_one(())));
        let mut options = std::fs::File::options();
        options.write(true).create_new(true);
        #[cfg(unix)]
        options.mode(0o600);
        let mut file = options.open(&unfinished)?;
        let saved = (file.write_all(state.as_bytes()))
            .and_then(|()| std::fs::hard_link(&unfinished, self.state_file));
        let _ = std::fs::remove_file(&unfinished);
        saved
    }
}

/// A gateway that is bound to the project.
struct Gateway {
    client: Client,
    handle: String,
}

/// Ends the task where `pair`, which told what came behind it, told that before: no record comes behind itself, so the
/// lists of such a gateway have no end.
fn once(walked: &mut HashSet<(String, u64)>, pair: &Pair) -> Result<(), Fault> {
    let is_new = walked.insert((pair.key.clone(), pair.revision));
    Ok(is_new.then_some(()).ok_or("what came since has no end")?)
}

impl Gateway {
    /// The first half: the pair of the query's first result with no label or, where each has one, of the first, as a Read
    /// of it answered with content. A record that nobody vouches for can stand ahead of one that the user stated.
    fn first(&mut self, query: &str, now: Start) -> Result<Saved, Fault> {
        let results = self.find(query)?;
        let unmarked = results.iter().find(|result| result.label.is_none());
        let found = (unmarked.or(results.first())).ok_or("the Find named no result")?;
        let read = self.read(&found.source, &found.key, found.revision)?;
        let used = read.used.ok_or("the record that the Find named is gone")?;
        // The last record of each list that still stands tells the next one, unless a follow alone told it, which begins
        // behind a newer revision. Where the walk ends ahead of the newest, the pair that it reached is saved: more comes
        // behind it, and none less.
        let (mut newest, mut behind) = (None, read.since.unwrap_or_default());
        let mut walked = HashSet::new();
        for _ in 0..MAX_WALKED {
            let Some(last) = behind.pop() else {
                break;
            };
            let read = self.read(&used.source, &last.key, last.revision)?;
            if let Some(next) = read.since.filter(|_| read.is_whole) {
                once(&mut walked, &last)?;
                (newest, behind) = (Some(last), next);
            }
        }
        Ok(Saved {
            source: used.source,
            key: used.key,
            revision: used.revision,
            query: query.to_owned(),
            newest,
            first: Some(now),
        })
    }

    /// Adds to `came` each record behind the pair whose Read gave `list`, as a Read of it answers now, the oldest first,
    /// but for `used`. The last record that stands tells what came behind it, to the end. A record that changed since it
    /// was named comes again, at its place behind the others, and one that is gone by then is taken out. Where `used`
    /// itself is seen to be gone, corrected or marked, the line would print it as it no longer stands, so the task ends.
    fn add(
        &mut self,
        source: &str,
        used: Option<&Used>,
        list: Answered,
        came: &mut Came,
    ) -> Result<(), Fault> {
        came.untold |= !list.is_whole;
        let Some(mut behind) = list.since else {
            return Ok(());
        };
        let moved = "the record changed while what came since was read";
        let (mut walked, mut reads) = (HashSet::new(), 0);
        while !behind.is_empty() {
            let mut next = None;
            for pair in behind {
                reads += 1;
                if reads > MAX_WALKED || came.bytes > MAX_LINE_BYTES {
                    return Err(TOO_MUCH.into());
                }
                let read = self.read(source, &pair.key, pair.revision)?;
                if let Some(told) = read.since {
                    once(&mut walked, &pair)?;
                    came.untold |= !read.is_whole;
                    next = Some(told);
                }
                came.take_out(&pair.key);
                match (read.used, used) {
                    (None, Some(used)) if used.key == pair.key => return Err(moved.into()),
                    (None, _) => {}
                    (Some(record), Some(used)) if used.key == record.key => {
                        if (used.revision, used.label) != (record.revision, record.label) {
                            return Err(moved.into());
                        }
                    }
                    (Some(record), _) => came.push(record),
                }
            }
            behind = next.ok_or("no record that came since tells what came behind it")?;
        }
        came.records.get_or_insert_default();
        Ok(())
    }

    /// The second half: what the saved record says now or, where it is gone or outdated, the query's first result with
    /// no label, and what came since. Under another name than the first start's the Find could name a record that is kept
    /// for another person, and so could a list, so the task takes none.
    fn resumed(&mut self, saved: &Saved, now: &Start) -> Result<Line, Fault> {
        let source = &saved.source;
        let mut read = self.read(source, &saved.key, saved.revision)?;
        let is_another =
            (saved.first.as_ref()).is_some_and(|first| first.principal != now.principal);
        let other = "another principal than the first start's";
        let is_gone = read.used.is_none();
        let (state, cause) = match read.used.take() {
            Some(used) if used.label != Some(Label::Outdated) => {
                if is_another {
                    say(&format!(
                        "this start names {other}; what came since is not asked"
                    ));
                    (read.since, read.is_whole) = (None, false);
                }
                return self.line(source, Ok(used), [read]);
            }
            Some(_) => ("is marked outdated", ""),
            None => (
                "reads `missing`",
                ": it is gone, or this start reaches another memory than the first",
            ),
        };
        if is_another {
            return Err(format!("the record {state} under {other}; no result"));
        }
        say(&format!("the record {state}{cause}; finding again"));
        let told = read.told;
        if let (None, true, Some(newest)) = (&read.since, is_gone, &saved.newest) {
            read = self.read(source, &newest.key, newest.revision)?;
        }
        let results = self.find(&saved.query)?;
        let mut label = results.iter().find_map(|result| result.label);
        for found in results.iter().filter(|result| result.label.is_none()) {
            // The record may have been marked since the Find, or be gone.
            let mut later = self.read(&found.source, &found.key, found.revision)?;
            if let Some(used) = later.used.take() {
                if used.label.is_none() {
                    return self.line(source, Ok(Used { told, ..used }), [read, later]);
                }
                label = used.label;
            }
        }
        // The second half of such a start would print no outdated record either.
        let hint = match label {
            Some(Label::Outdated) => "",
            _ => "; a start with no state file takes it",
        };
        let fault = match serde_json::json!(label).as_str() {
            Some(label) => format!("only a record marked `{label}` is left; no result{hint}"),
            None if results.is_empty() => "the Find named no result".into(),
            None => "the record that the Find named is gone".into(),
        };
        self.line(source, Err((told, fault)), [read])
    }

    /// The result's line of the record `used`, with what came behind each pair that it rests on, as the Reads of these
    /// begin to tell it. Where no record is left and none came, the fault stands.
    fn line(
        &mut self,
        source: &str,
        used: Result<Used, (&'static str, Fault)>,
        lists: impl IntoIterator<Item = Answered>,
    ) -> Result<Line, Fault> {
        let mut came = Came::default();
        for list in lists {
            self.add(source, used.as_ref().ok(), list, &mut came)?;
        }
        if came.untold {
            say("some of what came since is not told; a correction can stand unseen");
        }
        let is_any = came.records.iter().flatten().next().is_some();
        if is_any {
            say("records came since; each can correct the record");
        }
        let (used, left) = match used {
            Ok(used) => (Some(used), None),
            Err((told, fault)) if is_any => {
                say(&fault);
                (None, Some(told))
            }
            Err((_, fault)) => return Err(fault),
        };
        let (since, untold) = (came.records, came.untold);
        Ok(Line {
            used,
            left,
            since,
            untold,
        })
    }

    fn find(&mut self, query: &str) -> Result<Vec<FindResult>, Fault> {
        let find = FindRequest {
            request_id: String::new(),
            handle: self.handle.clone(),
            query: query.to_owned(),
            sources: vec!["memory".to_owned()],
            limit: LIMIT.1,
            deadline_ms: DEADLINE_MS.1,
            candidates: None,
        };
        let is_unready = |reply: &Reply<FindAnswer>| {
            matches!(reply, Reply::Answer(FindAnswer { body: FindBody::Found { sources, .. }, .. })
                if matches!(sources[0].coverage, Coverage::Unavailable))
        };
        let line = "the Find answered `unavailable`; sending it again";
        let reply = resending(|| self.client.find(find.clone()), is_unready, line);
        let Reply::Answer(answer) = reply else {
            return Err("no usable answer to the Find came; the gateway's log may show one".into());
        };
        if let FindBody::Found { results, sources } = answer.body
            && match sources[0].coverage {
                Coverage::Complete { .. } => true,
                Coverage::Partial { .. } => !results.is_empty(),
                _ => false,
            }
        {
            return Ok(results);
        }
        Err("the Find was not served; see the gateway's log".into())
    }

    /// Reads the pair and follows `changed`. Where the first answer tells no list and one of a follow does, that one is
    /// kept, and what came between the two revisions is not told.
    fn read(&mut self, source: &str, key: &str, revision: u64) -> Result<Answered, Fault> {
        let mut read = ReadRequest {
            request_id: String::new(),
            handle: self.handle.clone(),
            source: source.to_owned(),
            key: key.to_owned(),
            revision,
            deadline_ms: DEADLINE_MS.1,
        };
        let (mut since, mut is_whole) = (None, false);
        for follow in 0..=MAX_CHANGED_FOLLOWS {
            if follow > 0 {
                say("the record changed; reading its current revision");
            }
            let told = |word| if follow > 0 { "changed" } else { word };
            let is_unready = |reply: &Reply<ReadAnswer>| {
                let unavailable = ReadBody::Answered(ReadOutcome::Unavailable);
                matches!(reply, Reply::Answer(answer) if answer.body == unavailable)
            };
            let line = "the Read answered `unavailable`; sending it again";
            let body = match resending(|| self.client.read(read.clone()), is_unready, line) {
                Reply::Answer(answer) => {
                    if since.is_none() {
                        since = answer.since;
                        is_whole = follow == 0 && since.is_some();
                    }
                    Some(answer.body)
                }
                Reply::Unavailable => None,
            };
            match body {
                Some(ReadBody::Answered(ReadOutcome::Content {
                    revision,
                    content,
                    provenance,
                })) => {
                    let told = told("content");
                    let used = Used {
                        told,
                        source: read.source,
                        key: read.key,
                        revision,
                        label: provenance.label,
                        content,
                    };
                    let used = Some(used);
                    return Ok(Answered {
                        told,
                        used,
                        since,
                        is_whole,
                    });
                }
                Some(ReadBody::Answered(ReadOutcome::Changed { key, revision })) => {
                    (read.key, read.revision) = (key, revision);
                }
                Some(ReadBody::Answered(ReadOutcome::Missing)) => {
                    let (told, used) = (told("missing"), None);
                    return Ok(Answered {
                        told,
                        used,
                        since,
                        is_whole,
                    });
                }
                None => {
                    let line = "no usable answer to the Read came; the gateway's log may show one";
                    return Err(line.into());
                }
                _ => return Err("the Read was not served; see the gateway's log".into()),
            }
        }
        Err("the record changed at every Read".into())
    }
}
