//! A plain folder that kept memories of its own before a checkout came to stand above it. A Bind that maps it is the
//! checkout's, and of the folder's own project where the operator started the gateway with the folder as a root of its
//! own. The expected texts are those that the tests stored. The tests run the gateway library over the fixture daemon, and
//! the last one the program.

use std::path::{Path, PathBuf};

use portable_contract::{BindRequest, ReachRequest, ReachSource, Request};
use portable_gateway::{Gateway, SeedStanding, seed_as};
use serde_json::{Value, json};

use super::own::note;
use super::process::run;
use super::reach::{bind_of, complete};
use super::scripted::{find_request, read_request};
use super::write_effects::{Writer, correct, pair_of, put, retire, writing};
use super::{Daemon, bind_request, decoded, find, handle_of, serve_all, start};
use crate::support::gateway_process::{ended, workspace_command};

/// The six statements that the folder kept while it was a project by itself, in the order of their bytes. These and each
/// other statement here hold the word `ledger`.
const KEPT: [&str; 6] = [
    "a ledger entry is never deleted",
    "the harbor ledger is closed on Fridays",
    "the ledger has one line for each crane",
    "the ledger is kept in tonnes",
    "the ledger names no customer",
    "the ledger's year begins in April",
];
const CHECKOUTS: &str = "the checkout's ledger is public";

/// `bind`, whose workspace is the project that a session in `directory` goes by.
fn mapping(bind: BindRequest, directory: &Path) -> BindRequest {
    BindRequest {
        directory: Some(directory.to_str().unwrap().to_owned()),
        existing_project: true,
        ..bind
    }
}

fn mapped(version: u32, directory: &Path) -> BindRequest {
    mapping(
        bind_request("b-1", &[version], "ws-folder", "alice"),
        directory,
    )
}

/// Stores `text` in the project of `directory` in the name of `principal`, and returns its key.
async fn keep(
    daemon: &Daemon,
    (directory, principal): (&Path, &str),
    text: &str,
    standing: SeedStanding,
) -> String {
    let request = BindRequest {
        principal: principal.to_owned(),
        ..mapped(1, directory)
    };
    let statement = note(text, text, principal);
    let written = seed_as(&daemon.config(), &request, &statement, standing).await;
    written.expect("the statement is written").object_id
}

/// A folder that kept [`KEPT`] under `name` in the scratch directory, and the folder above it, which became a checkout
/// since and keeps [`CHECKOUTS`]. With them the key of the folder's first statement.
async fn grown(daemon: &Daemon, name: &str) -> (PathBuf, PathBuf, String) {
    let scratch = std::fs::canonicalize(daemon.scratch.path()).unwrap();
    let (above, folder) = (scratch.join(name), scratch.join(name).join("services/api"));
    std::fs::create_dir_all(&folder).unwrap();
    let mut keys = Vec::new();
    for text in KEPT {
        keys.push(keep(daemon, (&folder, "alice"), text, SeedStanding::Unnamed).await);
    }
    std::fs::create_dir(above.join(".git")).unwrap();
    keep(daemon, (&above, "alice"), CHECKOUTS, SeedStanding::Unnamed).await;
    (above, folder, keys.swap_remove(0))
}

/// The texts that `gateway` finds for `ledger` in `source`, in the order of their bytes, each read by its key. The source
/// is complete.
async fn texts_of(gateway: &Gateway, handle: &str, source: &str) -> Vec<String> {
    let mut request = find_request(handle, "ledger", 32, 5000);
    request.sources = vec![source.to_owned()];
    let answer = decoded(&find(gateway, &request).await);
    assert_eq!(answer["sources"], json!([complete(source)]), "{answer}");
    let mut texts = Vec::new();
    for result in answer["results"].as_array().unwrap() {
        assert_eq!(result["source"], source, "{answer}");
        let read = read(gateway, handle, source, result["key"].as_str().unwrap()).await;
        texts.push(read["content"]["summary"].as_str().unwrap().to_owned());
    }
    texts.sort();
    texts
}

async fn read(gateway: &Gateway, handle: &str, source: &str, key: &str) -> Value {
    let mut request = read_request(handle, key, 1, 5000);
    request.source = source.to_owned();
    serde_json::to_value(gateway.read(&request, start()).await).unwrap()
}

/// A gateway that the operator started with `own_root` as a root of its own, or with none.
fn gateway_with(daemon: &Daemon, own_root: Option<&Path>) -> Gateway {
    let own_root = own_root.map(|it| std::fs::canonicalize(it).unwrap());
    let config = daemon.config().with_own_root(own_root);
    Gateway::new(config).with_clock(start)
}

