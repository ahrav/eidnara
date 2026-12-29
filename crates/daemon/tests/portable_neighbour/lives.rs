//! The generator: two lives drawn from one small pool and laid between each other in one schedule.

use serde::{Deserialize, Serialize};

/// SplitMix64: a schedule is a function of its seed and its kind alone.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn below(&mut self, bound: u64) -> u64 {
        self.next() % bound
    }

    fn index(&mut self, bound: usize) -> u8 {
        self.below(bound as u64) as u8
    }
}

/// The one pool both tenants draw from.
pub const PRINCIPALS: [&str; 2] = ["ada", "bob"];
pub const SESSIONS: [&str; 2] = ["s-1", "s-2"];
pub const NAMES: [&str; 3] = ["launch", "deploy", "style"];
pub const QUERIES: [&str; 7] = [
    "harbor",
    "deploy friday",
    "tabs",
    "harbor deploy scripts tabs",
    "",
    "zebra",
    "six nine",
];
pub const LIMITS: [u64; 4] = [1, 2, 8, 32];
/// The texts that every schedule draws from: the first eight of [`TEXTS`].
pub const POOL_TEXTS: usize = 8;
/// A category and a summary. The sixth has expired by the contract's expiry rule and the seventh never does. The
/// last two are drawn only where a schedule moves a clock (`NEIGHBOUR_CLOCK=1`): they expire 12 and 36 hours behind
/// the instant at which each tenant's clock starts, `play::CLOCK_BASE_MS`.
pub const TEXTS: [(&str, &str); 10] = [
    ("FACT", "the harbor opens at six"),
    ("FACT", "the harbor closes at nine"),
    ("DECISION", "deploy on friday after the harbor check"),
    ("DECISION", "never deploy on friday"),
    ("PROJECT_RULES", "use tabs in the harbor scripts"),
    (
        "REJECTED_APPROACH",
        "Trigger: deploy on friday\nRejected strategy: harbor rollback\nRejection reason: too slow\nExpires at: 1",
    ),
    (
        "REJECTED_APPROACH",
        "Trigger: deploy on friday\nRejected strategy: harbor rollback\nRejection reason: too slow\nExpires at: 9007199254740991",
    ),
    ("FACT", "tabs and the harbor: deploy scripts use tabs"),
    (
        "REJECTED_APPROACH",
        "Trigger: deploy on friday\nRejected strategy: tabs in the harbor\nRejection reason: too late\nExpires at: 1800043200000",
    ),
    (
        "REJECTED_APPROACH",
        "Trigger: deploy on friday\nRejected strategy: six scripts\nRejection reason: too many\nExpires at: 1800129600000",
    ),
];

/// What keeps the two tenants apart, by the contract. Everything else they hold is drawn from the pool.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Kind {
    /// Two unmapped workspace ids.
    Workspaces,
    /// One workspace id, mapped by each tenant to an existing project of its own: two directories of one name.
    Projects,
    /// One unmapped workspace id and two principals, each of whom writes records of its own alone there.
    Principals,
    /// As `Principals`, but the first tenant also writes for the whole workspace; its answers alone are held.
    Shared,
    /// Two data roots, each with a daemon of its own, as two people on one machine have them: one workspace id, mapped
    /// by both to one project directory, and side workspaces of one name.
    Homes,
}

pub const KINDS: [Kind; 5] = [
    Kind::Workspaces,
    Kind::Projects,
    Kind::Principals,
    Kind::Shared,
    Kind::Homes,
];

/// The record an operation names: one of the tenant's own by its place in what the tenant was given, one of the
/// neighbour's by its place in what the neighbour was given, or a key that nobody ever wrote. A life played alone
/// has no neighbour, and a `Theirs` then names a key that nobody wrote.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ref {
    Own(u8),
    Theirs(u8),
    Never(u8),
}

