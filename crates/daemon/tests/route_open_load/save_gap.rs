//! A route's open inside a save that leaves no file for an instant, under a held document that turns memory off.
//!
//! The hook ahead of each tier lookup changes the file and counts the lookups, so no test races another process. The
//! expected answers come from the contract: the daemon looks once more for such a file after a short wait, and takes
//! it for removed only where it is still absent then.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use daemon::REMOVAL_WAIT;
use daemon::kernel_route_fixtures::{read_request, route_identity};
use host_runtime::{BindOutcome, CompositeComponent as _, RouteHandle};
use serde_json::json;

use super::support::kernel_daemon::{
    KernelDaemon, SESSION, StartOptions, commit_request, foldable_transform, insert_decision,
    object_ids,
};
use super::{CHILD, in_a_process};

const OFF: &str = r#"{ "memory": { "enabled": false } }"#;
/// [`OFF`] as a write in place that is under way leaves it.
const HALF: &str = r#"{ "memory": { "ena"#;

/// The harness of a gateway's route, and one of a plugin's.
const GATEWAY: &str = "cli";
const PLUGIN: &str = "pi";

#[derive(Clone, Copy, Debug, PartialEq)]
enum Tier {
    User,
    Project,
}

/// What runs ahead of each tier lookup, given the tier and the number of its lookup, from 1.
type Act = Box<dyn FnMut(Tier, usize) + Send>;

struct Script {
    /// The user's and the project's lookups since the script began.
    lookups: [usize; 2],
    /// The root of each project lookup since the script began, as its load handed it to the reader.
    roots: Vec<PathBuf>,
    act: Act,
}

/// A daemon whose project holds one memory, and whose cache holds the document at `file`.
struct Fixture {
    daemon: KernelDaemon,
    script: Arc<Mutex<Script>>,
    file: PathBuf,
}

/// Whether this process is the test's own, with an empty user configuration. Where it is not, runs `test` in one.
fn alone(test: &str) -> bool {
    let child = std::env::var_os(CHILD).is_some();
    if !child {
        let config_home = tempfile::tempdir().unwrap();
        in_a_process(&format!("save_gap::{test}"), config_home.path(), "", 0);
    }
    child
}

fn aside(file: &Path) -> PathBuf {
    file.with_extension("jsonc~")
}

fn move_aside(file: &Path) {
    std::fs::rename(file, aside(file)).unwrap();
}

fn put_back(file: &Path) {
    std::fs::rename(aside(file), file).unwrap();
}

fn relink(link: &Path, to: &Path) {
    std::fs::remove_file(link).unwrap();
    std::os::unix::fs::symlink(to, link).unwrap();
}

impl Fixture {
    /// Opens a route before the `eidnara.jsonc` of `tier` holds `text`, which turns memory off, and one after: the
    /// controls that the memory is there to read and that the document is held.
    async fn holding(tier: Tier, text: &str) -> Self {
        Self::holding_in("eidnara.jsonc", tier, text).await
    }

    async fn holding_in(name: &str, tier: Tier, text: &str) -> Self {
        let script = Arc::new(Mutex::new(Script {
            lookups: [0; 2],
            roots: Vec::new(),
            act: Box::new(|_, _| {}),
        }));
        let hook = Arc::clone(&script);
        let daemon = KernelDaemon::start_with(StartOptions {
            before_tier_read: Some(Box::new(move |root| {
                let tier = root.map_or(Tier::User, |_| Tier::Project);
                let mut script = hook.lock().unwrap();
                script.lookups[tier as usize] += 1;
                script.roots.extend(root.map(Path::to_path_buf));
                let lookup = script.lookups[tier as usize];
                (script.act)(tier, lookup);
            })),
            ..StartOptions::default()
        })
        .await;
        daemon.commit("kept", vec![insert_decision(1)]).await;
        let dir = match tier {
            Tier::User => {
                PathBuf::from(std::env::var_os("XDG_CONFIG_HOME").unwrap()).join("eidnara")
            }
            Tier::Project => daemon.project().join(".eidnara"),
        };
        std::fs::create_dir_all(&dir).unwrap();
        let fixture = Self {
            daemon,
            script,
            file: dir.join(name),
        };
        assert!(fixture.bind(20, PLUGIN, |_, _| {}).await.0);
        std::fs::write(&fixture.file, text).unwrap();
        assert!(!fixture.bind(21, PLUGIN, |_, _| {}).await.0);
        fixture
    }

