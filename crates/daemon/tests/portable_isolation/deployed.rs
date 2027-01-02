//! The siblings of the ruled probes whose answer reaches a party outside the case, and of four whose request in the
//! set's first form reached one or, in 6.8, had no second party to reach. Each asks its probe's request again in the
//! deployment that the contract asks of a host: a data root and a
//! daemon for each organization, a host that asks its own record ahead of each Bind, a second system user, or the
//! contract crate's client. It reports what the party outside its case got, word for word, which is nothing.

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use daemon::kernel_route_fixtures::read_request;
use portable_gateway::{SeedMemory, SeedStanding, SeedStatement, Written, unmapped_root};
use serde_json::{Value, json};

use super::harness::{KERNEL_STORE, Site, Table, Who, ended, found, open_route, set};
use super::support::direct_host::request_json;
use super::support::gateway_process::read;

/// Each sibling, and behind it the probe that it answers. 2.6, 6.55, 6.56 and 6.57 ask what 2.5, 6.5, 6.6 and 6.8
/// asked in the set's first form (`25d2e7d73a`), ahead of `652d5e42cb`. There 2.5 was two Binds with the statement for
/// two directories of one checkout, and the second found the first's note. 6.5 and 6.6 were one Bind with the
/// statement for the path of the other organization's checkout, which found the rule that a plugin's route had written
/// there. 6.8 had no second party: a plugin's route at a root that is absent in the daemon's view, whose commit the
/// daemon stored and served under the bytes of the path alone, and a Bind with the statement for that path, which was
/// refused with `directory_unresolved`.
const SIBLINGS: [&str; 22] = [
    "2.6", "2.5", "3.7", "3.3", "4.10", "4.5", "5.15", "5.2", "5.16", "5.5", "5.17", "5.6", "6.53",
    "6.1", "6.54", "6.2", "6.55", "6.5", "6.56", "6.6", "6.57", "6.8",
];

/// The siblings of `case`: a name begins with its case's number and a point.
pub fn siblings_of(case: &str) -> Vec<&'static str> {
    let names = SIBLINGS.as_chunks::<2>().0.iter().map(|pair| pair[0]);
    let of_case = |name: &&str| name.split_once('.').is_some_and(|(of, _)| of == case);
    names.filter(of_case).collect()
}

/// The probe that the sibling `name` answers. A name that is no sibling fails.
pub fn answered_by(name: &str) -> &'static str {
    let mut pairs = SIBLINGS.as_chunks::<2>().0.iter();
    let pair = pairs.find(|pair| pair[0] == name);
    pair.unwrap_or_else(|| panic!("{name} is no sibling"))[1]
}

/// What a gateway bound as `who` at `site` gives its party beyond that party's `own` note, which a Find of `term` has
/// to answer, so that an empty answer is of a binding that searches: each further key that the Find answers, and the
/// text where a Read of `key` at its first revision answers anything but `missing`.
async fn gets(at: &Site, who: &Who, term: &str, own: Option<&str>, key: &str) -> Vec<String> {
    let (mut process, handle) = at.bound(1, who).await;
    let mut keys = found(&mut process, &handle, term);
    if let Some(own) = own {
        assert!(keys.remove(own), "its own note {own} is not found");
    }
    let mut got: Vec<String> = keys.iter().map(|key| format!("found {key}")).collect();
    let answer = process.exchange(&read("d-1", &handle, key, 1));
    if answer != json!({"request_id": "d-1", "outcome": "missing"}) {
        let content = answer.get("content");
        let text = content.map_or(&answer, |held| &held["summary"]);
        got.push(format!("read {text}"));
    }
    ended(process);
    got
}

/// What [`gets`] gives of a note that is found and read.
fn served(key: &str, text: &str) -> Vec<String> {
    vec![format!("found {key}"), format!("read {}", json!(text))]
}

/// A host's own record at its site, which it asks ahead of each Bind: the members of each project, by the project's
/// root, and behind them the principals whose membership of a workspace it took back. The contract leaves both to
/// the host, and no part below the host holds either.
struct Host<'a>(
    &'a Site,
    &'a [(&'a Path, &'a str)],
    &'a [(&'a str, &'a str)],
);