/// [`texts_of`] the memory that `bind` reaches in a gateway started with `own_root`.
async fn texts(daemon: &Daemon, own_root: Option<&Path>, bind: &BindRequest) -> Vec<String> {
    let mut gateway = gateway_with(daemon, own_root);
    let handle = handle_of(&gateway.bind(bind).await);
    let texts = texts_of(&gateway, &handle, "memory").await;
    gateway.close().await;
    texts
}

/// In a gateway that was started with the folder as a root of its own, a Bind that maps the folder finds and reads the six
/// that it kept and nothing of the checkout, under either version, through a link and from a directory inside of it. A
/// Bind of the root, of a folder beside it and of a nested checkout is what it is without the option. A gateway without
/// it gives a Bind of the folder the checkout's memory alone, as the contract says.
///
/// Rejects the gateway before #1324, whose operator had no word for the folder, one that gives both memories under one
/// Bind, one that takes the folder for a root where nobody said so, and one that goes on to it from a nested checkout.
#[tokio::test]
async fn a_folder_named_as_a_root_of_its_own_is_bound_to_what_it_kept_and_no_other_bind_changes() {
    let daemon = Daemon::start().await;
    let (above, folder, _) = grown(&daemon, "grown").await;
    let (nested, inside) = (folder.join("vendor"), folder.join("src"));
    std::fs::create_dir_all(nested.join(".git")).unwrap();
    std::fs::create_dir(&inside).unwrap();
    let theirs = "the vendor's ledger";
    keep(&daemon, (&nested, "alice"), theirs, SeedStanding::Unnamed).await;
    let beside = above.join("services/web");
    std::fs::create_dir(&beside).unwrap();
    let link = daemon.scratch.path().join("link");
    std::os::unix::fs::symlink(&folder, &link).unwrap();
    for version in [1, 2] {
        for (directory, with, without) in [
            (&folder, &KEPT[..], CHECKOUTS),
            (&link, &KEPT, CHECKOUTS),
            (&inside, &KEPT, CHECKOUTS),
            (&above, &[CHECKOUTS], CHECKOUTS),
            (&beside, &[CHECKOUTS], CHECKOUTS),
            (&nested, &[theirs], theirs),
        ] {
            let (bind, named) = (mapped(version, directory), directory.display());
            let found = texts(&daemon, Some(&link), &bind).await;
            assert_eq!(found, with, "{version} {named}");
            assert_eq!(
                texts(&daemon, None, &bind).await,
                [without],
                "{version} {named}"
            );
        }
    }
}

/// One gateway gives a host both memories, each under its own source: Bind maps the checkout and a `reach` the folder.
/// Rejects an option that a `reach` does not follow, which refuses the entry as a second one of the checkout.
#[tokio::test]
async fn a_reach_maps_the_folder_beside_the_checkout() {
    let daemon = Daemon::start().await;
    let (above, folder, _) = grown(&daemon, "grown").await;
    let mut gateway = gateway_with(&daemon, Some(&folder));
    let bind = mapping(bind_of("ws-own", &["folder"]), &above);
    let handle = handle_of(&gateway.bind(&bind).await);
    let entry = ReachSource {
        source: "folder".to_owned(),
        workspace: "any".to_owned(),
        directory: Some(folder.to_str().unwrap().to_owned()),
        existing_project: true,
    };
    let reach = ReachRequest {
        request_id: "h-1".to_owned(),
        handle: handle.clone(),
        sources: vec![entry],
    };
    let answer = serde_json::to_value(gateway.reach(&reach).await).unwrap();
    assert_eq!(answer["outcome"], "reached", "{answer}");
    assert_eq!(texts_of(&gateway, &handle, "memory").await, [CHECKOUTS]);
    assert_eq!(texts_of(&gateway, &handle, "folder").await, KEPT);
    gateway.close().await;
}

