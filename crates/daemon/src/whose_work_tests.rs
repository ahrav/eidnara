//! Outside seat h421 (explore, system). A measurement, and no test of the product: which connected host each piece of
//! capture's model work is handed to where more than one host is connected to one daemon, and how long a session's
//! piece waits behind the lease of its queue. A case binds its routes as the plugins and a contract host's gateway do,
//! has each session's user type one sentence that holds the session's mark, and lets the hosts ask for work in a
//! stated order. A row names the sessions whose sentences a piece was made from and the host that was handed it.
//!
//! Each case runs under the rule of the default branch ([`Rule::Tip`]) and, where it bears on the case, under one of
//! the seat's two prototypes, which a desk turns on for itself ([`Rule::OwnFirst`], [`Rule::SessionLeases`]). It
//! prints its rows, and asserts what each rule did on the seat's host, so a change of a rule shows as a failure that
//! names the row. The rows of the waits are printed and not asserted.
//!
//! Run: `cargo test -p daemon --lib --locked whose_work -- --nocapture --test-threads=1`, and for the wait behind a
//! holder that says nothing, which takes 180 s by the machine's clock:
//! `cargo test -p daemon --lib --locked whose_work_the_wait_behind_a_silent_holder -- --ignored --nocapture`

use super::*;
use crate::config::StatementReadingConfig;
use crate::memory_capture::{
    CAPTURE_SYSTEM_PROMPT, STATEMENT_CHANGE_SYSTEM_PROMPT, STATEMENT_READING_SYSTEM_PROMPT,
};

/// One route of a session, with the calls that its client makes.
struct Host<'h> {
    handler: &'h Handler,
    route: u16,
    /// Harness, session and, where the route names one, principal.
    name: String,
    binding: SessionBinding,
}

impl<'h> Host<'h> {
    fn bind(handler: &'h Handler, route: u16, binding: SessionBinding) -> Self {
        let principal = binding.principal.as_deref();
        let principal = principal.map(|it| format!("/{it}")).unwrap_or_default();
        let name = format!("{}/{}{principal}", binding.harness, binding.session);
        handler.bind_route(test_route(route), binding.clone());
        Self {
            handler,
            route,
            name,
            binding,
        }
    }

    fn request(&self, method: &str, fields: Value) -> Value {
        let mut request = json!({"method": method, "session_id": self.binding.session});
        let fields = fields.as_object().unwrap().clone();
        request.as_object_mut().unwrap().extend(fields);
        request
    }

    /// The sentence that this session's user types. It holds the session's mark and no other's.
    fn sentence(&self) -> String {
        format!(
            "Keep the file {} under version control.",
            mark(&self.binding.session)
        )
    }

    /// The user types the session's sentence, and the session's client offers it to capture.
    async fn types(&self) {
        let id = format!("{}-m1", self.binding.session);
        let messages = json!({"messages": [{"id": id, "role": "user", "text": self.sentence()}]});
        let request = self.request("memory.capture", messages);
        let route = test_route(self.route);
        let said = tool_body(self.handler.handle_memory_capture(route, &request).await);
        assert_eq!(said["state"], "accepted", "{}: {said}", self.name);
    }

    async fn next(&self) -> Value {
        let request = self.request("memory.capture.next", json!({}));
        let route = test_route(self.route);
        tool_body(
            self.handler
                .handle_native_capture_next(route, &request)
                .await,
        )
    }

    /// Answers `work` as a model that finds nothing to keep, and names a model where the work did.
    async fn answer(&self, work: &Value) -> Value {
        let output = match kind_of(work) {
            "reading" => json!({"statements": []}),
            "changes" => json!({"changes": []}),
            _ => {
                let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
                let messages = prompt["messages"].as_array().unwrap().iter();
                let decisions: Vec<Value> = messages
                    .map(|message| json!({"message_id": message["id"], "memories": []}))
                    .collect();
                json!({"version": 1, "decisions": decisions})
            }
        };
        let mut fields = json!({"lease": work["lease"], "output": output.to_string()});
        if let Some(model) = work.get("model") {
            fields["model"] = model.clone();
        }
        let request = self.request("memory.capture.submit", fields);
        let route = test_route(self.route);
        tool_body(
            self.handler
                .handle_native_capture_submit(route, &request)
                .await,
        )
    }

    /// The session's host goes away: its route is gone.
    fn leaves(&self) {
        self.handler.unbind_route(test_route(self.route));
    }
}

/// The mark of a session's sentence.
fn mark(session: &str) -> String {
    format!("{session}-marker.txt")
}

/// Which of capture's three requests `work` is, by its instructions.
fn kind_of(work: &Value) -> &'static str {
    match work["system"].as_str().unwrap() {
        CAPTURE_SYSTEM_PROMPT => "extraction",
        STATEMENT_READING_SYSTEM_PROMPT => "reading",
        STATEMENT_CHANGE_SYSTEM_PROMPT => "changes",
        _ => "other",
    }
}

/// A route of `harness` for `session`, with capture on, as a plugin or a contract host's gateway opens one.
fn route_of(project: &Path, harness: &str, session: &str) -> SessionBinding {
    SessionBinding {
        session: session.to_owned(),
        ..capture_binding(project, harness)
    }
}