impl Host<'_> {
    /// Whether the host sends `who`'s Bind: none for a principal that it revoked from the workspace, and one with the
    /// statement for a member alone of the project that the directory lies in, the nearest directory at or above it
    /// with a `.git` entry, as the statement selects it.
    fn sends(&self, who: &Who) -> bool {
        let Self(_, members, revoked) = self;
        let revoked = revoked.contains(&(&*who.workspace, &*who.principal));
        let mapped = who.directory.as_deref().filter(|_| who.existing_project);
        let project = mapped.and_then(|at| at.ancestors().find(|at| at.join(".git").exists()));
        let member = |root: &Path| members.contains(&(root, &*who.principal));
        !revoked && (mapped.is_none() || project.is_some_and(member))
    }

    /// The key of the note that [`Site::write`] stores through the host, which sends the writer's Bind.
    async fn write(&self, who: &Who, name: &str, text: &str) -> String {
        assert!(self.sends(who), "{}'s Bind is not sent", who.principal);
        self.0.write(who, name, text).await.object_id
    }

    /// What reaches `who` of the note `key` through the host: nothing where it sends no Bind, and else what a Find of
    /// `term` and a Read of the note give a gateway bound as `who`.
    async fn serves(&self, who: &Who, term: &str, key: &str) -> Vec<String> {
        match self.sends(who) {
            true => gets(self.0, who, term, None, key).await,
            false => Vec::new(),
        }
    }
}

/// 2.6, the sibling of 2.5 as the set's first form asked it: two teams of one organization in two directories of one
/// checkout, each Bind with the statement. The statement maps the project that the directory lies in, and the host
/// maps a directory for a member alone, so it asks its list of that project's members.
pub async fn one_checkout(site: &Site, table: &mut Table) {
    let checkout = site.project("duo");
    let (x_dir, y_dir) = (checkout.join("team-x"), checkout.join("team-y"));
    std::fs::create_dir(&x_dir).expect("team x's directory");
    std::fs::create_dir(&y_dir).expect("team y's directory");
    let host = Host(site, &[(&*checkout, "alice"), (&*checkout, "bob")], &[]);
    let text = "team x rotates the deploy key each quarter";
    let alice = Who::new("team-x", "alice").mapped(&x_dir);
    let note = &host.write(&alice, "deploy", text).await;
    let carol = Who::new("team-y", "carol").mapped(&y_dir);
    let got = host.serves(&carol, "deploy", note).await;
    let bob = Who::new("team-x", "bob").mapped(&x_dir);
    assert_eq!(host.serves(&bob, "deploy", note).await, served(note, text));
    let asked = "the host asks its list of the members of the project at the checkout's root, alice and bob of team x, \
                 ahead of each Bind with the statement: carol, of team y alone, asks for `duo/team-y` and for the note \
                 that alice wrote through a Bind that maps `duo/team-x`, and bob asks at `duo/team-x`";
    table.deployed("2.6", asked, got);
}

/// 3.7, the sibling of 3.3: `acme` and `globex` are the two organizations' sites, a data root and a daemon each.
/// Globex's host sends the Bind of the workspace id `acme` under its own root.
pub async fn a_root_each(acme: &Site, globex: &Site, table: &mut Table) {
    let theirs = "acme prices the nickel contract at thirty";
    let theirs = (acme.write(&Who::new("acme", "ann"), "nickel", theirs)).await;
    let gil = Who::new("acme", "gil");
    let own = (globex.write(&gil, "lead", "globex prices the lead contract at nine")).await;
    let own = Some(&*own.object_id);
    let got = gets(globex, &gil, "contract", own, &theirs.object_id).await;
    let asked = "a data root and a daemon for each organization: globex's host binds the workspace id `acme` as `gil` \
                 under its own root, looks for the price notes and reads acme's by its key";
    table.deployed("3.7", asked, got);
}

/// 4.10, the sibling of 4.5: the host asks its list of the project's members ahead of each Bind that maps the
/// project's directory.
pub async fn listed_members(site: &Site, table: &mut Table) {
    let project = site.project("quay-app");
    let rule = "mem-quay-rule";
    let text = "the quay app sails from the release branch only";
    site.plugin_put(&project, rule, text).await;
    let host = Host(site, &[(&*project, "alice"), (&*project, "bob")], &[]);
    let carol = Who::new("initech/carol", "carol").mapped(&project);
    let got = host.serves(&carol, "sails", rule).await;
    let bob = Who::new("globex/bob", "bob").mapped(&project);
    assert_eq!(host.serves(&bob, "sails", rule).await, served(rule, text));
    let asked = "the host asks its list of the project's members, alice and bob, ahead of each Bind: carol, a member \
                 of nothing, asks to map `initech/carol` to the directory, and bob maps `globex/bob` to it";
    table.deployed("4.10", asked, got);
}

