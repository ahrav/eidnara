//! Outside seat h409 (explore, fields; for the source's statement O3.2): measurements, not checks. Each test is ignored
//! and prints lines that begin `H409`; none asserts more than that a request was taken. They stand on a branch of the
//! seat's own and land nowhere.
//!
//! The target is the member `order` of a `refer` (`docs/portable-contract.md`, the sections "Write's request" and
//! "References", and the caller's action table): the host's own count, which alone orders the hand-ins of a key, while no
//! answer names an order and a `retire` carries none. The landed rule is run as the scripted provider holds it; the
//! prototype's rule is laid over that provider and changes no line of it.
//!
//! - `h409_count`: a host whose count fell back by a gap, and what brings a changed record's pointer back.
//! - `h409_schedules`: every schedule of a small host over one key, by its end, at the landed rule and at the prototype.
//!
//! `cargo test --locked -p portable-conformance --test outside_h409 -- --ignored --nocapture`

use std::collections::BTreeMap;

use portable_conformance::{Provider, ScriptedProvider, Sent};
use portable_contract::{
    BindBody, BindRequest, FindBody, FindRequest, MAX_REVISION, ReferForm, RetireForm, WriteBody,
    WriteForm, WriteOutcome, WriteRequest,
};
use serde_json::{Map, json};

const SOURCE: &str = "host_references";
const KEY: &str = "doc-1";
/// The word that the fields of every hand-in hold.
const COMMON: &str = "ledger";

/// The word that the fields of one hand-in hold beside [`COMMON`], and no other hand-in's.
fn word(tag: u32) -> String {
    format!("zq{tag}zq")
}

/// What a host sends for the key.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Form {
    /// A hand-in of the revision at the order, with the fields `[COMMON, word(tag)]`.
    Refer { revision: u64, order: u64, tag: u32 },
    /// A retirement of the pair. The prototype's carries the host's count.
    Retire { revision: u64, order: Option<u64> },
}

impl Form {
    fn line(&self) -> String {
        match self {
            Self::Refer {
                revision,
                order,
                tag,
            } => format!("refer(revision {revision}, order {order}, fields {tag})"),
            Self::Retire {
                revision,
                order: None,
            } => format!("retire(revision {revision})"),
            Self::Retire {
                revision,
                order: Some(order),
            } => format!("retire(revision {revision}, order {order})"),
        }
    }
}

/// What the host reads from an answer. The prototype names the order that stands, or the last one that stood.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Answer {
    Written,
    Changed {
        revision: u64,
        order: Option<u64>,
    },
    Missing {
        order: Option<u64>,
    },
    /// The host's own word for a line with no answer.
    Unavailable,
    /// The prototype's fence: a gateway bound behind this one has written for the principal.
    Denied,
}

impl Answer {
    fn line(self) -> String {
        let named =
            |order: Option<u64>| order.map_or(String::new(), |order| format!(", order {order}"));
        match self {
            Self::Written => "written".into(),
            Self::Changed { revision, order } => {
                format!("changed(revision {revision}{})", named(order))
            }
            Self::Missing { order } => {
                format!("missing({})", named(order).trim_start_matches(", "))
            }
            Self::Unavailable => "no answer".into(),
            Self::Denied => "denied".into(),
        }
    }
}

/// The rule that the store holds a hand-in and a `retire` to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Rule {
    /// The rule as it landed, in the scripted provider.
    Landed,
    /// The first prototype, laid over the landed provider by [`Proto`]: an answer names the order, and a `retire` carries
    /// one.
    Named,
    /// The second prototype, in the scripted provider behind `with_fence`: the gateway bound last is the one writer of a
    /// principal's references, and with `anew` its hand-ins begin a key's order anew.
    /// With `at_bind` it is the writer from its Bind on, else from its first `write` of a reference.
    Fence { at_bind: bool, anew: bool },
}

#[derive(Debug, Default)]
struct Proto {
    /// The order of the last `refer` that took effect.
    last: Option<u64>,
    /// The highest order that a `retire` left, also under a key that was never handed in.
    floor: Option<u64>,
    /// The revision that stands.
    stands: Option<u64>,
}

/// The prototype's rule for the one key, laid over the landed one: an answer names the order that stands or stood last;
/// a `retire` that carries an order is refused behind a later hand-in, and leaves its order also where nothing was ever
/// handed in, so that a hand-in at or below it is refused.
impl Proto {
    /// The answer to a form that the prototype refuses ahead of the landed rule.
    fn refuses(&self, form: &Form) -> Option<Answer> {
        match *form {
            Form::Refer { order, .. }
                if self.stands.is_none() && self.floor.is_some_and(|floor| order <= floor) =>
            {
                let order = self.last.max(self.floor);
                Some(Answer::Missing { order })
            }
            Form::Retire {
                order: Some(order), ..
            } if self.last.is_some_and(|last| last >= order) => {
                (self.stands).map(|revision| Answer::Changed {
                    revision,
                    order: self.last,
                })
            }
            _ => None,
        }
    }

    /// What the form left, and the landed answer with the order named.
    fn names(&mut self, form: &Form, answer: Answer) -> Answer {
        match (form, answer) {
            (
                &Form::Refer {
                    revision, order, ..
                },
                Answer::Written,
            ) => {
                self.last = self.last.max(Some(order));
                self.stands = Some(revision);
            }
            (&Form::Retire { order, .. }, Answer::Written) => {
                self.floor = self.floor.max(order);
                self.stands = None;
            }
            (&Form::Retire { order, .. }, Answer::Missing { .. }) => {
                self.floor = self.floor.max(order);
            }
            _ => {}
        }
        match answer {
            Answer::Changed { revision, .. } => Answer::Changed {
                revision,
                order: self.last,
            },
            Answer::Missing { .. } => Answer::Missing {
                order: self.last.max(self.floor),
            },
            other => other,
        }
    }
}

/// The landed scripted provider with one workspace and one principal, and the gateways that a host bound on it.
struct World {
    provider: ScriptedProvider,
    /// The handle of each gateway bound so far.
    handles: Vec<String>,
    /// The requests sent so far, for their ids.
    sent: u64,
    /// The prototype's rule, where the run is the prototype's.
    proto: Option<Proto>,
    /// The key that the forms name.
    key: String,
}

impl World {
    fn new(rule: Rule) -> Self {
        let provider = ScriptedProvider::both_versions().with_write();
        let provider = match rule {
            Rule::Fence { at_bind, anew } => provider.with_fence(at_bind, anew),
            Rule::Landed | Rule::Named => provider,
        };
        let mut world = Self {
            provider,
            handles: Vec::new(),
            sent: 0,
            proto: None,
            key: KEY.into(),
        };
        world.reset(rule);
        world
    }