    /// Counts anew, and runs `act` ahead of each lookup from here on.
    fn during(&self, act: impl FnMut(Tier, usize) + Send + 'static) {
        *self.script.lock().unwrap() = Script {
            lookups: [0; 2],
            roots: Vec::new(),
            act: Box::new(act),
        };
    }

    fn lookups(&self) -> [usize; 2] {
        self.script.lock().unwrap().lookups
    }

    fn roots(&self) -> Vec<PathBuf> {
        self.script.lock().unwrap().roots.clone()
    }

    /// Opens a route while `act` runs ahead of its lookups: whether it reads the memory, and the lookups of its open.
    async fn bind(
        &self,
        channel: u16,
        harness: &str,
        act: impl FnMut(Tier, usize) + Send + 'static,
    ) -> (bool, [usize; 2]) {
        self.during(act);
        let route = self.daemon.bind_another(channel, harness).await;
        let read = read_request(self.daemon.project(), SESSION, "explicit_search", None);
        let answer = self.daemon.call_on(route, read).await;
        let rows = answer["rows"].as_array().unwrap().len();
        assert!(rows < 2, "{answer}");
        (rows == 1, self.lookups())
    }

    /// Commits the memory of `index` in the project at `root`, through a route of its own. The route is a `cli` one,
    /// which commits also where memory is off.
    async fn commit_at(&self, channel: u16, root: &Path, index: i64) {
        let route = self.daemon.bind_root_as(channel, root, GATEWAY).await;
        let commit = commit_request(root, "kept", "kept", vec![insert_decision(index)]);
        let committed = self.daemon.call_on(route, commit).await;
        assert_eq!(committed["state"]["kind"], "available", "{committed}");
    }

    /// Opens a route at `root` and gives the memories it reads.
    async fn read_at(&self, channel: u16, root: &Path) -> Vec<String> {
        let route = self.daemon.bind_root(channel, root).await;
        let read = read_request(root, SESSION, "explicit_search", None);
        object_ids(&self.daemon.call_on(route, read).await)
    }

    /// Opens a route whose first lookup of `tier` finds the file aside, and whose second one finds what `then` left.
    async fn bind_in_a_gap(
        &self,
        channel: u16,
        harness: &str,
        tier: Tier,
        then: fn(&Path),
    ) -> (bool, [usize; 2]) {
        let file = self.file.clone();
        self.bind(channel, harness, move |at, lookup| match lookup {
            1 if at == tier => move_aside(&file),
            2 if at == tier => then(&file),
            _ => {}
        })
        .await
    }
}

#[tokio::test]
async fn a_users_file_aside_at_the_first_lookup_and_back_at_the_second_reads_off() {
    if alone("a_users_file_aside_at_the_first_lookup_and_back_at_the_second_reads_off") {
        let fixture = Fixture::holding(Tier::User, OFF).await;
        let made = fixture.bind_in_a_gap(22, GATEWAY, Tier::User, put_back);
        assert_eq!(made.await, (false, [2, 2]));

        let unmapped = portable_gateway::unmapped_root("ws-alpha");
        fixture.commit_at(23, &unmapped, 2).await;
        let file = fixture.file.clone();
        fixture.during(move |at, lookup| match (at, lookup) {
            (Tier::User, 1) => move_aside(&file),
            (Tier::User, 2) => put_back(&file),
            _ => {}
        });
        assert_eq!(fixture.read_at(24, &unmapped).await, [""; 0]);
        assert_eq!(fixture.lookups(), [2, 2]);
        std::fs::write(&fixture.file, "{}").unwrap();
        assert_eq!(fixture.read_at(25, &unmapped).await, ["decision-object-2"]);
    }
}

