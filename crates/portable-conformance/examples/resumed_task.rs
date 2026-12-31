//! A host's task that is stopped half way and, started again, goes on from the record it used: it asks the memory what
//! that record says now, and never answers from a text it kept.
//!
//! `resumed_task [--listing] [--principal <name>] <state file> <directory> <query> <gateway program> [<gateway argument>...]`
//! starts the gateway and binds the existing project that the absolute path `directory` maps to. With `--principal` it binds
//! under that name and offers version 2 as well, so that a record kept for that person alone is reached under the name.
//! Both starts of one task have to name the same store, the same project behind the directory and the same principal. The
//! task does not check that: under another binding the saved pair can read `missing` though its record stands.
//!
//! Where the state file does not stand, the task finds with the query, reads the first result with no label or, where each
//! has one, the first, closes its gateway, and writes the record's source, key and revision and the query to the state file,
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
//! With `--listing` (a prototype of outside seat h399), the first half also writes the keys that its Find named to the
//! state file, as a build system records a directory's listing beside the files that a step read. A second start whose
//! state file holds that listing asks the saved query again, also where the saved pair reads `content`, and its result
//! holds one member more, `named_since`: each record that the query names now and did not name then, in the query's order,
//! with its `source`, `key`, `revision`, `content` and `label`, and with `ahead`, which is true where the query names it
//! ahead of the record that the task used, or names that record no longer: a clean run of the task would look at such a
//! record first. With `alike`, the hundredths of the words of the two summaries that both hold, it also says how near the
//! record's wording is to that of the record that the task used: a statement that changes one value of the other reads
//! high, and a record on another subject low. The member is left out where there is none. A record that was stated beside
//! the one that the task used, and not under its key, stands there. Where that Find is not served, the task says so on
//! standard error and prints the record alone. A listing that would take the state file to 32 KiB is not saved, which the
//! first half says on standard error, and neither is one of a Find that is not complete or that names as many results as
//! its limit: Find is no enumeration, and only a complete answer below the limit is every record that matches. Where the
//! second start's own Find is cut so and names a record since, the result says `"named_since_cut": true`: that record
//! can have matched all along.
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

/// More than the longest state that the task writes without a listing: a key and a query at the contract's bounds, each
/// byte escaped. A listing that would take the state past it is not saved.
const MAX_STATE_BYTES: u64 = 32 * 1024;

/// What the first half leaves for the second.
#[derive(Serialize, Deserialize)]
struct Saved {
    source: String,
    key: String,
    revision: u64,
    query: String,
    /// The keys that the query named at the first half, in its order, where the task was started with `--listing`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    named: Option<Vec<String>>,
}

/// The task's result, as it is printed.
#[derive(Serialize)]
struct Printed {
    #[serde(flatten)]
    used: Used,
    /// The records that the saved query names now and did not name at the first half.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    named_since: Vec<Since>,
    /// Whether a record named since can have matched all along: the query's answer now is not every record that matches.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    named_since_cut: bool,
}

/// A record that the saved query names now and did not name at the first half.
#[derive(Serialize)]
struct Since {
    /// Whether the query names it ahead of the record that the task used, or names that record no longer.
    ahead: bool,
    /// Of the words that its summary or that of the record that the task used holds, the hundredths that both hold.
    alike: u8,
    #[serde(flatten)]
    record: Used,
}

/// The words of a text, lowered: its runs of letters and digits.
fn words(text: &str) -> std::collections::BTreeSet<String> {
    let lowered = text.to_lowercase();
    let pieces = lowered.split(|c: char| !c.is_alphanumeric());
    (pieces.filter(|piece| !piece.is_empty()))
        .map(str::to_owned)
        .collect()
}

/// Of the words that either text holds, the hundredths that both hold; none where neither holds a word.
fn alike(one: &str, other: &str) -> u8 {
    let (one, other) = (words(one), words(other));
    let either = one.union(&other).count();
    let both = one.intersection(&other).count();
    u8::try_from(both * 100 / either.max(1)).unwrap_or(100)
}

/// A record as the task's result holds it.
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
        let usage = "usage: resumed_task [--listing] [--principal <name>] <state file> <directory> <query> \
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
    listing: bool,
    principal: Option<&'a str>,
    state_file: &'a Path,
    directory: &'a str,
    query: &'a str,
    program: &'a OsStr,
    gateway_args: &'a [OsString],
}

