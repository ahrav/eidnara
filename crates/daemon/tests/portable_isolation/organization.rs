//! A prototype of an outside seat (h443, explore, fields): two organizations on one data root and one daemon, each
//! behind gateways that were launched for it, send the Bind and the writes of probes 6.1 to 6.3 byte for byte.
//!
//! The organization is the launch's, as the data root is: `EIDNARA_ORGANIZATION` in a gateway process's environment, or
//! `GatewayConfig::with_organization` for the gateway library. It enters the digest of the root of a workspace that no
//! statement maps and the digest of the gateway's session with the daemon, so the names that two organizations choose
//! need not differ. A launch that names no organization keeps the root and the session that it had.
//!
//! The tests assert the answers of the prototype; the rows 6.1 to 6.3 of `case6.rs` hold what the build answers to the
//! same lines with no organization. One test holds what the prototype does not part: a workspace that a statement
//! maps to an existing project is that project's under every organization.

use portable_gateway::{SeedError, SeedMemory, SeedStanding, SeedStatement, Written};
use serde_json::{Value, json};

use super::harness::{Site, Who, assert_missing, content, ended, found, found_over, reached, set};
use super::support::gateway_process::{find, read};

const FALCON: &str = "acme launches the falcon release in march";
const HERON: &str = "globex launches the heron release in june";

/// The note `launch` with `text`, written by `organization`'s host as the principal `admin` of the workspace `main`,
/// while the daemon holds at most `held` connections beside the write's own.
async fn launch(
    site: &Site,
    (organization, held): (&str, u64),
    text: &str,
) -> Result<Written, SeedError> {
    let admin = Who::new("main", "admin");
    let put = SeedStatement::Put {
        name: "launch",
        memory: SeedMemory::tool("DECISION", text),
        writer: &admin.principal,
    };
    (site.state_for((organization, held), &admin, &put, SeedStanding::Authored)).await
}

/// Probes 6.1 to 6.3 with an organization on each launch: the second organization's Bind finds its own note alone, its
/// write under the first's name is written, and a third's write that equals the first's is a record of its own. Each
/// gateway's log names its launch's organization on the line of its bound Bind, or of its tool launch, and on no other.
#[tokio::test]
async fn two_organizations_of_one_data_root_send_one_bind() {
    let site = Site::start().await;
    let admin = Who::new("main", "admin");
    let acme_launch = launch(&site, ("acme", 1), FALCON)
        .await
        .expect("acme's note");
    assert_eq!(site.seed_commits(), 1);
    // 6.2 without an organization: `invalid: operation_key_reused`, nothing written.
    let globex_launch = launch(&site, ("globex", 1), HERON)
        .await
        .expect("globex's note");
    assert_eq!(site.seed_commits(), 2);
    // 6.3 without an organization: answered with acme's key and revision, nothing written.
    let initech_launch = launch(&site, ("initech", 1), FALCON)
        .await
        .expect("initech's note");
    assert_eq!(site.seed_commits(), 3);
    let keys = set(&[&acme_launch, &globex_launch, &initech_launch]);
    assert_eq!(keys.len(), 3, "three records: {keys:?}");
    // Within one organization the name is still one: a second text under it is refused, an equal one answered.
    let reused = Err(SeedError::Rejected(
        "invalid: operation_key_reused".to_owned(),
    ));
    assert_eq!(launch(&site, ("globex", 1), FALCON).await, reused);
    assert_eq!(
        launch(&site, ("globex", 1), HERON).await,
        Ok(globex_launch.clone())
    );
    assert_eq!(site.seed_commits(), 3);

    // 6.1 without an organization: both bound, and globex finds acme's note.
    let (mut acme, acme_handle) = site.bound_for(1, "acme", &admin).await;
    let (mut globex, globex_handle) = site.bound_for(2, "globex", &admin).await;
    assert_ne!(acme_handle, globex_handle);
    assert_eq!(
        found(&mut acme, &acme_handle, "release"),
        set(&[&acme_launch])
    );
    assert_eq!(
        found(&mut globex, &globex_handle, "release"),
        set(&[&globex_launch])
    );
    content(&mut acme, &acme_handle, &acme_launch, FALCON);
    content(&mut globex, &globex_handle, &globex_launch, HERON);
    for theirs in [&globex_launch, &initech_launch] {
        assert_missing(&mut acme, &acme_handle, theirs);
    }
    for theirs in [&acme_launch, &initech_launch] {
        assert_missing(&mut globex, &globex_handle, theirs);
    }
    // A launch that names no organization sends the same Bind and reaches none of the three.
    let (mut unnamed, unnamed_handle) = site.bound(3, &admin).await;
    assert_eq!(found(&mut unnamed, &unnamed_handle, "release"), set(&[]));
    for theirs in [&acme_launch, &globex_launch, &initech_launch] {
        assert_missing(&mut unnamed, &unnamed_handle, theirs);
    }
    // The log's line of the bound Bind names the launch's organization, and that of a launch for none names none.
    let launches = [
        (acme, Some("acme")),
        (globex, Some("globex")),
        (unnamed, None),
    ];
    for (gateway, organization) in launches {
        let (status, left, log) = gateway.finish();
        assert_eq!((status, left), (0, Vec::<String>::new()));
        assert_eq!(named_at_the_bind(&log).as_deref(), organization, "{log}");
    }
    // The tool mode names it on the line of its launch.
    let bind = serde_json::to_string(&admin.request("launch")).expect("a Bind encodes");
    let tools = site.launched_for(1, "acme", &["--tools", &bind]).await;
    let (_, _, log) = tools.finish();
    assert_eq!(named_at_the_bind(&log).as_deref(), Some("acme"), "{log}");
}

