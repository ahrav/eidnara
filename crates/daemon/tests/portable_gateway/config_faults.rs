//! A Bind made in the instant of a fault in the daemon's read of a configuration file. The daemon reads
//! `memory.enabled` when the binding is made, and the binding keeps what that gave until it ends (`memory_off.rs`).
//! Each test that goes through [`a_binding_made_inside`] holds a tier whose file sets `memory.enabled` to `false` in
//! every whole version
//! it ever has, makes a binding while a save of that file is under way or the file refuses its reader, lets the
//! fault end, and asks the binding. The contract gives the expected answers: where the configuration sets
//! `memory.enabled` to `false` when the binding is made, the binding reaches none of the project's memory, and so does
//! one made where the daemon cannot read a file whole and holds no whole document of it. A binding made behind the
//! fault stands beside it, as the control that the file reads as `false` again. A save that leaves no file for an
//! instant is held in the test's own process, in `route_open_load/save_gap.rs`.

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use daemon::kernel_route_fixtures::read_request;
use host_runtime::ClientRoute;
use serde_json::{Value, json};

use super::memory_off::{
    KEPT, ON, TOOL_OFF, UNMAPPED, answers, assert_none, assert_served, checkout, checkout_in, end,
    memory_tool, project_tier, served, switch_memory, user_tier,
};
use super::{ALPHA_ROOT, Daemon, bind_request, handle_of, mapped, start};
use crate::support::direct_host::request_json;
use crate::support::gateway_process::{self as process, GatewayProcess, private_dir};
use crate::support::log_time::text_of;

/// The document every whole version of the tier's file holds.
const OFF: &str = r#"{"memory":{"enabled":false}}"#;

/// What a reader meets at the tier's path where no whole document can be read.
#[derive(Clone, Copy)]
enum Fault {
    /// A save has truncated the file and has not written, as one that writes in place.
    Empty,
    /// A save has written the first half of the document.
    Half,
    /// The file holds the whole document under a mode that refuses its reader.
    Refused,
    /// The file holds JSON that is no object.
    NoObject,
    /// The file is a symbolic link to a path below a regular file, so its target cannot be looked up, for any user, and
    /// nothing tells whether the document is there. An `eidnara.json` that sets nothing stands beside it.
    LinkedOutOfReach,
}

impl Fault {
    fn begin(self, file: &Path) {
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        match self {
            Self::Empty => std::fs::write(file, "").unwrap(),
            Self::Half => std::fs::write(file, &OFF[..OFF.len() / 2]).unwrap(),
            Self::Refused => {
                std::fs::write(file, OFF).unwrap();
                std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o000)).unwrap();
            }
            Self::NoObject => std::fs::write(file, "[]").unwrap(),
            Self::LinkedOutOfReach => {
                let whole = file.with_file_name("whole.jsonc");
                std::fs::write(&whole, OFF).unwrap();
                let _ = std::fs::remove_file(file);
                std::os::unix::fs::symlink(whole.join("below"), file).unwrap();
                assert!(std::fs::exists(file).is_err());
                std::fs::write(file.with_extension("json"), "{}").unwrap();
            }
        }
    }

    /// The fault's end: the whole document stands at the path for its reader.
    fn end(self, file: &Path) {
        match self {
            Self::Empty | Self::Half | Self::NoObject => std::fs::write(file, OFF).unwrap(),
            Self::Refused => {
                std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o644)).unwrap();
            }
            Self::LinkedOutOfReach => {
                std::fs::rename(file.with_file_name("whole.jsonc"), file).unwrap();
            }
        }
    }
}

/// What the daemon read of the tier before the fault.
#[derive(Clone, Copy)]
enum Before {
    /// No whole document.
    Nothing,
    /// The whole document, which a route of the project was opened under.
    Whole,
    /// The whole document, and behind it the documents of this many other projects.
    WholeAndOthers(usize),
}

