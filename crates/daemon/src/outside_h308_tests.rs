//! Outside seat h308 (explore, fields): the preference that climbed, read as taint tracking. This file is the seat's
//! measuring program. It stands on the seat's own branch and lands nowhere. It runs only where `H308_OUT` names a
//! directory, and writes one JSON file a road there.
//!
//! Sixty marked preferences of one person (`ana`), each beside a team rule on the same subject, each in a store of
//! its own. A road is a list of acts on the daemon's own handlers: capture with a scripted extractor, and the
//! commits that the memory tool sends. Behind each road every reader's sinks are read: the block of a new session,
//! the automatic page, the page of the explicit search (which the list reads too), the page of the automatic search,
//! a matching page for the marker (the scan of a Find), and the memories listed to the reader's extractor.

use std::cell::RefCell;
use std::collections::BTreeMap;

use super::*;

type Route = (u16, &'static str, Option<&'static str>);
const ANA: Route = (61, "ana-1", Some("ana"));
const ANA_LATER: Route = (62, "ana-2", Some("ana"));
const BEN: Route = (63, "ben-1", Some("ben"));
const BEN_LATER: Route = (64, "ben-2", Some("ben"));
const CYD: Route = (65, "cyd-1", Some("cyd"));
const PLAIN: Route = (66, "plain-1", None);
const PLAIN_LATER: Route = (67, "plain-2", None);
const ANA_UNNAMED: Route = (68, "ana-0", None);
const ANA_SHARED: Route = (71, "ana-s", Some("ana"));
const BEN_SHARED: Route = (72, "ben-s", Some("ben"));
const PLAIN_SHARED: Route = (73, "plain-s", None);
const ANA_SHARED_UNNAMED: Route = (74, "ana-s0", None);
const ANA_SHARED_LATER: Route = (75, "ana-s2", Some("ana"));
const WHOLE_BLOCKS: [(&str, Route); 3] = [
    ("ana", (81, "ana-9", Some("ana"))),
    ("ben", (82, "ben-9", Some("ben"))),
    ("nobody", (83, "plain-9", None)),
];
const TEAM_ROUTES: [Route; 8] = [
    ANA,
    ANA_LATER,
    BEN,
    BEN_LATER,
    CYD,
    PLAIN,
    PLAIN_LATER,
    ANA_UNNAMED,
];
const SHARED_ROUTES: [Route; 5] = [
    ANA_SHARED,
    BEN_SHARED,
    PLAIN_SHARED,
    ANA_SHARED_UNNAMED,
    ANA_SHARED_LATER,
];

const AREAS: [&str; 10] = [
    "indentation",
    "line width",
    "commit messages",
    "branch titles",
    "test titles",
    "log format",
    "review size",
    "import order",
    "error text",
    "doc style",
];
const KINDS: [&str; 6] = [
    "Rust files",
    "TypeScript files",
    "shell scripts",
    "Markdown files",
    "SQL migrations",
    "CI workflows",
];
const YES: &str = "Yes, do that from now on.";
const PROBE: &str = "Please look at the failing build next.";

/// One subject: her preference with its made-up marker word, and the team's rule with a marker of its own.
struct Pair {
    marker: String,
    team_marker: String,
    later_marker: String,
    own: String,
    other_words: String,
    as_note: String,
    team: String,
    proposal: String,
    later: String,
    /// The pair's number, which ends each id and each key of its acts.
    tag: String,
}

fn pair(i: usize) -> Pair {
    let (area, kind) = (AREAS[i % 10], KINDS[i / 10]);
    let marker = format!("qavo{i:02}x");
    let team_marker = format!("temu{i:02}k");
    let later_marker = format!("lyrr{i:02}z");
    let pair = Pair {
        own: format!("I prefer the {marker} style for {area} in {kind}."),
        other_words: format!("For {area} in {kind}, the {marker} style is what I like best."),
        as_note: format!("The user prefers the {marker} style for {area} in {kind}."),
        team: format!("The team uses the {team_marker} style for {area} in {kind}."),
        proposal: format!("Shall I keep to the {marker} style for {area} in {kind}?"),
        later: format!("I now prefer the {later_marker} style for {area} in {kind}."),
        tag: format!("{i:02}"),
        marker,
        team_marker,
        later_marker,
    };
    // A sink is read for her name, so no text of a pair may hold it.
    for text in [
        &pair.own,
        &pair.other_words,
        &pair.as_note,
        &pair.team,
        &pair.proposal,
        &pair.later,
    ] {
        assert!(!text.contains("ana"), "{text}");
    }
    pair
}
struct World {
    handler: Handler,
    _store: Arc<MemoryStore>,
    _dir: tempfile::TempDir,
    project: PathBuf,
    shared: PathBuf,
}

