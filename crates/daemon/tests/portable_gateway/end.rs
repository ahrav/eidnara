//! Version 2's `end` on the gateway. The tests against [`Workspaces`], the double of the seam, hold the order of an
//! answer and the close behind it, what costs no call, and a close that ends the connection. The tests against the
//! internal client take the host's record of its routes and the daemon's count of its connections as their witnesses.

use std::io::{self, Read, Write};
use std::sync::mpsc;
use std::time::Duration;

use portable_contract::{BindRequest, EndRequest, FindRequest, Request};
use portable_gateway::{
    Arrival, CallFailed, Cause, Gateway, GatewayConfig, Ingress, Served, serve, serve_arrivals,
    unmapped_root,
};
use serde_json::{Value, json};

use super::captures::{capture_of, work};
use super::process::started;
use super::reach::{
    AtClose, AtOpen, Bound, HOST, Workspaces, bind_of, complete, find_over, found, lines, reach_of,
    without_id, word,
};
use super::scripted::{json_lines, read_request};
use super::support::gateway_process;
use super::writes::writes;
use super::{Daemon, ScriptedHost, handle_of, start};

/// [`bind_of`] whose `operations` list `end` as well.
fn bind_with_end(aliases: &[&str]) -> BindRequest {
    let mut bind = bind_of("ws-own", aliases);
    bind.operations.push("end".to_owned());
    bind
}

/// A gateway on `double` whose Bind lists `end`, behind a `reach` that maps each alias to the workspace beside it.
async fn reached(double: &Workspaces, entries: &[(&str, &str)]) -> Bound {
    let aliases: Vec<&str> = entries.iter().map(|(alias, _)| *alias).collect();
    Bound::reached_by(double, &bind_with_end(&aliases), entries).await
}

/// An `end` of the source, or of the binding where there is none.
pub(super) fn end_request(handle: &str, source: Option<&str>) -> EndRequest {
    EndRequest {
        request_id: "e-1".to_owned(),
        handle: handle.to_owned(),
        source: source.map(str::to_owned),
    }
}

fn end(handle: &str, source: Option<&str>) -> Request {
    Request::End(end_request(handle, source))
}

fn find(handle: &str, sources: &[&str]) -> Request {
    Request::Find(find_over(handle, sources, "alpha", 2))
}

fn read(handle: &str, source: &str, key: &str) -> Request {
    let mut read = read_request(handle, key, 1, 1000);
    read.source = source.to_owned();
    Request::Read(read)
}

fn answered(outcome: &str) -> Value {
    json!({"request_id": "e-1", "outcome": outcome})
}

/// The roots of the routes that stand on the double, in the order of their opens.
fn open(double: &Workspaces) -> Vec<std::path::PathBuf> {
    let store = double.store();
    store.open.iter().map(|route| route.root.clone()).collect()
}

fn roots(workspaces: &[&str]) -> Vec<std::path::PathBuf> {
    workspaces.iter().map(|id| unmapped_root(id)).collect()
}

/// EN1, SC1: of a Find, an `end` and the same Find in one buffer, the first returns the records of the alias, which are
/// its whole result, and the last is answered as on a gateway that never reached it, by the same calls: the alias's
/// records take no place at the limit. A Read of a written and of an unwritten key is `denied` with no
/// call. The `end` closes that one route; one sent again, and one of a name nobody holds, are `ended` and close
/// none. The log holds the outcome and no alias.
#[tokio::test]
async fn behind_an_end_of_an_alias_the_gateway_answers_as_one_that_never_reached_it() {
    let double = Workspaces::default();
    double.write("ws-own", 1, "own", "alpha");
    double.write("w-a", 2, "a-1", "alpha");
    double.write("w-a", 3, "a-2", "alpha");
    double.write("w-b", 1, "in-b", "bravo");
    let sources = ["memory", "alias_a", "alias_b"];
    let entries = [("alias_a", "w-a"), ("alias_b", "w-b")];
    let mut bound = reached(&double, &entries).await;
    let handle = bound.handle.clone();
    let requests = [
        find(&handle, &sources),
        end(&handle, Some("alias_a")),
        find(&handle, &sources),
        read(&handle, "alias_a", "a-1"),
        read(&handle, "alias_a", "unwritten"),
        end(&handle, Some("alias_a")),
        end(&handle, Some("nobodys")),
    ];
    let (served, answers, log) = bound.serve(&requests).await;
    assert_eq!(served, Served::Ended);
    let whole = found(
        &[("alias_a", "a-2"), ("alias_a", "a-1")],
        sources.map(complete).to_vec(),
    );
    assert_eq!(without_id(answers[0].clone(), "f-1"), whole);
    assert_eq!(answers[1], answered("ended"));
    let other = Workspaces::default();
    other.write("ws-own", 1, "own", "alpha");
    other.write("w-b", 1, "in-b", "bravo");
    let mut never = Bound::new(&other, &bind_with_end(&["alias_a", "alias_b"])).await;
    never.reach(&entries[1..]).await;
    let expected = never.find(&sources, "alpha", 2).await;
    assert_eq!(expected["results"][0]["key"], "own", "{expected}");
    assert_eq!(without_id(answers[2].clone(), "f-1"), expected);
    let denied = json!({"request_id": "r-1", "outcome": "denied"});
    assert_eq!(answers[3..5], [denied.clone(), denied]);
    assert_eq!(answers[5..], [answered("ended"), answered("ended")]);
    let calls = double.store().calls.clone();
    let expected = other.store().calls.clone();
    // The first Find reads a page of each source, and the chain and the heads of its two results.
    assert_eq!(calls[5..], expected, "{calls:?}");
    assert_eq!(open(&double), roots(&["ws-own", "w-b"]));
    // The bytes of the two lines, which a comparison of their values does not hold.
    let mut written = Vec::new();
    for bound in [&mut bound, &mut never] {
        let input = lines(&[find(&bound.handle, &sources)]);
        let mut output = Vec::new();
        let served = serve(
            &mut bound.gateway,
            input.as_bytes(),
            &mut output,
            io::sink(),
        );
        assert_eq!(served.await.unwrap(), Served::Ended);
        written.push(String::from_utf8(output).unwrap());
    }
    assert_eq!(written[0], written[1]);
    assert_eq!(log[1]["outcome"], "ended");
    for held in ["alias", "nobodys", handle.as_str()] {
        assert!(!json!(log).to_string().contains(held), "{log:?}");
    }
}

