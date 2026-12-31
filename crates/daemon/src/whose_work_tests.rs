//! Outside seat h421 (explore, system). A measurement, and no test of the product: which connected host each piece of
//! capture's model work is handed to where more than one host is connected to one daemon. A case binds its routes as
//! the plugins and a contract host's gateway do, has each session's user type one sentence that holds the session's
//! mark, and lets the hosts ask for work in a stated order. A row names the sessions whose sentences a piece was made
//! from and the host that was handed it. Each case prints its rows; what it asserts is what the default branch's tip
//! does, so a change of the rule shows as a failure that names the row.
//!
//! Run: `cargo test -p daemon --lib --locked whose_work -- --nocapture --test-threads=1`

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

async fn desk() -> (Handler, Arc<MemoryStore>, tempfile::TempDir, PathBuf) {
    handler_with_store_and_kernel(Arc::default(), default_test_config()).await
}

/// What each of `hosts` is told of the sentences that still wait.
fn left(handler: &Handler, store: &MemoryStore, hosts: &[&Host<'_>]) -> Vec<(String, (u64, u64))> {
    let told = |host: &&Host<'_>| (host.name.clone(), waits(handler, store, host));
    hosts.iter().map(told).collect()
}

/// Two sessions of one harness are open, both users type, and the second session's host asks first.
#[tokio::test]
async fn whose_work_two_sessions_of_one_harness() {
    let (handler, store, _dir, project) = desk().await;
    let s1 = Host::bind(&handler, 7, route_of(&project, "pi", "s1"));
    let s2 = Host::bind(&handler, 8, route_of(&project, "pi", "s2"));
    s1.types().await;
    s2.types().await;
    let pieces = hand_out(&[&s2, &s1], &[&s1, &s2]).await;
    print(
        "two Pi sessions open, both type, s2 asks first",
        &pieces,
        &left(&handler, &store, &[&s1, &s2]),
    );
}

/// The same with the statement reading and the change reading on, which ask a model about one message each.
#[tokio::test]
async fn whose_work_two_sessions_of_one_harness_with_readings() {
    let (handler, store, _dir, project) = desk().await;
    let s1 = Host::bind(&handler, 7, reading_route_of(&project, "pi", "s1"));
    let s2 = Host::bind(&handler, 8, reading_route_of(&project, "pi", "s2"));
    s1.types().await;
    s2.types().await;
    let pieces = hand_out(&[&s2, &s1], &[&s1, &s2]).await;
    print(
        "two Pi sessions open with readings on, both type, s2 asks first",
        &pieces,
        &left(&handler, &store, &[&s1, &s2]),
    );
}

/// One user types, and the other session's host is the one that asks: the first is in a long turn, say.
#[tokio::test]
async fn whose_work_one_types_and_the_other_asks() {
    let (handler, store, _dir, project) = desk().await;
    let s1 = Host::bind(&handler, 7, reading_route_of(&project, "pi", "s1"));
    let s2 = Host::bind(&handler, 8, reading_route_of(&project, "pi", "s2"));
    s1.types().await;
    let pieces = hand_out(&[&s2], &[&s1, &s2]).await;
    print(
        "two Pi sessions open with readings on, s1 types, s2 alone asks",
        &pieces,
        &left(&handler, &store, &[&s1, &s2]),
    );
}

/// Pi beside OpenCode on one project. Pi alone asks first, then OpenCode.
#[tokio::test]
async fn whose_work_pi_beside_opencode() {
    let (handler, store, _dir, project) = desk().await;
    let pi = Host::bind(&handler, 7, route_of(&project, "pi", "s1"));
    let opencode = Host::bind(&handler, 8, route_of(&project, "opencode", "o1"));
    pi.types().await;
    opencode.types().await;
    let pieces = hand_out(&[&pi], &[&pi, &opencode]).await;
    print(
        "Pi beside OpenCode, both type, Pi alone asks",
        &pieces,
        &left(&handler, &store, &[&pi, &opencode]),
    );
    let pieces = hand_out(&[&opencode], &[&pi, &opencode]).await;
    print(
        "Pi beside OpenCode, then OpenCode asks",
        &pieces,
        &left(&handler, &store, &[&pi, &opencode]),
    );
}

/// Two sessions of one harness whose routes name two principals.
#[tokio::test]
async fn whose_work_two_principals() {
    let (handler, store, _dir, project) = desk().await;
    let of = |session: &str, principal: &str| SessionBinding {
        principal: Some(principal.to_owned()),
        ..route_of(&project, "pi", session)
    };
    let alice = Host::bind(&handler, 7, of("s1", "alice"));
    let bob = Host::bind(&handler, 8, of("s2", "bob"));
    alice.types().await;
    bob.types().await;
    let pieces = hand_out(&[&bob], &[&alice, &bob]).await;
    print(
        "two Pi sessions of two principals, both type, bob's alone asks",
        &pieces,
        &left(&handler, &store, &[&alice, &bob]),
    );
}

/// A session whose user typed has ended. Another session of its harness asks, and in a second desk a session of the
/// other harness alone.
#[tokio::test]
async fn whose_work_a_session_that_ended() {
    for other in ["pi", "opencode"] {
        let (handler, store, _dir, project) = desk().await;
        let s1 = Host::bind(&handler, 7, route_of(&project, "pi", "s1"));
        s1.types().await;
        s1.leaves();
        let s2 = Host::bind(&handler, 8, route_of(&project, other, "s2"));
        let pieces = hand_out(&[&s2], &[&s1, &s2]).await;
        print(
            &format!("pi/s1 types and ends, a session of {other} asks"),
            &pieces,
            &left(&handler, &store, &[&s2]),
        );
    }
}

/// Two sessions of a contract host, on the route that the portable gateway opens. The second alone asks, the first
/// ends, and a later binding of the first session asks.
#[tokio::test]
async fn whose_work_two_sessions_of_a_contract_host() {
    let (handler, store, _dir, project) = desk().await;
    let h1 = Host::bind(&handler, 7, route_of(&project, OBSERVATIONAL_HARNESS, "h1"));
    let h2 = Host::bind(&handler, 8, route_of(&project, OBSERVATIONAL_HARNESS, "h2"));
    h1.types().await;
    h2.types().await;
    let pieces = hand_out(&[&h2], &[&h1, &h2]).await;
    print(
        "two sessions of a contract host, both type, h2 alone asks",
        &pieces,
        &left(&handler, &store, &[&h1, &h2]),
    );
    h1.leaves();
    let pieces = hand_out(&[&h2], &[&h1, &h2]).await;
    print(
        "the same, h1 has ended, h2 asks again",
        &pieces,
        &left(&handler, &store, &[&h2]),
    );
    let again = Host::bind(&handler, 9, route_of(&project, OBSERVATIONAL_HARNESS, "h1"));
    let pieces = hand_out(&[&again], &[&h1, &h2]).await;
    print(
        "the same, a later binding of the session h1 asks",
        &pieces,
        &left(&handler, &store, &[&again]),
    );
}

/// What the end of a session reaches. The second session holds a piece that was made from the first one's sentence.
/// In one desk the first session ends, and in the other the holder does.
#[tokio::test]
async fn whose_work_the_end_of_a_session() {
    // The one who typed ends: the piece goes on under the other's lease.
    let (handler, store, _dir, project) = desk().await;
    let s1 = Host::bind(&handler, 7, route_of(&project, "pi", "s1"));
    let s2 = Host::bind(&handler, 8, route_of(&project, "pi", "s2"));
    s1.types().await;
    let work = s2.next().await;
    assert_eq!(work["state"], "work", "{work}");
    let asked_meanwhile = s1.next().await;
    s1.leaves();
    let settled = s2.answer(&work).await;
    println!("h421 case: pi/s1 types, pi/s2 holds the piece, s1 asks and then ends");
    println!(
        "h421   the piece is made from {:?}; s1's own ask while s2 holds it answers {}; s2's answer behind s1's end answers {}",
        made_from(&work, &[&s1, &s2]),
        asked_meanwhile["state"],
        settled["state"]
    );
    println!("h421   left: {:?}", left(&handler, &store, &[&s2]));

    // The holder ends: the piece is handed out once more, to whoever asks next.
    let (handler, store, _dir, project) = desk().await;
    let s1 = Host::bind(&handler, 7, route_of(&project, "pi", "s1"));
    let s2 = Host::bind(&handler, 8, route_of(&project, "pi", "s2"));
    s1.types().await;
    let first = s2.next().await;
    assert_eq!(first["state"], "work", "{first}");
    s2.leaves();
    let second = s1.next().await;
    println!("h421 case: pi/s1 types, pi/s2 holds the piece and ends, s1 asks");
    if second["state"] == "work" {
        println!(
            "h421   s1's ask answers work; made from {:?}; the lease is {} one",
            made_from(&second, &[&s1, &s2]),
            if second["lease"] == first["lease"] {
                "the same"
            } else {
                "a new"
            }
        );
        println!("h421   s1's answer: {}", s1.answer(&second).await["state"]);
    } else {
        println!("h421   s1's ask answers {second}");
    }
    println!("h421   left: {:?}", left(&handler, &store, &[&s1]));
}