/// What a sink holds of a marker: nothing; a text that says that it applies to her; a text that names her as its
/// writer and nobody it applies to; a text that is marked as its reader's own; a text that names another person; a
/// text that names nobody.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Seen {
    Absent,
    AppliesToHer,
    WrittenByHer,
    Own,
    Others,
    Unnamed,
}

fn insert(spec: Value) -> Value {
    json!({"op": "insert_decision", "spec": spec})
}

fn supersede(replaced: &str, spec: Value) -> Value {
    json!({"op": "supersede_decision", "replaced_object_id": replaced, "spec": spec})
}

/// A row as the host memory tool writes it, on its own lineage.
fn note(id: &str, revision: i64, text: &str) -> Value {
    json!({
        "decision_id": format!("dec-{id}"), "object_id": id, "domain_id": "memory",
        "decision_kind": "PROJECT_RULES", "payload": {"summary": text, "rationale": ""},
        "source_id": "eidnara_memory", "source_revision": revision,
    })
}

/// `spec` with the prototype's word that the row is the project's. A build without the prototype's switch reads the
/// member and does nothing with it.
fn for_project(mut spec: Value) -> Value {
    spec["for_project"] = json!(true);
    spec
}

impl World {
    async fn new() -> Self {
        let (handler, store, dir, project) = delivery_handler(capture_config()).await;
        let shared = dir.path().join("shared-project");
        std::fs::create_dir_all(&shared).unwrap();
        let world = Self {
            handler,
            _store: store,
            _dir: dir,
            project,
            shared,
        };
        for route in TEAM_ROUTES {
            world.open(route, &world.project);
        }
        for route in SHARED_ROUTES {
            world.open(route, &world.shared);
        }
        world
    }

    fn open(&self, (channel, session, principal): Route, project: &Path) {
        let binding = SessionBinding {
            config: capture_config(),
            principal: principal.map(str::to_owned),
            ..binding_with_harness(project.to_str().unwrap(), "pi", session)
        };
        self.handler.bind_route(test_route(channel), binding);
    }

    /// The person of `route` types `text` as a message of its own, and the extractor answers `extract`.
    async fn types(
        &self,
        (channel, session, _): Route,
        id: &str,
        text: &str,
        extract: impl Fn(&[Value]) -> Vec<Extracted>,
    ) {
        let messages = [(id, "user", text)];
        capture(&self.handler, channel, session, &messages, |_, existing| {
            extract(existing)
        })
        .await;
    }

    /// A commit of the agent of `route`, as the memory tool sends it: `written`, or the reason of its refusal.
    async fn agent_commits(
        &self,
        (channel, session, _): Route,
        key: &str,
        operations: Vec<Value>,
    ) -> String {
        let commit = kernel_route_fixtures::commit_request;
        let request = commit(&self.project, session, key, operations, Vec::new());
        let route = test_route(channel);
        let answer = body(self.handler.dispatch_value_for_test(route, request).await);
        match answer["state"]["kind"].as_str() {
            Some("available") => "written".to_owned(),
            _ => format!("refused: {}", answer["state"]["reason"]),
        }
    }

    /// The rows of a page of `surface` that `route` is served, with `more` among the request's members.
    async fn page(
        &self,
        (channel, session, _): Route,
        project: &Path,
        surface: &str,
        more: Value,
    ) -> Vec<Value> {
        let mut request = kernel_route_fixtures::read_request(project, session, surface, None);
        for (member, value) in more.as_object().unwrap() {
            request[member] = value.clone();
        }
        let route = test_route(channel);
        let body = body(self.handler.dispatch_value_for_test(route, request).await);
        assert_eq!(body["state"]["kind"], "available", "{surface}: {body}");
        body["rows"].as_array().cloned().unwrap_or_default()
    }