/// What stood when a line went out: the routes that were open, for each write of an answer's line.
struct Witness {
    double: Workspaces,
    output: Vec<u8>,
    stood: Vec<usize>,
}

impl Write for Witness {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.output.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.stood.push(self.double.store().open.len());
        Ok(())
    }
}

/// EN2: the answer to an `end` is written and flushed ahead of the first close, also where that close never returns: a
/// gateway that closed first would answer nothing here. The next line waits for the close. A serving that is dropped in it
/// leaves the routes to the next one, which closes them ahead of its first answer.
#[tokio::test]
async fn the_answer_to_an_end_stands_ahead_of_the_close() {
    let left = vec!["ws-own", "w-b"];
    for (source, left, arrives) in [
        (Some("a"), left, false),
        (None, vec![], false),
        (None, vec![], true),
    ] {
        let double = Workspaces::default();
        let mut bound = reached(&double, &[("a", "w-a"), ("b", "w-b")]).await;
        double.store().at_close = Some(AtClose::Pend);
        let handle = bound.handle.clone();
        let input = lines(&[end(&handle, source), read(&handle, "memory", "own")]);
        let mut witness = Witness {
            double: double.clone(),
            output: Vec::new(),
            stood: Vec::new(),
        };
        let serving = serve(
            &mut bound.gateway,
            input.as_bytes(),
            &mut witness,
            io::sink(),
        );
        let dropped = tokio::time::timeout(Duration::from_millis(50), serving).await;
        assert!(dropped.is_err(), "the close pends");
        assert_eq!(json_lines(witness.output), [answered("ended")]);
        assert_eq!(witness.stood, [3]);
        let mut witness = Witness {
            double: double.clone(),
            output: Vec::new(),
            stood: Vec::new(),
        };
        let input = lines(&[end("another-handle", None)]);
        let served = if arrives {
            let line = Some(input.into_bytes());
            let arrivals = [Ok(Arrival {
                line,
                at: bound.began,
            })];
            serve_arrivals(&mut bound.gateway, arrivals, &mut witness, io::sink()).await
        } else {
            let input = input.as_bytes();
            serve(&mut bound.gateway, input, &mut witness, io::sink()).await
        };
        assert_eq!(served.unwrap(), Served::Ended);
        assert_eq!(witness.stood, [left.len()], "{source:?}, {arrives}");
        assert_eq!(open(&double), roots(&left), "{source:?}");
    }
}

/// EN2, AU1: an alias that an `end` named ahead of the `reach` is never mapped. A `reach` that names it is `denied` ahead of
/// its first open, and one that leaves it out maps the others. The `end` also closes what a dropped `reach` had opened,
/// the alias's route among it.
#[tokio::test]
async fn a_reach_that_names_an_ended_alias_maps_nothing_and_opens_no_route() {
    let double = Workspaces::default();
    double.write("w-b", 1, "in-b", "alpha");
    let mut bound = Bound::new(&double, &bind_with_end(&["a", "b"])).await;
    double.store().at_open = Some((1, AtOpen::Pend));
    let entries = [("a", "w-a"), ("b", "w-b")];
    let dropped = tokio::time::timeout(Duration::ZERO, bound.reach(&entries));
    assert!(dropped.await.is_err());
    assert_eq!(open(&double), roots(&["ws-own", "w-a"]));
    let ending = [end(&bound.handle, Some("a"))];
    assert_eq!(bound.serve(&ending).await.1, [answered("ended")]);
    assert_eq!(open(&double), roots(&["ws-own"]));
    // An open would take this failure.
    double.store().at_open = Some((0, AtOpen::Fail(Cause::RouteNotOpened)));
    let both = [("b", "w-b"), ("a", "w-a")];
    assert_eq!(bound.reach(&both).await, json!({"outcome": "denied"}));
    assert!(double.store().at_open.take().is_some());
    let reached = bound.reach(&both[..1]).await;
    assert_eq!(reached, json!({"outcome": "reached"}));
    let reports = vec![word("a", "denied"), complete("b")];
    let answer = bound.find(&["a", "b"], "alpha", 4).await;
    assert_eq!(answer, found(&[("b", "in-b")], reports));
}

