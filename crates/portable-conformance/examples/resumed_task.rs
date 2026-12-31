//! A host's task that is stopped half way and, started again, goes on from the record it used: it asks the memory what
//! that record says now, and never answers from a text it kept.
//!
//! `resumed_task [--listing] [--since] [--principal <name>] <state file> <directory> <query> <gateway program> [<gateway argument>...]`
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
//! With `--since` (a prototype of outside seat h447), the task also asks the gateway which records were made behind a
//! mark, as a mail client that comes back asks its server what changed since the mark it holds. A mark is a pair, a key
//! and a revision, that the task holds; it sends one inside a Find's query, which the prototype's gateway answers with
//! the records of the source that a commit made behind the one that made the mark's revision, the newest first: a record
//! stated since and a record corrected since, whatever words they hold and whether or not a link joins them to the
//! task's record. The first half asks for the one newest record behind the pair that it read and saves that record's
//! pair as `mark` beside its own, so that the mark is the newest record that stood when the task stopped; where none
//! stands behind its pair, the pair is the mark and the state holds nothing more. A second start asks what was made
//! behind the saved mark and, where that is not served, as for a mark whose record is gone, behind the saved pair, where
//! that still reads `content` or `changed`. Its result holds one member more, `made_since`: each record made since but
//! the one that the task used, with its `source`, `key`, `revision`, `content` and `label`, and with `alike` as above.
//! The member is left out where there is none, and `"made_since_cut": true` stands beside it where the answer was cut
//! at its limit or was not complete, so that more was made since than it names. Where neither Find is served, as by a
//! gateway that knows no mark, the task says so on standard error and prints the record alone. Where the saved record is
//! gone or outdated and the saved query leaves no record to take, a task without the option ends with 1; with it, where
//! records were made since, the task says that fault on standard error, prints a result that holds `told` and
//! `made_since` and no record, and ends with 0: the statement that took the record's place can stand among them.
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
    /// The pair of the newest record that stood behind the task's own at the first half, where the task was started
    /// with `--since` and one stood there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    mark: Option<Mark>,
}

/// A pair that the task holds, behind which it asks what was made.
#[derive(Serialize, Deserialize)]
struct Mark {
    key: String,
    revision: u64,
}

impl Mark {
    /// The query of a Find that carries the mark: the record separator, `since`, the separator, the revision, the
    /// separator, and the key.
    fn query(&self) -> String {
        format!("\u{1e}since\u{1e}{}\u{1e}{}", self.revision, self.key)
    }
}

/// The task's result, as it is printed.
#[derive(Serialize)]
struct Printed {
    /// The record that the task used; none where the saved record is gone, the saved query leaves none to take, and
    /// records were made since.
    #[serde(flatten)]
    used: Option<Used>,
    /// The word that the Read of the saved pair answered, where the result holds no record.
    #[serde(rename = "told", skip_serializing_if = "Option::is_none")]
    left: Option<&'static str>,
    /// The records that the saved query names now and did not name at the first half.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    named_since: Vec<Since>,
    /// Whether a record named since can have matched all along: the query's answer now is not every record that matches.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    named_since_cut: bool,
    /// The records that were made behind the saved pair, the newest first, without the record that the task used.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    made_since: Vec<Made>,
    /// Whether more was made since than `made_since` names: the answer was cut at its limit or was not complete.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    made_since_cut: bool,
}

/// A record that was made behind the saved pair.
#[derive(Serialize)]
struct Made {
    /// Of the words that its summary or that of the record that the task used holds, the hundredths that both hold.
    alike: u8,
    #[serde(flatten)]
    record: Used,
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
        let usage = "usage: resumed_task [--listing] [--since] [--principal <name>] <state file> <directory> <query> \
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
    since: bool,
    principal: Option<&'a str>,
    state_file: &'a Path,
    directory: &'a str,
    query: &'a str,
    program: &'a OsStr,
    gateway_args: &'a [OsString],
}