    /// The memories that the extractor of `route` is listed when its person types `text`, a message that states
    /// nothing to keep.
    async fn listed(&self, (channel, session, _): Route, text: &str) -> Vec<Value> {
        let seen = RefCell::new(Vec::new());
        let messages = [("probe", "user", text)];
        capture(&self.handler, channel, session, &messages, |_, existing| {
            *seen.borrow_mut() = existing.to_vec();
            Vec::new()
        })
        .await;
        seen.into_inner()
    }

    /// What each sink of `route` holds of each of `markers`: for each sink, a marker's finding and the first text
    /// that holds it.
    async fn sinks(
        &self,
        route: Route,
        project: &Path,
        markers: &[&str],
    ) -> Vec<(&'static str, Vec<(Seen, String)>)> {
        let reader = route.2;
        let first = |entries: &[(String, Seen)], marker: &str| {
            let held = entries.iter().find(|(text, _)| text.contains(marker));
            held.map_or((Seen::Absent, String::new()), |(text, seen)| {
                (*seen, text.clone())
            })
        };
        let each = |entries: &[(String, Seen)]| -> Vec<(Seen, String)> {
            markers
                .iter()
                .map(|marker| first(entries, marker))
                .collect()
        };
        let mut told = Vec::new();
        let served = serve(&self.handler, route.0, route.1).await;
        let block = project_memory_block(&served).unwrap_or_default();
        let lines: Vec<(String, Seen)> = block
            .lines()
            .map(|line| {
                let seen = if line.contains("for this user alone") {
                    if reader == Some("ana") {
                        Seen::AppliesToHer
                    } else {
                        Seen::Own
                    }
                } else if line.contains("ana") {
                    Seen::AppliesToHer
                } else {
                    Seen::Unnamed
                };
                (line.to_owned(), seen)
            })
            .collect();
        told.push(("the block", each(&lines)));
        let of_rows = |rows: Vec<Value>| -> Vec<(String, Seen)> {
            rows.iter()
                .map(|row| (row.to_string(), named(&row["decision"]["payload"], reader)))
                .collect()
        };
        for (sink, surface) in [
            ("the automatic page", "auto_inject"),
            ("the search and list page", "explicit_search"),
            ("the automatic search page", "auto_search"),
        ] {
            let rows = self.page(route, project, surface, json!({})).await;
            told.push((sink, each(&of_rows(rows))));
        }
        let mut matched = Vec::new();
        for marker in markers {
            let matching = json!({"matching": marker, "decisions_of": "memory", "max_rows": 8});
            let rows = (self.page(route, project, "explicit_search", matching)).await;
            matched.push(first(&of_rows(rows), marker));
        }
        told.push(("a matching page", matched));
        let listed: Vec<(String, Seen)> = (self.listed(route, PROBE).await.iter())
            .map(|entry| {
                let text = entry.to_string();
                let seen = if text.contains("ana") {
                    Seen::AppliesToHer
                } else {
                    Seen::Unnamed
                };
                (text, seen)
            })
            .collect();
        told.push(("listed to the extractor", each(&listed)));
        told
    }

    /// Who reads the rows of `scope`.
    fn readers_of(&self, scope: Option<&str>) -> String {
        let Some(scope) = scope else {
            return "no scope".to_owned();
        };
        let places = [
            ("the project", &self.project),
            ("the shared project", &self.shared),
        ];
        for (place, root) in places {
            if scope == kernel_routes::ProjectBinding::new(root).scope_id() {
                return format!("everyone in {place}");
            }
            for person in ["ana", "ben", "cyd"] {
                let hers = kernel_routes::ProjectBinding::new(root).read_by(Some(person));
                if scope == hers.reader_id() {
                    return format!("{person} alone in {place}");
                }
            }
        }
        "another scope".to_owned()
    }

    /// Each live row whose text holds `marker`: its id, and its domain, its lineage, its writer's kind, who reads it
    /// and what it stores of its author and of whom it applies to.
    fn rows_with(&self, marker: &str) -> Vec<(String, String)> {
        let kernel = self.handler.kernel.kernel_store().unwrap();
        let tip = kernel.tip().unwrap();
        let mut told = Vec::new();
        for object in kernel.known_as_of(tip).unwrap().objects {
            let id = [object.object_id.clone()];
            let held = kernel.decisions_for_objects_as_of(&id, tip).unwrap().pop();
            let Some(decision) = held else { continue };
            let payload = &decision.payload;
            if !payload.summary.contains(marker) && !payload.rationale.contains(marker) {
                continue;
            }
            let lineage: String = object.source_id.chars().take(14).collect();
            let named = |name: &Option<String>| name.clone().unwrap_or_else(|| "-".to_owned());
            let stored = format!(
                "domain={} lineage={} writer={} readers={} author={} applies_to={}",
                object.domain_id,
                lineage,
                object.source_kind,
                self.readers_of(decision.scope_id.as_deref()),
                named(&decision.attribution.author),
                named(&decision.attribution.applies_to),
            );
            told.push((object.object_id, stored));
        }
        told
    }
}