impl<'a> Task<'a> {
    /// `None` for a usage error: an option other than a leading `--listing` and a `--principal <name>` behind it, an
    /// argument that is missing, a directory that is no absolute path, or one, a name or a query that is not UTF-8. A
    /// state file whose own name opens with `--` is named by a path, as in `./--state`.
    fn of(args: &'a [OsString]) -> Option<Self> {
        let (listing, args) = match args {
            [flag, args @ ..] if flag == "--listing" => (true, args),
            args => (false, args),
        };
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
            listing,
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
        let mut gateway = self.bound()?;
        let Some(saved) = saved else {
            let first = gateway.first(self.query, self.listing);
            let _ = gateway.client.close(EXIT_WAIT);
            self.save(&first?)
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
    /// of it answered with content. A record that nobody vouches for can stand ahead of one that the user stated. With
    /// `listing`, the keys that the query named stand beside the pair.
    fn first(&mut self, query: &str, listing: bool) -> Result<Saved, Fault> {
        let (results, whole) = self.find(query)?;
        let unmarked = results.iter().find(|result| result.label.is_none());
        let found = (unmarked.or(results.first())).ok_or("the Find named no result")?;
        let (_, used) = self.read(&found.source, &found.key, found.revision)?;
        let used = used.ok_or("the record that the Find named is gone")?;
        // A listing is what the query named where that is every record that matches it.
        let named =
            (listing && whole).then(|| results.iter().map(|result| result.key.clone()).collect());
        if listing && !whole {
            say("the query's answer is cut or not complete; the state holds no listing");
        }
        let mut saved = Saved {
            source: used.source,
            key: used.key,
            revision: used.revision,
            query: query.to_owned(),
            named,
        };
        // The second start takes no longer state, so keys at the contract's bounds can leave a task without its listing.
        if saved.named.is_some()
            && serde_json::json!(saved).to_string().len() as u64 >= MAX_STATE_BYTES
        {
            say("the listing is too long for the state file; the state holds none");
            saved.named = None;
        }
        Ok(saved)
    }

    /// The second half: what the saved record says now or, where it is gone or outdated, the query's first result with
    /// no label; and, where the first half saved what the query named, each record that the query names beside it now.
    fn resumed(&mut self, saved: &Saved) -> Result<Printed, Fault> {
        let (told, read) = self.read(&saved.source, &saved.key, saved.revision)?;
        let (used, found) = match read.filter(|used| used.label != Some(Label::Outdated)) {
            Some(used) => (used, None),
            None => {
                say("the record is gone or marked outdated; finding again");
                let (results, whole) = self.find(&saved.query)?;
                (self.unmarked(told, &results)?, Some((results, whole)))
            }
        };
        let (mut named_since, mut cut) = (Vec::new(), false);
        if let Some(named) = &saved.named {
            // The record that the task used stands, so a Find that is not served takes nothing from its result.
            let results = found.map_or_else(|| self.find(&saved.query), Ok);
            let (results, whole) = results.unwrap_or_else(|_| {
                say("the saved query was not asked again: the Find was not served");
                (Vec::new(), true)
            });
            // Where the query no longer names the record that the task used, each of its results stands ahead of it.
            let place = results.iter().position(|found| found.key == used.key);
            let place = place.unwrap_or(results.len());
            for (at, found) in results.iter().enumerate() {
                if named.contains(&found.key) {
                    continue;
                }
                // A key that the first half did not see can lead to the record that the task used. A Read that is not
                // served takes nothing from the task's result either.
                let Ok((_, record)) = self.read(&found.source, &found.key, found.revision) else {
                    say("a record that the saved query names since was not read");
                    continue;
                };
                if let Some(record) = record.filter(|record| record.key != used.key) {
                    let ahead = at < place;
                    let alike = alike(&used.content.summary, &record.content.summary);
                    named_since.push(Since {
                        ahead,
                        alike,
                        record,
                    });
                }
            }
            if !named_since.is_empty() {
                say("the saved query names records that it did not name at the first half");
                // Below a cut, a record can have matched all along and come up as others left.
                cut = !whole;
            }
        }
        Ok(Printed {
            used,
            named_since,
            named_since_cut: cut,
        })
    }

    /// The first of `results` that reads with no label, under the word `told` that the saved pair's Read answered.
    fn unmarked(&mut self, told: &'static str, results: &[FindResult]) -> Result<Used, Fault> {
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

    /// The query's results, and whether they are every record that matches it: a complete answer of fewer results than
    /// the limit, as the contract's coverage rule gives.
    fn find(&mut self, query: &str) -> Result<(Vec<FindResult>, bool), Fault> {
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
        {
            let complete = matches!(sources[0].coverage, Coverage::Complete { .. });
            let partial = matches!(sources[0].coverage, Coverage::Partial { .. });
            if complete || (partial && !results.is_empty()) {
                let whole = complete && results.len() < LIMIT.1 as usize;
                return Ok((results, whole));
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