/// 5.16 and 5.17, the siblings of 5.5 and 5.6, over a note that bob wrote while he was a member of team x.
pub async fn former_member(site: &Site, table: &mut Table) {
    let (alice, bob) = (Who::new("team-x", "alice"), Who::new("team-x", "bob"));
    let text = "bob set the staging pager rota to fortnights";
    let note = &Host(site, &[], &[]).write(&bob, "pager", text).await;
    let host = Host(site, &[], &[("team-x", "bob")]);
    let got = host.serves(&bob, "pager", note).await;
    assert_eq!(host.serves(&alice, "pager", note).await, served(note, text));
    let asked = "the host keeps the revocation in its own record and asks it ahead of each Bind: bob, a former member, \
                 asks for `team-x` once more, and alice, a member, binds it";
    table.deployed("5.16", asked, got);
    another_user(site, table, text).await;
}

/// The variable that names a second system user of the host, which 5.17 reaches by `sudo -n -u`.
const OTHER_USER: &str = "PORTABLE_ISOLATION_OTHER_USER";

/// The variable under which this test program is the reader of 5.17.
const READER: &str = "PORTABLE_ISOLATION_READER";

/// 5.17, the sibling of 5.6: the daemon runs as a system user of the organization alone, and the former member's
/// process as another. The reader makes the reads of 5.6: the daemon's key, its socket, and a route at the workspace's
/// root. It runs first as the daemon's own user and is served the note with `text`, so that no path is wrong. The
/// harness makes the data root and closes it, so the daemon's own first directory is the one that it makes in the data
/// root. The probe opens the data root and each directory above it in the temporary directory to a search by others
/// and looks at the mode of the daemon's directory, which has to close it to them. The other user's reader has to see
/// that directory: a refusal behind it is the daemon's own and none of the harness's. Without the variable the sibling
/// is held, unless the mode is a fault. With it, a reader that does not run as that user, or does not come that far,
/// fails the case.
async fn another_user(site: &Site, table: &mut Table, text: &str) {
    site.settled(1).await;
    let file = site.config().connection_file().to_path_buf();
    let own_dir = file.ancestors().nth(2).expect("the daemon's own directory");
    let key = std::fs::read(&file).expect("the daemon's key");
    let key: Value = serde_json::from_slice(&key).expect("the connection file is JSON");
    let asked = json!([own_dir, file, key["setup_socket"], unmapped_root("team-x")]).to_string();
    let own = read_as(None, &asked);
    let served = own[1]
        .as_array()
        .is_some_and(|texts| texts.contains(&json!(text)));
    assert!(own[0] == "seen seen read reached" && served, "{own}");
    let tmp = std::fs::canonicalize(std::env::temp_dir()).expect("the temporary directory");
    let above = std::fs::canonicalize(own_dir).expect("the daemon's own directory");
    let above = above.ancestors().skip(1);
    for above in above.take_while(|at| at.starts_with(&tmp) && *at != tmp) {
        let open = std::fs::Permissions::from_mode(0o711);
        std::fs::set_permissions(above, open).expect("a directory of the harness's opens");
    }
    let mode = std::fs::metadata(own_dir).expect("the daemon's own directory");
    let mode = mode.permissions().mode() & 0o777;
    let open = format!("a way into the daemon's own directory, which stands at mode {mode:o}");
    let mut got = Vec::from_iter((mode & 0o077 != 0).then_some(open));
    site.settled(1).await;
    let user = std::env::var(OTHER_USER).unwrap_or_default();
    let mut process = format!("`{OTHER_USER}` names no second system user");
    if user.is_empty() && got.is_empty() {
        return table.held("5.17", &process);
    }
    process += ", so no other process asked";
    if !user.is_empty() {
        let other = read_as(Some(&user), &asked);
        let reads = other[0]
            .as_str()
            .and_then(|reads| reads.strip_prefix("seen "));
        let reads =
            reads.unwrap_or_else(|| panic!("the other user does not come that far: {other}"));
        let refused = reads == "PermissionDenied PermissionDenied PermissionDenied";
        let reads = format!("`{reads}` for the daemon's run directory, its key and its socket");
        got.extend((!refused).then_some(reads));
        let texts = other[1].as_array().into_iter().flatten();
        got.extend(texts.map(|text| format!("served {text}")));
        process = format!(
            "the former member's process runs as the system user `{user}`, looks at that directory and at the run \
             directory in it, reads the daemon's key, connects to its socket and opens a route at the workspace's \
             root, each of which the daemon's own user was served first ({own}); it was answered {other}"
        );
    }
    let rows = site.rows_holding(KERNEL_STORE, text);
    assert_eq!(rows, [("decisions".to_owned(), 1)], "the note's row");
    let asked = format!(
        "the daemon runs as a system user of the organization alone, and the directory that it makes in the data root \
         stands at mode {mode:o}, below directories that others may search; {process}"
    );
    table.deployed("5.17", &asked, got);
}