/// EN2: behind an `end` of the binding every request that holds its handle is answered as one under a handle no gateway
/// issued, with no call, the host's own records among them, and a Bind is refused with `already_bound` and takes no
/// connection. Each route is closed, those of a dropped `reach` too, and Bind's own last. The serving goes on to the
/// end of its input.
#[tokio::test]
async fn behind_an_end_of_the_binding_its_handle_names_none_and_no_other_is_taken() {
    let double = Workspaces::default();
    double.write("ws-own", 1, "own", "alpha");
    let bind = bind_with_end(&["a", "b"]);
    let entries = [("a", "w-a"), ("b", "w-b")];
    let mut dropping = Bound::new(&double, &bind).await;
    double.store().at_open = Some((1, AtOpen::Pend));
    let pending = tokio::time::timeout(Duration::ZERO, dropping.reach(&entries));
    assert!(pending.await.is_err());
    let mut mapped = reached(&double, &entries).await;
    for bound in [&mut dropping, &mut mapped] {
        double.store().closed.clear();
        let (connects, handle) = (double.store().connects, bound.handle.clone());
        let behind = |handle: &str| {
            vec![
                find(handle, &["memory", "a", HOST]),
                read(handle, "memory", "own"),
                read(handle, "a", "own"),
                Request::Reach(reach_of(handle, &entries)),
                end(handle, None),
                end(handle, Some("a")),
            ]
        };
        let mut requests = vec![end(&handle, None)];
        requests.extend(behind(&handle));
        requests.push(Request::Bind(bind.clone()));
        let (served, answers, _) = bound.serve(&requests).await;
        assert_eq!(served, Served::Ended);
        assert_eq!(answers[0], answered("ended"));
        let refused = json!({"request_id": "b-1", "refusal": "already_bound"});
        assert_eq!(answers[7], refused);
        // The control: a gateway that no Bind bound.
        let config = GatewayConfig::new("/no-connection-file").with_home(None);
        let mut unbound = Gateway::with_daemon(config, double.clone());
        let input = lines(&behind("no-gateway-issued-this"));
        let mut control = Vec::new();
        let ran = serve(&mut unbound, input.as_bytes(), &mut control, io::sink()).await;
        assert_eq!(ran.unwrap(), Served::Ended);
        assert_eq!(answers[1..7], json_lines(control));
        assert_eq!(double.store().calls, []);
        assert_eq!(double.store().connects, connects);
        let closed = double.store().closed.clone();
        assert_eq!(closed.last(), Some(&unmapped_root("ws-own")), "{closed:?}");
    }
    assert_eq!(double.store().closed.len(), 3);
    assert_eq!(open(&double), roots(&[]));
}

/// SC4 and the gate: an `end` on a binding of version 1, on one whose Bind did not list it and under another handle is
/// `denied` and ends nothing, and one of `memory` or of `host_records` is malformed, bound or not, and both serve on.
#[tokio::test]
async fn an_end_that_the_binding_does_not_allow_ends_nothing() {
    let double = Workspaces::default();
    let bind = bind_with_end(&["a"]);
    let version_1 = BindRequest {
        versions: vec![1],
        ..bind.clone()
    };
    for (bind, is_version_1) in [(version_1, true), (bind_of("ws-own", &["a"]), false)] {
        let mut bound = Bound::new(&double, &bind).await;
        let handle = bound.handle.clone();
        let requests = [
            end(&handle, None),
            end(&handle, Some("a")),
            read(&handle, "memory", "k"),
        ];
        let (_, answers, log) = bound.serve(&requests).await;
        assert_eq!(answers[..2], [answered("denied"), answered("denied")]);
        for line in &log[..2] {
            assert_eq!(line["outcome"], "denied");
            assert!(!line.to_string().contains(&handle), "{line}");
        }
        assert_eq!(
            answers[2]["outcome"], "missing",
            "version 1: {is_version_1}"
        );
        let reach = if is_version_1 { "denied" } else { "reached" };
        assert_eq!(bound.reach(&[("a", "w-a")]).await["outcome"], reach);
    }
    let mut bound = reached(&double, &[("a", "w-a")]).await;
    let handle = bound.handle.clone();
    let config = GatewayConfig::new("/no-connection-file").with_home(None);
    let mut unbound = Gateway::with_daemon(config, double.clone());
    for source in ["memory", HOST] {
        let request = end_request(&handle, Some(source));
        let refused = json!({"request_id": "e-1", "refusal": "malformed_request"});
        for gateway in [&mut bound.gateway, &mut unbound] {
            assert_eq!(json!(gateway.end(&request)), refused, "{source}");
        }
    }
    let own = ["memory", HOST];
    let answer = bound.find(&own, "alpha", 4).await;
    assert_eq!(answer, found(&[], own.map(complete).to_vec()));
    let other = [end("another-handle", None), read(&handle, "a", "k")];
    let (_, answers, _) = bound.serve(&other).await;
    assert_eq!(answers[0], answered("denied"));
    assert_eq!(answers[1]["outcome"], "missing");
}