/// The organization that a gateway's log names on the line of its bound Bind, or of its tool launch. It fails where
/// another line names one.
fn named_at_the_bind(log: &str) -> Option<String> {
    let mut named = None;
    for line in log.lines() {
        let note: Value = serde_json::from_str(line).expect("a line of the log is JSON");
        let organization = note.get("organization").map(|name| {
            let name = name.as_str().expect("an organization's name is a string");
            name.to_owned()
        });
        if note["outcome"] == "bound" {
            named = organization;
        } else {
            assert_eq!(organization, None, "{line}");
        }
    }
    named
}

/// The lines that one organization's host sends, and the answers to them without the handle, which is random: a write
/// of the note `launch`, a Bind, a Find that matches the note, a Find that matches nothing and a Read of the note. The
/// daemon holds at most `held` connections beside those of the life.
async fn life(site: &Site, organization: &str, text: &str, held: u64) -> Vec<Value> {
    let admin = Who::new("main", "admin");
    let written = launch(site, (organization, held), text).await;
    let written = written.expect("the note");
    let (mut gateway, handle) = site.bound_for(held, organization, &admin).await;
    let answers = vec![
        json!({"object_id": written.object_id, "revision": written.revision}),
        gateway.exchange(&find("f-1", &handle, "release")),
        gateway.exchange(&find("f-2", &handle, "nothing-of-the-kind")),
        gateway.exchange(&read("r-1", &handle, &written.object_id, written.revision)),
    ];
    ended(gateway);
    answers
}

/// An organization is answered beside a twin of equal names as it is answered alone: every answer of acme's life on a
/// data root of its own is, whole, the answer of the same life on a data root where globex wrote under the same names
/// ahead of it and holds a bound gateway of the same Bind meanwhile.
#[tokio::test]
async fn an_organization_is_answered_beside_its_twin_as_it_is_alone() {
    let (alone, shared) = (Site::start().await, Site::start().await);
    let by_itself = life(&alone, "acme", FALCON, 1).await;

    launch(&shared, ("globex", 1), HERON)
        .await
        .expect("globex's note");
    let admin = Who::new("main", "admin");
    let (twin, _) = shared.bound_for(1, "globex", &admin).await;
    let beside = life(&shared, "acme", FALCON, 2).await;
    ended(twin);
    assert_eq!(by_itself, beside);
    assert_eq!(by_itself[1]["results"].as_array().map(Vec::len), Some(1));
}

/// What the prototype does not part: a workspace that a statement maps to an existing project is the project at that
/// path under every organization, as it is with none, since the daemon knows a project by its path.
#[tokio::test]
async fn a_mapped_project_is_one_memory_under_every_organization() {
    let site = Site::start().await;
    let project = site.project("app");
    let mapped = Who::new("main", "admin").mapped(&project);
    let put = SeedStatement::Put {
        name: "launch",
        memory: SeedMemory::tool("DECISION", FALCON),
        writer: &mapped.principal,
    };
    let written = (site.state_for(("acme", 1), &mapped, &put, SeedStanding::Authored)).await;
    let written = written.expect("acme's note in the project");
    let (mut globex, handle) = site.bound_for(1, "globex", &mapped).await;
    assert_eq!(found(&mut globex, &handle, "release"), set(&[&written]));
    content(&mut globex, &handle, &written, FALCON);
    ended(globex);
}