/// What alice keeps in the folder for herself alone is given to her there and not to bob, who has the rest. The folder's
/// own settings file turns its memory off for a Bind of it, and so does that of the checkout above, whose no the daemon
/// takes for each folder below it. Rejects a route of the folder that names no principal, and an option that lets a
/// folder out of a no of either file.
#[tokio::test]
async fn a_folder_of_its_own_keeps_its_peoples_records_apart_and_goes_by_its_own_file() {
    let daemon = Daemon::start().await;
    let (above, folder, _) = grown(&daemon, "grown").await;
    let hers = "alice has a ledger of her own";
    // Laid under the folder's own path, as while no checkout stood above it.
    std::fs::remove_dir(above.join(".git")).unwrap();
    keep(&daemon, (&folder, "alice"), hers, SeedStanding::Own).await;
    std::fs::create_dir(above.join(".git")).unwrap();
    let found = async |principal: &str| {
        let bind = BindRequest {
            principal: principal.to_owned(),
            ..mapped(2, &folder)
        };
        texts(&daemon, Some(&folder), &bind).await
    };
    assert_eq!(found("bob").await, KEPT);
    let alices = found("alice").await;
    assert_eq!((alices.len(), alices.contains(&hers.to_owned())), (7, true));
    for directory in [&above, &folder] {
        let settings = directory.join(".eidnara");
        std::fs::create_dir(&settings).unwrap();
        let no = r#"{"memory": {"enabled": false}}"#;
        std::fs::write(settings.join("eidnara.jsonc"), no).unwrap();
        let named = directory.display();
        assert_eq!(found("bob").await, [""; 0], "{named}");
        std::fs::write(settings.join("eidnara.jsonc"), "{}").unwrap();
        assert_eq!(found("bob").await, KEPT, "{named}");
    }
}

/// A `write` in the folder is the folder's own in each form, and a `write_id` that took effect there is spent there. The
/// checkout has none of it. Rejects a gateway that writes the folder's to the checkout.
#[tokio::test]
async fn a_write_in_a_folder_of_its_own_stays_there() {
    let daemon = Daemon::start().await;
    let (above, folder, key) = grown(&daemon, "grown").await;
    let writer = async |directory: &Path| {
        let bind = mapping(writing("ws-folder", "alice", "s-1"), directory);
        Writer::of(gateway_with(&daemon, Some(&folder)), &bind).await
    };
    let (own, root) = (writer(&folder).await, writer(&above).await);
    let corrected = own.write(
        "w-1",
        correct(&(key.clone(), 1), "a ledger entry is struck"),
    );
    let second = pair_of(&corrected.await);
    assert_eq!(second, (key, 2));
    pair_of(&own.write("w-2", retire(&second)).await);
    let reused = own.write("w-2", put("the new ledger is blue")).await;
    assert_eq!(reused, json!({"refusal": "write_id_reused"}));
    pair_of(&own.write("w-3", put("the new ledger is blue")).await);
    assert_eq!(own.found("ledger").await.len(), 6);
    assert_eq!(root.found("ledger").await.len(), 1);
}

/// The log says once, behind the line of the Bind, that the mapped folder has memories which the binding does not reach,
/// how many, and the option's name; it names no path. It says so of no Bind of the root, of a folder that kept nothing
/// or of one in a gateway started with the option. Rejects a gateway that leaves the operator with a Find that is
/// `complete` and lacks the six, and one that says so at each Bind below a root.
#[tokio::test]
async fn the_log_tells_an_operator_of_a_folders_memories_that_the_binding_does_not_reach() {
    let daemon = Daemon::start().await;
    let (above, folder, _) = grown(&daemon, "grown").await;
    let empty = above.join("services/web");
    std::fs::create_dir(&empty).unwrap();
    for (own_root, directory, told) in [
        (None, &folder, Some(6)),
        (None, &above, None),
        (None, &empty, None),
        (Some(&*folder), &folder, None),
    ] {
        let mut gateway = gateway_with(&daemon, own_root);
        let requests = [Request::Bind(mapped(2, directory))];
        let (answers, log) = serve_all(&mut gateway, &requests).await;
        assert!(answers[0]["handle"].is_string(), "{answers:?}");
        let events: Vec<_> = log
            .iter()
            .map(|line| line["event"].as_str().unwrap())
            .collect();
        let Some(memories) = told else {
            assert_eq!(events, ["answered", "input_ended"]);
            continue;
        };
        assert_eq!(
            events,
            ["answered", "folder_memory_not_served", "input_ended"]
        );
        assert_eq!(log[1]["memories"], memories);
        let said = log[1].to_string();
        assert!(
            said.contains("--own-root") && !said.contains("grown"),
            "{said}"
        );
        gateway.close().await;
    }
}