/// The same, with the statement reading and the change reading on.
fn reading_route_of(project: &Path, harness: &str, session: &str) -> SessionBinding {
    let mut binding = route_of(project, harness, session);
    binding.config.statement_reading = StatementReadingConfig {
        enabled: true,
        model: Some("reader/model".to_owned()),
        changes: true,
    };
    binding
}

/// One piece of work: what it asks, the hosts whose sentences stand in it, and the host that was handed it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Piece {
    kind: &'static str,
    made_from: Vec<String>,
    handed_to: String,
}

impl Piece {
    /// Whether the piece holds a sentence of another session than the one that was handed it.
    fn is_foreign(&self) -> bool {
        self.made_from.iter().any(|from| *from != self.handed_to)
    }
}

/// The hosts among `all` whose sentence stands in the prompt of `work`.
fn made_from(work: &Value, all: &[&Host<'_>]) -> Vec<String> {
    let prompt = work["prompt"].as_str().unwrap();
    let holds = |host: &&&Host<'_>| prompt.contains(&mark(&host.binding.session));
    all.iter()
        .filter(holds)
        .map(|host| host.name.clone())
        .collect()
}

/// Lets `asking` ask for work in their order, round after round, until a whole round hands out nothing. The host that
/// gets a piece answers it. `all` are the hosts whose sentences a piece can hold.
async fn hand_out(asking: &[&Host<'_>], all: &[&Host<'_>]) -> Vec<Piece> {
    let mut pieces = Vec::new();
    for _round in 0..64 {
        let before = pieces.len();
        for host in asking {
            let work = host.next().await;
            if work["state"] != "work" {
                continue;
            }
            pieces.push(Piece {
                kind: kind_of(&work),
                made_from: made_from(&work, all),
                handed_to: host.name.clone(),
            });
            let settled = host.answer(&work).await;
            assert_eq!(settled["state"], "processed", "{}: {settled}", host.name);
        }
        if pieces.len() == before {
            return pieces;
        }
    }
    panic!("capture hands out work without an end: {pieces:?}");
}

/// How many sentences still wait for a model, as `host` is told: all of its queue, and those of other sessions.
fn waits(handler: &Handler, store: &MemoryStore, host: &Host<'_>) -> (u64, u64) {
    let waiting = handler.waiting_messages(store, &host.binding);
    let waiting = waiting.unwrap_or_default();
    let of = |key: &str| waiting[key].as_u64().unwrap_or(0);
    (of("count"), of("in_other_sessions"))
}

/// Prints the rows of one case.
fn print(case: &str, pieces: &[Piece], left: &[(String, (u64, u64))]) {
    println!("h421 case: {case}");
    for (index, piece) in pieces.iter().enumerate() {
        let foreign = if piece.is_foreign() { "FOREIGN" } else { "own" };
        println!(
            "h421   piece {} | {} | made from {} | handed to {} | {foreign}",
            index + 1,
            piece.kind,
            piece.made_from.join(" + "),
            piece.handed_to
        );
    }
    for (name, (count, others)) in left {
        println!(
            "h421   left waiting, as {name} is told: {count} in its queue, {others} of other sessions"
        );
    }
}

/// Which rule the daemon hands the sources of a queue out by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Rule {
    /// The default branch's: a claim takes the ripe sources of its queue, whichever session queued them, and a queue
    /// has one lease.
    Tip,
    /// The first prototype's: a plugin's claim takes its own session's ripe sources first, and those of another
    /// session where that session holds no route open or has left them for a minute.
    OwnFirst,
    /// The second prototype's: each session of a contract host holds a lease of its own.
    SessionLeases,
}

/// The two rules for a plugin's queue.
const RULES: [Rule; 2] = [Rule::Tip, Rule::OwnFirst];

async fn desk(rule: Rule) -> (Handler, Arc<MemoryStore>, tempfile::TempDir, PathBuf) {
    let desk = handler_with_store_and_kernel(Arc::default(), default_test_config()).await;
    {
        let mut native = desk.0.native_capture.lock().unwrap();
        native.own_first_for_test = Some(rule == Rule::OwnFirst);
        native.session_leases_for_test = Some(rule == Rule::SessionLeases);
    }
    desk
}

/// Has the minute passed for which the claims of other sessions leave a source to its open session.
fn the_minute_passes(handler: &Handler) {
    handler.native_capture.lock().unwrap().left_for_test = Some(Duration::ZERO);
}