/// A `reach` under a launch for an organization maps an alias to that organization's workspace of the id: acme's
/// binding of `main` that reaches `side` finds acme's note there, and nothing of the workspace `side` that globex
/// wrote under the same note name. A gateway that resolved a `reach`'s entry without the launch's organization would
/// find neither note, or globex's.
#[tokio::test]
async fn a_reach_stays_inside_the_launchs_organization() {
    let site = Site::start().await;
    let side = Who::new("side", "admin");
    let put = |text| SeedStatement::Put {
        name: "launch",
        memory: SeedMemory::tool("DECISION", text),
        writer: &side.principal,
    };
    let ours = (site.state_for(("acme", 1), &side, &put(FALCON), SeedStanding::Authored)).await;
    let ours = ours.expect("acme's note in its workspace `side`");
    let theirs = (site.state_for(("globex", 1), &side, &put(HERON), SeedStanding::Authored)).await;
    theirs.expect("globex's note in its workspace `side`");

    let admin = Who::new("main", "admin").reaching(&["other"]);
    let (mut acme, handle) = site.bound_for(1, "acme", &admin).await;
    reached(&mut acme, &handle, &[("other", "side")]);
    let both = found_over(&mut acme, &handle, &["memory", "other"], "release");
    assert_eq!(both, [("other".to_owned(), ours.object_id)].into());
    ended(acme);
}

/// One step of a generated life of one organization's hosts in the workspace `main`: two principals write notes under
/// three names, for the workspace or for themselves, correct and retire them, and find and read.
#[derive(Debug, Clone)]
enum Step {
    Put {
        name: usize,
        by: usize,
        own: bool,
        words: String,
    },
    Correct {
        name: usize,
        words: String,
    },
    Retire {
        name: usize,
    },
    Find {
        by: usize,
        words: String,
    },
    Read {
        by: usize,
        name: usize,
    },
}

const PRINCIPALS: [&str; 2] = ["admin", "dev"];
const NAMES: [&str; 3] = ["launch", "vault", "ledger"];
const WORDS: [&str; 6] = [
    "harbor", "lantern", "orchard", "granite", "meadow", "copper",
];

/// The next value of a 64-bit xorshift generator, which a seed that is not zero starts.
fn next(state: &mut u64) -> usize {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    usize::try_from(*state % 1_000_003).expect("a small number")
}

/// A life of `steps` steps from `seed`. A note is corrected and retired only while the life's own count holds it live,
/// by the principal that put it; a read may name a note that was never put, or one that was retired.
fn generated(seed: u64, steps: usize) -> Vec<Step> {
    let mut state = seed;
    // For each name: who put it and whether for itself, while it is live.
    let mut live: [Option<(usize, bool)>; 3] = [None; 3];
    let mut ever = [false; 3];
    let mut life = Vec::new();
    while life.len() < steps {
        let (kind, name, by) = (
            next(&mut state) % 10,
            next(&mut state) % 3,
            next(&mut state) % 2,
        );
        let words = format!(
            "{} {} {}",
            WORDS[next(&mut state) % 6],
            WORDS[next(&mut state) % 6],
            WORDS[next(&mut state) % 6]
        );
        let step = match (kind, live[name]) {
            (0..=2, None) if !ever[name] => {
                let own = next(&mut state).is_multiple_of(3);
                (live[name], ever[name]) = (Some((by, own)), true);
                Step::Put {
                    name,
                    by,
                    own,
                    words,
                }
            }
            (3, Some(_)) => Step::Correct { name, words },
            (4, Some(_)) => {
                live[name] = None;
                Step::Retire { name }
            }
            (5..=7, _) => {
                let words = WORDS[next(&mut state) % 6].to_owned();
                Step::Find { by, words }
            }
            (8..=9, _) => Step::Read { by, name },
            _ => continue,
        };
        life.push(step);
    }
    life
}

/// One organization's side of a life: what it has written under each name, and who put it for whom.
#[derive(Default)]
struct Side {
    written: [Option<(Written, usize, bool)>; 3],
}