/// A daemon, a project that holds one memory, and the file of `tier` as `before` gives, with `fault` begun at it;
/// `None` where the fault is none for this user. The first Bind and the plugin's read behind it are the controls that
/// the memory is there to find.
async fn faulted(
    fault: Fault,
    tier: fn(&Daemon, &Path) -> PathBuf,
    before: Before,
) -> Option<(Daemon, PathBuf, PathBuf)> {
    let daemon = Daemon::start().await;
    let project = checkout(&daemon, "checkout");
    daemon.plugin_put(&project, KEPT).await;
    let request = mapped("b-0", "ws-fault", &project);
    assert_served(&served(&daemon, &request, KEPT).await, KEPT);
    let page = daemon.read(&project, None).await;
    assert_eq!(page["rows"][0]["object"]["object_id"], KEPT, "{page}");
    let file = tier(&daemon, &project);
    if !matches!(before, Before::Nothing) {
        switch_memory(&daemon, &project, &file, OFF).await;
        assert_none(&served(&daemon, &request, KEPT).await);
    }
    if let Before::WholeAndOthers(others) = before {
        for other in 0..others {
            let other = checkout(&daemon, &format!("other-{other}"));
            switch_memory(&daemon, &other, &project_tier(&daemon, &other), OFF).await;
        }
    }

    fault.begin(&file);
    // No mode refuses root, so the daemon of such a user meets no fault at a refused file.
    let met = !matches!(fault, Fault::Refused) || std::fs::read(&file).is_err();
    if !met {
        const READABLE: &str =
            "this user reads a file of mode 000, so no route was opened over a refused file";
        assert!(std::env::var_os("CI").is_none(), "{READABLE}");
        eprintln!("{READABLE}");
    }
    met.then_some((daemon, project, file))
}

/// Makes a binding inside `fault` at the file of `tier` and checks that it serves nothing of the project's memory:
/// it answers the bytes of a binding made behind the fault, which are those of a project that holds no memory.
async fn a_binding_made_inside(fault: Fault, tier: fn(&Daemon, &Path) -> PathBuf, before: Before) {
    let Some((daemon, project, file)) = faulted(fault, tier, before).await else {
        return;
    };
    let request = mapped("b-1", "ws-fault", &project);
    let mut inside = daemon.unhurried().with_clock(start);
    let handle = handle_of(&inside.bind(&request).await);
    fault.end(&file);

    let behind = served(&daemon, &request, KEPT).await;
    let held = answers(&inside, &handle, KEPT).await;
    end(&daemon, inside).await;
    assert_none(&behind);
    assert_eq!(
        held, behind,
        "the binding made inside the fault answers as the one made behind it"
    );
}

#[tokio::test]
async fn a_binding_made_at_the_first_reading_of_the_users_emptied_file_serves_nothing() {
    a_binding_made_inside(Fault::Empty, user_tier, Before::Nothing).await;
}

#[tokio::test]
async fn a_binding_made_at_the_first_reading_of_the_users_half_written_file_serves_nothing() {
    a_binding_made_inside(Fault::Half, user_tier, Before::Nothing).await;
}

#[tokio::test]
async fn a_binding_made_at_the_first_reading_of_the_users_refused_file_serves_nothing() {
    a_binding_made_inside(Fault::Refused, user_tier, Before::Nothing).await;
}

#[tokio::test]
async fn a_binding_made_at_the_first_reading_of_the_projects_emptied_file_serves_nothing() {
    a_binding_made_inside(Fault::Empty, project_tier, Before::Nothing).await;
}

#[tokio::test]
async fn a_binding_made_at_the_first_reading_of_a_projects_file_that_is_no_object_serves_nothing() {
    a_binding_made_inside(Fault::NoObject, project_tier, Before::Nothing).await;
}

/// Writes `document` beside `file`, puts a symbolic link to it in the place of `file`, and gives its own path.
fn link_to(document: &str, file: &Path) -> PathBuf {
    let named = file.with_file_name("named.jsonc");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&named, document).unwrap();
    std::os::unix::fs::symlink(&named, file).unwrap();
    named
}

