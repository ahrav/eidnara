//! The campaign: schedules by seed and kind, three plays of each, the comparison, the cut to the shortest schedule that
//! still differs, and the counts.

use std::collections::BTreeMap;
use std::io::Write as _;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use serde_json::{Value, json};

use super::lives::{KINDS, Kind, Op, Step, alone, schedule};
use super::play::{Played, life, play};
use super::site::{Dirs, Site};

/// An answer less its request ids, and with a handle's bytes taken out.
fn plain(answer: &Value) -> Value {
    match answer {
        Value::Object(members) => {
            let kept = members.iter().filter(|(name, _)| *name != "request_id");
            let kept = kept.map(|(name, value)| {
                let value = if name == "handle" {
                    json!("<handle>")
                } else {
                    plain(value)
                };
                (name.clone(), value)
            });
            Value::Object(kept.collect())
        }
        Value::Array(values) => Value::Array(values.iter().map(plain).collect()),
        other => other.clone(),
    }
}

/// How two answers to one operation differ: `time` where either holds a word that a deadline or a lost store
/// answers, `operator's state` where an erase or a delete differs in its `state`, its `cause` and the exit status
/// that follows them alone, and `differs`.
fn class(op: &str, alone: &Value, both: &Value) -> &'static str {
    let words = format!("{alone}{both}");
    if words.contains("\"unavailable\"") || words.contains("\"deadline\"") {
        return "time";
    }
    if words.contains("daemon_busy")
        || words.contains("daemon_unreachable")
        || words.contains("host.server_busy")
    {
        return "connections";
    }
    let less_state = |answer: &Value| {
        let mut answer = answer.clone();
        if let Some(printed) = answer["stdout"].as_object_mut() {
            printed.remove("state");
            printed.remove("cause");
            // The command exits 0 only where it says `done`, so its status says what its state says.
            answer["status"] = Value::Null;
        }
        answer
    };
    if matches!(op, "Erase" | "Delete") && less_state(alone) == less_state(both) {
        return "operator's state";
    }
    "differs"
}

/// One answer of a tenant that is not the same in the two plays.
#[derive(Clone)]
struct Difference {
    who: u8,
    at: usize,
    op: String,
    class: &'static str,
    alone: Value,
    both: Value,
}

impl Difference {
    fn line(&self) -> Value {
        json!({"tenant": self.who, "at": self.at, "op": self.op, "class": self.class,
            "alone": self.alone, "with_neighbour": self.both})
    }
}

/// The answers of `who` that differ between its life alone and the schedule, in the life's order, and by operation
/// how many answers were compared.
fn compare(
    who: u8,
    alone: &[Value],
    both: &[Value],
    compared: &mut BTreeMap<String, u64>,
) -> Vec<Difference> {
    assert_eq!(alone.len(), both.len(), "a play left an operation out");
    let mut found = Vec::new();
    for (at, (alone, both)) in alone.iter().zip(both).enumerate() {
        let op = alone["op"].as_str().unwrap_or_default().to_owned();
        assert_eq!(alone["op"], both["op"], "the plays differ in an operation");
        *compared.entry(op.clone()).or_default() += 1;
        let (alone, both) = (plain(&alone["answer"]), plain(&both["answer"]));
        if alone != both {
            let class = class(&op, &alone, &both);
            found.push(Difference {
                who,
                at,
                op,
                class,
                alone,
                both,
            });
        }
    }
    found
}

/// The tenants whose answers the kind holds: both, but for `Shared`, where the second reads what the first shares.
fn held(kind: Kind) -> &'static [u8] {
    if kind == Kind::Shared { &[0] } else { &[0, 1] }
}

/// The first answer of `who` that differs, with the class `differs`, between `steps` and its life alone.
async fn shows(
    steps: &[Step],
    kind: Kind,
    who: u8,
    dirs: &Dirs,
    bound: Option<u64>,
) -> Option<Difference> {
    let both = play(steps, kind, dirs, bound).await;
    let single = play(&alone(steps, who), kind, dirs, bound).await;
    let place = usize::from(who);
    let found = compare(
        who,
        &single.answers[place],
        &both.answers[place],
        &mut BTreeMap::new(),
    );
    found
        .into_iter()
        .find(|difference| difference.class == "differs")
}

