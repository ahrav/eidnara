//! Seat h621 (outside, explore, fields), on its own branch: identical names across organizations on the contract's
//! `capture`. Two hosts bind one workspace id, one principal and one host session, each with the statement that the
//! workspace is the existing project at a directory of its own, and each hands in what its user typed.

use serde_json::json;

use super::harness::{Site, Who};
use super::leaving::Host;

/// What the user of each project types, each with a word that nobody else types.
const NORTHS: &str = "Cut every release from the branch zqn01.";
const SOUTHS: &str = "Keep every changelog entry short zqs01.";

/// Each of the two is answered as where it is alone: its part is taken in, it is handed its own part and no other, and
/// it finds its own statement alone. Rejects a gateway that names its session with the daemon by the three names alone:
/// the capture queue then holds that session to the first project, and the second's `offer` is `unavailable` for as long
/// as the queue knows the first's parts, with nothing of what its user typed kept anywhere.
#[tokio::test]
async fn equal_names_at_two_projects_each_hand_in_and_work_their_own_parts() {
    let site = Site::start().await;
    let names = Who::new("ward", "alice");
    let (north, south) = (site.project("north-app"), site.project("south-app"));
    let mut first = Host::bind(&site, 1, &names.mapped(&north)).await;
    let mut second = Host::bind(&site, 2, &names.mapped(&south)).await;
    assert_eq!(first.offers("p-1", NORTHS), "accepted");
    let answer = second.offers("p-1", SOUTHS);
    eprintln!("h621 the second project's offer under the first's three names: {answer}");
    assert_eq!(answer, json!("accepted"));
    for (host, text, word, others) in [
        (&mut first, NORTHS, "zqn01", "zqs01"),
        (&mut second, SOUTHS, "zqs01", "zqn01"),
    ] {
        let (work, texts) = host.handed();
        assert_eq!(texts, [text], "{work}");
        assert!(!work.to_string().contains(others), "{work}");
        // The piece is handed back: the statement is the project's person's own.
        let prompt: serde_json::Value =
            serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
        let memory =
            json!({"category": "CONFIG_VALUES", "content": text, "quote": text, "speaker": "user"});
        let decisions = json!([{"message_id": prompt["messages"][0]["id"], "memories": [memory]}]);
        let output = json!({"version": 1, "decisions": decisions}).to_string();
        let result = json!({"result": {"work_id": work["work_id"], "output": output}});
        assert_eq!(host.asks("capture", result)["outcome"], "taken");
        assert_eq!(host.finds(word).len(), 1);
        assert_eq!(host.finds(others), Vec::<String>::new());
    }
    super::harness::ended(first.process);
    super::harness::ended(second.process);
}

/// One host that binds its workspace with no statement and then, under the same three names, with the statement that it
/// is the existing project at a directory, hands in under each; and so does one that binds in the reverse order under
/// another host session. Rejects a session that holds the project only where two Binds both state one: the second
/// binding of each pair is then `unavailable`, since the first's root is the reserved one and the second's a project's.
#[tokio::test]
async fn a_host_that_adds_the_statement_or_takes_it_out_still_hands_in() {
    let site = Site::start().await;
    let project = site.project("north-app");
    for (session, mapped_first) in [("s-1", false), ("s-2", true)] {
        let mut names = Who::new("ward", "alice");
        names.host_session = session.to_owned();
        let order = if mapped_first {
            [names.mapped(&project), names.clone()]
        } else {
            [names.clone(), names.mapped(&project)]
        };
        for (at, who) in order.iter().enumerate() {
            let mut host = Host::bind(&site, 1, who).await;
            let answer = host.offers(&format!("p-{at}"), if at == 0 { NORTHS } else { SOUTHS });
            eprintln!("h621 host session {session}, binding {at} of the pair: {answer}");
            assert_eq!(answer, json!("accepted"), "{session}, binding {at}");
            super::harness::ended(host.process);
        }
    }
}

/// A project whose directory is renamed between two Binds of the same three names: the host hands in at the new path
/// as at the old one. Rejects a session of the three names alone, which the capture queue holds to the old root.
#[tokio::test]
async fn a_host_whose_project_is_renamed_still_hands_in() {
    let site = Site::start().await;
    let names = Who::new("ward", "alice");
    let old = site.project("north-app");
    let mut first = Host::bind(&site, 1, &names.mapped(&old)).await;
    assert_eq!(first.offers("p-1", NORTHS), "accepted");
    super::harness::ended(first.process);
    let new = old.with_file_name("north-app-renamed");
    std::fs::rename(&old, &new).expect("the project's directory is renamed");
    let mut second = Host::bind(&site, 1, &names.mapped(&new)).await;
    let answer = second.offers("p-2", SOUTHS);
    eprintln!("h621 the offer at the renamed project's path: {answer}");
    assert_eq!(answer, json!("accepted"));
    let (work, texts) = second.handed();
    assert_eq!(texts, [SOUTHS], "{work}");
    super::harness::ended(second.process);
}