/// The daemon follows a symbolic link in the place of the user's file: a binding is served where the document behind it
/// leaves memory on, and serves nothing once that document turns memory off. A loader that refuses the link serves
/// nothing in the first case, and one that takes it for no file serves in both.
#[tokio::test]
async fn a_binding_made_at_the_first_reading_of_the_users_linked_file_goes_by_the_file_it_names() {
    let daemon = Daemon::start().await;
    let project = checkout(&daemon, "checkout");
    daemon.plugin_put(&project, KEPT).await;
    let named = link_to(ON, &user_tier(&daemon, &project));
    let request = mapped("b-1", "ws-fault", &project);
    assert_served(&served(&daemon, &request, KEPT).await, KEPT);
    std::fs::write(&named, OFF).unwrap();
    assert_none(&served(&daemon, &request, KEPT).await);
}

/// The daemon follows no symbolic link in the place of a project's file, so it did not read that file whole, also where
/// the document behind it leaves memory on. The first Bind is the control that the memory is there to find.
#[tokio::test]
async fn a_binding_made_at_the_first_reading_of_a_projects_linked_file_serves_nothing() {
    let daemon = Daemon::start().await;
    let project = checkout(&daemon, "checkout");
    daemon.plugin_put(&project, KEPT).await;
    let request = mapped("b-1", "ws-fault", &project);
    assert_served(&served(&daemon, &request, KEPT).await, KEPT);
    link_to(ON, &project_tier(&daemon, &project));
    assert_none(&served(&daemon, &request, KEPT).await);
}