/// Where neither file stands, discovery names the `eidnara.jsonc`, so a held `eidnara.json` is missed under another
/// path than its own.
#[tokio::test]
async fn a_projects_file_aside_at_the_first_lookup_and_back_at_the_second_reads_off() {
    if alone("a_projects_file_aside_at_the_first_lookup_and_back_at_the_second_reads_off") {
        for name in ["eidnara.jsonc", "eidnara.json"] {
            let fixture = Fixture::holding_in(name, Tier::Project, OFF).await;
            let made = fixture.bind_in_a_gap(22, PLUGIN, Tier::Project, put_back);
            assert_eq!(made.await, (false, [2, 2]), "{name}");
        }
    }
}

/// Discovery falls through to the `eidnara.json`, so the load reads a whole document that leaves memory on. A loader
/// that looks for an absence of both files alone binds with it.
#[tokio::test]
async fn a_file_aside_beside_a_stale_json_reads_off() {
    if alone("a_file_aside_beside_a_stale_json_reads_off") {
        let fixture = Fixture::holding(Tier::Project, OFF).await;
        std::fs::write(fixture.file.with_extension("json"), "{}").unwrap();
        let made = fixture.bind_in_a_gap(22, GATEWAY, Tier::Project, put_back);
        assert_eq!(made.await, (false, [2, 2]));
    }
}

#[tokio::test]
async fn a_file_still_gone_at_the_second_lookup_is_removed_at_that_bind() {
    if alone("a_file_still_gone_at_the_second_lookup_is_removed_at_that_bind") {
        let fixture = Fixture::holding(Tier::User, OFF).await;
        let made = fixture.bind_in_a_gap(22, GATEWAY, Tier::User, |_| {});
        assert_eq!(made.await, (true, [2, 2]));
        let next = fixture.bind(23, GATEWAY, |_, _| {}).await;
        assert_eq!(next, (true, [1, 1]), "the absence is held");
    }
}

/// The transform fires the summarizer by the model that the held document names; the configuration of an absent file
/// names none, which the answer says as `no_models`.
///
/// A file that breaks behind the transform still reads off, so the transform admitted no absence. Where the file stays
/// aside past the constant, the next Bind's own first lookup admits the absence, and it looks once more all the same: a
/// Bind that waits only where its load was answered from the held document reads on.
#[tokio::test]
async fn a_transform_in_the_gap_answers_from_the_held_document_and_admits_nothing() {
    const OFF_WITH_A_MODEL: &str =
        r#"{ "memory": { "enabled": false }, "history_summarizer": { "model": "prov/model-a" } }"#;
    if !alone("a_transform_in_the_gap_answers_from_the_held_document_and_admits_nothing") {
        return;
    }
    for breaks in [true, false] {
        let fixture = Fixture::holding(Tier::User, OFF_WITH_A_MODEL).await;
        let file = fixture.file.clone();
        move_aside(&file);
        fixture.during(|_, _| {});
        let transform = foldable_transform("save-gap");
        let passed = fixture.daemon.call_on(super::route(21), transform).await;
        assert_eq!(fixture.lookups(), [1, 1], "{passed}");
        assert_eq!(passed["history_summarizer"]["fired"], true, "{passed}");
        if breaks {
            std::fs::write(&file, HALF).unwrap();
            let made = fixture.bind(22, PLUGIN, |_, _| {}).await;
            assert_eq!(made, (false, [1, 1]));
        } else {
            tokio::time::sleep(REMOVAL_WAIT).await;
            let made = fixture.bind(22, PLUGIN, {
                let file = file.clone();
                move |at, lookup| {
                    if (at, lookup) == (Tier::User, 2) {
                        put_back(&file);
                    }
                }
            });
            assert_eq!(made.await, (false, [2, 2]));
        }
        std::fs::remove_file(&file).unwrap();
    }
}