/// What each of `hosts` is told of the sentences that still wait.
fn left(handler: &Handler, store: &MemoryStore, hosts: &[&Host<'_>]) -> Vec<(String, (u64, u64))> {
    let told = |host: &&Host<'_>| (host.name.clone(), waits(handler, store, host));
    hosts.iter().map(told).collect()
}

/// How many of `pieces` hold a sentence of another session than the one that was handed them.
fn foreign(pieces: &[Piece]) -> usize {
    pieces.iter().filter(|piece| piece.is_foreign()).count()
}

/// Two sessions of one harness are open, both users type, and the second session's host asks first.
#[tokio::test]
async fn whose_work_two_sessions_of_one_harness() {
    for rule in RULES {
        let (handler, store, _dir, project) = desk(rule).await;
        let s1 = Host::bind(&handler, 7, route_of(&project, "pi", "s1"));
        let s2 = Host::bind(&handler, 8, route_of(&project, "pi", "s2"));
        s1.types().await;
        s2.types().await;
        let pieces = hand_out(&[&s2, &s1], &[&s1, &s2]).await;
        print(
            &format!("{rule:?}: two Pi sessions open, both type, s2 asks first"),
            &pieces,
            &left(&handler, &store, &[&s1, &s2]),
        );
        let expected = match rule {
            // A plugin's queue is as on the default branch under the second prototype.
            Rule::Tip | Rule::SessionLeases => (1, 1),
            Rule::OwnFirst => (2, 0),
        };
        assert_eq!((pieces.len(), foreign(&pieces)), expected, "{rule:?}");
    }
}

/// The same with the statement reading and the change reading on, which ask a model about one message each.
#[tokio::test]
async fn whose_work_two_sessions_of_one_harness_with_readings() {
    for rule in RULES {
        let (handler, store, _dir, project) = desk(rule).await;
        let s1 = Host::bind(&handler, 7, reading_route_of(&project, "pi", "s1"));
        let s2 = Host::bind(&handler, 8, reading_route_of(&project, "pi", "s2"));
        s1.types().await;
        s2.types().await;
        let pieces = hand_out(&[&s2, &s1], &[&s1, &s2]).await;
        print(
            &format!("{rule:?}: two Pi sessions open with readings on, both type, s2 asks first"),
            &pieces,
            &left(&handler, &store, &[&s1, &s2]),
        );
        let expected = match rule {
            // A plugin's queue is as on the default branch under the second prototype.
            Rule::Tip | Rule::SessionLeases => (3, 3),
            Rule::OwnFirst => (4, 0),
        };
        assert_eq!((pieces.len(), foreign(&pieces)), expected, "{rule:?}");
    }
}

/// One user types, and the other session's host is the one that asks: the first is in a long turn, say. Under the
/// prototype the second session leaves the sentence to the first for a minute, and takes it then.
#[tokio::test]
async fn whose_work_one_types_and_the_other_asks() {
    for rule in RULES {
        let (handler, store, _dir, project) = desk(rule).await;
        let s1 = Host::bind(&handler, 7, reading_route_of(&project, "pi", "s1"));
        let s2 = Host::bind(&handler, 8, reading_route_of(&project, "pi", "s2"));
        s1.types().await;
        let pieces = hand_out(&[&s2], &[&s1, &s2]).await;
        let told = s2.next().await;
        print(
            &format!("{rule:?}: two Pi sessions open with readings on, s1 types, s2 alone asks"),
            &pieces,
            &left(&handler, &store, &[&s1, &s2]),
        );
        println!("h421   s2's next ask is told {told}");
        let expected = match rule {
            // A plugin's queue is as on the default branch under the second prototype.
            Rule::Tip | Rule::SessionLeases => (2, 2),
            Rule::OwnFirst => (0, 0),
        };
        assert_eq!((pieces.len(), foreign(&pieces)), expected, "{rule:?}");
        if rule == Rule::OwnFirst {
            assert_eq!(told["state"], "ready", "nothing here is for s2: {told}");
            the_minute_passes(&handler);
            let pieces = hand_out(&[&s2], &[&s1, &s2]).await;
            print(
                "OwnFirst: the same a minute later, s2 asks again",
                &pieces,
                &left(&handler, &store, &[&s1, &s2]),
            );
            assert_eq!((pieces.len(), foreign(&pieces)), (2, 2));
        }
    }
}

/// Pi beside OpenCode on one project. Pi alone asks first, then OpenCode. Each harness has a queue of its own under
/// both rules.
#[tokio::test]
async fn whose_work_pi_beside_opencode() {
    for rule in RULES {
        let (handler, store, _dir, project) = desk(rule).await;
        let pi = Host::bind(&handler, 7, route_of(&project, "pi", "s1"));
        let opencode = Host::bind(&handler, 8, route_of(&project, "opencode", "o1"));
        pi.types().await;
        opencode.types().await;
        let pieces = hand_out(&[&pi], &[&pi, &opencode]).await;
        let waiting = left(&handler, &store, &[&pi, &opencode]);
        print(
            &format!("{rule:?}: Pi beside OpenCode, both type, Pi alone asks"),
            &pieces,
            &waiting,
        );
        assert_eq!((pieces.len(), foreign(&pieces)), (1, 0), "{rule:?}");
        assert_eq!(
            waiting[1].1,
            (1, 0),
            "OpenCode's sentence waits for OpenCode"
        );
        let pieces = hand_out(&[&opencode], &[&pi, &opencode]).await;
        print(
            &format!("{rule:?}: Pi beside OpenCode, then OpenCode asks"),
            &pieces,
            &left(&handler, &store, &[&pi, &opencode]),
        );
        assert_eq!((pieces.len(), foreign(&pieces)), (1, 0), "{rule:?}");
    }
}

/// Two sessions of one harness whose routes name two principals: a queue each, under both rules.
#[tokio::test]
async fn whose_work_two_principals() {
    for rule in RULES {
        let (handler, store, _dir, project) = desk(rule).await;
        let of = |session: &str, principal: &str| SessionBinding {
            principal: Some(principal.to_owned()),
            ..route_of(&project, "pi", session)
        };
        let alice = Host::bind(&handler, 7, of("s1", "alice"));
        let bob = Host::bind(&handler, 8, of("s2", "bob"));
        alice.types().await;
        bob.types().await;
        let pieces = hand_out(&[&bob], &[&alice, &bob]).await;
        let waiting = left(&handler, &store, &[&alice, &bob]);
        print(
            &format!("{rule:?}: two Pi sessions of two principals, both type, bob's alone asks"),
            &pieces,
            &waiting,
        );
        assert_eq!((pieces.len(), foreign(&pieces)), (1, 0), "{rule:?}");
        assert_eq!(
            waiting[0].1,
            (1, 0),
            "alice's sentence waits for a route of alice"
        );
    }
}

/// A session whose user typed has ended. Another session of its harness asks and gets the sentence at once under both
/// rules; in a second desk a session of the other harness alone asks, and gets nothing and is told of nothing.
#[tokio::test]
async fn whose_work_a_session_that_ended() {
    for rule in RULES {
        for (other, expected) in [("pi", (1, 1)), ("opencode", (0, 0))] {
            let (handler, store, _dir, project) = desk(rule).await;
            let s1 = Host::bind(&handler, 7, route_of(&project, "pi", "s1"));
            s1.types().await;
            s1.leaves();
            let s2 = Host::bind(&handler, 8, route_of(&project, other, "s2"));
            let pieces = hand_out(&[&s2], &[&s1, &s2]).await;
            print(
                &format!("{rule:?}: pi/s1 types and ends, a session of {other} asks"),
                &pieces,
                &left(&handler, &store, &[&s2]),
            );
            assert_eq!(
                (pieces.len(), foreign(&pieces)),
                expected,
                "{rule:?} {other}"
            );
        }
    }
}

/// Two sessions of a contract host, on the route that the portable gateway opens. The second alone asks, the first
/// ends, and a later binding of the first session asks. A contract host's session keeps to its own under both rules.
#[tokio::test]
async fn whose_work_two_sessions_of_a_contract_host() {
    for rule in RULES {
        let (handler, store, _dir, project) = desk(rule).await;
        let host = |route, session| {
            Host::bind(
                &handler,
                route,
                route_of(&project, OBSERVATIONAL_HARNESS, session),
            )
        };
        let (h1, h2) = (host(7, "h1"), host(8, "h2"));
        h1.types().await;
        h2.types().await;
        let pieces = hand_out(&[&h2], &[&h1, &h2]).await;
        print(
            &format!("{rule:?}: two sessions of a contract host, both type, h2 alone asks"),
            &pieces,
            &left(&handler, &store, &[&h1, &h2]),
        );
        assert_eq!((pieces.len(), foreign(&pieces)), (1, 0), "{rule:?}");
        h1.leaves();
        let pieces = hand_out(&[&h2], &[&h1, &h2]).await;
        let waiting = left(&handler, &store, &[&h2]);
        print(
            &format!("{rule:?}: the same, h1 has ended, h2 asks again"),
            &pieces,
            &waiting,
        );
        assert!(pieces.is_empty(), "{rule:?}: {pieces:?}");
        assert_eq!(
            waiting[0].1,
            (1, 1),
            "h1's sentence waits, and h2 is told of it"
        );
        let again = host(9, "h1");
        let pieces = hand_out(&[&again], &[&h1, &h2]).await;
        print(
            &format!("{rule:?}: the same, a later binding of the session h1 asks"),
            &pieces,
            &left(&handler, &store, &[&again]),
        );
        assert_eq!((pieces.len(), foreign(&pieces)), (1, 0), "{rule:?}");
    }
}

/// What the end of a session reaches under the default branch's rule. The second session holds a piece that was made
/// from the first one's sentence. In one desk the first session ends, and in the other the holder does.
#[tokio::test]
async fn whose_work_the_end_of_a_session() {
    // The one who typed ends: the piece goes on under the other's lease.
    let (handler, store, _dir, project) = desk(Rule::Tip).await;
    let s1 = Host::bind(&handler, 7, route_of(&project, "pi", "s1"));
    let s2 = Host::bind(&handler, 8, route_of(&project, "pi", "s2"));
    s1.types().await;
    let work = s2.next().await;
    assert_eq!(work["state"], "work", "{work}");
    let asked_meanwhile = s1.next().await;
    s1.leaves();
    let settled = s2.answer(&work).await;
    println!("h421 case: Tip: pi/s1 types, pi/s2 holds the piece, s1 asks and then ends");
    println!(
        "h421   the piece is made from {:?}; s1's own ask while s2 holds it is told {}; s2's answer behind s1's end is told {}",
        made_from(&work, &[&s1, &s2]),
        asked_meanwhile["state"],
        settled["state"]
    );
    println!("h421   left: {:?}", left(&handler, &store, &[&s2]));
    assert_eq!(
        (&asked_meanwhile["state"], &settled["state"]),
        (&json!("pending"), &json!("processed"))
    );

    // The holder ends: the piece is handed out once more, behind the wait of its dispatch, to whoever asks then.
    let (handler, store, _dir, project) = desk(Rule::Tip).await;
    let s1 = Host::bind(&handler, 7, route_of(&project, "pi", "s1"));
    let s2 = Host::bind(&handler, 8, route_of(&project, "pi", "s2"));
    s1.types().await;
    let first = s2.next().await;
    assert_eq!(first["state"], "work", "{first}");
    s2.leaves();
    let at_once = s1.next().await;
    let asked = Instant::now();
    let mut second = at_once.clone();
    while second["state"] != "work" && asked.elapsed() < Duration::from_secs(5) {
        tokio::time::sleep(Duration::from_millis(50)).await;
        second = s1.next().await;
    }
    println!("h421 case: Tip: pi/s1 types, pi/s2 holds the piece and ends, s1 asks");
    println!(
        "h421   s1's ask at once is told {}; {} ms later it is told {}, under {} lease, made from {:?}",
        at_once["state"],
        asked.elapsed().as_millis(),
        second["state"],
        if second["lease"] == first["lease"] {
            "the same"
        } else {
            "a new"
        },
        made_from(&second, &[&s1, &s2])
    );
    assert_eq!(second["state"], "work", "{second}");
    println!(
        "h421   s1's answer is told {}",
        s1.answer(&second).await["state"]
    );
    println!("h421   left: {:?}", left(&handler, &store, &[&s1]));
}

/// How long each session's sentence waits for its answer where `sessions` sessions of `harness` type one sentence each
/// at the same moment. Each host asks every 5 ms while it holds no piece, holds a piece for `model`, which stands for
/// the time of its model's call, and answers it then. Returns the pieces that were handed out and, for each sentence
/// in the order in which they were answered for, the milliseconds from the start to the answer of its extraction.
async fn waits_behind_the_lease(
    rule: Rule,
    harness: &str,
    sessions: usize,
    model: Duration,
) -> (usize, Vec<u128>) {
    let (handler, _store, _dir, project) = desk(rule).await;
    let hosts: Vec<Host<'_>> = (0..sessions)
        .map(|index| {
            let route = 20 + u16::try_from(index).unwrap();
            Host::bind(
                &handler,
                route,
                route_of(&project, harness, &format!("w{index}")),
            )
        })
        .collect();
    for host in &hosts {
        host.types().await;
    }
    let all: Vec<&Host<'_>> = hosts.iter().collect();
    let started = Instant::now();
    let mut holding: Vec<Option<(Instant, Value)>> = vec![None; sessions];
    let (mut pieces, mut answered) = (0, Vec::new());
    while answered.len() < sessions {
        assert!(started.elapsed() < Duration::from_secs(60), "{answered:?}");
        for (index, host) in hosts.iter().enumerate() {
            match holding[index].take() {
                Some((until, work)) if Instant::now() >= until => {
                    let settled = host.answer(&work).await;
                    assert_eq!(settled["state"], "processed", "{}: {settled}", host.name);
                    if kind_of(&work) == "extraction" {
                        let at = started.elapsed().as_millis();
                        answered.extend(made_from(&work, &all).iter().map(|_| at));
                    }
                }
                Some(held) => holding[index] = Some(held),
                None => {
                    let work = host.next().await;
                    if work["state"] == "work" {
                        pieces += 1;
                        holding[index] = Some((Instant::now() + model, work));
                    }
                }
            }
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    (pieces, answered)
}

/// The wait of a sentence behind the one lease of its queue, for one to eight sessions and a model's call of 200 ms.
/// A row holds the pieces and the time at which each sentence was answered for. It asserts nothing of the times.
#[tokio::test]
async fn whose_work_the_wait_behind_the_lease() {
    let model = Duration::from_millis(200);
    for (rule, harness) in [
        (Rule::Tip, "pi"),
        (Rule::OwnFirst, "pi"),
        (Rule::Tip, OBSERVATIONAL_HARNESS),
        (Rule::SessionLeases, OBSERVATIONAL_HARNESS),
    ] {
        for sessions in [1, 2, 4, 8] {
            let (pieces, answered) = waits_behind_the_lease(rule, harness, sessions, model).await;
            println!(
                "h421 wait | {rule:?} | {harness} | sessions {sessions} | model 200 ms | pieces {pieces} | answered at ms {answered:?}"
            );
            assert_eq!(answered.len(), sessions);
        }
    }
}

/// Two sessions of a contract host, and one asks while the other holds its piece. Under the default branch's rule the
/// queue's one lease is out, and under the second prototype's each session holds its own. An answer under the other
/// session's lease stores nothing under both.
#[tokio::test]
async fn whose_work_two_sessions_of_a_contract_host_at_once() {
    for rule in [Rule::Tip, Rule::SessionLeases] {
        let (handler, store, _dir, project) = desk(rule).await;
        let host = |route, session| {
            Host::bind(
                &handler,
                route,
                route_of(&project, OBSERVATIONAL_HARNESS, session),
            )
        };
        let (h1, h2) = (host(7, "h1"), host(8, "h2"));
        h1.types().await;
        h2.types().await;
        let held = h2.next().await;
        assert_eq!(held["state"], "work", "{held}");
        let asked = h1.next().await;
        let crossed = h1.answer(&held).await;
        println!(
            "h421 case: {rule:?}: two sessions of a contract host; h2 holds its piece, h1 asks"
        );
        println!(
            "h421   h1 is told {}; h1's answer under h2's lease is told {}",
            asked["state"], crossed["state"]
        );
        assert_eq!(crossed["state"], "stale", "{rule:?}");
        let expected = if rule == Rule::Tip { "pending" } else { "work" };
        assert_eq!(asked["state"], expected, "{rule:?}: {asked}");
        if asked["state"] == "work" {
            assert_eq!(
                made_from(&asked, &[&h1, &h2]),
                std::slice::from_ref(&h1.name)
            );
            assert_eq!(h1.answer(&asked).await["state"], "processed");
        }
        assert_eq!(h2.answer(&held).await["state"], "processed");
        let pieces = hand_out(&[&h1, &h2], &[&h1, &h2]).await;
        print(
            &format!("{rule:?}: the same, behind h2's answer both ask"),
            &pieces,
            &left(&handler, &store, &[&h1, &h2]),
        );
        assert_eq!(foreign(&pieces), 0, "{rule:?}");
    }
}

/// One session takes a piece and says nothing more, with its route open: its model hangs, say. Returns how long, by the
/// machine's clock, the other session of the queue asks once a second until it is handed work that holds its own
/// sentence, in milliseconds, and how often it asked.
async fn waits_behind_a_silent_holder(rule: Rule, harness: &str) -> (u128, u32) {
    let (handler, _store, _dir, project) = desk(rule).await;
    let first = Host::bind(&handler, 7, route_of(&project, harness, "quiet"));
    let second = Host::bind(&handler, 8, route_of(&project, harness, "waits"));
    second.types().await;
    first.types().await;
    let held = first.next().await;
    assert_eq!(held["state"], "work", "{rule:?} {harness}: {held}");
    let (started, mut asks) = (Instant::now(), 0);
    loop {
        asks += 1;
        let work = second.next().await;
        if work["state"] == "work" && made_from(&work, &[&second]).len() == 1 {
            assert_eq!(second.answer(&work).await["state"], "processed");
            return (started.elapsed().as_millis(), asks);
        }
        assert!(
            started.elapsed() < Duration::from_secs(400),
            "{rule:?} {harness}: {work}"
        );
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

/// The wait behind a holder that says nothing, by the machine's clock: three desks at once, for about 180 s.
#[tokio::test]
#[ignore = "waits out the lease of 180 s by the machine's clock"]
async fn whose_work_the_wait_behind_a_silent_holder() {
    let cases = [
        (Rule::Tip, "pi"),
        (Rule::Tip, OBSERVATIONAL_HARNESS),
        (Rule::SessionLeases, OBSERVATIONAL_HARNESS),
    ];
    let [plugin, host, host_with_its_own] =
        cases.map(|(rule, harness)| waits_behind_a_silent_holder(rule, harness));
    let waited = tokio::join!(plugin, host, host_with_its_own);
    for ((rule, harness), (ms, asks)) in cases.into_iter().zip([waited.0, waited.1, waited.2]) {
        println!(
            "h421 silent holder | {rule:?} | {harness} | the other session got its own sentence after {ms} ms and {asks} asks"
        );
    }
}

/// The sentence `number` of a session whose user types several: each states a port of its own.
fn stated(session: &str, number: usize) -> String {
    format!(
        "Use port {} for the service {}.",
        4000 + number,
        mark(session)
    )
}

/// Answers `work` as a model that keeps every message of an extraction as a statement of the user's.
async fn answer_keeping(host: &Host<'_>, work: &Value) -> Value {
    if kind_of(work) != "extraction" {
        return host.answer(work).await;
    }
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    let messages = prompt["messages"].as_array().unwrap().iter();
    let decisions: Vec<Value> = messages
        .map(|message| {
            let text = &message["text"];
            let memory = json!({"category": "CONFIG_VALUES", "content": text, "quote": text, "speaker": "user"});
            json!({"message_id": message["id"], "memories": [memory]})
        })
        .collect();
    let output = json!({"version": 1, "decisions": decisions});
    let mut fields = json!({"lease": work["lease"], "output": output.to_string()});
    if let Some(model) = work.get("model") {
        fields["model"] = model.clone();
    }
    let request = host.request("memory.capture.submit", fields);
    let route = test_route(host.route);
    tool_body(
        host.handler
            .handle_native_capture_submit(route, &request)
            .await,
    )
}

/// `sessions` sessions of a contract host at once, each on a task of its own, each with `sentences` sentences of which
/// the model keeps every one. A model's call takes no time, so that the answers meet at the commit. Returns how many
/// of the sentences stand as one memory, as more than one and as none, the pieces that were handed out, and the
/// answers that were not `processed`.
async fn stored_at_once(
    rule: Rule,
    sessions: usize,
    sentences: usize,
) -> (usize, usize, usize, usize, Vec<String>) {
    let (handler, store, _dir, project) = desk(rule).await;
    let mut hosts = Vec::new();
    let mut tasks = tokio::task::JoinSet::new();
    for index in 0..sessions {
        let route = 40 + u16::try_from(index).unwrap();
        let session = format!("w{index}");
        let binding = route_of(&project, OBSERVATIONAL_HARNESS, &session);
        let host = Host::bind(&handler, route, binding);
        let messages: Vec<Value> = (0..sentences)
            .map(|number| {
                let id = format!("{session}-m{number}");
                json!({"id": id, "role": "user", "text": stated(&session, number)})
            })
            .collect();
        let offer = host.request("memory.capture", json!({"messages": messages}));
        let said = tool_body(
            handler
                .handle_memory_capture(test_route(route), &offer)
                .await,
        );
        assert_eq!(said["state"], "accepted", "{said}");
        // The session's host, on a task of its own.
        let own = Handler {
            core: Arc::clone(&handler.core),
        };
        let (name, binding) = (host.name.clone(), host.binding.clone());
        hosts.push(host);
        tasks.spawn(async move {
            let host = Host {
                handler: &own,
                route,
                name,
                binding,
            };
            let store = own.store().unwrap();
            let (started, mut pieces, mut odd) = (Instant::now(), 0, Vec::new());
            while started.elapsed() < Duration::from_secs(60) {
                let work = host.next().await;
                if work["state"] == "work" {
                    pieces += 1;
                    let settled = answer_keeping(&host, &work).await;
                    if settled["state"] != "processed" {
                        odd.push(format!("{}: {settled}", host.name));
                    }
                    continue;
                }
                // The session is done once every sentence that still waits for a model is another session's.
                let (waiting, of_others) = waits(&own, &store, &host);
                if waiting == of_others {
                    return (pieces, odd);
                }
                tokio::time::sleep(Duration::from_millis(2)).await;
            }
            odd.push(format!("{}: not done in 60 s", host.name));
            (pieces, odd)
        });
    }
    let (mut pieces, mut odd) = (0, Vec::new());
    while let Some(done) = tasks.join_next().await {
        let (handed, said) = done.unwrap();
        pieces += handed;
        odd.extend(said);
    }
    // A plan that an answer froze and could not publish is published by a later ask of any session of the queue.
    for _ in 0..32 {
        let mut waits_on = false;
        for host in &hosts {
            let told = host.next().await;
            waits_on |= told["state"] != "ready" || told["pending"] != 0;
        }
        if !waits_on {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    drop(store);
    let read = kernel_routes::read::read_visible(
        &handler.kernel.kernel_store().unwrap(),
        &kernel_routes::ProjectBinding::new(&project).read_by(None),
        kernel::Surface::ExplicitSearch,
        None,
        kernel_routes::read::RowSelection::DomainDecisions("memory"),
    );
    let summaries: Vec<String> = (read.unwrap().decisions.into_values())
        .map(|decision| decision.payload.summary)
        .collect();
    let (mut once, mut more, mut none) = (0, 0, 0);
    for index in 0..sessions {
        for number in 0..sentences {
            let sentence = stated(&format!("w{index}"), number);
            let holds = |summary: &&String| summary.contains(&sentence);
            match summaries.iter().filter(holds).count() {
                0 => none += 1,
                1 => once += 1,
                _ => more += 1,
            }
        }
    }
    (once, more, none, pieces, odd)
}

/// Whether a lease a session keeps each sentence to one memory where sixteen sessions answer at once: three desks
/// under each rule, 16 sessions with 8 sentences each. It prints the counts and asserts them for the default branch.
#[tokio::test(flavor = "multi_thread", worker_threads = 16)]
async fn whose_work_sixteen_sessions_answer_at_once() {
    for rule in [Rule::Tip, Rule::SessionLeases] {
        for desk in 1..=3 {
            let started = Instant::now();
            let (once, more, none, pieces, odd) = stored_at_once(rule, 16, 8).await;
            println!(
                "h421 at once | {rule:?} | desk {desk} | 16 sessions of a contract host, 8 sentences each | stored once {once}, more than once {more}, not at all {none} | pieces {pieces} | {} ms | answers not processed: {odd:?}",
                started.elapsed().as_millis()
            );
            if rule == Rule::Tip {
                assert_eq!((once, more, none), (128, 0, 0), "{odd:?}");
            }
        }
    }
}

/// The memories that stand for the sentences of `sessions` sessions with `sentences` each: how many of the sentences
/// stand as one memory, as more than one and as none.
fn stored_of(
    handler: &Handler,
    project: &Path,
    sessions: usize,
    sentences: usize,
) -> (usize, usize, usize) {
    let read = kernel_routes::read::read_visible(
        &handler.kernel.kernel_store().unwrap(),
        &kernel_routes::ProjectBinding::new(project).read_by(None),
        kernel::Surface::ExplicitSearch,
        None,
        kernel_routes::read::RowSelection::DomainDecisions("memory"),
    );
    let summaries: Vec<String> = (read.unwrap().decisions.into_values())
        .map(|decision| decision.payload.summary)
        .collect();
    let (mut once, mut more, mut none) = (0, 0, 0);
    for index in 0..sessions {
        for number in 0..sentences {
            let sentence = stated(&format!("w{index}"), number);
            let holds = |summary: &&String| summary.contains(&sentence);
            match summaries.iter().filter(holds).count() {
                0 => none += 1,
                1 => once += 1,
                _ => more += 1,
            }
        }
    }
    (once, more, none)
}

/// Plans that their sessions froze and could not publish, and then every session of the queue asks at once, each on a
/// task of its own, three times. A plan of any session is published by whichever session asks. Returns the plans that
/// stood frozen ahead of the asks, how many sentences stand as one memory, as more than one and as none behind them,
/// and what the asks were told.
async fn frozen_plans_at_once(
    rule: Rule,
    sessions: usize,
    sentences: usize,
) -> (
    i64,
    (usize, usize, usize),
    std::collections::BTreeMap<String, usize>,
) {
    let (handler, store, _dir, project) = desk(rule).await;
    let waits = |plan_commit_budget| crate::memory_capture::CaptureWaits {
        plan_commit_budget,
        ..crate::memory_capture::CaptureWaits::for_test()
    };
    let set = |waits| {
        handler
            .native_capture
            .lock()
            .unwrap()
            .set_waits_for_test(waits)
    };
    // No answer has the time to publish what it froze.
    set(waits(Duration::ZERO));
    let mut hosts = Vec::new();
    for index in 0..sessions {
        let route = 40 + u16::try_from(index).unwrap();
        let session = format!("w{index}");
        let host = Host::bind(
            &handler,
            route,
            route_of(&project, OBSERVATIONAL_HARNESS, &session),
        );
        let messages: Vec<Value> = (0..sentences)
            .map(|number| {
                let id = format!("{session}-m{number}");
                json!({"id": id, "role": "user", "text": stated(&session, number)})
            })
            .collect();
        let offer = host.request("memory.capture", json!({"messages": messages}));
        let said = tool_body(
            handler
                .handle_memory_capture(test_route(route), &offer)
                .await,
        );
        assert_eq!(said["state"], "accepted", "{said}");
        let work = host.next().await;
        assert_eq!(work["state"], "work", "{}: {work}", host.name);
        let settled = answer_keeping(&host, &work).await;
        assert_eq!(settled["state"], "processed", "{}: {settled}", host.name);
        hosts.push(host);
    }
    assert_eq!(
        stored_of(&handler, &project, sessions, sentences).0,
        0,
        "{rule:?}"
    );
    let frozen = store
        .memory_capture_status(&capture_key(&project))
        .unwrap()
        .prepared;
    set(crate::memory_capture::CaptureWaits::for_test());
    store
        .execute_tag_sql_for_test("UPDATE memory_capture_jobs SET retry_at_ms=0")
        .unwrap();

    let mut tasks = tokio::task::JoinSet::new();
    for host in &hosts {
        let own = Handler {
            core: Arc::clone(&handler.core),
        };
        let (route, name, binding) = (host.route, host.name.clone(), host.binding.clone());
        tasks.spawn(async move {
            let host = Host {
                handler: &own,
                route,
                name,
                binding,
            };
            let mut told = Vec::new();
            for _ in 0..3 {
                told.push(host.next().await["state"].to_string());
            }
            told
        });
    }
    let mut told = std::collections::BTreeMap::new();
    while let Some(done) = tasks.join_next().await {
        for state in done.unwrap() {
            *told.entry(state).or_insert(0) += 1;
        }
    }
    // What a first round left frozen is published by a later ask.
    for _ in 0..8 {
        for host in &hosts {
            host.next().await;
        }
    }
    (
        frozen,
        stored_of(&handler, &project, sessions, sentences),
        told,
    )
}

/// Whether a lease a session publishes each frozen plan once where sixteen sessions ask at once: three desks under
/// each rule, 16 sessions with 8 sentences each. It prints the counts and asserts them for the default branch.
#[tokio::test(flavor = "multi_thread", worker_threads = 16)]
async fn whose_work_sixteen_sessions_publish_frozen_plans_at_once() {
    for rule in [Rule::Tip, Rule::SessionLeases] {
        for desk in 1..=3 {
            let (frozen, (once, more, none), told) = frozen_plans_at_once(rule, 16, 8).await;
            println!(
                "h421 frozen | {rule:?} | desk {desk} | 16 sessions of a contract host, 8 sentences each | frozen ahead of the asks {frozen} | stored once {once}, more than once {more}, not at all {none} | the 48 asks at once were told {told:?}"
            );
            if rule == Rule::Tip {
                assert_eq!((once, more, none), (128, 0, 0));
            }
        }
    }
}