/// Cuts `steps` down while the tenant of `first` still has an answer that differs: to the step of that answer, then
/// by taking out runs of steps of halving length, in at most `budget` checks of two plays each. Returns the shortest
/// schedule it reached, the difference that schedule shows, and the checks it made.
async fn shrink(
    mut steps: Vec<Step>,
    kind: Kind,
    first: &Difference,
    dirs: &Dirs,
    (budget, bound): (usize, Option<u64>),
) -> (Vec<Step>, Difference, usize) {
    let who = first.who;
    let mut seen = 0;
    let own = |step: &Step| {
        seen += usize::from(step.0 == who);
        step.0 == who && seen == first.at + 1
    };
    if let Some(last) = steps.iter().position(own) {
        steps.truncate(last + 1);
    }
    let (mut shown, mut checks) = (first.clone(), 0);
    let mut run = steps.len().div_ceil(2).max(1);
    loop {
        let (mut start, mut cut) = (0, false);
        while start < steps.len() && checks < budget {
            let mut fewer = steps.clone();
            fewer.drain(start..(start + run).min(steps.len()));
            checks += 1;
            match shows(&fewer, kind, who, dirs, bound).await {
                Some(difference) => {
                    (steps, shown, cut) = (fewer, difference, true);
                }
                None => start += run,
            }
        }
        if checks >= budget || (run == 1 && !cut) {
            return (steps, shown, checks);
        }
        run = (run / 2).max(1);
    }
}

/// The scan bound of a seed's gateways: the build's own for one seed in three, 2 rows for the next, 5 for the third.
fn bound_of(seed: u64) -> Option<u64> {
    [None, Some(2), Some(5)][(seed % 3) as usize]
}

/// What a run takes from its environment.
struct Settings {
    plugin: bool,
    control: u64,
    budget: usize,
    beside: bool,
}

/// One schedule on sites of its own: the whole schedule, each held life alone, the comparison and, where an answer
/// differs, the cut. Every `control`th seed plays the first life alone a second time, which shows what differs between
/// two plays of one life with no neighbour in either.
async fn three(steps: &[Step], seed: u64, kind: Kind, settings: &Settings) -> Value {
    let dirs = Dirs::new();
    let before = dirs.entries();
    let bound = bound_of(seed);
    let both = play(steps, kind, &dirs, bound).await;
    let (mut compared, mut differences) = (BTreeMap::new(), Vec::new());
    let (mut again, mut control) = (both.again, Value::Null);
    for who in held(kind) {
        let place = usize::from(*who);
        let single: Played = play(&alone(steps, *who), kind, &dirs, bound).await;
        again += single.again;
        let found = compare(
            *who,
            &single.answers[place],
            &both.answers[place],
            &mut compared,
        );
        differences.extend(found);
        if *who == 0 && settings.control > 0 && seed.is_multiple_of(settings.control) {
            let second = play(&alone(steps, 0), kind, &dirs, bound).await;
            let unequal = compare(
                0,
                &single.answers[0],
                &second.answers[0],
                &mut BTreeMap::new(),
            );
            control = json!(unequal.iter().map(Difference::line).collect::<Vec<_>>());
        }
    }
    let first = differences
        .iter()
        .find(|difference| difference.class == "differs");
    let mut shortest = Value::Null;
    if let Some(first) = first {
        let (cut, shown, checks) =
            shrink(steps.to_vec(), kind, first, &dirs, (settings.budget, bound)).await;
        shortest = json!({"steps": cut.len(), "checks": checks, "schedule": cut, "difference": shown.line()});
    }
    json!({
        "lives": [alone(steps, 0).len(), alone(steps, 1).len()],
        "compared": compared,
        "answered": census(kind, &both.answers),
        "collisions": both.collisions,
        "again": again,
        "differences": differences.iter().map(Difference::line).collect::<Vec<_>>(),
        "control": control,
        "shortest": shortest,
        "shared_directories_touched": dirs.entries() != before,
    })
}

/// A runtime of a schedule's own: the caller's thread drives the plays, and two more serve the client's tasks while a
/// play waits on a gateway's answer.
fn runtime() -> tokio::runtime::Runtime {
    let mut builder = tokio::runtime::Builder::new_multi_thread();
    builder
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("a runtime")
}