/// The program's own words: a tool server started with `--own-root` finds the folder's memory, and one without it tells of
/// them on standard error alone. Each act of `workspace` with `--own-root` is done to the folder's memory and to none of
/// the checkout's. With `--directory` an erase answers as for a key never written, `show` counts the checkout's, and each
/// of the others refuses a folder below the root, as they did. Rejects an option that the program takes and does not hand
/// on, for each of its places, and one that an act reads as the checkout's directory.
#[tokio::test]
async fn the_program_takes_a_folder_as_a_root_of_its_own() {
    let daemon = Daemon::start().await;
    let (_, folder, key) = grown(&daemon, "grown").await;
    // A second folder takes what the first one's file holds.
    let beside = folder.join("../web");
    std::fs::create_dir(&beside).unwrap();
    let (root, folder) = (daemon.fixture.root(), folder.to_str().unwrap());
    let bind = serde_json::to_value(Request::Bind(mapped(2, Path::new(folder)))).unwrap();
    let bind = bind["bind"].to_string();
    let call = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "memory_find",
        "arguments": {"query": "ledger", "sources": ["memory"], "limit": 9}}});
    let served = |options: &[&str]| {
        let args = [&["--tools", &bind], options].concat();
        let output = run(root, &args, format!("{call}\n").as_bytes());
        let [out, log] = [output.stdout, output.stderr].map(|it| String::from_utf8(it).unwrap());
        let reply: Value = serde_json::from_str(&out).unwrap();
        let found: Value =
            serde_json::from_str(reply["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
        let count = found["results"].as_array().unwrap().len();
        (count, log.contains("folder_memory_not_served"))
    };
    assert_eq!(served(&[]), (1, true));
    assert_eq!(served(&["--own-root", folder]), (6, false));

    let workspace_at = |act: &str, at: [&str; 2], rest: &[&str]| {
        let order = [&["--workspace", "any"], &at[..], rest].concat();
        ended(workspace_command(root, act, &order))
    };
    let workspace =
        |act: &str, option: &str, rest: &[&str]| workspace_at(act, [option, folder], rest);
    let count = |option: &str| {
        let (status, line, _) = workspace("show", option, &[]);
        let shown: Value = serde_json::from_str(&line).unwrap();
        (status, shown["memories"].as_u64().unwrap())
    };
    assert_eq!(
        [count("--directory"), count("--own-root")],
        [(0, 1), (0, 6)]
    );
    let erase = ["--key", &key, "--operator", "me"];
    let (status, _, line) = workspace("erase-record", "--directory", &erase);
    assert_eq!(status, 1, "{line}");
    assert!(line.contains("no memory of that workspace"), "{line}");
    assert_eq!(count("--own-root"), (0, 6));
    let (_, line, told) = workspace("erase-record", "--own-root", &erase);
    assert!(line.contains("\"state\""), "{line} {told}");
    assert_eq!(served(&["--own-root", folder]), (5, false));

    let (file, operator) = (daemon.scratch.path().join("file"), ["--operator", "me"]);
    let (to, from) = (["--operator", "me", "--to"], ["--operator", "me", "--from"]);
    let [to, from] = [to, from].map(|it| [&it[..], &[file.to_str().unwrap()]].concat());
    for (act, rest, left) in [
        ("archive", &operator[..], 5),
        ("export", &to, 5),
        ("restore", &operator, 5),
        ("delete-memory", &operator, 0),
    ] {
        let (status, line, told) = workspace(act, "--directory", rest);
        assert_eq!((status, &*line), (1, ""), "{act} {told}");
        let (_, line, told) = workspace(act, "--own-root", rest);
        assert!(line.starts_with('{'), "{act} {told}");
        assert_eq!(
            [count("--directory").1, count("--own-root").1],
            [1, left],
            "{act}"
        );
    }
    let beside = ["--own-root", beside.to_str().unwrap()];
    let (status, _, told) = workspace_at("import", beside, &from);
    assert_eq!(status, 0, "{told}");
    let (_, line, _) = workspace_at("show", beside, &[]);
    assert!(line.contains("\"memories\":5"), "{line}");
    assert_eq!([count("--directory").1, count("--own-root").1], [1, 0]);
}

/// A root of its own that does not stand, or is no directory, ends the program with its usage. Rejects one that starts:
/// its Bind would go by the `.git` above and serve the checkout's memory to a host whose operator named the folder.
#[tokio::test]
async fn the_program_refuses_a_root_of_its_own_that_is_no_directory() {
    let scratch = tempfile::tempdir().unwrap();
    std::fs::write(scratch.path().join("file"), "").unwrap();
    let paths = ["gone", "file"].map(|name| scratch.path().join(name));
    for path in [
        paths[0].to_str().unwrap(),
        paths[1].to_str().unwrap(),
        "",
        ".",
    ] {
        let served = run(scratch.path(), &["--own-root", path], b"");
        let act = ["--workspace", "any", "--own-root", path];
        let shown = ended(workspace_command(scratch.path(), "show", &act));
        assert_eq!((served.status.code(), shown.0), (Some(2), 2), "{path}");
        let told = String::from_utf8(served.stderr).unwrap();
        assert!(
            told.contains("--own-root requires the absolute path of a directory"),
            "{told}"
        );
    }
}
