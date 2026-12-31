//! A host's task that is stopped half way and, started again, goes on from the record it used: it asks the memory what
//! that record says now, and never answers from a text it kept.
//!
//! `resumed_task [--principal <name>] <state file> <directory> <query> <gateway program> [<gateway argument>...]` starts
//! the gateway and binds the existing project that the absolute path `directory` maps to. With `--principal` it binds
//! under that name and offers version 2 as well, so that a record kept for that person alone is reached under the name.
//! Both starts of one task have to name the same store, the same project behind the directory and the same principal.
//! Under another binding the saved pair can read `missing` though its record stands. The task keeps what it knows of
//! its first binding itself, the directory's real path and the variable `XDG_DATA_HOME` of its environment, and behind a
//! `missing` under another of the two it takes no record and ends with 1. It does not check the principal.
//!
//! Where the state file does not stand, the task says so on standard error, with the file's absolute path, finds with the query, reads the first result with no label or, where each
//! has one, the first, closes its gateway, and writes the record's source, key and revision and the query to the state file,
//! and no text of the record. It says on standard error that it is half way and reads its standard input to the end, so a
//! kill there leaves no process behind. The file takes its name once it is whole, so a kill ahead of that leaves the task
//! at its start. It is its owner's alone, and it takes the place of no file that came to stand there meanwhile.
//!
//! Where the state file stands, the task sends a Read of the saved pair and follows `changed` within the client rules'
//! bound. A Bind that is refused with `daemon_unreachable` or `daemon_busy` and a Read or a Find that answers
//! `unavailable`, as beside a start of the daemon, it sends again a bounded number of times, each behind a pause. Behind `missing`, and behind content that is marked `outdated`, it finds again by the saved query, not by the
//! one it was given, and takes the first result with no label. It prints one JSON line: `told`, the word that the Read
//! of the saved pair answered, the record's `source`, `key`, `revision` and `content`, and its `label` where it has one,
//! which a host shows with the content. Standard error says each follow and the new Find. The task ends here and leaves
//! the state file as it is; a host that goes on drops a pair that reads `missing` and saves the pair that it now uses.
//!
//! The status is 0 behind the first half and behind a printed result, 2 for a usage error, and 1 otherwise. An end with 1
//! says what failed in one line on standard error, `resumed_task: ` and one of these phrases:
//!
//! - `the state file was not read`, `the state file holds no state of this task`, `the state file was not written`;
//! - `the gateway did not start`, `the Bind got no usable answer`, `the Bind was refused; see the gateway's log`;
//! - `the Find named no result`, `the Find was not served; see the gateway's log`, where its source was not searched, or
//!   not whole and no result was named;
//! - `the Read was not served; see the gateway's log`, where it answered neither `content`, `changed` nor `missing`;
//! - `the record changed at every Read`, `the record that the Find named is gone`;
//! - `the record reads \`missing\` under `, what differs from the first start, and `; no result`;
//! - `only a record marked `, the label and ` is left; no result`, of the results that the Find named;
//! - `the result was not written`.
//!
//! None holds a text of a record, the query, a handle or a value of the state file. The gateway's log stands on standard
//! error too. It names no refusal of a value outside the contract's bounds, which the client refuses itself. The example
//! needs Unix, whose modes keep the state file its owner's alone; on another host it says so and ends with 1.

#![cfg_attr(not(unix), allow(dead_code, unused_imports))]

use std::ffi::{OsStr, OsString};
use std::hash::{BuildHasher, RandomState};
use std::io::{ErrorKind, Read, Write};
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::process::{Command, ExitCode};
use std::time::Duration;

use portable_contract::{
    BindBody, BindReply, BindRequest, CONTRACT_VERSION, CONTRACT_VERSION_2, Client, Coverage,
    DEADLINE_MS, FindBody, FindRequest, FindResult, LIMIT, Label, MAX_CHANGED_FOLLOWS,
    MemoryContent, ReadBody, ReadOutcome, ReadRequest, Refusal, Reply,
};
use serde::{Deserialize, Serialize};

/// The task's workspace id, its host session, and its principal where none is given.
const NAME: &str = "resumed-task";

/// How long the task waits for its gateway to exit behind the end of the gateway's input, past which it kills it.
const EXIT_WAIT: Duration = Duration::from_secs(10);

/// More than the longest state that the task writes: a key and a query at the contract's bounds, each byte escaped.
const MAX_STATE_BYTES: u64 = 32 * 1024;

/// How often the task sends again a Bind that was refused with `daemon_unreachable` or `daemon_busy` and a Read or a Find
/// that answered `unavailable`, and its pause ahead of each. The contract leaves both to the caller; these cover a daemon
/// that is started beside the task and a store that opens within two seconds of that.
const RESENDS: u32 = 8;
const RESEND_PAUSE: Duration = Duration::from_millis(250);

/// What the first half leaves for the second.
#[derive(Serialize, Deserialize)]
struct Saved {
    source: String,
    key: String,
    revision: u64,
    query: String,
    /// What the first start bound under. A state of the earlier form has none, and one too long with it is saved without.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    first: Option<Bound>,
}