/// One schedule's line: its seed, kind and steps with what [`three`] found, or the failure that ended its plays.
fn one(seed: u64, kind: Kind, settings: &Settings) -> Value {
    let started = Instant::now();
    let plugin = settings.plugin && matches!(kind, Kind::Workspaces | Kind::Projects | Kind::Homes);
    let steps = schedule(seed, kind, plugin);
    let played = catch_unwind(AssertUnwindSafe(|| {
        if settings.beside {
            return beside(seed, kind, settings);
        }
        runtime().block_on(three(&steps, seed, kind, settings))
    }));
    let mut line = played.unwrap_or_else(|panic| {
        let said = panic.downcast_ref::<String>().cloned();
        let said = said.or_else(|| panic.downcast_ref::<&str>().map(|said| (*said).to_owned()));
        json!({"failure": said.unwrap_or_default()})
    });
    line["seed"] = json!(seed);
    line["kind"] = json!(kind);
    line["seconds"] = json!(started.elapsed().as_secs_f64());
    line["scan_bound"] = json!(bound_of(seed));
    line["schedule"] = json!(steps);
    line
}

/// Runs what the environment names and returns the number of schedules with a difference or a failure.
pub fn run() -> usize {
    if std::env::var_os("NEIGHBOUR_GATEWAY_ID").is_some() {
        return gateway_id();
    }
    if std::env::var_os("NEIGHBOUR_PLANT").is_some() {
        return plant();
    }
    if let Some(file) = std::env::var_os("NEIGHBOUR_REPLAY") {
        return replay(&file);
    }
    if let Some(queues) = std::env::var("NEIGHBOUR_FLOOD")
        .ok()
        .and_then(|queues| queues.parse().ok())
    {
        return flood(queues);
    }
    if let Some(deletes) = std::env::var("NEIGHBOUR_GATE")
        .ok()
        .and_then(|deletes| deletes.parse().ok())
    {
        return gate(deletes);
    }
    let number = |name: &str, default: u64| {
        let given = std::env::var(name)
            .ok()
            .and_then(|value| value.parse().ok());
        given.unwrap_or(default)
    };
    let settings = Settings {
        plugin: number("NEIGHBOUR_PLUGIN", 0) == 1,
        control: number("NEIGHBOUR_CONTROL", 0),
        budget: number("NEIGHBOUR_SHRINK", 120) as usize,
        beside: number("NEIGHBOUR_BESIDE", 0) == 1,
    };
    let (pairs, base) = (number("NEIGHBOUR_PAIRS", 3), number("NEIGHBOUR_SEED", 1));
    let named = std::env::var("NEIGHBOUR_KINDS").ok();
    let wanted = |kind: &Kind| {
        let name = format!("{kind:?}");
        named
            .as_ref()
            .is_none_or(|list| list.split(',').any(|entry| entry == name))
    };
    // Two threads on one data root cannot play the kind whose tenants have a data root each.
    let kinds = KINDS.into_iter().filter(wanted);
    let kinds: Vec<Kind> = kinds
        .filter(|kind| !(settings.beside && *kind == Kind::Homes))
        .collect();
    let jobs: Vec<(u64, Kind)> = (0..pairs)
        .flat_map(|place| kinds.iter().map(move |kind| (base + place, *kind)))
        .collect();
    let out = std::env::var_os("NEIGHBOUR_OUT").map(|path| {
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path);
        Mutex::new(file.expect("the output file"))
    });
    let (next, lines) = (AtomicU64::new(0), Mutex::new(Vec::new()));
    let started = Instant::now();
    std::thread::scope(|scope| {
        for _ in 0..number("NEIGHBOUR_WORKERS", 3) {
            scope.spawn(|| {
                while let Some((seed, kind)) =
                    jobs.get(next.fetch_add(1, Ordering::Relaxed) as usize)
                {
                    let line = one(*seed, *kind, &settings);
                    if let Some(out) = &out {
                        let mut out = out.lock().expect("the output file's lock");
                        writeln!(out, "{line}").expect("a line of the output file");
                    }
                    lines.lock().expect("the lines' lock").push(line);
                }
            });
        }
    });
    let lines = lines.into_inner().expect("the lines");
    let (table, found) = summary(&lines);
    println!("neighbour-summary {table}");
    println!(
        "neighbour-wall-seconds {:.1}",
        started.elapsed().as_secs_f64()
    );
    found
}

fn add(count: &mut Value, by: u64) {
    *count = json!(count.as_u64().unwrap_or(0) + by);
}