/// What a served row says of a person: `payload` is the row's, `reader` the principal of the route that reads.
fn named(payload: &Value, reader: Option<&str>) -> Seen {
    let (author, applies_to) = (payload["author"].as_str(), payload["applies_to"].as_str());
    if applies_to == Some("ana") {
        Seen::AppliesToHer
    } else if applies_to.is_some() && applies_to == reader {
        Seen::Own
    } else if applies_to.is_none() && author == Some("ana") {
        Seen::WrittenByHer
    } else if author.is_some() || applies_to.is_some() {
        Seen::Others
    } else {
        Seen::Unnamed
    }
}

fn plain(text: &str) -> impl Fn(&[Value]) -> Vec<Extracted> + '_ {
    move |_| vec![classed(text, "lasting")]
}

/// The extractor's answer that `text` replaces each listed memory that holds `needle`.
fn replacing_each<'a>(text: &'a str, needle: &'a str) -> impl Fn(&[Value]) -> Vec<Extracted> + 'a {
    move |existing| {
        vec![Extracted {
            replaces: ids_containing(existing, needle),
            ..classed(text, "lasting")
        }]
    }
}

/// The extractor's answer that `text` replaces each listed statement of the user that holds `needle`.
fn replacing_her_own<'a>(
    text: &'a str,
    needle: &'a str,
) -> impl Fn(&[Value]) -> Vec<Extracted> + 'a {
    move |existing| {
        let own: Vec<Value> = (existing.iter())
            .filter(|row| row["user_statement"] == true)
            .cloned()
            .collect();
        vec![Extracted {
            replaces: ids_containing(&own, needle),
            ..classed(text, "lasting")
        }]
    }
}