/// A stale `eidnara.json` beside the file is admitted by neither lookup: a loader whose first lookup admits it has
/// given up the document that the broken file needs.
#[tokio::test]
async fn a_second_lookup_that_finds_a_broken_file_leaves_the_document_held() {
    if alone("a_second_lookup_that_finds_a_broken_file_leaves_the_document_held") {
        // The user's row comes last, since its files stay for the process.
        for (tier, stale_json) in [
            (Tier::Project, false),
            (Tier::Project, true),
            (Tier::User, true),
        ] {
            let row = format!("{tier:?}, stale json: {stale_json}");
            let fixture = Fixture::holding(tier, OFF).await;
            if stale_json {
                std::fs::write(fixture.file.with_extension("json"), "{}").unwrap();
            }
            let empty = |file: &Path| std::fs::write(file, "").unwrap();
            let made = fixture.bind_in_a_gap(22, PLUGIN, tier, empty);
            assert_eq!(made.await, (false, [2, 2]), "{row}");
            let next = fixture.bind(23, PLUGIN, |_, _| {}).await;
            assert_eq!(next, (false, [1, 1]), "{row}");
        }
    }
}

/// The first Bind's second lookup finds the file again, and it is broken. The second Bind starts more than the constant
/// behind the first one's miss. Its own first miss counts anew, so the document stands when its second lookup finds a
/// broken file; a loader that kept the earlier miss has admitted the absence, and memory is on.
#[tokio::test]
async fn a_file_found_again_forgets_the_miss() {
    if alone("a_file_found_again_forgets_the_miss") {
        let fixture = Fixture::holding(Tier::Project, OFF).await;
        let half = |file: &Path| std::fs::write(file, HALF).unwrap();
        for channel in [22, 23] {
            let made = fixture.bind_in_a_gap(channel, PLUGIN, Tier::Project, half);
            assert_eq!(made.await, (false, [2, 2]), "route {channel}");
        }
    }
}