/// The lines' counts by kind, and the number of schedules with a difference of the class `differs` or a failure.
fn summary(lines: &[Value]) -> (Value, usize) {
    let (mut table, mut found) = (json!({}), 0);
    for line in lines {
        let row = &mut table[line["kind"].as_str().unwrap_or("?")];
        add(&mut row["schedules"], 1);
        let failed = line.get("failure").is_some();
        add(&mut row["failures"], u64::from(failed));
        let seconds =
            row["seconds"].as_f64().unwrap_or(0.0) + line["seconds"].as_f64().unwrap_or(0.0);
        row["seconds"] = json!(seconds);
        for length in line["lives"].as_array().into_iter().flatten() {
            add(&mut row["operations"], length.as_u64().unwrap_or(0));
        }
        add(&mut row["sent_again"], line["again"].as_u64().unwrap_or(0));
        let touched = line["shared_directories_touched"] == true;
        add(&mut row["shared_directories_touched"], u64::from(touched));
        for name in ["compared", "collisions", "answered"] {
            for (key, count) in line[name].as_object().into_iter().flatten() {
                add(&mut row[name][key], count.as_u64().unwrap_or(0));
            }
        }
        let mut differs = false;
        for difference in line["differences"].as_array().into_iter().flatten() {
            let op = difference["op"].as_str().unwrap_or("?");
            let class = difference["class"].as_str().unwrap_or("?");
            add(&mut row["differences"][op][class], 1);
            differs |= class == "differs";
        }
        add(&mut row["schedules_that_differ"], u64::from(differs));
        if let Some(control) = line["control"].as_array() {
            add(&mut row["controls"], 1);
            add(&mut row["controls_unequal"], u64::from(!control.is_empty()));
        }
        found += usize::from(differs || failed);
    }
    (table, found)
}

/// Plays the schedule that `file` holds, a line of an earlier run or its `shortest` member with a `kind` beside it,
/// and prints each held answer of the life alone beside the one of the whole schedule.
fn replay(file: &std::ffi::OsStr) -> usize {
    // A path that does not stand from the test's directory, the crate's, is taken from the workspace's root.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let text = std::fs::read_to_string(file).or_else(|_| std::fs::read_to_string(root.join(file)));
    let text = text.expect("the schedule's file");
    let line: Value = serde_json::from_str(&text).expect("a JSON object");
    let kind: Kind = serde_json::from_value(line["kind"].clone()).expect("a kind");
    let steps: Vec<Step> = serde_json::from_value(line["schedule"].clone()).expect("a schedule");
    runtime().block_on(async {
        let dirs = Dirs::new();
        let bound = line["scan_bound"].as_u64();
        let both = play(&steps, kind, &dirs, bound).await;
        let mut found = 0;
        for (place, step) in steps.iter().enumerate() {
            println!("schedule {place}: tenant {} {:?}", step.0, step.1);
        }
        for who in held(kind) {
            let place = usize::from(*who);
            let own = alone(&steps, *who);
            let single = play(&own, kind, &dirs, bound).await;
            for (at, step) in own.iter().enumerate() {
                let alone = plain(&single.answers[place][at]["answer"]);
                let both = plain(&both.answers[place][at]["answer"]);
                let mark = if alone == both { "same" } else { "DIFFERS" };
                found += usize::from(alone != both);
                println!("tenant {who} step {at} {mark}: {:?}", step.1);
                println!("  alone:          {alone}\n  with neighbour: {both}");
            }
        }
        println!("neighbour-replay collisions {}", json!(both.collisions));
        found
    })
}