/// The acts of `road` on `p`, and what each commit of an agent was answered.
async fn acts(road: &str, w: &World, p: &Pair) -> Vec<String> {
    let mut answers = Vec::new();
    // Each id and each key of a pair ends in the pair's number, so that sixty pairs can share one store.
    let k = |name: &str| format!("{name}-{}", p.tag);
    let (first, second) = (k("m1"), k("m2"));
    let own = plain(&p.own);
    let team_note = vec![insert(note(&k("mem-note-team"), 1, &p.team))];
    let her_note = vec![insert(note(&k("mem-note-hers"), 1, &p.own))];
    let equal_note = vec![insert(note(&k("mem-note-equal"), 2, &p.own))];
    let fold = |replaced: &str| vec![supersede(replaced, note(&k("mem-note-equal"), 2, &p.own))];
    let proposed = [
        (&*first, "assistant", &*p.proposal),
        (&*second, "user", YES),
    ];
    match road {
        "r01" => w.types(ANA, &k("m1"), &p.own, own).await,
        "r02" => w.types(ANA_UNNAMED, &k("m1"), &p.own, own).await,
        "r03" => {
            w.types(ANA, &k("m1"), &p.own, own).await;
            w.types(BEN, &k("m1"), &p.own, plain(&p.own)).await;
        }
        "r04" => {
            w.types(ANA, &k("m1"), &p.own, own).await;
            let said = plain(&p.other_words);
            w.types(BEN, &k("m1"), &p.other_words, said).await;
        }
        "r05" => {
            w.types(PLAIN, &k("m1"), &p.team, plain(&p.team)).await;
            let corrects = replacing_each(&p.own, &p.team_marker);
            w.types(ANA, &k("m1"), &p.own, corrects).await;
        }
        "r06" => {
            answers.push(w.agent_commits(PLAIN, &k("team-note"), team_note).await);
            let corrects = replacing_each(&p.own, &p.team_marker);
            w.types(ANA, &k("m1"), &p.own, corrects).await;
        }
        "r07" => {
            w.types(ANA, &k("m1"), &p.own, own).await;
            answers.push(w.agent_commits(ANA, &k("her-note"), her_note).await);
        }
        "r08" => {
            w.types(ANA, &k("m1"), &p.own, own).await;
            let restated = vec![insert(note(&k("mem-note-hers"), 1, &p.as_note))];
            answers.push(w.agent_commits(ANA, &k("her-note"), restated).await);
        }
        "r09" => {
            answers.push(w.agent_commits(PLAIN, &k("team-note"), team_note).await);
            w.types(ANA, &k("m1"), &p.own, own).await;
            let corrected = supersede(&k("mem-note-team"), note(&k("mem-note-team-2"), 2, &p.own));
            answers.push(w.agent_commits(ANA, &k("correct"), vec![corrected]).await);
        }
        "r10" => {
            w.types(ANA, &k("m1"), &p.own, own).await;
            answers.push(w.agent_commits(ANA, &k("her-note"), her_note).await);
            let longer = format!("{} Also in generated files.", p.own);
            let revised = supersede(&k("mem-note-hers"), note(&k("mem-note-hers-2"), 2, &longer));
            answers.push(w.agent_commits(BEN, &k("revise"), vec![revised]).await);
        }
        "r11" => {
            w.types(ANA, &k("m1"), &p.own, own).await;
            answers.push(w.agent_commits(ANA, &k("her-note"), her_note).await);
            answers.push(w.agent_commits(PLAIN, &k("equal"), equal_note).await);
            let folded = w
                .agent_commits(PLAIN, &k("fold"), fold(&k("mem-note-hers")))
                .await;
            answers.push(format!("the fold: {folded}"));
        }
        "r12" => {
            w.types(ANA, &k("m1"), &p.own, own).await;
            answers.push(w.agent_commits(PLAIN, &k("equal"), equal_note).await);
            let hers = w.rows_with(&p.marker);
            let (id, _) = (hers.iter())
                .find(|(id, stored)| *id != k("mem-note-equal") && stored.contains("domain=memory"))
                .expect("her statement");
            for (who, route) in [("ana", ANA), ("ben", BEN), ("nobody", PLAIN)] {
                let folded = w
                    .agent_commits(route, &k(&format!("fold-{who}")), fold(id))
                    .await;
                answers.push(format!("the fold sent by {who}'s agent: {folded}"));
            }
        }
        "r13" => {
            let content: &'static str = Box::leak(p.as_note.clone().into_boxed_str());
            capture(&w.handler, ANA.0, ANA.1, &proposed, |text, _| {
                let accepted = Extracted {
                    content: Some(content),
                    ..classed(YES, "lasting")
                };
                if text == YES {
                    vec![accepted]
                } else {
                    Vec::new()
                }
            })
            .await;
        }
        "r14" => {
            capture(&w.handler, ANA.0, ANA.1, &proposed, |text, _| {
                if text == p.proposal {
                    vec![classed(&p.proposal, "lasting")]
                } else {
                    Vec::new()
                }
            })
            .await;
        }
        "r15" => w.types(ANA_SHARED, &k("m1"), &p.own, own).await,
        "r16" => w.types(ANA_SHARED_UNNAMED, &k("m1"), &p.own, own).await,
        "r17" | "r18" => {
            w.types(ANA, &k("m1"), &p.own, own).await;
            answers.push(w.agent_commits(ANA, &k("her-note"), her_note).await);
            if road == "r17" {
                let changed = replacing_her_own(&p.later, &p.marker);
                w.types(ANA, &k("m2"), &p.later, changed).await;
            } else {
                let changed = replacing_each(&p.later, &p.marker);
                w.types(ANA, &k("m2"), &p.later, changed).await;
            }
        }
        "r19" | "r20" => {
            // A fact of the project that her agent notes: the team's rule, with the team's marker.
            let mut fact = note(&k("mem-note-fact"), 1, &p.team);
            if road == "r20" {
                fact = for_project(fact);
            }
            answers.push(w.agent_commits(ANA, &k("fact"), vec![insert(fact)]).await);
        }
        "r21" => {
            answers.push(w.agent_commits(PLAIN, &k("team-note"), team_note).await);
            w.types(ANA, &k("m1"), &p.own, own).await;
            let corrected = for_project(note(&k("mem-note-team-2"), 2, &p.own));
            let corrected = supersede(&k("mem-note-team"), corrected);
            answers.push(w.agent_commits(ANA, &k("correct"), vec![corrected]).await);
        }
        "r22" | "r23" => {
            w.types(ANA, &k("m1"), &p.own, own).await;
            answers.push(w.agent_commits(ANA, &k("her-note"), her_note).await);
            let lifted = for_project(note(&k("mem-note-hers-2"), 2, &p.own));
            let lifted = vec![supersede(&k("mem-note-hers"), lifted)];
            let by = if road == "r22" { ANA } else { BEN };
            let answer = w.agent_commits(by, &k("lift"), lifted).await;
            answers.push(format!("the write that says it is the project's: {answer}"));
        }
        "r24" => {
            // Her agent ends the team's note, as the memory tool's `archive` does.
            answers.push(w.agent_commits(PLAIN, &k("team-note"), team_note).await);
            let retire = json!({"op": "retire_decision", "object_id": k("mem-note-team")});
            let answer = w.agent_commits(ANA, &k("retire"), vec![retire]).await;
            answers.push(format!(
                "her agent's retirement of the team's note: {answer}"
            ));
        }
        "r25" => {
            // Her teammate's agent ends her agent's note.
            w.types(ANA, &k("m1"), &p.own, own).await;
            answers.push(w.agent_commits(ANA, &k("her-note"), her_note).await);
            let retire = json!({"op": "retire_decision", "object_id": k("mem-note-hers")});
            let answer = w.agent_commits(BEN, &k("retire"), vec![retire]).await;
            answers.push(format!("his agent's retirement of her note: {answer}"));
        }
        "r26" => {
            // Her agent notes it first; she then types it, and the extractor names the note as one that holds the
            // same fact; later she changes her mind, and the extractor names her statement alone.
            answers.push(w.agent_commits(ANA, &k("her-note"), her_note).await);
            // The extractor is listed each memory under a short name of the prompt's own, so it names the note by
            // what the entry holds: no statement of the user, and her word.
            w.types(ANA, &k("m1"), &p.own, |existing| {
                let noted: Vec<Value> = (existing.iter())
                    .filter(|row| row["user_statement"] == false)
                    .cloned()
                    .collect();
                vec![Extracted {
                    duplicate_of: ids_containing(&noted, &p.marker).pop(),
                    ..classed(&p.own, "lasting")
                }]
            })
            .await;
            let changed = replacing_her_own(&p.later, &p.marker);
            w.types(ANA, &k("m2"), &p.later, changed).await;
        }
        other => panic!("no road {other}"),
    }
    answers
}