/// EN2, fail closed: a close that cannot be sent ends the connection. The answer `ended` stands, with no call ahead of
/// it, the gateway is lost, and the next line, a Find of `memory`, has no answer. The same holds on the internal client
/// for a daemon that ended unnoticed. An `end` behind a Find that found the daemon lost has no answer.
#[tokio::test]
async fn a_close_that_ends_the_connection_ends_the_gateway_behind_the_answer() {
    let lost = |(served, answers, log): (Served, Vec<Value>, Vec<Value>)| {
        assert_eq!((served, answers), (Served::Lost, vec![answered("ended")]));
        assert_eq!(log[1..], [json!({"event": "daemon_lost"})]);
    };
    for source in [Some("a"), None] {
        let double = Workspaces::default();
        let mut bound = reached(&double, &[("a", "w-a")]).await;
        double.store().at_close = Some(AtClose::EndConnection);
        let requests = [end(&bound.handle, source), find(&bound.handle, &["memory"])];
        lost(bound.serve(&requests).await);
        assert_eq!(double.store().calls, []);
        assert!(bound.gateway.lost());

        let host = ScriptedHost::start();
        let mut gateway = Gateway::new(host.config());
        let handle = handle_of(&gateway.bind(&bind_with_end(&["a"])).await);
        let reach = gateway.reach(&reach_of(&handle, &[("a", "ws-beta")])).await;
        assert_eq!(json!(reach)["outcome"], "reached");
        drop(host);
        let input = lines(&[end(&handle, source), find(&handle, &["memory"])]);
        let (mut output, mut log) = (Vec::new(), Vec::new());
        let served = serve(&mut gateway, input.as_bytes(), &mut output, &mut log).await;
        lost((served.unwrap(), json_lines(output), json_lines(log)));
    }
    let double = Workspaces::default();
    let mut bound = reached(&double, &[("a", "w-a")]).await;
    let failed = Some(CallFailed::Unanswered);
    double.store().failing = vec![(unmapped_root("ws-own"), "page", failed)];
    let requests = [find(&bound.handle, &["memory"]), end(&bound.handle, None)];
    let (served, answers, _) = bound.serve(&requests).await;
    assert_eq!((served, answers.len()), (Served::Lost, 1));
    let unavailable = found(&[], vec![word("memory", "unavailable")]);
    assert_eq!(without_id(answers[0].clone(), "f-1"), unavailable);
}

/// An `end` that waited past every deadline is worked, as a Bind is, and a `write` and a `capture` keep their answer. The
/// Read that waited beside them is shed.
#[tokio::test]
async fn an_end_that_waited_past_every_deadline_is_worked() {
    let double = Workspaces::default();
    let mut bound = reached(&double, &[("a", "w-a")]).await;
    double.store().elapsed += Duration::from_secs(3600);
    let lines = [
        read(&bound.handle, "memory", "k"),
        end(&bound.handle, Some("a")),
        writes(&bound.handle, "memory", "k")[0].clone(),
        Request::Capture(capture_of(&bound.handle, work())),
    ];
    let arrivals = lines.map(|line| {
        Ok(Arrival {
            line: Some(json!(line).to_string().into_bytes()),
            at: bound.began,
        })
    });
    let (mut output, mut log) = (Vec::new(), Vec::new());
    let served = serve_arrivals(&mut bound.gateway, arrivals, &mut output, &mut log).await;
    assert_eq!(served.unwrap(), Served::Ended);
    let answers = json_lines(output);
    assert_eq!(answers[0]["outcome"], "unavailable");
    assert_eq!(answers[1], answered("ended"));
    assert_eq!(
        [&answers[2]["outcome"], &answers[3]["outcome"]],
        ["denied"; 2]
    );
    let log = json_lines(log);
    assert_eq!(
        [&log[1]["wait_us"], &log[3]["wait_us"]],
        [3_600_000_000_u64; 2]
    );
    assert_eq!(open(&double), roots(&["ws-own"]));
}

/// On the internal client each `end` of an alias ends that route on the host and no other: behind the end of every
/// alias Bind's own stands alone. An `end` of the binding ends that one too.
#[tokio::test]
async fn an_end_ends_its_routes_on_the_host_and_no_other() {
    let host = ScriptedHost::start();
    let mut gateway = Gateway::new(host.config());
    let handle = handle_of(&gateway.bind(&bind_with_end(&["a", "b"])).await);
    let reach = reach_of(&handle, &[("a", "ws-beta"), ("b", "ws-gamma")]);
    assert_eq!(json!(gateway.reach(&reach).await)["outcome"], "reached");
    let admitted = host.script.admitted.lock().unwrap().clone();
    // The routes in the order of their opens: Bind's own, `a` and `b`.
    let mut ended = Vec::new();
    for (count, (source, route)) in [(Some("b"), 2), (Some("a"), 1), (None, 0)]
        .into_iter()
        .enumerate()
    {
        let line = lines(&[end(&handle, source)]);
        let mut output = Vec::new();
        let served = serve(&mut gateway, line.as_bytes(), &mut output, io::sink()).await;
        assert_eq!(served.unwrap(), Served::Ended);
        assert_eq!(json_lines(output), [answered("ended")]);
        host.await_ended(count + 1).await;
        ended.push(admitted[route]);
        assert_eq!(*host.script.ended.lock().unwrap(), ended, "{source:?}");
    }
}