/// One operation of a life. Each small number is a place in the pool, or in the limits.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Op {
    Bind {
        v2: bool,
        principal: u8,
        session: u8,
        reach: bool,
    },
    Put {
        side: bool,
        name: u8,
        text: u8,
        standing: u8,
        principal: u8,
    },
    Correct {
        of: Ref,
        text: u8,
        side: bool,
        standing: u8,
        principal: u8,
    },
    Retire {
        of: Ref,
        side: bool,
        standing: u8,
        principal: u8,
    },
    Find {
        query: u8,
        limit: u8,
        sources: u8,
    },
    Read {
        of: Ref,
        alias: bool,
        revision: u8,
    },
    Erase {
        of: Ref,
        side: bool,
        principal: Option<u8>,
    },
    Delete {
        side: bool,
    },
    Restart,
    Capture {
        session: u8,
        text: u8,
        message: u8,
    },
    Work {
        session: u8,
    },
    Forget {
        session: u8,
    },
    Pass {
        session: u8,
        message: u8,
    },
    /// The to-do state of a session, set by a plugin's route: one entry whose content is a text of the pool. No
    /// generated life holds it; a pair file does.
    /// The status of a session, as a plugin's route reads it. No generated life holds it; a pair file does.
    Status {
        session: u8,
    },
    /// One further call of a plugin's route that names a session, by its place in `play::CALLS`. No generated life
    /// holds it; a pair file does.
    Call {
        session: u8,
        method: u8,
    },
    /// The tenant's own clock moves a day on: the wall time that its gateway is given for each later request.
    Clock,
    Todo {
        session: u8,
        text: u8,
    },
    /// `count` puts of names of the tenant's own, one behind the other: a neighbour with many records.
    Flood {
        count: u16,
    },
}

/// The tenant, 0 or 1, and its operation.
pub type Step = (u8, Op);

/// The principal a tenant names: its own where the kind keeps the tenants apart by principal, else one of the pool.
fn principal(rng: &mut Rng, kind: Kind, who: u8) -> u8 {
    match kind {
        Kind::Principals | Kind::Shared => who,
        Kind::Workspaces | Kind::Projects | Kind::Homes => rng.index(PRINCIPALS.len()),
    }
}

/// A standing, 0 unnamed, 1 authored, 2 own. In the workspace that two principals share, a tenant writes records of its
/// own alone, but for the first tenant of `Shared`.
fn standing(rng: &mut Rng, kind: Kind, who: u8, side: bool) -> u8 {
    match kind {
        Kind::Principals if !side => 2,
        Kind::Shared if !side && who == 1 => 2,
        Kind::Principals | Kind::Shared => 1 + rng.index(2),
        Kind::Workspaces | Kind::Projects | Kind::Homes => rng.index(3),
    }
}

/// A record to change. The second tenant of `Shared` may by the contract change what the first wrote for the whole
/// workspace, so it names none of the first's.
fn target(rng: &mut Rng, kind: Kind, who: u8) -> Ref {
    let place = rng.index(8);
    match rng.below(10) {
        0..=5 => Ref::Own(place),
        6..=8 if !(kind == Kind::Shared && who == 1) => Ref::Theirs(place),
        _ => Ref::Never(place),
    }
}

fn bind(rng: &mut Rng, kind: Kind, who: u8) -> Op {
    let v2 = rng.below(4) != 0;
    Op::Bind {
        v2,
        principal: principal(rng, kind, who),
        session: rng.index(SESSIONS.len()),
        reach: v2 && rng.below(3) == 0,
    }
}