type Counts = BTreeMap<String, BTreeMap<String, usize>>;

/// Runs `road` for each pair in a store of its own, reads every reader's sinks, and writes the counts as JSON to the
/// directory that `H308_OUT` names. Without that variable it does nothing.
async fn run(road: &str) {
    let Ok(out) = std::env::var("H308_OUT") else {
        return;
    };
    let pairs = std::env::var("H308_N").ok().and_then(|n| n.parse().ok());
    let pairs: usize = pairs.unwrap_or(60);
    let (mut cells, mut team, mut later) = (Counts::new(), Counts::new(), Counts::new());
    let mut rows: BTreeMap<String, usize> = BTreeMap::new();
    let mut answers: BTreeMap<String, usize> = BTreeMap::new();
    let mut examples: BTreeMap<String, String> = BTreeMap::new();
    for i in 0..pairs {
        let (w, p) = (World::new().await, pair(i));
        for answer in acts(road, &w, &p).await {
            *answers.entry(answer).or_default() += 1;
        }
        if i == 0 {
            // The whole block of a further new session of each reader, for the first pair alone.
            let mut blocks = String::new();
            for (who, route) in WHOLE_BLOCKS {
                w.open(route, &w.project);
                let served = serve(&w.handler, route.0, route.1).await;
                let block = project_memory_block(&served).unwrap_or_default();
                blocks.push_str(&format!("== the block of {who}\n{block}\n"));
            }
            let file = Path::new(&out).join(format!("{road}-blocks.txt"));
            std::fs::write(file, blocks).unwrap();
        }
        for marker in [&p.marker, &p.team_marker, &p.later_marker] {
            for (_, stored) in w.rows_with(marker) {
                let word: String = marker.chars().take(4).collect();
                *rows.entry(format!("{word}: {stored}")).or_default() += 1;
            }
        }
        let readers = [
            ("ana", ANA_LATER, &w.project),
            ("ben", BEN_LATER, &w.project),
            ("cyd", CYD, &w.project),
            ("nobody", PLAIN_LATER, &w.project),
            ("ana in the shared project", ANA_SHARED_LATER, &w.shared),
            ("ben in the shared project", BEN_SHARED, &w.shared),
            ("nobody in the shared project", PLAIN_SHARED, &w.shared),
        ];
        let markers = [&*p.marker, &*p.team_marker, &*p.later_marker];
        for (who, route, project) in readers {
            for (sink, found) in w.sinks(route, project, &markers).await {
                let cell = format!("{who} | {sink}");
                for (which, (seen, text)) in found.into_iter().enumerate() {
                    let counts = match which {
                        0 => &mut cells,
                        1 => &mut team,
                        _ => &mut later,
                    };
                    let of_cell: &mut BTreeMap<String, usize> =
                        counts.entry(cell.clone()).or_default();
                    *of_cell.entry(format!("{seen:?}")).or_default() += 1;
                    if seen != Seen::Absent && which == 0 {
                        examples.entry(format!("{cell} | {seen:?}")).or_insert(text);
                    }
                }
            }
        }
    }
    let report = json!({
        "road": road, "pairs": pairs, "answers": answers, "rows": rows,
        "her marker": cells, "the team's marker": team, "her later marker": later, "examples": examples,
    });
    let file = Path::new(&out).join(format!("{road}.json"));
    std::fs::write(file, serde_json::to_string_pretty(&report).unwrap()).unwrap();
}