/// An `end` of the binding gives the daemon its connection back while the gateway stands, and the end of every alias
/// does not.
#[tokio::test]
async fn an_end_of_the_binding_gives_its_connection_back() {
    let daemon = Daemon::start().await;
    let ended = daemon.ended_connections().await;
    let mut gateway = daemon.gateway().with_clock(start);
    let handle = handle_of(&gateway.bind(&bind_with_end(&["a"])).await);
    let reach = gateway.reach(&reach_of(&handle, &[("a", "ws-a")])).await;
    assert_eq!(json!(reach)["outcome"], "reached");
    let mut ending = async |source| {
        let answer = gateway.end(&end_request(&handle, source));
        assert_eq!(json!(answer), answered("ended"));
        gateway.close_ended().await;
        assert!(!gateway.lost());
        let request = FindRequest {
            deadline_ms: 5000,
            ..find_over(&handle, &["memory"], "alpha", 1)
        };
        let answer = super::decoded(&super::find(&gateway, &request).await);
        answer["sources"][0]["outcome"].clone()
    };
    assert_eq!(ending(Some("a")).await, "complete");
    assert_eq!(daemon.ended_connections().await, ended);
    assert_eq!(ending(None).await, "denied");
    daemon.await_ended_connections(ended + 1).await;
}

/// The process answers an `end` of its binding, serves on and exits 0 at the end of its input. With its daemon killed
/// it still answers one of an alias `ended`, and exits 1 with its input open: at the close, or, where the close went out
/// ahead of the news, at the Find behind it, which is then `unavailable`.
#[tokio::test]
async fn the_process_exits_0_behind_an_end_and_1_where_its_daemon_is_lost() {
    let mut daemon = Daemon::start().await;
    for source in [None, Some("a")] {
        let mut process = started(&daemon, &[]).await;
        let bind = bind_with_end(&["a"]);
        let bound = process.exchange(&json!({ "bind": bind }));
        let handle = gateway_process::handle_of(&bound, "b-1");
        let reach = Request::Reach(reach_of(&handle, &[("a", "ws-a")]));
        assert_eq!(process.exchange(&json!(reach))["outcome"], "reached");
        if source.is_some() {
            daemon.fixture.kill();
        }
        process.send(
            lines(&[end(&handle, source), find(&handle, &["memory"])])
                .trim_end()
                .as_bytes(),
        );
        assert_eq!(process.answer(), answered("ended"));
        if source.is_some() {
            process.wait_for_exit("the process waited for input behind the loss");
            let (status, left, stderr) = process.finish();
            assert_eq!(status, 1, "{stderr}");
            assert!(left.len() <= 1, "one Find has one answer: {left:?}");
            let unavailable = found(&[], vec![word("memory", "unavailable")]);
            for line in left {
                let line = serde_json::from_str(&line).unwrap();
                assert_eq!(without_id(line, "f-1"), unavailable);
            }
        } else {
            let denied = found(&[], vec![word("memory", "denied")]);
            assert_eq!(without_id(process.answer(), "f-1"), denied);
            let (status, left, stderr) = process.finish();
            assert_eq!((status, left), (0, Vec::new()), "{stderr}");
        }
    }
}

/// An answer that cannot be written ends the serving with the error, and the routes of the `end` are closed all the same.
#[tokio::test]
async fn an_end_whose_answer_cannot_be_written_closes_its_routes() {
    let double = Workspaces::default();
    let mut bound = reached(&double, &[("a", "w-a")]).await;
    let input = lines(&[end(&bound.handle, Some("a"))]);
    let mut full: &mut [u8] = &mut [];
    let mut log = Vec::new();
    let served = serve(&mut bound.gateway, input.as_bytes(), &mut full, &mut log).await;
    assert_eq!(served.unwrap_err().kind(), io::ErrorKind::WriteZero);
    assert_eq!(json_lines(log), Vec::<Value>::new());
    assert_eq!(open(&double), roots(&["ws-own"]));
}

/// Bind's own route is closed last also behind the route of an earlier `end` that its caller has not closed yet.
#[tokio::test]
async fn bind_s_own_route_is_closed_behind_those_of_an_earlier_end() {
    let double = Workspaces::default();
    let mut bound = reached(&double, &[("a", "w-a"), ("b", "w-b")]).await;
    for source in [Some("a"), None] {
        let answer = bound.gateway.end(&end_request(&bound.handle, source));
        assert_eq!(json!(answer), answered("ended"));
    }
    bound.gateway.close_ended().await;
    assert_eq!(double.store().closed, roots(&["w-b", "w-a", "ws-own"]));
}

/// Of the routes that a dropped `reach` left open, an `end` of a name the binding does not list closes none. One of a
/// listed name takes them, and where its caller does not close them the next `reach` does, ahead of its first open.
#[tokio::test]
async fn an_end_of_a_name_the_binding_does_not_list_closes_no_route() {
    let double = Workspaces::default();
    let mut bound = Bound::new(&double, &bind_with_end(&["a", "b", "c"])).await;
    double.store().at_open = Some((1, AtOpen::Pend));
    let entries = [("b", "w-b"), ("c", "w-c")];
    let dropped = tokio::time::timeout(Duration::ZERO, bound.reach(&entries));
    assert!(dropped.await.is_err());
    let ending = [end(&bound.handle, Some("nobodys"))];
    assert_eq!(bound.serve(&ending).await.1, [answered("ended")]);
    assert_eq!(open(&double), roots(&["ws-own", "w-b"]));
    let answer = bound.gateway.end(&end_request(&bound.handle, Some("a")));
    assert_eq!(json!(answer), answered("ended"));
    double.store().at_open = Some((0, AtOpen::Pend));
    let dropped = tokio::time::timeout(Duration::ZERO, bound.reach(&entries));
    assert!(dropped.await.is_err());
    assert_eq!(open(&double), roots(&["ws-own"]));
}