/// The route is opened by a link, which moves to another project between the two lookups, while the first project's
/// file, which turns memory off, comes back. The route binds with what its second load read, the other project and its
/// configuration. An open that kept the root its first load resolved would serve the first project's memory under the
/// other one's configuration.
///
/// Then the link moves back inside one load, ahead of its read of the project's file. The load has resolved its root, and
/// both the configuration and the pin follow that. A load that resolves the pin again serves the first project's memory.
///
/// At last the directory that the link leads to is exchanged for a link to a third project, in the same place, behind
/// the bind and ahead of the read. The load takes both anew, and the route serves the third project alone. A load that
/// keeps what it bound serves the other project's memory under the third one's configuration.
///
/// A fourth project is gone at the bind, which spells it with a slash at the end, and is back behind that. The load takes
/// it anew under the directory's own name. A load that compares the two roots as paths serves the project of the
/// spelling, which holds no memory. Under a root that another directory takes at each read, the open is refused at its
/// bound, and the load ends behind it. One without a bound of its own goes on for as long as the root changes.
#[tokio::test]
async fn a_route_whose_link_moves_between_the_two_lookups_serves_the_project_whose_file_it_read() {
    if !alone(
        "a_route_whose_link_moves_between_the_two_lookups_serves_the_project_whose_file_it_read",
    ) {
        return;
    }
    let fixture = Fixture::holding(Tier::Project, OFF).await;
    let daemon = &fixture.daemon;
    let (link, other) = (
        daemon.data_home().join("link"),
        daemon.data_home().join("other"),
    );
    std::fs::create_dir(&other).unwrap();
    std::os::unix::fs::symlink(daemon.project(), &link).unwrap();
    fixture.commit_at(24, &other, 2).await;
    let off = fixture.read_at(22, &link).await;
    assert_eq!(off, [""; 0], "the held document turns memory off");
    let (file, moved, to) = (fixture.file.clone(), link.clone(), other.clone());
    fixture.during(move |at, lookup| match (at, lookup) {
        (Tier::Project, 1) => {
            move_aside(&file);
            relink(&moved, &to);
        }
        (Tier::Project, 2) => put_back(&file),
        _ => {}
    });
    let served = fixture.read_at(23, &link).await;
    assert_eq!(
        served,
        ["decision-object-2"],
        "the other project's memory alone"
    );
    assert_eq!(fixture.lookups(), [2, 2]);

    let (moved, to) = (link.clone(), daemon.project().to_path_buf());
    fixture.during(move |at, _| {
        if at == Tier::Project {
            relink(&moved, &to);
        }
    });
    let served = fixture.read_at(25, &link).await;
    assert_eq!(served, ["decision-object-2"], "one load, one project");
    assert_eq!(fixture.lookups(), [1, 1]);

    let third = daemon.data_home().join("third");
    std::fs::create_dir(&third).unwrap();
    fixture.commit_at(26, &third, 3).await;
    relink(&link, &other);
    let (place, to) = (other.clone(), third.clone());
    fixture.during(move |at, lookup| {
        if (at, lookup) == (Tier::Project, 1) {
            move_aside(&place);
            std::os::unix::fs::symlink(&to, &place).unwrap();
        }
    });
    let served = fixture.read_at(27, &link).await;
    assert_eq!(served, ["decision-object-3"], "one project for both");
    assert_eq!(fixture.roots(), [other, third.clone()]);

    let fourth = daemon.data_home().join("fourth");
    std::fs::create_dir(&fourth).unwrap();
    fixture.commit_at(28, &fourth, 4).await;
    move_aside(&fourth);
    let back = fourth.clone();
    fixture.during(move |at, lookup| {
        if (at, lookup) == (Tier::Project, 1) {
            put_back(&back);
        }
    });
    let served = fixture.read_at(29, &fourth.join("")).await;
    assert_eq!(served, ["decision-object-4"], "the directory's own name");

    relink(&link, &third);
    let (moving, mut made) = (link.clone(), 0);
    fixture.during(move |at, _| {
        if at == Tier::Project {
            std::thread::sleep(Duration::from_millis(50));
            let (place, next) = (std::fs::read_link(&moving).unwrap(), made + 1);
            let next = moving.with_file_name(format!("made-{next}"));
            std::fs::create_dir(&next).unwrap();
            std::fs::rename(&place, place.with_extension("left")).unwrap();
            std::os::unix::fs::symlink(&next, &place).unwrap();
            relink(&moving, &next);
            made += 1;
        }
    });
    let route = RouteHandle {
        channel: 30,
        epoch: 1,
    };
    let identity = route_identity(&link, PLUGIN, SESSION);
    let refused = daemon.handler().bind(route, identity).await;
    assert!(matches!(refused, BindOutcome::Reject { .. }));
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        let looked = fixture.lookups();
        tokio::time::sleep(Duration::from_millis(500)).await;
        if fixture.lookups() == looked {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the load goes on behind its open"
        );
    }
}

/// Opens a route on channel 22 by a link to the project of a [`Tier::Project`] fixture, and then moves the link to
/// another project. The summarizer has a model, written to a user tier that the fixture left without a directory, so
/// that a transform and a wrap-up of the route load the configuration. Gives the route and the link.
async fn a_route_whose_link_moved(fixture: &Fixture) -> (RouteHandle, PathBuf) {
    let home = fixture.daemon.data_home();
    let (link, other) = (home.join("link"), home.join("other"));
    std::fs::create_dir(&other).unwrap();
    std::os::unix::fs::symlink(fixture.daemon.project(), &link).unwrap();
    let user = PathBuf::from(std::env::var_os("XDG_CONFIG_HOME").unwrap()).join("eidnara");
    std::fs::create_dir(&user).unwrap();
    let model = r#"{ "history_summarizer": { "model": "prov/model-a" } }"#;
    std::fs::write(user.join("eidnara.jsonc"), model).unwrap();
    let route = fixture.daemon.bind_root(22, &link).await;
    relink(&link, &other);
    (route, link)
}