/// A link whose target is absent, in the place of the user's file or of the project's own, is no absent file: a `false`
/// can lie behind it, on a disk that is not mounted. A binding made over it serves nothing, each reading of the file leaves
/// one line on it in the daemon's log, here one for each Bind, and the same Bind is served ahead of the link and behind
/// it. A daemon that takes the link for no file serves each Bind, and one that gives the open's own error says that there
/// is no such file or, of a project's file, that there are too many links. The contract page holds the sentence that says so.
#[tokio::test]
async fn a_binding_made_over_a_link_without_a_target_serves_nothing_and_each_bind_says_why() {
    const PAGE: &str = include_str!("../../../../docs/portable-contract.md");
    const SENTENCE: &str = "Where the user's file or the project's own is a symbolic link whose target is absent, that file counts as one that the daemon cannot read whole, and not as absent.";
    const THE_FILE: &str = "daemon: config warning: config file ";
    const DEAD: &str = "could not be read (a link there, or at a directory above it, has no target; `eidnara doctor`, under the daemon's own home and in the bound project, says which); it turns memory off";
    const REFUSED: &str = "could not be read (it is a link, and the daemon follows none there; put the file itself in its place); it turns memory off";
    let words: Vec<&str> = PAGE.split_whitespace().collect();
    assert!(words.join(" ").contains(SENTENCE));
    for (tier, above, why) in [
        (user_tier as fn(&Daemon, &Path) -> PathBuf, false, DEAD),
        (project_tier, false, REFUSED),
        (project_tier, true, DEAD),
    ] {
        let daemon = Daemon::start().await;
        let project = checkout(&daemon, "checkout");
        daemon.plugin_put(&project, KEPT).await;
        let request = mapped("b-1", "ws-fault", &project);
        assert_served(&served(&daemon, &request, KEPT).await, KEPT);
        let file = tier(&daemon, &project);
        let directory = file.parent().unwrap();
        let link = if above { directory } else { &file };
        std::fs::create_dir_all(link.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(link.with_file_name("not-there"), link).unwrap();
        for _ in 0..2 {
            assert_none(&served(&daemon, &request, KEPT).await);
        }
        std::fs::remove_file(link).unwrap();
        assert_served(&served(&daemon, &request, KEPT).await, KEPT);

        let Daemon {
            fixture, client, ..
        } = daemon;
        client.close().await.expect("client closes");
        let log = fixture.shutdown().stderr;
        let says = |text: &str| text.starts_with(THE_FILE) && text.contains(why);
        let said = log.lines().filter(|line| text_of(line).is_some_and(says));
        assert_eq!(said.count(), 2, "{}: {log}", link.display());
    }
}

/// Discovery that takes a link it cannot follow to its end for no file reads the `eidnara.json` in its place.
#[tokio::test]
async fn a_binding_made_over_a_link_out_of_reach_beside_a_whole_json_serves_nothing() {
    for before in [Before::Nothing, Before::Whole] {
        a_binding_made_inside(Fault::LinkedOutOfReach, project_tier, before).await;
    }
}

/// The document that the daemon holds stands in for the emptied file, and it leaves memory on. A gate that takes
/// every file it cannot read whole for an opt-out fails here.
#[tokio::test]
async fn a_binding_made_inside_a_rewrite_in_place_of_a_file_that_leaves_memory_on_is_served() {
    let daemon = Daemon::start().await;
    let project = checkout(&daemon, "checkout");
    daemon.plugin_put(&project, KEPT).await;
    let file = user_tier(&daemon, &project);
    switch_memory(&daemon, &project, &file, ON).await;
    Fault::Empty.begin(&file);
    let request = mapped("b-1", "ws-fault", &project);
    assert_served(&served(&daemon, &request, KEPT).await, KEPT);
}

/// The file is repaired to a document that leaves memory on: a new binding is served, and the one made over the
/// emptied file serves nothing until it ends. A gate that reads the file again at a request serves both.
#[tokio::test]
async fn a_binding_made_over_an_emptied_file_serves_nothing_once_the_file_leaves_memory_on() {
    let daemon = Daemon::start().await;
    let project = checkout(&daemon, "checkout");
    daemon.plugin_put(&project, KEPT).await;
    let file = user_tier(&daemon, &project);
    Fault::Empty.begin(&file);
    let request = mapped("b-1", "ws-fault", &project);
    let mut inside = daemon.unhurried().with_clock(start);
    let handle = handle_of(&inside.bind(&request).await);
    switch_memory(&daemon, &project, &file, ON).await;
    assert_served(&served(&daemon, &request, KEPT).await, KEPT);
    assert_none(&answers(&inside, &handle, KEPT).await);
    end(&daemon, inside).await;
}

/// A workspace that no statement maps has no file of its own, and the user's covers it as it covers a project. The
/// first Bind is the control that the memory is there to find.
#[tokio::test]
async fn an_unmapped_binding_made_at_the_first_reading_of_the_users_emptied_file_serves_nothing() {
    let daemon = Daemon::start().await;
    let root = Path::new(ALPHA_ROOT);
    daemon.plugin_put(root, KEPT).await;
    let request = bind_request("b-1", &[1], "ws-alpha", "p-1");
    assert_served(&served(&daemon, &request, KEPT).await, KEPT);
    Fault::Empty.begin(&user_tier(&daemon, root));
    assert_none(&served(&daemon, &request, KEPT).await);
}

/// The daemon holds an `eidnara.json` that leaves memory on, and an emptied `eidnara.jsonc` comes to stand beside it.
/// The held document is no earlier version of that file, so it stands in for it on no route: neither a plugin's nor a
/// gateway's reads the memory. The reads ahead of the fault are the control that the document is held and leaves it on.
#[tokio::test]
async fn a_plugins_route_over_an_unread_jsonc_beside_a_held_json_reads_memory_as_off() {
    let daemon = Daemon::start().await;
    let project = checkout(&daemon, "checkout");
    daemon.plugin_put(&project, KEPT).await;
    let file = project_tier(&daemon, &project);
    switch_memory(&daemon, &project, &file.with_extension("json"), ON).await;
    let request = mapped("b-1", "ws-fault", &project);
    assert_served(&served(&daemon, &request, KEPT).await, KEPT);
    Fault::Empty.begin(&file);
    let tool = memory_tool(&daemon, &project).await;
    assert!(tool.contains(TOOL_OFF), "{tool}");
    let page = daemon.read(&project, None).await;
    assert_eq!(page["rows"], json!([]), "{page}");
    assert_none(&served(&daemon, &request, KEPT).await);
}

/// The daemon keeps the last whole document of a tier it read, and answers a file it cannot read or parse from
/// that document. These two hold that fallback at the gateway: a loader that takes such a file for no file fails
/// them.
#[tokio::test]
async fn a_binding_made_inside_a_rewrite_of_the_users_file_in_place_serves_nothing() {
    a_binding_made_inside(Fault::Empty, user_tier, Before::Whole).await;
}

#[tokio::test]
async fn a_binding_made_inside_a_rewrite_of_the_projects_file_in_place_serves_nothing() {
    a_binding_made_inside(Fault::Half, project_tier, Before::Whole).await;
}

/// The daemon keeps the documents of eight projects. Eight other projects whose own files it read stand between
/// the project's whole document and the rewrite.
#[tokio::test]
async fn a_binding_made_inside_a_rewrite_in_place_behind_eight_other_projects_serves_nothing() {
    a_binding_made_inside(Fault::Empty, project_tier, Before::WholeAndOthers(8)).await;
}

/// What a plugin's route is answered by the daemon's memory tool, by a read of the explicit search surface and at a
/// commit of a memory: the calls behind the plugins' memory tool and explicit search. The commit is of the kind that
/// `plugin_put` lands while memory is on. The route was opened at `root` for `session`.
async fn plugin_answers(
    daemon: &Daemon,
    route: ClientRoute,
    root: &Path,
    session: &str,
) -> [Value; 3] {
    let tool = json!({"name": "eidnara_memory", "arguments": {"action": "get"}});
    let read = read_request(root, session, "explicit_search", None);
    let write = vec![super::insert_decision(
        "refused",
        "written by a plugin",
        json!({}),
    )];
    [
        request_json(&daemon.client, route, tool).await,
        request_json(&daemon.client, route, read).await,
        daemon
            .commit_answer(route, root, session, "refused", write)
            .await,
    ]
}

/// Opens a route as a session of OpenCode opens one, inside `fault` at the file of `tier`, and checks that the
/// daemon's memory tool and its commit refuse it and its explicit search reads no row, as on a route opened behind the
/// fault.
async fn a_plugins_route_opened_inside(
    fault: Fault,
    tier: fn(&Daemon, &Path) -> PathBuf,
    before: Before,
) {
    let Some((daemon, project, file)) = faulted(fault, tier, before).await else {
        return;
    };
    let inside = daemon.route(&project, "opencode", "inside").await;
    fault.end(&file);

    let behind = daemon.route(&project, "opencode", "behind").await;
    let of_behind = plugin_answers(&daemon, behind, &project, "behind").await;
    let of_inside = plugin_answers(&daemon, inside, &project, "inside").await;
    for route in [inside, behind] {
        daemon
            .client
            .close_route(route)
            .await
            .expect("route closes");
    }
    assert!(
        of_behind[0].to_string().contains(TOOL_OFF),
        "{}",
        of_behind[0]
    );
    // The whole page: the store's tip is above 0, so an empty page that names it would tell that memory is held.
    let page = json!({"gated": false, "known_as_of": 0, "rows": [], "state": {"kind": "available"}, "tip": 0, "truncated": false});
    assert_eq!(of_behind[1], page);
    let refused = json!({"state": {"kind": "invalid", "reason": "admission_policy"}});
    assert_eq!(of_behind[2], refused);
    assert_eq!(
        of_inside, of_behind,
        "the route opened inside the fault is answered as the one opened behind it"
    );
}

/// The same faults at the open of a plugin's route, which is asked through its memory tool and its explicit search.
#[tokio::test]
async fn a_plugins_route_opened_at_the_first_reading_of_the_users_emptied_file_is_served_nothing() {
    a_plugins_route_opened_inside(Fault::Empty, user_tier, Before::Nothing).await;
}

#[tokio::test]
async fn a_plugins_route_opened_at_the_first_reading_of_the_users_refused_file_is_served_nothing() {
    a_plugins_route_opened_inside(Fault::Refused, user_tier, Before::Nothing).await;
}

/// A rewrite in place of a file whose held document turns memory off reads as off at a plugin's route too.
#[tokio::test]
async fn a_plugins_route_opened_inside_a_rewrite_of_the_users_file_in_place_is_served_nothing() {
    a_plugins_route_opened_inside(Fault::Empty, user_tier, Before::Whole).await;
}

/// A plugin's route too goes by the file behind the user's link. A loader that refuses the link serves nothing where the
/// document leaves memory on, and one that takes it for no file serves the memory in both cases.
#[tokio::test]
async fn a_plugins_route_over_the_users_linked_file_goes_by_the_file_it_names() {
    let daemon = Daemon::start().await;
    let project = checkout(&daemon, "checkout");
    daemon.plugin_put(&project, KEPT).await;
    let named = link_to(ON, &user_tier(&daemon, &project));
    let page = daemon.read(&project, None).await;
    assert_eq!(page["rows"][0]["object"]["object_id"], KEPT, "{page}");
    std::fs::write(&named, OFF).unwrap();
    let tool = memory_tool(&daemon, &project).await;
    assert!(tool.contains(TOOL_OFF), "{tool}");
    let page = daemon.read(&project, None).await;
    assert_eq!(page["rows"], json!([]), "{page}");
}

/// Two projects hold a memory each, and one of their files writes the switch as a text. A binding made to that project
/// beside an open one to the other is served nothing, the open one is served as before, and the daemon's log names the
/// key and the file. The bindings ahead of the file are the control that both memories are there to find. A route that
/// takes its switch from a load made for another root serves the memory here, and so does a loader that takes the text
/// for the default.
#[tokio::test]
async fn a_second_route_reads_a_projects_switch_as_a_first_does() {
    const OTHER: &str = "kept-in-the-second-project";
    let daemon = Daemon::start().await;
    let [plain, wrong] = ["plain", "wrong"].map(|name| checkout(&daemon, name));
    daemon.plugin_put(&plain, KEPT).await;
    daemon.plugin_put(&wrong, OTHER).await;
    let of_plain = mapped("b-1", "ws-plain", &plain);
    let of_wrong = mapped("b-2", "ws-wrong", &wrong);
    assert_served(&served(&daemon, &of_wrong, OTHER).await, OTHER);

    let file = project_tier(&daemon, &wrong);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, r#"{"memory":{"enabled":"false"}}"#).unwrap();
    let mut first = daemon.unhurried().with_clock(start);
    let handle = handle_of(&first.bind(&of_plain).await);
    assert_served(&answers(&first, &handle, KEPT).await, KEPT);
    assert_none(&served(&daemon, &of_wrong, OTHER).await);
    assert_served(&answers(&first, &handle, KEPT).await, KEPT);
    end(&daemon, first).await;

    let Daemon {
        fixture, client, ..
    } = daemon;
    client.close().await.expect("client closes");
    let log = fixture.shutdown().stderr;
    let told = "daemon: config warning: /memory/enabled in the project tier is not a literal boolean; memory is off (config file .eidnara/eidnara.jsonc of the bound project)";
    assert!(log.lines().any(|line| text_of(line) == Some(told)), "{log}");
}

/// A directory of a test's own that outlives each daemon the test runs over one store: it holds the test's configuration
/// directories, the project whose memory is [`KEPT`] and a project that holds none.
pub(super) struct Beside {
    directory: tempfile::TempDir,
    pub(super) project: PathBuf,
    empty: PathBuf,
}

impl Beside {
    pub(super) fn new() -> Self {
        let directory = tempfile::tempdir().unwrap();
        let [project, empty] =
            ["checkout", "empty"].map(|name| checkout_in(directory.path(), name));
        Self {
            directory,
            project,
            empty,
        }
    }

    /// `name` in the directory, joined as it is written: a `..` stays in the path.
    pub(super) fn at(&self, name: &str) -> PathBuf {
        self.directory.path().join(name)
    }

    /// Writes `config` as the file `name` of the configuration directory `home`.
    fn write(&self, home: &str, name: &str, config: &str) {
        let tier = self.at(home).join("eidnara");
        std::fs::create_dir_all(&tier).unwrap();
        std::fs::write(tier.join(name), config).unwrap();
    }

    /// Writes a memory in the project and one in the unmapped workspace, each through a plugin's route.
    pub(super) async fn fill(&self, daemon: &Daemon) {
        daemon.plugin_put(&self.project, KEPT).await;
        daemon.plugin_put(Path::new(ALPHA_ROOT), UNMAPPED).await;
    }

    /// What a new binding to the project and one to the unmapped workspace answer, each asked for its own memory.
    async fn both(&self, daemon: &Daemon) -> [[String; 2]; 2] {
        let project = mapped("b-1", "ws-fault", &self.project);
        let unmapped = bind_request("b-2", &[1], "ws-alpha", "p-1");
        [
            served(daemon, &project, KEPT).await,
            served(daemon, &unmapped, UNMAPPED).await,
        ]
    }

    /// Checks that a new binding of each kind finds and reads its memory.
    async fn assert_both_served(&self, daemon: &Daemon) {
        let [project, unmapped] = self.both(daemon).await;
        assert_served(&project, KEPT);
        assert_served(&unmapped, UNMAPPED);
    }

    /// What a binding to the project that holds no memory answers.
    async fn none(&self, daemon: &Daemon) -> [String; 2] {
        let empty = mapped("b-3", "ws-empty", &self.empty);
        let none = served(daemon, &empty, "never-written").await;
        assert_none(&none);
        none
    }
}

/// Checks that the store of `daemon` holds both memories, since a route whose memory is off does not tell.
pub(super) fn assert_both_stored(daemon: &Daemon) {
    for key in [KEPT, UNMAPPED] {
        daemon.stored(key);
    }
}

/// The path of the user's configuration directory goes up with `..` from a directory that stands when the daemon starts
/// and is removed while it runs, and no file stands under it. A binding made ahead of the removal finds its memory, the
/// control that a `..` which resolves is no fault. One made behind it answers the bytes of a project that holds no
/// memory, mapped or not. A daemon that refuses every `..`, or that asks for the directory at its start alone, fails here.
#[tokio::test]
async fn a_binding_made_once_the_users_directory_leads_nowhere_serves_nothing_without_a_file() {
    let beside = Beside::new();
    std::fs::create_dir(beside.at("real")).unwrap();
    let daemon = Daemon::start_under(private_dir(), &beside.at("real/../cfg")).await;
    beside.fill(&daemon).await;
    beside.assert_both_served(&daemon).await;
    let none = beside.none(&daemon).await;

    std::fs::remove_dir(beside.at("real")).unwrap();
    assert_eq!(beside.both(&daemon).await, [none.clone(), none]);
}

/// The path of the user's configuration directory is faulty from the daemon's start: it holds U+FFFD, or the last
/// `..` in it goes up from a directory that was never there. A binding answers the bytes of a project that holds no memory,
/// mapped or not, with no file under that directory and with one that turns memory on, under either of its names, which
/// for the second path stands where the path folds to. The control is a daemon under a sound directory that wrote both
/// memories to the same store and serves them. A daemon that takes the fault only where a file stands serves the memory
/// with none, and one that reads a file under such a directory serves it with that file.
#[tokio::test]
async fn a_binding_under_a_users_directory_that_is_not_followed_serves_nothing_with_or_without_a_file()
 {
    let beside = Beside::new();
    let daemon = Daemon::start_under(private_dir(), &beside.at("sound")).await;
    beside.fill(&daemon).await;
    beside.assert_both_served(&daemon).await;
    let none = beside.none(&daemon).await;
    let mut state = daemon.into_state().await;

    for (home, folded) in [
        ("home-\u{fffd}", "home-\u{fffd}"),
        ("checkout/../missing/../cfg", "cfg"),
    ] {
        let daemon = Daemon::start_under(state, &beside.at(home)).await;
        assert_both_stored(&daemon);
        let without = beside.both(&daemon).await;
        assert_eq!(without, [none.clone(), none.clone()], "{home}, no file");
        for file in ["eidnara.json", "eidnara.jsonc"] {
            beside.write(folded, file, ON);
            let with = beside.both(&daemon).await;
            assert_eq!(with, [none.clone(), none.clone()], "{home}, {file}");
        }
        state = daemon.into_state().await;
    }
}

/// The daemon accepted the user's file, which leaves memory on, ahead of the removal of the directory that its path goes
/// up from. The daemon finds neither name then and takes the `eidnara.jsonc` for the user's file, so the version that it
/// accepted under that name stands in and a binding made behind the removal is served, also where an `eidnara.json` that
/// turns memory off stands in the file's stead at the place that the path folds to: the daemon reads no file under that
/// directory. A daemon that takes every such directory for an opt-out, or that folds the path, fails here.
#[tokio::test]
async fn a_binding_made_once_the_directory_of_an_accepted_file_leads_nowhere_is_served() {
    let beside = Beside::new();
    std::fs::create_dir(beside.at("real")).unwrap();
    beside.write("cfg", "eidnara.jsonc", ON);
    let daemon = Daemon::start_under(private_dir(), &beside.at("real/../cfg")).await;
    beside.fill(&daemon).await;
    beside.assert_both_served(&daemon).await;

    std::fs::remove_dir(beside.at("real")).unwrap();
    beside.assert_both_served(&daemon).await;
    beside.write("cfg", "eidnara.json", OFF);
    std::fs::remove_file(beside.at("cfg/eidnara/eidnara.jsonc")).unwrap();
    beside.assert_both_served(&daemon).await;
}

/// The daemon accepted an `eidnara.json` ahead of the removal: it follows the `false` and then the `true` of that file.
/// Behind the removal the user's file is the `eidnara.jsonc`, for which a version read under the other filename does not
/// stand in, so a binding answers the bytes of a project that holds no memory. A daemon that lets any accepted version
/// stand in serves the memory here.
#[tokio::test]
async fn a_binding_made_once_the_directory_of_an_accepted_json_leads_nowhere_serves_nothing() {
    let beside = Beside::new();
    std::fs::create_dir(beside.at("real")).unwrap();
    let daemon = Daemon::start_under(private_dir(), &beside.at("real/../cfg")).await;
    beside.fill(&daemon).await;
    let none = beside.none(&daemon).await;
    beside.write("cfg", "eidnara.json", OFF);
    assert_eq!(beside.both(&daemon).await, [none.clone(), none.clone()]);
    beside.write("cfg", "eidnara.json", ON);
    beside.assert_both_served(&daemon).await;

    std::fs::remove_dir(beside.at("real")).unwrap();
    assert_eq!(beside.both(&daemon).await, [none.clone(), none]);
}

/// A gateway process whose own environment names a user's file that turns memory off serves what its daemon serves, whose
/// file turns it on. A gateway that follows that switch of its own finds nothing here.
#[tokio::test]
async fn a_gateway_goes_by_its_daemons_users_file_and_not_by_one_of_its_own() {
    let beside = Beside::new();
    let daemon = Daemon::start_under(private_dir(), &beside.at("sound")).await;
    beside.fill(&daemon).await;
    beside.write("sound", "eidnara.jsonc", ON);
    beside.write("own", "eidnara.jsonc", OFF);
    let mut command = process::gateway_command(daemon.fixture.root(), &[]);
    command.env("XDG_CONFIG_HOME", beside.at("own"));
    let mut gateway = GatewayProcess::spawn(command);
    let handle = process::handle_of(&gateway.exchange(&process::bind("b", "ws-alpha")), "b");
    let found = gateway.exchange(&process::find("f", &handle, "plugin"));
    let content = gateway.exchange(&process::read("r", &handle, UNMAPPED, 1));
    assert_served(&[found.to_string(), content.to_string()], UNMAPPED);
    gateway.finish();
}