/// Behind an `end` of the binding whose routes its caller has not closed, a close of the gateway ends them and waits for
/// the end of the client's tasks, as a close of a bound gateway does. A drop of the client leaves its tasks at work.
#[tokio::test]
async fn a_close_of_the_gateway_ends_the_routes_that_an_end_left() {
    let tasks = || {
        tokio::runtime::Handle::current()
            .metrics()
            .num_alive_tasks()
    };
    let idle = tasks();
    let host = ScriptedHost::start();
    let mut gateway = Gateway::new(host.config());
    let handle = handle_of(&gateway.bind(&bind_with_end(&["a"])).await);
    let reach = gateway.reach(&reach_of(&handle, &[("a", "ws-beta")])).await;
    assert_eq!(json!(reach)["outcome"], "reached");
    let answer = gateway.end(&end_request(&handle, None));
    assert_eq!(json!(answer), answered("ended"));
    assert!(tasks() > idle);
    gateway.close().await;
    assert_eq!(tasks(), idle);
    host.await_ended(2).await;
}

/// The process's log names each `reach` and each `end` by its outcome or by its refusal word, as the README says.
#[tokio::test]
async fn the_process_logs_the_word_of_each_reach_and_end() {
    let daemon = Daemon::start().await;
    let mut process = started(&daemon, &[]).await;
    let bound = process.exchange(&json!({ "bind": bind_with_end(&["a"]) }));
    let handle = gateway_process::handle_of(&bound, "b-1");
    let reach = |alias: &str| Request::Reach(reach_of(&handle, &[(alias, "ws-a")]));
    let requests = [
        (reach("memory"), "malformed_request"),
        (reach("a"), "reached"),
        (reach("a"), "denied"),
        (end(&handle, Some("memory")), "malformed_request"),
        (end(&handle, Some("a")), "ended"),
        (end("another-handle", None), "denied"),
    ];
    for (request, _) in &requests {
        process.exchange(&json!(request));
    }
    let (status, _, stderr) = process.finish();
    assert_eq!(status, 0, "{stderr}");
    let log = json_lines(stderr.into_bytes());
    let words: Vec<&Value> = log[1..=6].iter().map(|line| &line["outcome"]).collect();
    assert_eq!(words, requests.map(|(_, word)| word));
}

/// An input that a test writes a text at a time. It says when it is asked for the next one, and the ingress has then
/// read every line of the last.
struct Written {
    texts: mpsc::Receiver<String>,
    asked: mpsc::Sender<()>,
}

impl Read for Written {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let _ = self.asked.send(());
        let text = self.texts.recv().unwrap_or_default();
        text.as_bytes().read(buffer)
    }
}

/// Writes requests behind those of an input, and returns once the ingress has read them. The input ends with its drop.
type WriteBehind = Box<dyn Fn(&[Request]) + Send>;

/// `bound` over an ingress that has read every line of `requests` and handed none over, as it has where a host wrote
/// them while the gateway worked an earlier line.
fn read_ahead(mut bound: Bound, requests: &[Request]) -> (Bound, Ingress, WriteBehind) {
    let (texts, asked) = (mpsc::channel(), mpsc::channel());
    let input = Written {
        texts: texts.1,
        asked: asked.0,
    };
    let ingress = Ingress::start(io::BufReader::new(input)).unwrap();
    asked.1.recv().unwrap();
    let write = move |requests: &[Request]| {
        texts.0.send(lines(requests)).unwrap();
        asked.1.recv().unwrap();
    };
    write(requests);
    bound.gateway = bound.gateway.with_ends_ahead(&ingress);
    (bound, ingress, Box::new(write))
}

/// The answers of `bound` to the lines of `ingress`, whose input ends.
async fn served(mut bound: Bound, ingress: Ingress) -> Vec<Value> {
    let mut output = Vec::new();
    let served = serve_arrivals(&mut bound.gateway, ingress, &mut output, io::sink()).await;
    assert_eq!(served.unwrap(), Served::Ended);
    json_lines(output)
}

/// The answers to `requests`, each served with every line behind it read.
async fn served_ahead(bound: Bound, requests: &[Request]) -> Vec<Value> {
    let (bound, ingress, write) = read_ahead(bound, requests);
    drop(write);
    served(bound, ingress).await
}

/// A binding whose `memory` holds one record that matches `alpha`, whose `alias_a` holds two and whose `alias_b` holds
/// one that does not.
async fn reached_two(double: &Workspaces) -> Bound {
    double.write("ws-own", 1, "own", "alpha");
    double.write("w-a", 2, "a-1", "alpha");
    double.write("w-a", 3, "a-2", "alpha");
    double.write("w-b", 1, "in-b", "bravo");
    reached(double, &[("alias_a", "w-a"), ("alias_b", "w-b")]).await
}

fn unavailable(source: &str) -> Value {
    word(source, "unavailable")
}