/// What a start itself knows of its binding beside its principal: the directory, and the variable that names the data
/// root to its gateway, each by its real path where it has one and else as it was given.
#[derive(Serialize, Deserialize, PartialEq, Eq)]
struct Bound {
    directory: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    data_home: Option<String>,
}

impl Bound {
    fn of(directory: &str) -> Self {
        let real = |given: &OsStr| {
            let real = std::fs::canonicalize(given).unwrap_or_else(|_| given.into());
            real.to_string_lossy().into_owned()
        };
        Self {
            directory: real(OsStr::new(directory)),
            data_home: std::env::var_os("XDG_DATA_HOME").map(|given| real(&given)),
        }
    }

    /// What of `self` differs from `first`, in the words of the task's line, or none.
    fn differs_from(&self, first: &Self) -> Option<&'static str> {
        match (
            self.directory != first.directory,
            self.data_home != first.data_home,
        ) {
            (true, true) => {
                Some("another directory and another `XDG_DATA_HOME` than the first start's")
            }
            (true, false) => Some("another directory than the first start's"),
            (false, true) => Some("another `XDG_DATA_HOME` than the first start's"),
            (false, false) => None,
        }
    }
}

/// The task's result, as it is printed.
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

/// The word that the first Read of a pair answered, and the record behind its follows, or none where it is gone.
type Answered = (&'static str, Option<Used>);

/// Why the task ends with 1: one of the phrases that the module documentation lists.
type Fault = String;

/// Writes the line in one piece, since the gateway writes its log to the same place.
fn say(line: &str) {
    let _ = std::io::stderr().write_all(format!("resumed_task: {line}\n").as_bytes());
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
        // The path as a later start has to name it, whatever its own working directory.
        let state_file = std::path::absolute(self.state_file);
        let state_file = state_file.unwrap_or_else(|_| self.state_file.to_owned());
        let state_file = state_file.display();
        if saved.is_none() {
            say(&format!("no state at `{state_file}`; beginning the task"));
        }
        let now = Bound::of(self.directory);
        let mut gateway = self.bound()?;
        let Some(saved) = saved else {
            let first = gateway.first(self.query);
            let _ = gateway.client.close(EXIT_WAIT);
            let mut first = first?;
            first.first = Some(now);
            if serde_json::json!(first).to_string().len() as u64 >= MAX_STATE_BYTES {
                first.first = None;
            }
            self.save(&first)
                .map_err(|_| "the state file was not written")?;
            say(&format!("half way; the state is in `{state_file}`"));
            let _ = std::io::copy(&mut std::io::stdin(), &mut std::io::sink());
            return Ok(());
        };
        let used = gateway.resumed(&saved, &now);
        let _ = gateway.client.close(EXIT_WAIT);
        writeln!(std::io::stdout(), "{}", serde_json::json!(used?))
            .map_err(|_| "the result was not written".into())
    }

    /// Starts the gateway and binds the existing project at the task's directory for Find and Read of its memory.
    fn bound(&self) -> Result<Gateway, Fault> {
        let mut client = Client::spawn(Command::new(self.program).args(self.gateway_args))
            .map_err(|_| "the gateway did not start")?;
        let mut versions = vec![CONTRACT_VERSION];
        if self.principal.is_some() {
            versions.push(CONTRACT_VERSION_2);
        }
        let bind = BindRequest {
            request_id: String::new(),
            versions,
            workspace: NAME.to_owned(),
            principal: self.principal.unwrap_or(NAME).to_owned(),
            host_session: NAME.to_owned(),
            sources: vec!["memory".to_owned()],
            operations: vec!["find".to_owned(), "read".to_owned()],
            directory: Some(self.directory.to_owned()),
            existing_project: true,
        };
        let mut resent = 0;
        let fault = loop {
            match client.bind(bind.clone(), portable_conformance::REFERENCE_BIND_WAIT) {
                BindReply::Answer(answer) => match answer.body {
                    BindBody::Bound { handle, .. } => return Ok(Gateway { client, handle }),
                    // The two refusals that the contract calls retryable: a daemon that starts beside the task is there
                    // within the resends, and one that nobody started is not.
                    BindBody::Refused {
                        refusal: Refusal::DaemonUnreachable | Refusal::DaemonBusy,
                        ..
                    } if resent < RESENDS => {
                        resent += 1;
                        say("the Bind found no daemon ready; sending it again");
                        std::thread::sleep(RESEND_PAUSE);
                    }
                    BindBody::Refused { .. } => break "the Bind was refused; see the gateway's log",
                },
                _ => break "the Bind got no usable answer",
            }
        };
        let _ = client.close(EXIT_WAIT);
        Err(fault.into())
    }

    /// Writes the state whole under a name of this start's own beside its place, and gives it the state file's name where
    /// that is still free.
    fn save(&self, saved: &Saved) -> std::io::Result<()> {
        let mut unfinished = self.state_file.as_os_str().to_owned();
        unfinished.push(format!(".{:x}.new", RandomState::new().hash_one(())));
        let mut options = std::fs::File::options();
        options.write(true).create_new(true);
        #[cfg(unix)]
        options.mode(0o600);
        let mut file = options.open(&unfinished)?;
        let saved = write!(file, "{}", serde_json::json!(saved))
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

impl Gateway {
    /// The first half: the pair of the query's first result with no label or, where each has one, of the first, as a Read
    /// of it answered with content. A record that nobody vouches for can stand ahead of one that the user stated.
    fn first(&mut self, query: &str) -> Result<Saved, Fault> {
        let results = self.find(query)?;
        let unmarked = results.iter().find(|result| result.label.is_none());
        let found = (unmarked.or(results.first())).ok_or("the Find named no result")?;
        let (_, used) = self.read(&found.source, &found.key, found.revision)?;
        let used = used.ok_or("the record that the Find named is gone")?;
        Ok(Saved {
            source: used.source,
            key: used.key,
            revision: used.revision,
            query: query.to_owned(),
            first: None,
        })
    }

    /// The second half: what the saved record says now or, where it is gone or outdated, the query's first result with
    /// no label. Behind a `missing` under another binding than the first start's, `now`, it takes none: the memory that
    /// this start reaches may be another project's or another store's, where the saved query can name another record.
    fn resumed(&mut self, saved: &Saved, now: &Bound) -> Result<Used, Fault> {
        let (told, used) = self.read(&saved.source, &saved.key, saved.revision)?;
        let gone = used.is_none();
        if let Some(used) = used.filter(|used| used.label != Some(Label::Outdated)) {
            return Ok(used);
        }
        let other = saved
            .first
            .as_ref()
            .and_then(|first| now.differs_from(first));
        if let Some(other) = other.filter(|_| gone) {
            return Err(format!(
                "the record reads `missing` under {other}; no result"
            ));
        }
        say(if gone {
            "the record reads `missing`: it is gone, or this start reaches another memory than the first; finding again"
        } else {
            "the record is marked outdated; finding again"
        });
        let results = self.find(&saved.query)?;
        let mut label = results.iter().find_map(|result| result.label);
        for found in results.iter().filter(|result| result.label.is_none()) {
            // The record may have been marked since the Find, or be gone.
            if let (_, Some(used)) = self.read(&found.source, &found.key, found.revision)? {
                if used.label.is_none() {
                    return Ok(Used { told, ..used });
                }
                label = used.label;
            }
        }
        Err(match serde_json::json!(label).as_str() {
            Some(label) => format!("only a record marked `{label}` is left; no result"),
            None if results.is_empty() => "the Find named no result".into(),
            None => "the record that the Find named is gone".into(),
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
        for resend in 0..=RESENDS {
            let Reply::Answer(answer) = self.client.find(find.clone()) else {
                break;
            };
            let FindBody::Found { results, sources } = answer.body else {
                break;
            };
            match sources[0].coverage {
                Coverage::Complete { .. } => return Ok(results),
                Coverage::Partial { .. } if !results.is_empty() => return Ok(results),
                Coverage::Unavailable if resend < RESENDS => {
                    say("the Find answered `unavailable`; sending it again");
                    std::thread::sleep(RESEND_PAUSE);
                }
                _ => break,
            }
        }
        Err("the Find was not served; see the gateway's log".into())
    }

    /// Reads the pair and follows `changed`.
    fn read(&mut self, source: &str, key: &str, revision: u64) -> Result<Answered, Fault> {
        let mut read = ReadRequest {
            request_id: String::new(),
            handle: self.handle.clone(),
            source: source.to_owned(),
            key: key.to_owned(),
            revision,
            deadline_ms: DEADLINE_MS.1,
        };
        for follow in 0..=MAX_CHANGED_FOLLOWS {
            if follow > 0 {
                say("the record changed; reading its current revision");
            }
            let told = |word| if follow > 0 { "changed" } else { word };
            let mut resent = 0;
            let body = loop {
                let body = match self.client.read(read.clone()) {
                    Reply::Answer(answer) => Some(answer.body),
                    Reply::Unavailable => None,
                };
                let unavailable = Some(ReadBody::Answered(ReadOutcome::Unavailable));
                if body != unavailable || resent == RESENDS {
                    break body;
                }
                resent += 1;
                say("the Read answered `unavailable`; sending it again");
                std::thread::sleep(RESEND_PAUSE);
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
                    return Ok((told, Some(used)));
                }
                Some(ReadBody::Answered(ReadOutcome::Changed { key, revision })) => {
                    (read.key, read.revision) = (key, revision);
                }
                Some(ReadBody::Answered(ReadOutcome::Missing)) => {
                    return Ok((told("missing"), None));
                }
                _ => return Err("the Read was not served; see the gateway's log".into()),
            }
        }
        Err("the record changed at every Read".into())
    }
}