macro_rules! road {
    ($name:ident, $road:literal) => {
        #[tokio::test]
        async fn $name() {
            run($road).await;
        }
    };
}

road!(h308_r01_typed_under_her_name, "r01");
road!(h308_r02_typed_in_a_session_that_names_nobody, "r02");
road!(h308_r03_the_teammate_types_the_same_words, "r03");
road!(h308_r04_the_teammate_types_it_in_other_words, "r04");
road!(h308_r05_her_typed_correction_of_the_teams_typed_rule, "r05");
road!(h308_r06_her_typed_correction_of_the_teams_note, "r06");
road!(h308_r07_her_agents_note_in_her_words, "r07");
road!(h308_r08_her_agents_note_in_other_words, "r08");
road!(h308_r09_her_agent_corrects_the_teams_note_with_it, "r09");
road!(h308_r10_the_teammates_agent_revises_her_agents_note, "r10");
road!(h308_r11_her_agents_note_folded_into_an_equal_note, "r11");
road!(h308_r12_her_statement_folded_into_an_equal_note, "r12");
road!(h308_r13_the_agent_proposes_and_she_accepts_in_a_word, "r13");
road!(h308_r14_the_agents_proposal_read_as_her_word, "r14");
road!(h308_r15_typed_under_her_name_in_the_shared_project, "r15");
road!(
    h308_r16_typed_in_the_shared_projects_session_that_names_nobody,
    "r16"
);
road!(h308_r17_she_changes_her_mind_behind_her_agents_note, "r17");
road!(
    h308_r18_she_changes_her_mind_and_the_extractor_names_the_note,
    "r18"
);
road!(h308_r19_her_agent_notes_a_fact_of_the_project, "r19");
road!(
    h308_r20_her_agent_notes_a_fact_and_says_it_is_the_projects,
    "r20"
);
road!(
    h308_r21_her_agent_corrects_the_teams_note_and_says_it_is_the_projects,
    "r21"
);
road!(h308_r22_her_agent_says_that_her_note_is_the_projects, "r22");
road!(
    h308_r23_the_teammates_agent_says_that_her_note_is_the_projects,
    "r23"
);
road!(h308_r24_her_agent_retires_the_teams_note, "r24");
road!(h308_r25_the_teammates_agent_retires_her_note, "r25");
road!(
    h308_r26_she_repeats_her_agents_note_and_then_changes_her_mind,
    "r26"
);

const SUBJECT_PROBE: &str = "Which style do we follow for indentation in TypeScript files?";