/// A bound that the two tenants share, by a directed run with `NEIGHBOUR_FLOOD=<queues>`: the neighbour's plugin routes
/// stand at its own project under `<queues>` names and each hands in typed messages until its queue is full. Then the
/// tenant's plugin hands in one typed message at its own project, and the answer is held against the answer that the
/// same hand-in gets on a data root with no neighbour.
fn flood(queues: u64) -> usize {
    use super::site::{Site, open_route};
    use super::support::direct_host::try_request_json;
    use daemon::kernel_route_fixtures::route_request;
    runtime().block_on(async {
        let dirs = Dirs::new();
        let mut answers = Vec::new();
        for neighbour in [0, queues] {
            let site = Site::start(&dirs).await;
            let (client, started) = (site.client(), Instant::now());
            let mut filled = Vec::new();
            for queue in 0..neighbour {
                let (person, session) = (format!("flood-{queue}"), format!("flood-session-{queue}"));
                let root = &dirs.projects[1];
                // With `NEIGHBOUR_FLOOD_NAMES=none` every queue's route names no principal, and the sessions alone differ.
                let unnamed = std::env::var("NEIGHBOUR_FLOOD_NAMES").is_ok_and(|word| word == "none");
                let person = (!unnamed).then_some(person.as_str());
                let route = open_route(client, root, "pi", &session, person).await;
                let (mut taken, mut last) = (0, Value::Null);
                for batch in 0..1100 {
                    let text = format!("harbor rule {queue}-{batch}: moor the boat at pier {batch}");
                    let mut capture = route_request("memory.capture", &session, root);
                    capture["messages"] = json!([{"id": format!("f-{batch}"), "role": "user", "text": text}]);
                    let answer = try_request_json(client, route, capture).await;
                    let answer = answer.unwrap_or_else(|error| json!({"error": error.to_string()}));
                    taken += answer["jobs"].as_array().map_or(0, Vec::len);
                    if answer["state"] != "accepted" {
                        last = answer;
                        break;
                    }
                }
                client.close_route(route).await.expect("the neighbour's route closes");
                filled.push(json!({"queue": queue, "taken": taken, "then": last}));
            }
            let root = &dirs.projects[0];
            let route = open_route(client, root, "pi", "s-1", None).await;
            let mut capture = route_request("memory.capture", "s-1", root);
            capture["messages"] = json!([{"id": "typed-0", "role": "user", "text": "use tabs in the harbor scripts"}]);
            let answer = try_request_json(client, route, capture).await;
            let answer = answer.unwrap_or_else(|error| json!({"error": error.to_string()}));
            client.close_route(route).await.expect("the tenant's route closes");
            let seconds = started.elapsed().as_secs_f64();
            println!("neighbour-flood {}", json!({"neighbour_queues": filled, "tenant": plain(&answer), "seconds": seconds}));
            answers.push(answer["state"].clone());
        }
        usize::from(answers[0] != answers[1])
    })
}

/// A second bound that the two tenants share, by a directed run with `NEIGHBOUR_GATE=<deletes>`: the tenant's plugin
/// deletes its session and then hands in a typed message under the deleted id, which the daemon answers with no job
/// while it remembers the deletion. Between the two, the neighbour's plugin at its own project sends `<deletes>`
/// deletions of sessions of its own names. The tenant's answer is held against the one with no neighbour.
fn gate(deletes: u64) -> usize {
    use super::site::{Site, open_route};
    use super::support::direct_host::try_request_json;
    use daemon::kernel_route_fixtures::route_request;
    runtime().block_on(async {
        let dirs = Dirs::new();
        let mut answers = Vec::new();
        for neighbour in [0, deletes] {
            let site = Site::start(&dirs).await;
            let (client, started) = (site.client(), Instant::now());
            let ask = async |root: &std::path::Path, session: &str, body: Value| {
                let route = open_route(client, root, "pi", session, None).await;
                let answer = try_request_json(client, route, body).await;
                client.close_route(route).await.expect("the route closes");
                answer.unwrap_or_else(|error| json!({"error": error.to_string()}))
            };
            let own = &dirs.projects[0];
            let deleted = ask(own, "s-1", json!({"method": "session.delete", "session_id": "s-1"})).await;
            let mut refused = 0;
            for place in 0..neighbour {
                let session = format!("gone-{place}");
                let body = json!({"method": "session.delete", "session_id": session});
                let answer = ask(&dirs.projects[1], &session, body).await;
                refused += u64::from(answer["ok"] != true);
            }
            let mut capture = route_request("memory.capture", "s-1", own);
            capture["messages"] = json!([{"id": "typed-0", "role": "user", "text": "use tabs in the harbor scripts"}]);
            let answer = plain(&ask(own, "s-1", capture).await);
            let seconds = started.elapsed().as_secs_f64();
            println!("neighbour-gate {}", json!({"neighbours_deletes": neighbour, "not_ok": refused,
                "tenants_delete": deleted, "tenants_capture": answer, "seconds": seconds}));
            answers.push(answer["jobs"].as_array().map(Vec::len));
        }
        usize::from(answers[0] != answers[1])
    })
}