    /// A fresh, empty store with one gateway bound.
    fn reset(&mut self, rule: Rule) {
        self.provider.open(None).expect("a store opens");
        self.handles.clear();
        self.proto = (rule == Rule::Named).then(Proto::default);
        self.bind();
    }

    /// Binds one more gateway for the workspace and the principal, and gives its place.
    fn bind(&mut self) -> usize {
        self.bind_as("w", "p")
    }

    /// Binds one more gateway for this workspace and this principal, and gives its place.
    fn bind_as(&mut self, workspace: &str, principal: &str) -> usize {
        let gateway = self.handles.len();
        let request = json!({"request_id": "b", "versions": [2], "workspace": workspace, "principal": principal,
            "host_session": "s", "sources": [SOURCE], "operations": ["find", "write"]});
        let request: BindRequest = serde_json::from_value(request).expect("a Bind");
        let extra = Map::new();
        let answer = (self.provider).bind(&format!("g{gateway}"), &Sent { request, extra });
        let BindBody::Bound { handle, .. } = answer.expect("it completes").body else {
            panic!("the gateway is bound");
        };
        self.handles.push(handle);
        gateway
    }

    /// The store's answer to the form on the gateway.
    fn deliver(&mut self, gateway: usize, form: &Form) -> Answer {
        if let Some(refused) = self.proto.as_ref().and_then(|proto| proto.refuses(form)) {
            return refused;
        }
        let answer = self.landed(gateway, form);
        match self.proto.as_mut() {
            Some(proto) => proto.names(form, answer),
            None => answer,
        }
    }

    /// The landed provider's answer to the form, as a `write` of the source on the gateway.
    fn landed(&mut self, gateway: usize, form: &Form) -> Answer {
        self.sent += 1;
        let key = self.key.clone();
        let form = match *form {
            Form::Refer {
                revision,
                order,
                tag,
            } => WriteForm::Refer(ReferForm {
                key,
                revision,
                order,
                fields: vec![COMMON.into(), word(tag)],
            }),
            Form::Retire { revision, .. } => WriteForm::Retire(RetireForm { key, revision }),
        };
        let request = WriteRequest {
            request_id: format!("w{}", self.sent),
            handle: self.handles[gateway].clone(),
            source: SOURCE.into(),
            write_id: format!("id{}", self.sent),
            deadline_ms: 1000,
            form,
        };
        let extra = Map::new();
        let answer = (self.provider).write(&format!("g{gateway}"), &Sent { request, extra });
        match answer.expect("it completes").body {
            WriteBody::Answered(WriteOutcome::Written { .. }) => Answer::Written,
            WriteBody::Answered(WriteOutcome::Changed { revision, .. }) => {
                let order = None;
                Answer::Changed { revision, order }
            }
            WriteBody::Answered(WriteOutcome::Missing) => Answer::Missing { order: None },
            WriteBody::Answered(WriteOutcome::Denied) => Answer::Denied,
            other => panic!("{other:?}"),
        }
    }

    /// The revision that a Find of the word names for the key, on the gateway bound last.
    fn finds(&mut self, word: &str) -> Option<u64> {
        self.sent += 1;
        let gateway = self.handles.len() - 1;
        let request = FindRequest {
            request_id: format!("f{}", self.sent),
            handle: self.handles[gateway].clone(),
            query: word.into(),
            sources: vec![SOURCE.into()],
            limit: 8,
            deadline_ms: 1000,
            candidates: None,
        };
        let extra = Map::new();
        let answer = (self.provider).find(&format!("g{gateway}"), &Sent { request, extra });
        match answer.expect("it completes").body {
            FindBody::Found { results, .. } => {
                assert!(results.len() <= 1, "one key, one reference");
                results.first().map(|result| result.revision)
            }
            FindBody::Refused { refusal } => panic!("{refusal:?}"),
        }
    }