fn op(rng: &mut Rng, kind: Kind, who: u8, plugin: bool) -> Op {
    let side = rng.below(5) == 0;
    let shared = matches!(kind, Kind::Principals | Kind::Shared);
    let text = rng.index(POOL_TEXTS);
    let session = rng.index(SESSIONS.len());
    match rng.below(if plugin { 132 } else { 100 }) {
        0..=9 => bind(rng, kind, who),
        10..=35 => Op::Put {
            side,
            name: rng.index(NAMES.len()),
            text,
            standing: standing(rng, kind, who, side),
            principal: principal(rng, kind, who),
        },
        36..=43 => Op::Correct {
            of: target(rng, kind, who),
            text,
            side,
            standing: standing(rng, kind, who, side),
            principal: principal(rng, kind, who),
        },
        44..=48 => Op::Retire {
            of: target(rng, kind, who),
            side,
            standing: standing(rng, kind, who, side),
            principal: principal(rng, kind, who),
        },
        49..=71 => Op::Find {
            query: rng.index(QUERIES.len()),
            limit: rng.index(LIMITS.len()),
            sources: rng.index(3),
        },
        72..=87 => Op::Read {
            of: match rng.below(10) {
                0..=5 => Ref::Own(rng.index(8)),
                6..=8 => Ref::Theirs(rng.index(8)),
                _ => Ref::Never(rng.index(8)),
            },
            alias: rng.below(4) == 0,
            revision: rng.index(3),
        },
        88..=93 => Op::Erase {
            of: target(rng, kind, who),
            side,
            principal: (rng.below(2) == 0).then(|| principal(rng, kind, who)),
        },
        // A delete of the workspace that two principals share takes both principals' records, by the contract.
        94..=96 => Op::Delete {
            side: side || shared,
        },
        97..=99 => Op::Restart,
        100..=109 => Op::Capture {
            session,
            text,
            message: rng.index(3),
        },
        110..=118 => Op::Work { session },
        119..=123 => Op::Forget { session },
        _ => Op::Pass {
            session,
            message: rng.index(3),
        },
    }
}

/// One life of 20 to 60 operations, which opens with a Bind.
fn life(rng: &mut Rng, kind: Kind, who: u8, plugin: bool) -> Vec<Op> {
    let length = 20 + rng.below(41) as usize;
    let mut ops = vec![bind(rng, kind, who)];
    while ops.len() < length {
        ops.push(op(rng, kind, who, plugin));
    }
    ops
}

/// Two lives of `seed` and `kind`, laid between each other in an order drawn evenly from all orders that keep each
/// life's own. With `plugin` a life also holds the operations of a plugin's route. With `NEIGHBOUR_RESTARTS=none` in
/// the environment each restart is left out, so that a run shows what differs with no restart between.
pub fn schedule(seed: u64, kind: Kind, plugin: bool) -> Vec<Step> {
    let mut rng = Rng::new(seed ^ ((kind as u64 + 1) << 56));
    let mut first = life(&mut rng, kind, 0, plugin).into_iter();
    let mut second = life(&mut rng, kind, 1, plugin).into_iter();
    let restarts = std::env::var("NEIGHBOUR_RESTARTS").is_ok_and(|word| word == "none");
    let mut steps = Vec::new();
    loop {
        let (left, right) = (first.len() as u64, second.len() as u64);
        if left + right == 0 {
            steps.retain(|step: &Step| !(restarts && step.1 == Op::Restart));
            // With `NEIGHBOUR_HEAVY=<count>` the second tenant writes `count` records at a place within the first
            // third of the schedule, so that the first tenant's records stand on both sides of them.
            let heavy = std::env::var("NEIGHBOUR_HEAVY")
                .ok()
                .and_then(|count| count.parse().ok());
            if let Some(count) = heavy {
                let place = 1 + rng.below(steps.len() as u64 / 3) as usize;
                steps.insert(place, (1, Op::Flood { count }));
            }
            // With `NEIGHBOUR_CLOCK=1` a third of the puts and corrections take one of the two texts that expire, and
            // each tenant's clock moves a day on at three places of the schedule.
            if std::env::var_os("NEIGHBOUR_CLOCK").is_some() {
                for step in &mut steps {
                    if let Op::Put { text, .. } | Op::Correct { text, .. } = &mut step.1
                        && rng.below(3) == 0
                    {
                        *text = POOL_TEXTS as u8 + rng.index(2);
                    }
                }
                for who in [0, 1, 0, 1, 0, 1] {
                    let place = 1 + rng.below(steps.len() as u64) as usize;
                    steps.insert(place, (who, Op::Clock));
                }
            }
            return steps;
        }
        if rng.below(left + right) < left {
            steps.extend(first.next().map(|op| (0, op)));
        } else {
            steps.extend(second.next().map(|op| (1, op)));
        }
    }
}

/// The steps of `who` alone, in their order.
pub fn alone(steps: &[Step], who: u8) -> Vec<Step> {
    steps.iter().filter(|step| step.0 == who).cloned().collect()
}