/// What the held tenants were answered in the whole schedule, counted by operation and by the word that says what the
/// operation did, so that a run shows how often its operations did something.
fn census(kind: Kind, answers: &[Vec<Value>; 2]) -> BTreeMap<String, u64> {
    let mut counts = BTreeMap::new();
    for who in held(kind) {
        for entry in &answers[usize::from(*who)] {
            let (op, answer) = (entry["op"].as_str().unwrap_or("?"), &entry["answer"]);
            let word = match op {
                "Bind" => match (
                    answer["bind"]["handle"].is_string(),
                    answer["reach"]["outcome"].as_str(),
                ) {
                    (true, Some(reach)) => format!("bound, {reach}"),
                    (true, None) => "bound".to_owned(),
                    (false, _) => "refused".to_owned(),
                },
                "Find" => {
                    let results = answer["results"].as_array().map_or(0, Vec::len);
                    let reports = answer["sources"].as_array().cloned().unwrap_or_default();
                    let words: Vec<&str> = reports
                        .iter()
                        .filter_map(|report| report["outcome"].as_str())
                        .collect();
                    let gaps: Vec<&str> = reports
                        .iter()
                        .filter_map(|report| report["gap"].as_str())
                        .collect();
                    match (answer.is_string(), results) {
                        (true, _) => "no binding".to_owned(),
                        (false, 0) => format!("no result, {} {}", words.join("+"), gaps.join("+")),
                        (false, _) => format!("results, {} {}", words.join("+"), gaps.join("+")),
                    }
                }
                "Read" => (answer["outcome"].as_str())
                    .unwrap_or("no binding")
                    .to_owned(),
                "Put" | "Correct" | "Retire" => match answer["error"].as_str() {
                    Some(error) => error.split(';').next().unwrap_or_default().to_owned(),
                    None => "written".to_owned(),
                },
                "Erase" | "Delete" => match answer["stdout"]["state"].as_str() {
                    Some(state) => state.to_owned(),
                    None => format!("exit {}", answer["status"]),
                },
                "Capture" | "Work" => (answer["state"].as_str()).unwrap_or("error").to_owned(),
                "Forget" => match answer["deleted_rows"].as_u64() {
                    Some(0) => "deleted no row".to_owned(),
                    Some(_) => "deleted rows".to_owned(),
                    None => "refused".to_owned(),
                },
                "Pass" => format!("committed {}", answer["committed"]),
                _ => "done".to_owned(),
            };
            *counts.entry(format!("{op}: {}", word.trim())).or_default() += 1;
        }
    }
    counts
}

/// One schedule with `NEIGHBOUR_BESIDE=1`: the first tenant's life is played alone, and then again while a second
/// thread plays the neighbour's life on the same data root at the same time, over and over until the first is done.
/// No restart is in either life, since the two share the daemon, and the neighbour names none of the first tenant's
/// keys, since the two threads share no table. The first tenant's answers are held equal in both plays; every
/// `control`th seed plays the life alone a second time.
fn beside(seed: u64, kind: Kind, settings: &Settings) -> Value {
    use std::sync::atomic::AtomicBool;
    let bound = bound_of(seed);
    let mut steps = schedule(seed, kind, false);
    steps.retain(|step| step.1 != Op::Restart);
    let (own, theirs) = (alone(&steps, 0), alone(&steps, 1));
    let dirs = Dirs::new();
    let runtime = runtime();
    let once = || {
        runtime.block_on(async {
            let mut site = Site::start(&dirs).await;
            life(&mut site, &own, kind, &dirs, bound, None).await
        })
    };
    let single = once();
    let mut control = Value::Null;
    if settings.control > 0 && seed.is_multiple_of(settings.control) {
        let unequal = compare(
            0,
            &single.answers[0],
            &once().answers[0],
            &mut BTreeMap::new(),
        );
        control = json!(unequal.iter().map(Difference::line).collect::<Vec<_>>());
    }
    let mut site = runtime.block_on(Site::start(&dirs));
    let (root, stop) = (site.root.clone(), AtomicBool::new(false));
    let (both, neighbour) = std::thread::scope(|scope| {
        let neighbour = scope.spawn(|| {
            let own = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build();
            own.expect("the neighbour's runtime").block_on(async {
                let mut attached = Site::attached(root.clone());
                life(&mut attached, &theirs, kind, &dirs, bound, Some(&stop)).await
            })
        });
        let both = runtime.block_on(life(&mut site, &own, kind, &dirs, bound, None));
        stop.store(true, Ordering::SeqCst);
        (both, neighbour.join().expect("the neighbour's thread"))
    });
    drop(site);
    let mut compared = BTreeMap::new();
    let differences = compare(0, &single.answers[0], &both.answers[0], &mut compared);
    json!({
        "lives": [own.len(), theirs.len()],
        "compared": compared,
        "answered": census(kind, &[both.answers[0].clone(), Vec::new()]),
        "collisions": {"the neighbour's operations at the same time": neighbour.answers[1].len()},
        "again": single.again + both.again + neighbour.again,
        "differences": differences.iter().map(Difference::line).collect::<Vec<_>>(),
        "control": control,
        "shortest": Value::Null,
    })
}