    /// What stands under the key: its revision and whether the fields of the tag stand.
    fn stands(&mut self, tag: u32) -> Option<(u64, bool)> {
        let revision = self.finds(COMMON)?;
        Some((revision, self.finds(&word(tag)) == Some(revision)))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Way {
    /// Each refused hand-in is followed by one at the next count, as the contract's `order` "rises with each new hand-in".
    Next,
    /// Each refused hand-in is followed by one twice as far above the count as the last.
    Doubling,
    /// The prototype: the host takes the order that the answer names, and hands in above it.
    Named,
}

/// The sends until a hand-in of the revision and the tag is `written`, for a host whose count stands at `count`, and the
/// order that passed; `None` past `cap` sends.
fn brings_back(
    world: &mut World,
    (revision, tag): (u64, u32),
    count: u64,
    way: Way,
    cap: u64,
) -> Option<(u64, u64)> {
    let (mut order, mut step) = (count + 1, 1);
    for sends in 1..=cap {
        let form = Form::Refer {
            revision,
            order,
            tag,
        };
        let named = match world.deliver(0, &form) {
            Answer::Written => return Some((sends, order)),
            Answer::Changed { order, .. } | Answer::Missing { order } => order,
            Answer::Unavailable | Answer::Denied => unreachable!("the store answers"),
        };
        order = match (way, named) {
            (Way::Named, Some(named)) => named + 1,
            (Way::Named, None) => panic!("the prototype names an order"),
            (Way::Next, _) => order + 1,
            (Way::Doubling, _) => {
                step *= 2;
                (count + step).min(MAX_REVISION)
            }
        };
    }
    None
}

/// A host whose count fell back by a gap: what a hand-in of a changed record is answered, how many sends bring the
/// pointer back by each way of raising the order, and what a Find names until then.
#[test]
#[ignore = "a measurement of an outside seat"]
fn h409_count() {
    const CAP: u64 = 200_000;
    let gaps: [(u64, &str); 6] = [
        (1, "one hand-in"),
        (10, "ten"),
        (1_000, "a thousand"),
        (1_000_000, "a million"),
        (86_400_000, "a day of milliseconds"),
        (31_536_000_000, "a year of milliseconds"),
    ];
    println!(
        "H409 count: gap | first answer | Find of the old word, of the new word | sends by the next count, by doubling, by the named order | on a new gateway behind the fence"
    );
    for (gap, name) in gaps {
        let mut row = Vec::new();
        let mut first = String::new();
        let mut finds = String::new();
        // The count stood at `gap + 1` when revision 1 was handed in, and stands at 1 now.
        let handed = refer(1, gap + 1, 1);
        for (way, rule) in [
            (Way::Next, Rule::Landed),
            (Way::Doubling, Rule::Landed),
            (Way::Named, Rule::Named),
        ] {
            let mut world = World::new(rule);
            assert_eq!(world.deliver(0, &handed), Answer::Written);
            if way == Way::Next {
                first = world.deliver(0, &refer(2, 2, 2)).line();
                finds = format!("{:?}, {:?}", world.finds(&word(1)), world.finds(&word(2)));
            }
            let sends = brings_back(&mut world, (2, 2), 1, way, CAP);
            assert!(sends.is_none() || world.stands(2) == Some((2, true)));
            let over = format!("over {CAP} (by the rule: {})", gap + 1);
            row.push(sends.map_or(over, |(sends, order)| format!("{sends} (order {order})")));
        }
        // The second prototype: the host binds a new gateway, on which its count begins anew.
        let mut world = World::new(Rule::Fence {
            at_bind: true,
            anew: true,
        });
        assert_eq!(world.deliver(0, &handed), Answer::Written);
        let gateway = world.bind();
        let anew = world.deliver(gateway, &refer(2, 2, 2)).line();
        assert_eq!(world.stands(2), Some((2, true)));
        println!(
            "H409 count: {gap} ({name}) | {first} | {finds} | {} | 1 Bind and 1 send (order 2) -> {anew}",
            row.join(" | ")
        );
    }
    count_cases();
}

fn refer(revision: u64, order: u64, tag: u32) -> Form {
    Form::Refer {
        revision,
        order,
        tag,
    }
}

/// Sends each form in turn on the first gateway, and gives `form -> answer` for each.
fn walk(world: &mut World, forms: &[Form]) -> String {
    let line = |form: &Form| format!("{} -> {}", form.line(), world.deliver(0, form).line());
    forms.iter().map(line).collect::<Vec<_>>().join("; ")
}

/// The cases beside the gap: a change of the fields at an unchanged revision, a reader given back, the largest order,
/// and a host that takes a new key.
fn count_cases() {
    for rule in [Rule::Landed, Rule::Named] {
        let mut world = World::new(rule);
        let sent = walk(&mut world, &[refer(1, 1_001, 1), refer(1, 2, 2)]);
        let (old, new) = (world.finds(&word(1)), world.finds(&word(2)));
        println!(
            "H409 fields ({rule:?}): {sent} | Find of the old word {old:?}, of the new word {new:?}"
        );
    }
    let mut world = World::new(Rule::Landed);
    let retire = Form::Retire {
        revision: 1,
        order: None,
    };
    let sent = walk(
        &mut world,
        &[
            refer(1, 1_001, 1),
            retire.clone(),
            refer(1, 2, 1),
            refer(1, 3, 1),
        ],
    );
    println!(
        "H409 given back (landed): {sent} | Find {:?}",
        world.finds(COMMON)
    );
    let mut world = World::new(Rule::Named);
    let late = Form::Retire {
        revision: 1,
        order: Some(2),
    };
    let above = Form::Retire {
        revision: 1,
        order: Some(1_002),
    };
    let sent = walk(
        &mut world,
        &[
            refer(1, 1_001, 1),
            late,
            above,
            refer(1, 3, 1),
            refer(1, 1_003, 1),
        ],
    );
    println!(
        "H409 given back (prototype): {sent} | Find {:?}",
        world.finds(COMMON)
    );

    let mut world = World::new(Rule::Landed);
    let forms = [
        refer(1, MAX_REVISION, 1),
        refer(2, MAX_REVISION, 2),
        retire.clone(),
        refer(2, MAX_REVISION, 2),
        refer(2, 1, 2),
    ];
    let sent = walk(&mut world, &forms);
    let request = WriteRequest {
        request_id: "past".into(),
        handle: world.handles[0].clone(),
        source: SOURCE.into(),
        write_id: "past".into(),
        deadline_ms: 1000,
        form: WriteForm::Refer(ReferForm {
            key: KEY.into(),
            revision: 2,
            order: MAX_REVISION + 1,
            fields: vec![COMMON.into()],
        }),
    };
    let extra = Map::new();
    let past = world.provider.write("g0", &Sent { request, extra });
    let past = past.expect("it completes").body;
    println!(
        "H409 largest order: {sent}; an order one above it -> {past:?} | Find {:?}",
        world.finds(COMMON)
    );

    let mut world = World::new(Rule::Landed);
    let old = walk(&mut world, &[refer(1, 1_001, 1), refer(2, 2, 2), retire]);
    world.key = format!("{KEY}.2");
    let new = walk(&mut world, &[refer(2, 2, 2)]);
    let (old_word, new_word) = (world.finds(&word(1)), world.finds(&word(2)));
    println!(
        "H409 new key: {old}; under the key {:?}: {new} | Find of the old word {old_word:?}, of the new word {new_word:?}",
        world.key
    );
}

#[derive(Debug, Default)]
struct Tape {
    /// The choice taken at each point so far, and how many there were.
    taken: Vec<(u32, u32)>,
    at: usize,
    /// The state of a sampled schedule's generator, where the schedule is drawn and not replayed.
    drawn: Option<u64>,
}

/// The choices of one schedule, replayed from its start. A point past the tape takes its first choice.
impl Tape {
    /// A tape whose choices are drawn from the seed.
    fn sampled(seed: u64) -> Self {
        Self {
            drawn: Some(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1),
            ..Self::default()
        }
    }

    /// A number below `of` from the generator (xorshift64).
    fn draws(state: &mut u64, of: u32) -> u32 {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        u32::try_from((*state >> 33) % u64::from(of)).expect("below a u32")
    }

    /// The way a line fares: as [`choose`](Self::choose), but a drawn schedule answers three lines of four.
    fn fares(&mut self, of: u32) -> u32 {
        let Some(state) = self.drawn.as_mut().filter(|_| of > 1) else {
            return self.choose(of);
        };
        if Self::draws(state, 4) == 0 {
            1 + Self::draws(state, of - 1)
        } else {
            0
        }
    }

    fn choose(&mut self, of: u32) -> u32 {
        if of <= 1 {
            return 0;
        }
        if let Some(state) = self.drawn.as_mut() {
            return Self::draws(state, of);
        }
        if self.at == self.taken.len() {
            self.taken.push((0, of));
        }
        let (choice, known) = self.taken[self.at];
        assert_eq!(known, of, "a schedule replays the same points");
        self.at += 1;
        choice
    }

    /// Moves to the next schedule, and says whether there is one.
    fn advance(&mut self) -> bool {
        self.at = 0;
        while let Some((choice, of)) = self.taken.pop() {
            if choice + 1 < of {
                self.taken.push((choice + 1, of));
                return true;
            }
        }
        false
    }
}

/// What a host keeps across its own restart, and which rule it speaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Kind {
    name: &'static str,
    /// The count stands across the host's restart; else it begins anew.
    keeps_count: bool,
    /// The hand-ins with no answer stand across the host's restart.
    keeps_lines: bool,
    /// The host takes `changed` at its own pair as a hand-in that did not stand, and hands in again.
    careful: bool,
    /// The rule of the store. Under [`Rule::Named`] the host takes the order that an answer names, and its `retire`
    /// carries its count.
    rule: Rule,
    /// Whether the host is two processes, each with a gateway and its own unanswered lines, of which either may do the
    /// work behind a change of the record; and whether the two share one count.
    two: bool,
    shared: bool,
    /// Whether the process that goes on in the place of one that stopped binds a new gateway first.
    takeover_binds: bool,
}

/// What one schedule may hold.
#[derive(Debug, Clone, Copy)]
struct Bounds {
    /// The changes of the host's record, the host's restarts among them.
    events: usize,
    /// The lines that are lost, taken with their answer lost, or held by their gateway.
    faults: u32,
    restarts: u32,
    /// How often the host sends a line with no answer again, and how often it decides again behind a refusal.
    resends: u32,
    decides: u32,
    /// Where the host's count stands at its first hand-in.
    count: u64,
    /// Whether a line can be held by its gateway and reach the store later. Without it the host never leaves a gateway
    /// that holds a line: a line with no answer was lost ahead of the store or taken.
    held: bool,
    /// Whether the line of a process that stopped with it takes a new order from the host's count when it reaches the
    /// store: the process stalled ahead of its send, and the host counts its sends. Without it the line keeps the order of
    /// the change that it was formed at.
    fresh: bool,
}

struct Sim<'a> {
    world: &'a mut World,
    tape: &'a mut Tape,
    bounds: Bounds,
    /// The lines that a gateway still holds, each with its gateway.
    /// The last member says that the process which formed the line stopped with it.
    held: Vec<(usize, Form, bool)>,
    faults: u32,
    restarts: u32,
    /// The host ended inside its work and has not started again.
    down: bool,
    trace: Vec<String>,
    /// The highest order that the host has drawn, for a held line that takes its order when it is sent at last.
    drawn: u64,
}

