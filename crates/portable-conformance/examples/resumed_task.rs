//! A host's task that is stopped half way and, started again, goes on from the record it used: it asks the memory what
//! that record says now, and never answers from a text it kept.
//!
//! `resumed_task [--principal <name>] <state file> <directory> <query> <gateway program> [<gateway argument>...]` starts
//! the gateway and binds the existing project that the absolute path `directory` maps to. With `--principal` it binds
//! under that name and offers version 2 as well, so that a record kept for that person alone is reached under the name.
//! Both starts of one task have to name the same store and the same project behind the directory, and a task that was
//! begun under a principal names it again. Of these the task checks the principal alone, which the state file keeps: a
//! second start under another name, or under none, ends before its gateway is started. A task that was begun under none
//! goes on under a name, which reads the project's records too. Under another store or another project the saved pair
//! can read `missing` though its record stands.
//!
//! Where the state file does not stand, the task finds with the query, reads the first result with no label or, where each
//! has one, the first, closes its gateway, and writes the record's source, key and revision, the query and the principal
//! that it was given, if any, to the state file,
//! and no text of the record. It says on standard error that it is half way and reads its standard input to the end, so a
//! kill there leaves no process behind. The file takes its name once it is whole, so a kill ahead of that leaves the task
//! at its start. It is its owner's alone, and it takes the place of no file that came to stand there meanwhile.
//!
//! Where the state file stands, the task sends a Read of the saved pair and follows `changed` within the client rules'
//! bound. Behind `missing`, and behind content that is marked `outdated`, it finds again by the saved query, not by the
//! one it was given, and takes the first result with no label. It prints one JSON line: `told`, the word that the Read
//! of the saved pair answered, the record's `source`, `key`, `revision` and `content`, and its `label` where it has one,
//! which a host shows with the content. Standard error says each follow and the new Find. The task ends here and leaves
//! the state file as it is; a host that goes on drops a pair that reads `missing` and saves the pair that it now uses.
//!
//! The status is 0 behind the first half and behind a printed result, 2 for a usage error, and 1 otherwise. An end with 1
//! says what failed in one line on standard error, `resumed_task: ` and one of these phrases:
//!
//! - `the state file was not read`, `the state file holds no state of this task`, `the state file was not written`,
//!   `the task was begun under a principal that this start does not name`;
//! - `the gateway did not start`, `the Bind got no usable answer`, `the Bind was refused; see the gateway's log`;
//! - `the Find named no result`, `the Find was not served; see the gateway's log`, where its source was not searched, or
//!   not whole and no result was named;
//! - `the Read was not served; see the gateway's log`, where it answered neither `content`, `changed` nor `missing`;
//! - `the record changed at every Read`, `the record that the Find named is gone`;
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
    MemoryContent, ReadBody, ReadOutcome, ReadRequest, Reply,
};
use serde::{Deserialize, Serialize};

/// The task's workspace id, its host session, and its principal where none is given.
const NAME: &str = "resumed-task";

/// How long the task waits for its gateway to exit behind the end of the gateway's input, past which it kills it.
const EXIT_WAIT: Duration = Duration::from_secs(10);

/// More than the longest state that the task writes: a key and a query at the contract's bounds, each byte escaped.
const MAX_STATE_BYTES: u64 = 32 * 1024;

/// What the first half leaves for the second.
#[derive(Serialize, Deserialize)]
struct Saved {
    source: String,
    key: String,
    revision: u64,
    query: String,
    /// The principal of the first start, which the second has to name again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    principal: Option<String>,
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
        // Under another name, or under none, the saved pair would read `missing` though its record stands, and the task
        // would drop it. A pair that was saved under no name is the project's, which every name reads.
        let begun_as = saved.as_ref().and_then(|saved| saved.principal.as_deref());
        if begun_as.is_some_and(|name| Some(name) != self.principal) {
            return Err(
                "the task was begun under a principal that this start does not name".into(),
            );
        }
        let mut gateway = self.bound()?;
        let Some(saved) = saved else {
            let first = gateway.first(self.query);
            let _ = gateway.client.close(EXIT_WAIT);
            let principal = self.principal.map(str::to_owned);
            self.save(&Saved {
                principal,
                ..first?
            })
            .map_err(|_| "the state file was not written")?;
            let state_file = self.state_file.display();
            say(&format!("half way; the state is in `{state_file}`"));
            let _ = std::io::copy(&mut std::io::stdin(), &mut std::io::sink());
            return Ok(());
        };
        let used = gateway.resumed(&saved);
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
        let fault = match client.bind(bind, portable_conformance::REFERENCE_BIND_WAIT) {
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
            principal: None,
        })
    }

    /// The second half: what the saved record says now or, where it is gone or outdated, the query's first result with
    /// no label.
    fn resumed(&mut self, saved: &Saved) -> Result<Used, Fault> {
        let (told, used) = self.read(&saved.source, &saved.key, saved.revision)?;
        if let Some(used) = used.filter(|used| used.label != Some(Label::Outdated)) {
            return Ok(used);
        }
        say("the record is gone or marked outdated; finding again");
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
        if let Reply::Answer(answer) = self.client.find(find)
            && let FindBody::Found { results, sources } = answer.body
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
            let body = match self.client.read(read.clone()) {
                Reply::Answer(answer) => Some(answer.body),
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