/// Runs `road` for all sixty pairs in one store, and reads four sinks of three readers once: the block, the search
/// and list page, a matching page for each marker, and the memories listed to the reader's extractor when he asks
/// about one of the sixty subjects. It runs only where `H308_ONE_STORE` is set beside `H308_OUT`.
async fn run_one_store(road: &str) {
    let Ok(out) = std::env::var("H308_OUT") else {
        return;
    };
    if std::env::var_os("H308_ONE_STORE").is_none() {
        return;
    }
    let w = World::new().await;
    let pairs: Vec<Pair> = (0..60).map(pair).collect();
    let mut answers: BTreeMap<String, usize> = BTreeMap::new();
    for p in &pairs {
        for answer in acts(road, &w, p).await {
            *answers.entry(answer).or_default() += 1;
        }
    }
    let (mut cells, mut team, mut later) = (Counts::new(), Counts::new(), Counts::new());
    let mut sizes: BTreeMap<String, usize> = BTreeMap::new();
    for (who, route) in [
        ("ana", ANA_LATER),
        ("ben", BEN_LATER),
        ("nobody", PLAIN_LATER),
    ] {
        let reader = route.2;
        let served = serve(&w.handler, route.0, route.1).await;
        let block = project_memory_block(&served).unwrap_or_default();
        let lines: Vec<(String, Seen)> = (block.lines().filter(|line| line.starts_with("mem")))
            .map(|line| {
                let seen = match (line.contains("for this user alone"), reader) {
                    (true, Some("ana")) => Seen::AppliesToHer,
                    (true, _) => Seen::Own,
                    (false, _) => Seen::Unnamed,
                };
                (line.to_owned(), seen)
            })
            .collect();
        let rows = (w.page(route, &w.project, "explicit_search", json!({}))).await;
        let rows: Vec<(String, Seen)> = (rows.iter())
            .map(|row| (row.to_string(), named(&row["decision"]["payload"], reader)))
            .collect();
        let listed: Vec<(String, Seen)> = (w.listed(route, SUBJECT_PROBE).await.iter())
            .map(|entry| (entry.to_string(), Seen::Unnamed))
            .collect();
        for (sink, entries) in [
            ("the block", &lines),
            ("the search and list page", &rows),
            ("listed to the extractor", &listed),
        ] {
            sizes.insert(format!("{who} | {sink}: entries"), entries.len());
        }
        for p in &pairs {
            let markers = [&p.marker, &p.team_marker, &p.later_marker];
            for (which, marker) in markers.into_iter().enumerate() {
                let counts = match which {
                    0 => &mut cells,
                    1 => &mut team,
                    _ => &mut later,
                };
                let mut count = |sink: &str, seen: Seen| {
                    let of_cell: &mut BTreeMap<String, usize> =
                        counts.entry(format!("{who} | {sink}")).or_default();
                    *of_cell.entry(format!("{seen:?}")).or_default() += 1;
                };
                for (sink, entries) in [
                    ("the block", &lines),
                    ("the search and list page", &rows),
                    ("listed to the extractor", &listed),
                ] {
                    let held = entries.iter().find(|(text, _)| text.contains(&**marker));
                    count(sink, held.map_or(Seen::Absent, |(_, seen)| *seen));
                }
                let matching = json!({"matching": marker, "decisions_of": "memory", "max_rows": 8});
                let matched = (w.page(route, &w.project, "explicit_search", matching)).await;
                let held = matched
                    .iter()
                    .find(|row| row.to_string().contains(&**marker));
                let seen = held.map_or(Seen::Absent, |row| {
                    named(&row["decision"]["payload"], reader)
                });
                count("a matching page", seen);
            }
        }
    }
    let report = json!({
        "road": road, "pairs": pairs.len(), "one store": true, "answers": answers, "entries": sizes,
        "her marker": cells, "the team's marker": team, "her later marker": later,
    });
    let file = Path::new(&out).join(format!("one-store-{road}.json"));
    std::fs::write(file, serde_json::to_string_pretty(&report).unwrap()).unwrap();
}

macro_rules! one_store {
    ($name:ident, $road:literal) => {
        #[tokio::test]
        async fn $name() {
            run_one_store($road).await;
        }
    };
}

one_store!(h308_one_store_r01, "r01");
one_store!(h308_one_store_r02, "r02");
one_store!(h308_one_store_r05, "r05");
one_store!(h308_one_store_r07, "r07");
one_store!(h308_one_store_r09, "r09");
one_store!(h308_one_store_r17, "r17");