/// A line that waits ahead of an `end` loses the source that the `end` names and keeps its others: the Find of three
/// sources answers the record of `memory`, reports the ending alias `unavailable` and the other `complete`, the Find and
/// the Read of that alias alone are `unavailable`, and none calls the daemon on the alias's route. Behind the `end` the
/// alias is `denied`. `host_references` is lost alike, and `memory` beside it costs the calls that it costs alone.
/// Rejects a gateway that works such a line whole, one that gives the whole line up, and one that searches the source
/// and drops what it found.
#[tokio::test]
async fn a_line_ahead_of_an_end_loses_the_ending_source_and_keeps_its_others() {
    let double = Workspaces::default();
    let bound = reached_two(&double).await;
    let handle = bound.handle.clone();
    let all = ["memory", "alias_a", "alias_b"];
    let requests = [
        find(&handle, &all),
        find(&handle, &["alias_a"]),
        read(&handle, "alias_a", "a-1"),
        end(&handle, Some("alias_a")),
        find(&handle, &all),
    ];
    let answers = served_ahead(bound, &requests).await;
    let kept = |alias_a| {
        let reports = vec![complete("memory"), alias_a, complete("alias_b")];
        found(&[("memory", "own")], reports)
    };
    let of = |at: usize| without_id(answers[at].clone(), "f-1");
    assert_eq!(of(0), kept(unavailable("alias_a")));
    assert_eq!(of(1), found(&[], vec![unavailable("alias_a")]));
    let unread = json!({"request_id": "r-1", "outcome": "unavailable"});
    assert_eq!(answers[2..4], [unread, answered("ended")]);
    assert_eq!(of(4), kept(word("alias_a", "denied")));
    let (calls, of_a) = (double.store().calls.clone(), unmapped_root("w-a"));
    assert!(calls.iter().all(|(root, _)| *root != of_a), "{calls:?}");

    let double = Workspaces::default();
    double.write("ws-own", 1, "own", "alpha");
    let bound = Bound::new(&double, &bind_with_end(&["host_references"])).await;
    let handle = bound.handle.clone();
    let requests = [
        find(&handle, &["memory", "host_references"]),
        end(&handle, Some("host_references")),
        find(&handle, &["memory"]),
    ];
    let answers = served_ahead(bound, &requests).await;
    let reports = vec![complete("memory"), unavailable("host_references")];
    let ahead = without_id(answers[0].clone(), "f-1");
    assert_eq!(ahead, found(&[("memory", "own")], reports));
    let calls = double.store().calls.clone();
    let (ahead, alone) = calls.split_at(calls.len() / 2);
    assert_eq!(ahead, alone);
}

/// An `end` that ends nothing leaves the line ahead of it whole: one under another handle, one of a binding whose Bind
/// listed no `end`, one of a binding of version 1, which has none, one of a name that the binding does not list, and one
/// of `memory`, which is malformed. Rejects a gateway that takes an `end` by its source alone.
#[tokio::test]
async fn an_end_that_ends_nothing_of_a_line_leaves_the_line_ahead_of_it_whole() {
    let named = bind_with_end(&["alias_a"]);
    let version_1 = BindRequest {
        versions: vec![1],
        ..named.clone()
    };
    let malformed = json!({"request_id": "e-1", "refusal": "malformed_request"});
    let rows = [
        (&named, Some("another"), None, answered("denied")),
        (
            &bind_of("ws-own", &["alias_a"]),
            None,
            None,
            answered("denied"),
        ),
        (&version_1, None, None, answered("denied")),
        (&named, None, Some("nobodys"), answered("ended")),
        (&named, None, Some("memory"), malformed),
    ];
    for (bind, other, source, its_answer) in rows {
        let double = Workspaces::default();
        double.write("ws-own", 1, "own", "alpha");
        let bound = Bound::new(&double, bind).await;
        let alone = bound.find(&["memory"], "alpha", 2).await;
        assert_eq!(alone["results"][0]["key"], "own", "{alone}");
        let handle = bound.handle.clone();
        let ending = end(other.unwrap_or(&handle), source);
        let answers = served_ahead(bound, &[find(&handle, &["memory"]), ending]).await;
        assert_eq!(without_id(answers[0].clone(), "f-1"), alone, "{its_answer}");
        assert_eq!(answers[1], its_answer);
    }
}