/// A directed run with `NEIGHBOUR_PLANT=1`: before the first project's session has made a pass, the neighbour's route at
/// its own project imports a history segment under the same session id by `state_sync`, as the isolation target's
/// probe 6.13 folds a session of its own. Then the first project's route sends its first pass, of three typed
/// messages. The pass's answer is held against the one on a data root with no neighbour: whether it committed, and
/// whether it holds the neighbour's text.
fn plant() -> usize {
    use super::site::{Site, open_route};
    use super::support::direct_host::try_request_json;
    const SEGMENT: &str = "the falcon budget is nine thousand";
    // With `NEIGHBOUR_PLANT=other` the first project's messages carry ids that the planted segment does not name.
    let other = std::env::var("NEIGHBOUR_PLANT").is_ok_and(|word| word == "other");
    let ids = if other {
        ["x-1", "x-2", "x-3"]
    } else {
        ["m-1", "m-2", "m-3"]
    };
    let said = [
        (ids[0], "Remember the harbor rule."),
        (ids[1], "The boats leave in march."),
        (ids[2], "What is next?"),
    ];
    let profiles = [("pi", "pi"), ("opencode", "opencode-aisdk")];
    runtime().block_on(async {
        let dirs = Dirs::new();
        let mut found = 0;
        for (harness, profile) in profiles {
            let mut given = Vec::new();
            for neighbour in [false, true] {
                let site = Site::start(&dirs).await;
                let client = site.client();
                let ask = async |root: &std::path::Path, body: Value| {
                    let route = open_route(client, root, harness, "s-1", None).await;
                    let answer = try_request_json(client, route, body).await;
                    client.close_route(route).await.expect("the route closes");
                    answer.unwrap_or_else(|error| json!({"error": error.to_string()}))
                };
                let mut planted = Vec::new();
                if neighbour {
                    let segment = json!({"sequence": 1, "start_message": 1, "end_message": 2,
                        "start_message_id": "m-1#0", "end_message_id": "m-2#0", "content": SEGMENT, "p1": SEGMENT});
                    let import = json!({"method": "state_sync", "session_id": "s-1", "shadow_generation": 0,
                        "expected_shadow_seq": 0, "seed_boundary_id": "m-2#0", "history_segments": [segment]});
                    let recomp = json!({"method": "session.recomp", "session_id": "s-1", "command_id": "c-0"});
                    for body in [import.clone(), recomp, import] {
                        let answer = ask(&dirs.projects[1], body).await;
                        planted.push(json!({"ok": answer["ok"], "error": answer["error"], "row_version": answer["row_version"]}));
                    }
                }
                let mut parent = Value::Null;
                let window: Vec<Value> = (said.iter())
                    .map(|(mid, text)| match profile {
                        "pi" => json!({"type": "message", "id": mid,
                            "parentId": std::mem::replace(&mut parent, json!(mid)),
                            "message": {"role": "user", "content": text, "timestamp": 1_700_000_000_000_u64}}),
                        _ => json!({"info": {"id": mid, "sessionID": "s-1", "role": "user",
                            "time": {"created": 1_700_000_000_000_u64}}, "parts": [{"type": "text", "text": text}]}),
                    })
                    .collect();
                let pass = json!({"kind": "transform", "boundary": null, "base_revision": "base-1",
                    "serializer_profile": profile, "session_id": "s-1", "render_config": "config-1",
                    "native_messages": window});
                let answer = ask(&dirs.projects[0], pass).await;
                let text = answer.to_string();
                let holds = text.contains(SEGMENT);
                // Where the text stands in the answer: what leads up to it, for a reader of the run.
                if let Some(at) = text.find(SEGMENT) {
                    let from = text[..at].char_indices().rev().nth(360).map_or(0, |(place, _)| place);
                    println!("neighbour-plant-where {profile}: {}", &text[from..at + SEGMENT.len()]);
                }
                // The recipe's operations by their kind, each with what it names but a text: which of the window's
                // messages the pass keeps, and whether the first project's own typed words still stand in it.
                let operations = answer["operations"].as_array().cloned().unwrap_or_default();
                let kinds: Vec<Value> = (operations.iter())
                    .map(|operation| {
                        let mut brief = operation.clone();
                        if let Some(values) = brief.get_mut("values") {
                            *values = json!(values.as_array().map_or(0, Vec::len));
                        }
                        brief
                    })
                    .collect();
                let own: Vec<bool> = said.iter().map(|(_, typed)| text.contains(typed)).collect();
                println!("neighbour-plant-recipe {profile} neighbour={neighbour}: {} own typed words in the answer: {own:?}", json!(kinds));
                println!("neighbour-plant {}", json!({"profile": profile, "neighbour": neighbour, "planted": planted,
                    "pass": {"status": answer["status"], "committed": answer["committed"], "error": answer["error"],
                        "holds_the_neighbours_text": holds}}));
                given.push((answer["committed"].clone(), holds));
            }
            found += usize::from(given[0] != given[1]);
        }
        found
    })
}