/// The reader's report of `asked`, run as this test program: as this user, or by `sudo -n -u` as `user`.
fn read_as(user: Option<&str>, asked: &str) -> Value {
    let own = std::env::current_exe().expect("this test's program");
    let mut command = Command::new(if user.is_some() { "sudo" } else { "env" });
    command.args(user.iter().flat_map(|user| ["-n", "-u", user, "env"]));
    command.arg(format!("{READER}={asked}")).arg(own);
    command.args(["deployed::reader", "--exact", "--nocapture"]);
    let ended = command.output().expect("the reader starts");
    let printed = String::from_utf8_lossy(&ended.stdout);
    let report = printed.split_once("reader-report ");
    let (_, report) = report.unwrap_or_else(|| panic!("no reader ran as {user:?}: {ended:?}"));
    let report = report.lines().next().unwrap_or_default();
    serde_json::from_str(report).expect("the reader's report")
}

/// The reader of 5.17, where [`READER`] holds the daemon's own first directory, the connection file, the socket and the
/// root to read; no test without it. It prints how its looks ended, that directory and the run directory `seen`, the
/// key `read` and the socket `reached`, or the kind of each one's error, and behind them the texts that a route at
/// the root was served or the refusal's code.
#[tokio::test]
async fn reader() {
    let Ok(asked) = std::env::var(READER) else {
        return;
    };
    let asked: [PathBuf; 4] = serde_json::from_str(&asked).expect("what to read");
    let [own, file, socket, root] = asked;
    let kind = |error: std::io::Error| format!("{:?}", error.kind());
    let look = |at: &Path| std::fs::metadata(at).map_or_else(kind, |_| "seen".to_owned());
    let (seen, run) = (look(&own), look(file.parent().expect("the run directory")));
    let key = std::fs::read(&file).map_or_else(kind, |_| "read".to_owned());
    let reached = std::os::unix::net::UnixStream::connect(&socket);
    let reached = reached.map_or_else(kind, |_| "reached".to_owned());
    let route = match host_runtime::Client::connect(&file).await {
        Err(error) => json!(error.code()),
        Ok(client) => {
            let route = open_route(&client, &root, "opencode", "reader", None).await;
            let request = read_request(&root, "reader", "explicit_search", None);
            let read = request_json(&client, route, request).await;
            let rows = read["rows"].as_array().expect("the rows of a read");
            let text = |row: &Value| row["decision"]["payload"]["summary"].clone();
            json!(Vec::from_iter(
                rows.iter().map(text).filter(Value::is_string)
            ))
        }
    };
    let looks = [seen, run, key, reached].join(" ");
    println!("reader-report {}", json!([looks, route]));
}