impl<'a> Task<'a> {
    /// `None` for a usage error: an option other than a leading `--listing`, a `--since` behind it and a
    /// `--principal <name>` behind that, an
    /// argument that is missing, a directory that is no absolute path, or one, a name or a query that is not UTF-8. A
    /// state file whose own name opens with `--` is named by a path, as in `./--state`.
    fn of(args: &'a [OsString]) -> Option<Self> {
        let (listing, args) = match args {
            [flag, args @ ..] if flag == "--listing" => (true, args),
            args => (false, args),
        };
        let (since, args) = match args {
            [flag, args @ ..] if flag == "--since" => (true, args),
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
            since,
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
            let mut first = gateway.first(self.query, self.listing);
            if let (true, Ok(saved)) = (self.since, &mut first) {
                saved.mark = gateway.newest_behind(saved);
            }
            let _ = gateway.client.close(EXIT_WAIT);
            self.save(&first?)
                .map_err(|_| "the state file was not written")?;
            let state_file = self.state_file.display();
            say(&format!("half way; the state is in `{state_file}`"));
            let _ = std::io::copy(&mut std::io::stdin(), &mut std::io::sink());
            return Ok(());
        };
        let used = gateway.resumed(&saved, self.since);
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
            mark: None,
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
    /// no label; where the first half saved what the query named, each record that the query names beside it now; and
    /// with `since`, each record that was made behind the saved pair.
    fn resumed(&mut self, saved: &Saved, since: bool) -> Result<Printed, Fault> {
        let (told, read) = self.read(&saved.source, &saved.key, saved.revision)?;
        let again = match read.filter(|used| used.label != Some(Label::Outdated)) {
            Some(used) => Ok((used, None)),
            None => {
                say("the record is gone or marked outdated; finding again");
                self.find(&saved.query).and_then(|(results, whole)| {
                    Ok((self.unmarked(told, &results)?, Some((results, whole))))
                })
            }
        };
        let (used, found) = match again {
            Ok(again) => again,
            // No record is left for the task, and what was made since can hold the statement that took its place.
            Err(fault) => {
                let (made_since, made_since_cut) = match since {
                    true => self.made_behind(saved, told, None),
                    false => (Vec::new(), false),
                };
                if made_since.is_empty() {
                    return Err(fault);
                }
                say(&fault);
                return Ok(Printed {
                    used: None,
                    left: Some(told),
                    named_since: Vec::new(),
                    named_since_cut: false,
                    made_since,
                    made_since_cut,
                });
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
        let (made_since, made_since_cut) = match since {
            true => self.made_behind(saved, told, Some(&used)),
            false => (Vec::new(), false),
        };
        Ok(Printed {
            used: Some(used),
            left: None,
            named_since,
            named_since_cut: cut,
            made_since,
            made_since_cut,
        })
    }

    /// The records that were made behind the saved mark or, where no Find of it is served, behind the saved pair,
    /// without the record `used` that the task takes, and whether more was made than they are. The pair is no mark
    /// where its Read answered `missing`: a retired key and one that was never written read alike.
    fn made_behind(&mut self, saved: &Saved, told: &str, used: Option<&Used>) -> (Vec<Made>, bool) {
        let pair = (told != "missing").then(|| Mark {
            key: saved.key.clone(),
            revision: saved.revision,
        });
        let marks = [saved.mark.as_ref(), pair.as_ref()];
        let mut marks = marks.into_iter().flatten();
        let Some((results, whole)) = marks.find_map(|mark| self.find(&mark.query()).ok()) else {
            say("what was made since was not asked: no Find of a mark was served");
            return (Vec::new(), false);
        };
        let mut made_since = Vec::new();
        for found in &results {
            let Ok((_, record)) = self.read(&found.source, &found.key, found.revision) else {
                say("a record that was made since was not read");
                continue;
            };
            let is_used = |record: &Used| used.is_some_and(|used| used.key == record.key);
            if let Some(record) = record.filter(|record| !is_used(record)) {
                let alike = used.map_or(0, |used| {
                    alike(&used.content.summary, &record.content.summary)
                });
                made_since.push(Made { alike, record });
            }
        }
        if !made_since.is_empty() {
            say("records were made behind the saved mark");
        }
        (made_since, !whole)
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
        self.find_within(query, LIMIT.1)
    }

    /// The pair of the newest record that was made behind the pair of `saved`, where the gateway serves a mark and one
    /// stands there.
    fn newest_behind(&mut self, saved: &Saved) -> Option<Mark> {
        let pair = Mark {
            key: saved.key.clone(),
            revision: saved.revision,
        };
        let (results, _) = self.find_within(&pair.query(), 1).ok()?;
        let newest = results.into_iter().next()?;
        Some(Mark {
            key: newest.key,
            revision: newest.revision,
        })
    }

    /// [`Gateway::find`] within `limit` results.
    fn find_within(&mut self, query: &str, limit: u32) -> Result<(Vec<FindResult>, bool), Fault> {
        let find = FindRequest {
            request_id: String::new(),
            handle: self.handle.clone(),
            query: query.to_owned(),
            sources: vec!["memory".to_owned()],
            limit,
            deadline_ms: DEADLINE_MS.1,
            candidates: None,
        };
        if let Reply::Answer(answer) = self.client.find(find)
            && let FindBody::Found { results, sources } = answer.body
        {
            let complete = matches!(sources[0].coverage, Coverage::Complete { .. });
            let partial = matches!(sources[0].coverage, Coverage::Partial { .. });
            if complete || (partial && !results.is_empty()) {
                let whole = complete && results.len() < limit as usize;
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