/// A directed run with `NEIGHBOUR_GATEWAY_ID=1`: a plugin's route of a second project carries the session id that a
/// gateway derives for the first tenant's binding, `gw-` and a digest of the workspace id, the principal and the host
/// session, which Pi takes by `--session-id`. The route sends the calls that name a session; the first tenant's Find
/// and Read through its gateway are held against those on a data root with no neighbour.
fn gateway_id() -> usize {
    use super::site::{Site, open_route};
    use super::support::direct_host::try_request_json;
    use super::support::gateway_process::GatewayProcess;
    use daemon::kernel_route_fixtures::route_request;
    use portable_contract::BindRequest;
    use portable_gateway::{SeedMemory, SeedStatement, internal_session, seed_as};
    runtime().block_on(async {
        let dirs = Dirs::new();
        let (workspace, principal, host_session) = ("acme", "ada", "s-1");
        let derived = internal_session(workspace, principal, host_session);
        let mut answers = Vec::new();
        for neighbour in [false, true] {
            let site = Site::start(&dirs).await;
            let client = site.client();
            let list = |word: &str| vec![word.to_owned()];
            let bind = BindRequest {
                request_id: "b-1".to_owned(),
                versions: vec![1, 2],
                workspace: workspace.to_owned(),
                principal: principal.to_owned(),
                host_session: host_session.to_owned(),
                sources: list("memory"),
                operations: [list("find"), list("read")].concat(),
                directory: None,
                existing_project: false,
            };
            let statement = SeedStatement::Put {
                name: "launch",
                memory: SeedMemory::tool("FACT", "the harbor opens at six"),
                writer: principal,
            };
            let written = seed_as(&site.config(&dirs), &bind, &statement, portable_gateway::SeedStanding::Unnamed).await;
            let written = written.expect("the tenant's memory is written");
            let mut process = GatewayProcess::start(&site.root, &[]);
            let bound = process.exchange(&json!({"bind": serde_json::to_value(&bind).expect("a Bind encodes")}));
            let handle = bound["handle"].as_str().expect("a binding").to_owned();
            let mut said = Vec::new();
            if neighbour {
                let root = &dirs.projects[1];
                let route = open_route(client, root, "pi", &derived, None).await;
                let mut capture = route_request("memory.capture", &derived, root);
                capture["messages"] = json!([{"id": "typed-0", "role": "user", "text": "use tabs in the harbor scripts"}]);
                let calls = [
                    capture,
                    json!({"method": "todo_state.set", "session_id": derived, "owner_message_id": "p-0",
                        "state_json": r#"[{"content":"mail the ledger","status":"pending","priority":"high"}]"#}),
                    json!({"method": "session.flush", "session_id": derived}),
                    json!({"method": "session.status", "session_id": derived}),
                    json!({"method": "session.delete", "session_id": derived}),
                ];
                for call in calls {
                    let answer = try_request_json(client, route, call.clone()).await;
                    let answer = answer.unwrap_or_else(|error| json!({"error": error.to_string()}));
                    said.push(json!({"method": call["method"], "ok": answer["ok"], "state": answer["state"],
                        "error": answer["error"], "deleted_rows": answer["deleted_rows"]}));
                }
                client.close_route(route).await.expect("the neighbour's route closes");
            }
            let find = json!({"find": {"request_id": "f-1", "handle": handle, "query": "harbor", "sources": ["memory"],
                "limit": 8, "deadline_ms": 5000}});
            let read = json!({"read": {"request_id": "r-1", "handle": handle, "source": "memory",
                "key": written.object_id, "revision": written.revision, "deadline_ms": 5000}});
            let (found, content) = (plain(&process.exchange(&find)), plain(&process.exchange(&read)));
            println!("neighbour-gateway-id {}", json!({"neighbour": neighbour, "session": derived, "said": said,
                "find": found, "read": content}));
            answers.push((found, content));
        }
        usize::from(answers[0] != answers[1])
    })
}