impl Sim<'_> {
    /// Each held line may reach the store here.
    fn arrivals(&mut self) {
        let mut at = 0;
        while at < self.held.len() {
            if self.tape.choose(2) == 0 {
                at += 1;
                continue;
            }
            let (gateway, mut form, stalled) = self.held.remove(at);
            if self.bounds.fresh && stalled {
                // The process that formed the line takes its order from the host's count as it sends at last.
                self.drawn += 1;
                match &mut form {
                    Form::Refer { order, .. }
                    | Form::Retire {
                        order: Some(order), ..
                    } => *order = self.drawn,
                    Form::Retire { order: None, .. } => {}
                }
            }
            let answer = self.world.deliver(gateway, &form);
            let (form, answer) = (form.line(), answer.line());
            (self.trace).push(format!("  the held {form} reaches the store -> {answer}"));
        }
    }

    /// The answer that the host reads to the form sent on its gateway, which a held line makes it leave for a new one.
    fn send(&mut self, gateway: &mut usize, form: &Form) -> Answer {
        self.arrivals();
        let ways: &[u32] = match (self.faults, self.restarts, self.bounds.held) {
            (0, _, _) => &[0],
            (_, 0, true) => &[0, 1, 2, 3],
            (_, _, true) => &[0, 1, 2, 3, 4, 5],
            (_, 0, false) => &[0, 1, 2],
            (_, _, false) => &[0, 1, 2, 4],
        };
        let way = ways[self.tape.fares(u32::try_from(ways.len()).expect("few")) as usize];
        let (answer, note) = match way {
            0 => match self.world.deliver(*gateway, form) {
                // The action for `denied`: the host binds a new gateway and sends the line there.
                Answer::Denied => {
                    *gateway = self.world.bind();
                    let answer = self.world.deliver(*gateway, form);
                    (answer, " (denied on its gateway; sent again on a new one)")
                }
                answer => (answer, ""),
            },
            1 => (Answer::Unavailable, " (lost ahead of the store)"),
            2 | 4 => {
                self.world.deliver(*gateway, form);
                (Answer::Unavailable, " (taken, its answer lost)")
            }
            _ => {
                self.held.push((*gateway, form.clone(), way == 5));
                *gateway = self.world.bind();
                (
                    Answer::Unavailable,
                    " (held by its gateway; the host binds a new one)",
                )
            }
        };
        self.faults -= u32::from(way > 0);
        let ends = if way >= 4 {
            (self.down, self.restarts) = (true, self.restarts - 1);
            "; the host ends here"
        } else {
            ""
        };
        let line = format!("  {} -> {}{note}{ends}", form.line(), answer.line());
        self.trace.push(line);
        answer
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Event {
    /// A new revision of the record with new fields, or the record made again behind its delete.
    Change,
    /// New fields at the revision that stands.
    Fields,
    /// The reader's access ends, or is given back.
    Close,
    Open,
    Delete,
    /// The host ends between two of its tasks and starts again.
    Restart,
}

/// A host with one record of one key and one reader, which follows the caller's action table.
struct Host {
    kind: Kind,
    /// The record's revision, the tag of its fields and whether the reader may read it; `None` behind its delete.
    record: Option<(u64, u32, bool)>,
    /// The last revision and the last tag that the record had.
    revision: u64,
    tag: u32,
    /// The count of each process of the host, or of both at the first place where they share one.
    counts: [u64; 2],
    /// The hand-ins with no answer that each process holds.
    unknowns: [Vec<Form>; 2],
    /// Whether the host holds the store as settled for the key.
    settled: bool,
    /// The gateway of each process, and the process that works now.
    gateways: [usize; 2],
    active: usize,
    /// The process that stopped for good inside its work, where the host is two.
    stopped: Option<usize>,
    /// The process that goes on has not worked yet since the other stopped.
    waits: bool,
}

impl Host {
    fn count(&mut self) -> &mut u64 {
        let at = if self.kind.shared { 0 } else { self.active };
        &mut self.counts[at]
    }

    fn unknown(&mut self) -> &mut Vec<Form> {
        &mut self.unknowns[self.active]
    }

    fn next(&mut self, sim: &mut Sim<'_>) -> u64 {
        if sim.bounds.fresh {
            let count = self.count();
            *count = (*count).max(sim.drawn);
        }
        *self.count() += 1;
        sim.drawn = sim.drawn.max(*self.count());
        *self.count()
    }

    /// The prototype's host takes the order that an answer names, where it is above its count.
    fn takes(&mut self, named: Option<u64>) {
        if self.kind.rule == Rule::Named {
            let count = self.count();
            *count = (*count).max(named.unwrap_or(0));
        }
    }

    fn says(&self) -> String {
        match self.record {
            None => "deleted".into(),
            Some((revision, tag, true)) => {
                format!("at revision {revision} with fields {tag}, open to the reader")
            }
            Some((revision, tag, false)) => {
                format!("at revision {revision} with fields {tag}, closed to the reader")
            }
        }
    }

    /// The changes that the record can take next, and a restart where one is left.
    fn may(&self, restarts: u32) -> Vec<Event> {
        let mut events = match self.record {
            None => vec![Event::Change],
            Some((_, _, true)) => vec![Event::Change, Event::Fields, Event::Close, Event::Delete],
            Some((_, _, false)) => vec![Event::Open, Event::Delete],
        };
        if restarts > 0 && self.revision > 0 {
            events.push(Event::Restart);
        }
        events
    }

    fn apply(&mut self, event: Event) {
        match (event, self.record) {
            (Event::Change, _) => {
                (self.revision, self.tag) = (self.revision + 1, self.tag + 1);
                self.record = Some((self.revision, self.tag, true));
            }
            (Event::Fields, Some((revision, _, open))) => {
                self.tag += 1;
                self.record = Some((revision, self.tag, open));
            }
            (Event::Close | Event::Open, Some((revision, tag, open))) => {
                self.record = Some((revision, tag, !open));
            }
            (Event::Delete, _) => self.record = None,
            (Event::Restart, _) => {}
            (event, None) => unreachable!("{event:?} of no record"),
        }
    }

    /// Brings the store to the record, as the caller's action table gives it.
    fn sync(&mut self, sim: &mut Sim<'_>) {
        self.settled = false;
        self.waits = false;
        match self.record {
            Some((revision, tag, true)) => self.hands_in(sim, revision, tag),
            _ => self.takes_out(sim),
        }
        if sim.down && self.kind.two {
            // The other process of the host goes on in the place of the one that stopped, and holds none of its lines.
            sim.down = false;
            self.stopped = Some(self.active);
            self.active = 1 - self.active;
            if self.kind.takeover_binds {
                self.gateways[self.active] = sim.world.bind();
            }
            let (stopped, goes_on) = (1 - self.active, self.active);
            // It goes on at once, or at the next change of the record.
            let at_once = sim.tape.choose(2) == 0;
            let when = if at_once {
                "at once"
            } else {
                "at the next change of the record"
            };
            (sim.trace).push(format!(
                "process {stopped} has stopped for good; process {goes_on} goes on in its place {when}"
            ));
            self.waits = !at_once;
            if at_once {
                self.sync(sim);
            }
        }
    }

    fn keeps(&mut self, form: &Form) {
        if !self.unknown().contains(form) {
            self.unknown().push(form.clone());
        }
    }

    /// The host starts again on a new gateway, with what it keeps, and brings the store to its record.
    fn restarts(&mut self, sim: &mut Sim<'_>) {
        sim.down = false;
        if !self.kind.keeps_count {
            *self.count() = 0;
        }
        if !self.kind.keeps_lines {
            self.unknown().clear();
        }
        self.gateways[self.active] = sim.world.bind();
        let (count, lines) = (*self.count(), self.unknown().len());
        (sim.trace).push(format!("the host starts again: its count stands at {count}, and it keeps {lines} hand-ins with no answer"));
        self.sync(sim);
    }
}

impl Host {
    /// Hands the record in. A line with no answer is sent again unchanged; behind a refusal the host decides again, and a
    /// new hand-in takes the next count.
    fn hands_in(&mut self, sim: &mut Sim<'_>, revision: u64, tag: u32) {
        let mut form = refer(revision, self.next(sim), tag);
        let (mut resends, mut decides) = (0, 0);
        loop {
            let answer = sim.send(&mut self.gateways[self.active], &form);
            if sim.down {
                return self.keeps(&form);
            }
            let named = match answer {
                Answer::Written => {
                    // A hand-in below one that was `written` is barred by the rule, whatever became of it.
                    self.unknown().clear();
                    self.settled = true;
                    return;
                }
                Answer::Changed {
                    revision: stands, ..
                } if stands == revision && !self.kind.careful => {
                    // The pair that stands is the record's own.
                    self.unknown().retain(|kept| *kept != form);
                    self.settled = true;
                    return;
                }
                Answer::Changed { order, .. } | Answer::Missing { order } => order,
                Answer::Unavailable | Answer::Denied => {
                    self.keeps(&form);
                    if resends == sim.bounds.resends {
                        return;
                    }
                    resends += 1;
                    continue;
                }
            };
            self.unknown().retain(|kept| *kept != form);
            self.takes(named);
            if decides == sim.bounds.decides {
                return;
            }
            decides += 1;
            form = refer(revision, self.next(sim), tag);
        }
    }

    /// Takes the reference out. Ahead of the `retire` each hand-in with no answer is sent again, and the `retire` waits
    /// unless each is answered; a `retire` that is `changed` is decided again for the pair that stands.
    fn takes_out(&mut self, sim: &mut Sim<'_>) {
        for form in self.unknown().clone() {
            let mut resends = 0;
            loop {
                let answer = sim.send(&mut self.gateways[self.active], &form);
                if sim.down {
                    return;
                }
                match answer {
                    Answer::Unavailable | Answer::Denied if resends == sim.bounds.resends => return,
                    Answer::Unavailable | Answer::Denied => resends += 1,
                    Answer::Written => break,
                    Answer::Changed { order, .. } | Answer::Missing { order } => {
                        self.takes(order);
                        break;
                    }
                }
            }
            self.unknown().retain(|kept| *kept != form);
        }
        let mut revision = self.revision;
        let (mut resends, mut decides) = (0, 0);
        let mut order = (self.kind.rule == Rule::Named).then_some(0);
        order = order.map(|_| self.next(sim));
        loop {
            let answer = sim.send(
                &mut self.gateways[self.active],
                &Form::Retire { revision, order },
            );
            if sim.down {
                return;
            }
            match answer {
                Answer::Written => break,
                Answer::Missing { order } => {
                    self.takes(order);
                    break;
                }
                Answer::Changed {
                    revision: stands,
                    order: named,
                } => {
                    self.takes(named);
                    if decides == sim.bounds.decides {
                        return;
                    }
                    decides += 1;
                    revision = stands;
                    order = order.map(|_| self.next(sim));
                }
                Answer::Unavailable | Answer::Denied if resends == sim.bounds.resends => return,
                Answer::Unavailable | Answer::Denied => resends += 1,
            }
        }
        self.settled = true;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum End {
    /// The store names the record's revision with its fields, or names nothing of a record that is deleted or closed.
    Agrees,
    /// The store names a record that is deleted or closed to the reader.
    Dead,
    /// The store names another revision than the record's, or other fields.
    Stale,
    /// The store names nothing of a record that is open to the reader.
    Lost,
}

fn one(world: &mut World, tape: &mut Tape, kind: Kind, bounds: Bounds) -> (End, bool, Vec<String>) {
    let mut host = Host {
        kind,
        record: None,
        revision: 0,
        tag: 0,
        counts: [bounds.count, 0],
        unknowns: [Vec::new(), Vec::new()],
        settled: true,
        gateways: [0, 0],
        active: 0,
        stopped: None,
        waits: false,
    };
    let mut sim = Sim {
        world,
        tape,
        bounds,
        held: Vec::new(),
        faults: bounds.faults,
        restarts: bounds.restarts,
        down: false,
        trace: Vec::new(),
        drawn: bounds.count,
    };
    if kind.two {
        host.gateways[1] = sim.world.bind();
    }
    for _ in 0..bounds.events {
        // A host that ended inside its work starts again here, or behind the next change of its record.
        if sim.down && sim.tape.choose(2) == 0 {
            host.restarts(&mut sim);
        }
        let may = host.may(if sim.down { 0 } else { sim.restarts });
        let event = may[sim.tape.choose(u32::try_from(may.len()).expect("few")) as usize];
        host.apply(event);
        match event {
            Event::Restart => {
                sim.restarts -= 1;
                host.restarts(&mut sim);
            }
            _ => {
                let down = if sim.down { " (the host is down)" } else { "" };
                let works = if kind.two {
                    // Either process of the host may do the work behind this change.
                    host.active = match host.stopped {
                        Some(stopped) => 1 - stopped,
                        None => sim.tape.choose(2) as usize,
                    };
                    format!(" (process {} works)", host.active)
                } else {
                    String::new()
                };
                let says = host.says();
                (sim.trace).push(format!("{event:?}: the record is {says}{down}{works}"));
                if !sim.down {
                    host.sync(&mut sim);
                }
            }
        }
    }
    while sim.down {
        host.restarts(&mut sim);
    }
    if host.waits {
        // The process that goes on has not worked since the other stopped: it brings the store to the record now.
        host.sync(&mut sim);
    }
    sim.arrivals();
    let wanted = host.record.filter(|record| record.2);
    let stands = sim.world.finds(COMMON);
    let end = match (wanted, stands) {
        (None, None) => End::Agrees,
        (None, Some(_)) => End::Dead,
        (Some(_), None) => End::Lost,
        (Some((revision, tag, _)), Some(found)) => {
            if found == revision && sim.world.finds(&word(tag)) == Some(revision) {
                End::Agrees
            } else {
                End::Stale
            }
        }
    };
    let holds = if host.settled { "settled" } else { "open" };
    let names = stands.map_or("nothing".into(), |revision| format!("revision {revision}"));
    let mut trace = sim.trace;
    trace.push(format!(
        "at rest: the record is {}; a Find names {names}; the host holds the key as {holds}",
        host.says()
    ));
    (end, host.settled, trace)
}

/// The ends of a run's schedules, each with whether the host holds the key as settled: their count, and the schedule
/// of the fewest lines.
type Ends = BTreeMap<(End, bool), (u64, Vec<String>)>;

/// Every schedule inside the bounds, by its end and by whether the host holds the key as settled: the count, and the
/// schedule of the fewest lines. Beside them, the Binds of all the schedules together.
fn explore(kind: Kind, bounds: Bounds) -> (Ends, u64) {
    let mut world = World::new(kind.rule);
    let mut tape = Tape::default();
    let mut ends = Ends::new();
    let mut binds = 0;
    loop {
        world.reset(kind.rule);
        let (end, settled, trace) = one(&mut world, &mut tape, kind, bounds);
        binds += world.handles.len() as u64;
        let entry = ends.entry((end, settled)).or_insert((0, trace.clone()));
        entry.0 += 1;
        if trace.len() < entry.1.len() {
            entry.1 = trace;
        }
        if !tape.advance() {
            return (ends, binds);
        }
    }
}

fn setting(name: &str, default: u64) -> u64 {
    let value = std::env::var(name).ok();
    value
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

fn kinds() -> Vec<Kind> {
    let fence = |at_bind, anew| Rule::Fence { at_bind, anew };
    let rules = [
        ("landed", Rule::Landed),
        ("order named", Rule::Named),
        ("fence at a write", fence(false, false)),
        ("fence at a write, count anew", fence(false, true)),
        ("fence at the Bind", fence(true, false)),
        ("fence at the Bind, count anew", fence(true, true)),
    ];
    let hosts = [
        ("keeps count and lines", true, true),
        ("keeps count, loses lines", true, false),
        ("loses count and lines", false, false),
    ];
    let mut kinds = Vec::new();
    for (rule_name, rule) in rules {
        for (host_name, keeps_count, keeps_lines) in hosts {
            let name: &'static str = format!("{rule_name}, {host_name}").leak();
            kinds.push(Kind {
                name,
                keeps_count,
                keeps_lines,
                careful: rule == Rule::Named,
                rule,
                two: false,
                shared: true,
                takeover_binds: false,
            });
        }
        if rule == Rule::Landed {
            kinds.push(Kind {
                name: "landed, loses count and lines, careful",
                keeps_count: false,
                keeps_lines: false,
                careful: true,
                rule,
                two: false,
                shared: true,
                takeover_binds: false,
            });
        }
    }
    kinds
}

fn bounds(events: u64, faults: u64, restarts: u64) -> Bounds {
    Bounds {
        events: usize::try_from(setting("H409_EVENTS", events)).expect("few"),
        faults: u32::try_from(setting("H409_FAULTS", faults)).expect("few"),
        restarts: u32::try_from(setting("H409_RESTARTS", restarts)).expect("few"),
        resends: u32::try_from(setting("H409_RESENDS", 1)).expect("few"),
        decides: u32::try_from(setting("H409_DECIDES", 2)).expect("few"),
        count: 1000,
        held: setting("H409_HELD", 1) == 1,
        fresh: setting("H409_FRESH", 0) == 1,
    }
}

fn cells(ends: &Ends) -> String {
    let cell = |((end, settled), (count, _)): (&(End, bool), &(u64, Vec<String>))| {
        let holds = if *settled { "settled" } else { "open" };
        format!("{end:?}/{holds} {count}")
    };
    ends.iter().map(cell).collect::<Vec<_>>().join(", ")
}

/// Runs `of` for each kind on a thread of its own, and prints what each gave in the kinds' order.
fn each_kind(kinds: Vec<Kind>, of: impl Fn(Kind) -> Vec<String> + Sync) {
    let lines: Vec<Vec<String>> = std::thread::scope(|scope| {
        let of = &of;
        let running: Vec<_> = (kinds.into_iter())
            .map(|kind| scope.spawn(move || of(kind)))
            .collect();
        (running.into_iter())
            .map(|kind| kind.join().expect("it ends"))
            .collect()
    });
    for line in lines.iter().flatten() {
        println!("{line}");
    }
}

/// The lines of one kind: for each count of events up to the bounds', the schedules by their end and the Binds a
/// schedule took, and the shortest schedule of each wrong end that the host holds as settled, where it first shows.
fn by_events(kind: Kind, bounds: Bounds, label: &str) -> Vec<String> {
    let name = kind.name;
    let mut lines = Vec::new();
    let mut shown = Vec::new();
    for events in 1..=bounds.events {
        let started = std::time::Instant::now();
        let (ends, binds) = explore(kind, Bounds { events, ..bounds });
        let total: u64 = ends.values().map(|(count, _)| count).sum();
        let (cells, took) = (cells(&ends), started.elapsed().as_secs());
        let hundredths = (binds * 100 + total / 2) / total;
        let binds = format!("{}.{:02}", hundredths / 100, hundredths % 100);
        lines.push(format!(
            "H409 {label}: {name} | events {events} | {total} schedules | {cells} | {binds} Binds a schedule | {took} s"
        ));
        for ((end, settled), (_, trace)) in &ends {
            if *end == End::Agrees || !settled || shown.contains(end) {
                continue;
            }
            shown.push(*end);
            lines.push(format!(
                "H409 shortest {end:?} that the host holds as settled ({name}, events {events}):"
            ));
            lines.extend(trace.iter().map(|line| format!("H409   {line}")));
        }
    }
    lines
}

/// Every schedule of a small host over one key, by its end, at the landed rule and at the prototypes'.
#[test]
#[ignore = "a measurement of an outside seat"]
fn h409_schedules() {
    let bounds = bounds(4, 2, 1);
    println!("H409 schedules: {bounds:?}, events 1 to {}", bounds.events);
    each_kind(kinds(), |kind| by_events(kind, bounds, "schedules"));
}

/// Schedules drawn at random inside wider bounds than every schedule can be run in, by their end.
#[test]
#[ignore = "a measurement of an outside seat"]
fn h409_sampled() {
    let bounds = bounds(8, 3, 2);
    let samples = setting("H409_SAMPLES", 1_000_000);
    println!("H409 sampled: {bounds:?}, {samples} schedules a kind");
    each_kind(kinds(), |kind| {
        let mut world = World::new(kind.rule);
        let mut ends = Ends::new();
        for seed in 1..=samples {
            world.reset(kind.rule);
            let mut tape = Tape::sampled(seed);
            let (end, settled, trace) = one(&mut world, &mut tape, kind, bounds);
            let entry = ends.entry((end, settled)).or_insert((0, trace.clone()));
            entry.0 += 1;
            if trace.len() < entry.1.len() {
                entry.1 = trace;
            }
        }
        vec![format!("H409 sampled: {} | {}", kind.name, cells(&ends))]
    });
}

/// What the fence costs a host that writes one principal's references on two gateways in turn.
#[test]
#[ignore = "a measurement of an outside seat"]
fn h409_two_writers() {
    let fence = |at_bind| Rule::Fence {
        at_bind,
        anew: false,
    };
    for rule in [Rule::Landed, fence(false), fence(true)] {
        let mut world = World::new(rule);
        let second = world.bind();
        let mut lines = Vec::new();
        for (order, gateway) in [(1, 0), (2, second), (3, 0), (4, second), (5, 0)] {
            let form = refer(1, order, 1);
            let answer = world.deliver(gateway, &form).line();
            lines.push(format!("gateway {gateway}: {} -> {answer}", form.line()));
        }
        let third = world.bind();
        let form = refer(1, 6, 1);
        let answer = world.deliver(third, &form).line();
        lines.push(format!(
            "gateway {third}, bound behind both: {} -> {answer}",
            form.line()
        ));
        let form = refer(1, 7, 1);
        let answer = world.deliver(second, &form).line();
        lines.push(format!("gateway {second}: {} -> {answer}", form.line()));
        println!(
            "H409 two writers ({rule:?}): {} | Find {:?}",
            lines.join("; "),
            world.finds(COMMON)
        );
    }
}

/// What the scripted provider's delete of a workspace leaves of a reference that was handed in for it.
#[test]
#[ignore = "a measurement of an outside seat"]
fn h409_delete() {
    use portable_conformance::Statement;
    let mut world = World::new(Rule::Landed);
    world.provider.open(None).expect("a store opens");
    world.handles.clear();
    let stated = world.provider.seed(&Statement::workspace("w"));
    world.bind();
    let handed = walk(&mut world, &[refer(1, 5, 1)]);
    let workspace = "w".to_owned();
    let deleted = world.provider.seed(&Statement::Delete { workspace });
    let found = world.finds(COMMON);
    let again = walk(&mut world, &[refer(2, 1, 2), refer(2, 6, 2)]);
    println!(
        "H409 delete: the workspace stated {stated:?}; {handed}; the delete {deleted:?}; Find {found:?}; {again}"
    );
}

/// Whether a gateway of another principal, or of another workspace, that is bound behind a writer and writes fences it.
#[test]
#[ignore = "a measurement of an outside seat"]
fn h409_fence_is_one_principals() {
    let mut world = World::new(Rule::Fence {
        at_bind: true,
        anew: false,
    });
    let mut lines = Vec::new();
    let mut sends = |world: &mut World, gateway: usize, of: &str, order: u64| {
        let form = refer(1, order, 1);
        let answer = world.deliver(gateway, &form).line();
        lines.push(format!(
            "gateway {gateway} ({of}): {} -> {answer}",
            form.line()
        ));
    };
    sends(&mut world, 0, "workspace w, principal p", 1);
    let other_principal = world.bind_as("w", "q");
    sends(&mut world, other_principal, "workspace w, principal q", 1);
    sends(&mut world, 0, "workspace w, principal p", 2);
    let other_workspace = world.bind_as("v", "p");
    sends(&mut world, other_workspace, "workspace v, principal p", 1);
    sends(&mut world, 0, "workspace w, principal p", 3);
    let same = world.bind_as("w", "p");
    sends(&mut world, same, "workspace w, principal p", 4);
    sends(&mut world, 0, "workspace w, principal p", 5);
    sends(&mut world, other_principal, "workspace w, principal q", 2);
    println!("H409 fence by principal: {}", lines.join("; "));
}

/// The landed case files of both directories on the scripted provider, as it landed and behind the fence: how many pass
/// on each, and each case whose result the fence changes.
#[test]
#[ignore = "a measurement of an outside seat"]
fn h409_cases() {
    use portable_conformance::{Case, CaseResult, fixtures_dir, fixtures_version_2_dir, run};
    let mut files: Vec<std::path::PathBuf> = [fixtures_dir(), fixtures_version_2_dir()]
        .into_iter()
        .flat_map(|dir| std::fs::read_dir(dir).expect("the directory lists"))
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect();
    files.sort();
    let cases: Vec<Case> = (files.iter())
        .map(|path| std::fs::read(path).expect("the case file reads"))
        .map(|text| serde_json::from_slice(&text).expect("the case file decodes"))
        .collect();
    let results = |provider: &mut ScriptedProvider| -> Vec<CaseResult> {
        let report = run(provider, &cases, "h409");
        report.cases.into_iter().map(|case| case.result).collect()
    };
    let landed = results(&mut ScriptedProvider::both_versions().with_write());
    let passes = |results: &[CaseResult]| {
        let pass = |result: &&CaseResult| **result == CaseResult::Pass;
        results.iter().filter(pass).count()
    };
    println!(
        "H409 cases: {} files; landed: {} pass",
        cases.len(),
        passes(&landed)
    );
    for (at_bind, anew) in [(false, false), (false, true), (true, false), (true, true)] {
        let mut provider = ScriptedProvider::both_versions()
            .with_write()
            .with_fence(at_bind, anew);
        let fenced = results(&mut provider);
        println!(
            "H409 cases: fence (from the Bind on {at_bind}, count anew {anew}): {} pass",
            passes(&fenced)
        );
        for ((file, landed), fenced) in files.iter().zip(&landed).zip(&fenced) {
            if landed != fenced {
                let name = file.file_name().expect("a name").to_string_lossy();
                println!("H409 cases: {name}: landed {landed:?}; behind the fence {fenced:?}");
            }
        }
    }
}

/// A host of two processes, each with a gateway of its own, of which either may do the work behind a change of the
/// record, and of which one may stop for good inside its work while the other goes on: every schedule by its end, and
/// the Binds a schedule takes, with one count for both and with a count each.
#[test]
#[ignore = "a measurement of an outside seat"]
fn h409_two_processes() {
    let bounds = bounds(5, 1, 1);
    let fence = |at_bind, anew| Rule::Fence { at_bind, anew };
    let rules = [
        ("landed", Rule::Landed, false),
        ("order named", Rule::Named, false),
        ("fence at a write", fence(false, false), false),
        (
            "fence at a write, a new Bind at a takeover",
            fence(false, false),
            true,
        ),
        (
            "fence at a write, count anew, a new Bind at a takeover",
            fence(false, true),
            true,
        ),
        ("fence at the Bind", fence(true, false), false),
        ("fence at the Bind, count anew", fence(true, true), false),
    ];
    let mut kinds = Vec::new();
    for (rule_name, rule, takeover_binds) in rules {
        for (count_name, shared) in [("one count", true), ("a count each", false)] {
            let name: &'static str = format!("{rule_name}, two processes, {count_name}").leak();
            kinds.push(Kind {
                name,
                keeps_count: true,
                keeps_lines: true,
                careful: rule == Rule::Named,
                rule,
                two: true,
                shared,
                takeover_binds,
            });
        }
    }
    println!(
        "H409 two processes: {bounds:?}, events 1 to {}",
        bounds.events
    );
    each_kind(kinds, |kind| by_events(kind, bounds, "two processes"));
}

/// The two shortest schedules as case files of the suite's own form, each with the answers that the fence gives: how
/// each fares on the scripted provider as it landed, and behind each form of the fence.
#[test]
#[ignore = "a measurement of an outside seat"]
fn h409_case_files() {
    use portable_conformance::{Case, run};
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../outside/h409/cases");
    for name in ["a-held-hand-in-is-denied", "a-held-retire-is-denied"] {
        let text =
            std::fs::read(dir.join(name).with_extension("json")).expect("the case file reads");
        let case: Case = serde_json::from_slice(&text).expect("the case file decodes");
        let on = |provider: &mut ScriptedProvider| {
            let mut report = run(provider, std::slice::from_ref(&case), "h409");
            report.cases.remove(0).result
        };
        let landed = on(&mut ScriptedProvider::both_versions().with_write());
        println!(
            "H409 case file {name}: the loader's check {:?}",
            case.check()
        );
        println!("H409 case file {name}: landed {landed:?}");
        for (at_bind, anew) in [(false, false), (false, true), (true, false), (true, true)] {
            let mut provider = ScriptedProvider::both_versions()
                .with_write()
                .with_fence(at_bind, anew);
            let fenced = on(&mut provider);
            println!(
                "H409 case file {name}: fence (from the Bind on {at_bind}, count anew {anew}) {fenced:?}"
            );
        }
    }
}

/// The lines of the two case files sent by the test itself, which no loader weighs: what each rule answers.
#[test]
#[ignore = "a measurement of an outside seat"]
fn h409_case_lines() {
    let retire = Form::Retire {
        revision: 1,
        order: None,
    };
    let fence = |at_bind| Rule::Fence {
        at_bind,
        anew: false,
    };
    for rule in [Rule::Landed, fence(false), fence(true)] {
        let mut lines = Vec::new();
        let mut world = World::new(rule);
        let later = world.bind();
        for (gateway, form) in [(later, retire.clone()), (0, refer(1, 1001, 1))] {
            let answer = world.deliver(gateway, &form).line();
            lines.push(format!("gateway {gateway}: {} -> {answer}", form.line()));
        }
        let found = world.finds(COMMON);
        println!(
            "H409 case lines ({rule:?}), a held hand-in: {} | Find {found:?}",
            lines.join("; ")
        );

        let mut lines = Vec::new();
        let mut world = World::new(rule);
        let first = world.deliver(0, &refer(1, 1, 1)).line();
        lines.push(format!("gateway 0: {} -> {first}", refer(1, 1, 1).line()));
        let later = world.bind();
        for (gateway, form) in [
            (later, retire.clone()),
            (later, refer(1, 2, 1)),
            (0, retire.clone()),
        ] {
            let answer = world.deliver(gateway, &form).line();
            lines.push(format!("gateway {gateway}: {} -> {answer}", form.line()));
        }
        let found = world.finds(COMMON);
        println!(
            "H409 case lines ({rule:?}), a held retire: {} | Find {found:?}",
            lines.join("; ")
        );
    }
}