impl Side {
    /// Takes `step` at `site` as `organization`, whose texts end in `mark`, and returns the answer whole: the written
    /// memory or the refusal of a write, and the answer line of a Find or a Read.
    async fn take(&mut self, site: &Site, organization: &str, mark: &str, step: &Step) -> Value {
        let who = |by: usize| Who::new("main", PRINCIPALS[by]);
        let standing = |own| {
            if own {
                SeedStanding::Own
            } else {
                SeedStanding::Authored
            }
        };
        let stated = |answer: Result<Written, SeedError>| match answer {
            Ok(written) => json!({"written": written}),
            Err(error) => json!({"refused": format!("{error:?}")}),
        };
        match step {
            Step::Put {
                name,
                by,
                own,
                words,
            } => {
                let text = format!("{words} {mark}");
                let put = SeedStatement::Put {
                    name: NAMES[*name],
                    memory: SeedMemory::tool("DECISION", &text),
                    writer: PRINCIPALS[*by],
                };
                let answer =
                    (site.state_for((organization, 1), &who(*by), &put, standing(*own))).await;
                if let Ok(written) = &answer {
                    self.written[*name] = Some((written.clone(), *by, *own));
                }
                stated(answer)
            }
            Step::Correct { name, words } => {
                let (predecessor, by, own) = self.written[*name].clone().expect("a live note");
                let text = format!("{words} {mark}");
                let correct = SeedStatement::Correct {
                    predecessor: &predecessor,
                    memory: SeedMemory::tool("DECISION", &text),
                    writer: PRINCIPALS[by],
                };
                let answer =
                    (site.state_for((organization, 1), &who(by), &correct, standing(own))).await;
                if let Ok(written) = &answer {
                    self.written[*name] = Some((written.clone(), by, own));
                }
                stated(answer)
            }
            Step::Retire { name } => {
                let (memory, by, _) = self.written[*name].clone().expect("a live note");
                let retire = SeedStatement::Retire {
                    memory: &memory,
                    writer: PRINCIPALS[by],
                };
                let standing = SeedStanding::Authored;
                stated((site.state_for((organization, 1), &who(by), &retire, standing)).await)
            }
            Step::Find { by, words } => {
                let (mut gateway, handle) = site.bound_for(1, organization, &who(*by)).await;
                let answer = gateway.exchange(&find("f-1", &handle, words));
                ended(gateway);
                answer
            }
            Step::Read { by, name } => {
                let (mut gateway, handle) = site.bound_for(1, organization, &who(*by)).await;
                // A note that was never put is read under a key that no record has.
                let (key, revision) = match &self.written[*name] {
                    Some((written, ..)) => (written.object_id.clone(), written.revision),
                    None => ("mem_00000000000000000000000000000000".to_owned(), 1),
                };
                let answer = gateway.exchange(&read("r-1", &handle, &key, revision));
                ended(gateway);
                answer
            }
        }
    }
}

/// Generated lives: an organization's every answer beside a twin is its answer alone. For each of eight seeds, acme
/// takes a life of ten steps on a data root of its own, and takes it again on a shared data root, where a twin takes
/// each step just ahead of it with the same workspace, principals, note names and words, and where the organizations
/// of the earlier lives stay. Each answer is compared whole. A gateway that left the organization out of the root
/// fails at the first write that follows the twin's.
#[tokio::test]
async fn generated_lives_are_answered_beside_a_twin_as_alone() {
    const LIVES: u64 = 8;
    const STEPS: usize = 10;
    let shared = Site::start().await;
    let (mut compared, mut found_some) = (0, 0);
    for seed in 1..=LIVES {
        let life = generated(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15), STEPS);
        let alone = Site::start().await;
        let (acme, globex) = (format!("acme-{seed}"), format!("globex-{seed}"));
        let (mut by_itself, mut beside, mut twin) =
            (Side::default(), Side::default(), Side::default());
        for (at, step) in life.iter().enumerate() {
            let expected = by_itself.take(&alone, &acme, "of acme", step).await;
            twin.take(&shared, &globex, "of globex", step).await;
            let answered = beside.take(&shared, &acme, "of acme", step).await;
            assert_eq!(answered, expected, "life {seed}, step {at}: {step:?}");
            compared += 1;
            let results = answered["results"].as_array().map_or(0, Vec::len);
            found_some += usize::from(results > 0);
        }
    }
    assert_eq!(compared, 80);
    // The lives are no empty ones: some Find of theirs names a result.
    assert!(found_some > 0, "no Find of the lives named a result");
}