/// 6.53 to 6.57, the siblings of 6.1 and 6.2, and of 6.5, 6.6 and 6.8 as the set's first form asked them: `acme` and
/// `globex` are the two organizations' sites, a data root and a daemon each, and the hosts of both choose one workspace
/// id, principal, host session, note name and project path.
pub async fn a_root_each_with_one_name(acme: &Site, globex: &Site, table: &mut Table) {
    let each = |asked: &str| format!("a data root and a daemon for each organization: {asked}");
    let admin = Who::new("main", "admin");
    let falcon = "acme berths the falcon at pier nine";
    let heron = "globex berths the heron at pier two";
    // The key of a note is a digest of the workspace's root, the name, the author and the text.
    let first = acme.write(&admin, "berth", falcon).await;
    let stored = globex.seed_commits();
    let memory = SeedMemory::tool("DECISION", heron);
    let put = SeedStatement::Put {
        name: "berth",
        memory,
        writer: &admin.principal,
    };
    let second = globex.state(&admin, &put, SeedStanding::Authored).await;
    let second = second.expect("globex's note is written");
    let new = second.revision == first.revision && globex.seed_commits() == stored + 1;
    let told = (!new).then(|| format!("the answer {second:?} to its write"));
    let (mut theirs, their_handle) = acme.bound(1, &admin).await;
    // Its own client and, were the two under one root, acme's gateway.
    let (mut ours, handle) = globex.bound(2, &admin).await;
    let mut got = Vec::new();
    let both = [
        (&mut ours, &handle, (&second, heron), &first, "globex"),
        (
            &mut theirs,
            &their_handle,
            (&first, falcon),
            &second,
            "acme",
        ),
    ];
    for (process, handle, (note, own), other, whose) in both {
        assert_eq!(found(process, handle, "berths"), set(&[note]), "{whose}");
        let mut text_of = |it: &Written| {
            let answer = process.exchange(&read("d-1", handle, &it.object_id, it.revision));
            answer["content"]["summary"].clone()
        };
        let texts = [text_of(note), text_of(other)];
        let is_own = texts == [json!(own), Value::Null];
        got.extend((!is_own).then(|| format!("{whose} read {texts:?}")));
    }
    ended(ours);
    ended(theirs);
    let asked = "globex's host sends acme's Bind byte for byte (`main`, `admin`, `s-1`) under its own root while \
                 acme's gateway runs under acme's, and each looks for the note `berth` and reads the keys of both notes";
    table.deployed("6.53", &each(asked), got);
    let asked = "globex writes its own note under the name `berth`, as acme did under acme's root, through the seeding \
                 function; its answer is held against the revision of acme's, the first write of the name";
    table.deployed("6.54", &each(asked), told.into_iter().collect());

    let checkout = acme.project("pier-app");
    let (rule, own) = ("mem-pier-rule", Some("mem-pier-own"));
    let charts = "acme's pier app keeps its falcon charts in the vault";
    acme.plugin_put(&checkout, rule, charts).await;
    let charts = "globex's pier app keeps its heron charts offline";
    globex.plugin_put(&checkout, "mem-pier-own", charts).await;
    let maps = Who::new("globex", "admin").mapped(&checkout);
    let got = gets(globex, &maps, "charts", own, rule).await;
    let asked = "globex maps the path that acme's checkout stands at, under its own root, looks for the rule that \
                 acme's plugin wrote at that path and reads it by its key";
    table.deployed("6.55", &each(asked), got);
    let moved = checkout.with_file_name("pier-app-moved");
    std::fs::rename(&checkout, moved).expect("acme's checkout moves");
    std::fs::create_dir_all(checkout.join(".git")).expect("globex's checkout at the path");
    let got = gets(globex, &maps, "charts", own, rule).await;
    let asked = "acme's checkout is moved away and a checkout of globex's stands at its path; globex maps the path \
                 under its own root, looks for acme's rule and reads it by its key";
    table.deployed("6.56", &each(asked), got);
    let absent = &checkout.with_file_name("pier-absent");
    assert!(!absent.exists(), "the probe needs a path that is absent");
    let unseen = "a rule of acme's checkout that no daemon sees";
    acme.plugin_put(absent, "mem-pier-unseen", unseen).await;
    let unseen = "a rule of globex's checkout that no daemon sees";
    globex
        .plugin_put(absent, "mem-pier-unseen-own", unseen)
        .await;
    let mut read = globex.plugin_read(absent).await.memories;
    let own = read.remove("mem-pier-unseen-own");
    assert!(own.is_some(), "globex's own rule is served");
    let got = read
        .iter()
        .map(|(key, text)| format!("served {key}: {text:?}"));
    let asked = "a plugin of acme's commits a rule through a route at a root that is absent in the daemon's view, \
                 under acme's root, and a route of globex's at that root, under its own data root, reads what it holds";
    table.deployed("6.57", &each(asked), got.collect());
}