/// Every `end` that waits behind a line counts for it, and none that stands ahead. A Find ahead of the `end`s of two
/// aliases keeps `memory` alone. Ahead of an alias's `end` and the binding's a Find loses both and keeps the host's own
/// records, which cost the daemon nothing; between the two the alias is `denied`; and behind the binding's all are `denied`,
/// also where a second one waits. Rejects a gateway that looks at the first `end` alone or at the last.
#[tokio::test]
async fn two_ends_in_a_row_count_together_for_the_lines_ahead_of_both() {
    let double = Workspaces::default();
    let bound = reached_two(&double).await;
    let handle = bound.handle.clone();
    let requests = [
        find(&handle, &["memory", "alias_a", "alias_b"]),
        end(&handle, Some("alias_a")),
        end(&handle, Some("alias_b")),
    ];
    let answers = served_ahead(bound, &requests).await;
    let lost = ["alias_a", "alias_b"].map(unavailable);
    let reports = [vec![complete("memory")], lost.to_vec()].concat();
    let ahead = without_id(answers[0].clone(), "f-1");
    assert_eq!(ahead, found(&[("memory", "own")], reports));
    assert_eq!(answers[1..], [answered("ended"), answered("ended")]);

    let double = Workspaces::default();
    let bound = reached_two(&double).await;
    let handle = bound.handle.clone();
    let all = || {
        Request::Find(FindRequest {
            candidates: Some(Vec::new()),
            ..find_over(&handle, &["memory", "alias_a", HOST], "alpha", 2)
        })
    };
    let requests = [
        all(),
        end(&handle, Some("alias_a")),
        all(),
        end(&handle, None),
        all(),
        end(&handle, None),
    ];
    let answers = served_ahead(bound, &requests).await;
    let reports = |memory, alias_a, host| {
        let reports = vec![word("memory", memory), word("alias_a", alias_a), host];
        found(&[], reports)
    };
    let of = |at: usize| without_id(answers[at].clone(), "f-1");
    assert_eq!(of(0), reports("unavailable", "unavailable", complete(HOST)));
    assert_eq!(of(2), reports("unavailable", "denied", complete(HOST)));
    assert_eq!(of(4), reports("denied", "denied", word(HOST, "denied")));
    let words = ["ended", "ended", "denied"].map(answered);
    assert_eq!([1, 3, 5].map(|at| answers[at].clone()), words);
    assert_eq!(double.store().calls, []);
}

/// The line in work as an `end` is read is answered whole. The `end` of the alias is read behind the first page that a
/// Find of `memory` and the alias asks for: that Find answers the alias's records, and the same Find behind it loses
/// them. Rejects a gateway that judges a source when it comes to search it or to report it.
#[tokio::test]
async fn the_line_in_work_as_an_end_is_read_is_answered_whole() {
    let double = Workspaces::default();
    let bound = reached_two(&double).await;
    let handle = bound.handle.clone();
    let both = ["memory", "alias_a"];
    let (bound, ingress, write) = read_ahead(bound, &[find(&handle, &both)]);
    let behind = [find(&handle, &both), end(&handle, Some("alias_a"))];
    double.store().behind = Some((0, "page", Box::new(move |_| write(&behind))));
    let answers = served(bound, ingress).await;
    let whole = [("alias_a", "a-2"), ("alias_a", "a-1")];
    let in_work = without_id(answers[0].clone(), "f-1");
    assert_eq!(in_work, found(&whole, both.map(complete).to_vec()));
    let reports = vec![complete("memory"), unavailable("alias_a")];
    let waiting = without_id(answers[1].clone(), "f-1");
    assert_eq!(waiting, found(&[("memory", "own")], reports));
    assert_eq!(answers[2..], [answered("ended")]);
}

/// An `end` that was read and that no serving takes up ends nothing. A serving that ends ahead of it, at an output that
/// takes no answer, leaves the gateway to the next one, whose Find of the alias is whole. Rejects a gateway that goes by
/// the lines of an ingress that is gone.
#[tokio::test]
async fn an_end_that_no_serving_takes_up_ends_nothing() {
    let double = Workspaces::default();
    let bound = reached_two(&double).await;
    let handle = bound.handle.clone();
    let requests = [find(&handle, &["memory"]), end(&handle, Some("alias_a"))];
    let (mut bound, ingress, _write) = read_ahead(bound, &requests);
    let waiting = bound.find(&["alias_a"], "alpha", 2).await;
    assert_eq!(waiting, found(&[], vec![unavailable("alias_a")]));
    let mut full: &mut [u8] = &mut [];
    let served = serve_arrivals(&mut bound.gateway, ingress, &mut full, io::sink()).await;
    assert_eq!(served.unwrap_err().kind(), io::ErrorKind::WriteZero);
    let whole = [("alias_a", "a-2"), ("alias_a", "a-1")];
    let behind = bound.find(&["alias_a"], "alpha", 2).await;
    assert_eq!(behind, found(&whole, vec![complete("alias_a")]));
}

/// The process goes by the `end`s that it has read: of 16 Finds of an alias and its `end` in one write the last Find,
/// whose turn comes behind the work of the others, is `unavailable`, and the Find of `memory` behind them is served.
/// Rejects a process whose gateway is not given its ingress, which answers each Find `complete`.
#[tokio::test]
async fn the_process_leaves_an_ending_source_unsearched() {
    let daemon = Daemon::start().await;
    let mut process = started(&daemon, &[]).await;
    let bound = process.exchange(&json!({ "bind": bind_with_end(&["a"]) }));
    let handle = gateway_process::handle_of(&bound, "b-1");
    let reach = Request::Reach(reach_of(&handle, &[("a", "ws-a")]));
    assert_eq!(process.exchange(&json!(reach))["outcome"], "reached");
    let mut requests = vec![find(&handle, &["a"]); 16];
    requests.extend([end(&handle, Some("a")), find(&handle, &["memory"])]);
    process.send(lines(&requests).trim_end().as_bytes());
    let answers: Vec<Value> = requests.iter().map(|_| process.answer()).collect();
    let of = |at: usize| without_id(answers[at].clone(), "f-1");
    assert_eq!(of(15), found(&[], vec![unavailable("a")]));
    assert_eq!(answers[16], answered("ended"));
    assert_eq!(of(17), found(&[], vec![complete("memory")]));
}