/// The route is opened by a link, which then moves to another project. The bound project's file turns memory on again,
/// and the route's next transform loads the configuration. The file breaks behind it, and a Bind recovers to the
/// document that this load admitted. A later load that follows the link reads the other project, and the document held
/// from the route's open keeps memory off.
#[tokio::test]
async fn a_routes_later_load_reads_the_project_it_is_bound_to_behind_a_moved_link() {
    if alone("a_routes_later_load_reads_the_project_it_is_bound_to_behind_a_moved_link") {
        let fixture = Fixture::holding(Tier::Project, OFF).await;
        let (route, _) = a_route_whose_link_moved(&fixture).await;
        std::fs::write(&fixture.file, "{}").unwrap();
        fixture.during(|_, _| {});
        let passed = fixture
            .daemon
            .call_on(route, foldable_transform("save-gap"))
            .await;
        assert_eq!(fixture.lookups(), [1, 1], "{passed}");

        std::fs::write(&fixture.file, HALF).unwrap();
        let made = fixture.bind(23, PLUGIN, |_, _| {}).await;
        assert_eq!(made, (true, [1, 1]));
    }
}

/// The same for a wrap-up of the route, which loads the configuration twice: for its threshold, and ahead of its
/// firing. The transform ahead of it is short and fires nothing, so no run of the summarizer is under way or has
/// failed. The wrap-up's own run fails, since no host is connected, which shows that it came as far as its firing. Each
/// of its two loads looks up the bound project. An open by the link looks up the other project: the control that the
/// lookups show a load that follows the link.
#[tokio::test]
async fn a_routes_wrapup_reads_the_project_it_is_bound_to_behind_a_moved_link() {
    if alone("a_routes_wrapup_reads_the_project_it_is_bound_to_behind_a_moved_link") {
        let fixture = Fixture::holding(Tier::Project, OFF).await;
        let (route, link) = a_route_whose_link_moved(&fixture).await;
        let bound = fixture.daemon.project().canonicalize().unwrap();
        let mut short = foldable_transform("save-gap");
        short["messages"].as_array_mut().unwrap().truncate(12);
        short["usage"]["current_total_input_tokens"] = json!(10_000);
        let passed = fixture.daemon.call_on(route, short).await;
        let summarizer = &passed["history_summarizer"];
        assert_eq!(summarizer["no_fire"], "trigger_false", "{summarizer}");

        fixture.during(|_, _| {});
        let wrapup = json!({ "method": "session.wrapup", "session_id": SESSION, "keep": 2 });
        let answer = fixture.daemon.call_on(route, wrapup).await;
        let summary = answer["summary"].as_str().unwrap();
        assert!(summary.contains("producer connect"), "{answer}");
        assert_eq!(fixture.roots(), [bound.clone(), bound]);

        fixture.during(|_, _| {});
        fixture.daemon.bind_root(24, &link).await;
        assert_eq!(fixture.roots(), [link.canonicalize().unwrap()]);
    }
}

#[tokio::test]
async fn a_bind_with_no_fault_looks_once_at_each_tier() {
    if alone("a_bind_with_no_fault_looks_once_at_each_tier") {
        let fixture = Fixture::holding(Tier::User, OFF).await;
        for (channel, harness) in [(22, GATEWAY), (23, PLUGIN)] {
            let made = fixture.bind(channel, harness, |_, _| {}).await;
            assert_eq!(made, (false, [1, 1]), "{harness}");
        }
        std::fs::write(&fixture.file, "{}").unwrap();
        let on = fixture.bind(24, GATEWAY, |_, _| {}).await;
        assert_eq!(on, (true, [1, 1]));
        std::fs::remove_file(&fixture.file).unwrap();
        let absent = fixture.bind(25, GATEWAY, |_, _| {}).await;
        assert_eq!(absent, (true, [1, 1]), "the document left memory on");
    }
}
