//! Prototype of an outside seat: the release case files on the scripted provider, once at the provider interface
//! and once with the contract crate's client between the suite and the provider. The test prints each case's two
//! results and the steps by route, and holds what the run on this tree showed.

use portable_conformance::{
    ScriptedProvider, ThroughClient, comparison, fixtures_dir, load_cases, run,
};
use portable_contract::Client;

const HOST_REVISION: &str = "through-client-prototype";

#[test]
fn the_release_cases_give_the_same_results_through_the_contract_s_client_on_the_scripted_provider()
{
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let direct = run(&mut ScriptedProvider::new(), &cases, HOST_REVISION);
    let mut provider: ThroughClient<ScriptedProvider, Client> =
        ThroughClient::new(ScriptedProvider::new(), Client::new);
    let through = run(&mut provider, &cases, HOST_REVISION);
    let routes = provider.routes().clone();
    let (text, differ) = comparison(&direct, &through, &routes);
    println!("{text}");
    assert!(direct.passed, "the direct run passes");
    assert_eq!(differ, Vec::<String>::new(), "cases whose results differ");
    assert_eq!(
        routes.left,
        Vec::<String>::new(),
        "steps where the client left its route"
    );
    assert_eq!(
        routes.sent + routes.refused + routes.raw,
        routes.steps.len() as u64
    );
    // The figures of the release set at this tree: 282 Bind, Find and Read steps, 14 of them raw.
    assert_eq!(
        (routes.sent, routes.refused, routes.raw, routes.unavailable),
        (268, 0, 14, 0)
    );
    drop(provider.into_inner());
}

/// A Bind's three outcomes of the client's own have no place in a case. The one an honest build can cause is "the
/// gateway had ended": a Bind on a gateway behind the answer that found the store down, where the build's gateway
/// has exited. The loader refuses the case that states it, since a gateway's name holds its binding until a
/// `close` step; a case states the host's part instead, a `close` and a new Bind.
#[test]
fn the_loader_refuses_a_case_that_binds_on_a_gateway_behind_its_end() {
    let dir =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases/bind-behind-the-end");
    let refused = load_cases(&dir).expect_err("the loader refuses the case");
    let said = format!("{refused:?}");
    assert!(
        said.contains("holds a binding already, so a Bind on it is refused with already_bound"),
        "{said}"
    );
}

/// The prototype's case with steps behind a gateway's end passes on the scripted provider too, at the interface
/// and through the client, so both providers can run it.
#[test]
fn the_case_with_steps_behind_a_gateway_s_end_passes_on_the_scripted_provider() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases/behind-the-end");
    let cases = load_cases(&dir).expect("the case loads");
    let direct = run(&mut ScriptedProvider::new(), &cases, HOST_REVISION);
    let mut provider: ThroughClient<ScriptedProvider, Client> =
        ThroughClient::new(ScriptedProvider::new(), Client::new);
    let through = run(&mut provider, &cases, HOST_REVISION);
    let (text, differ) = comparison(&direct, &through, provider.routes());
    println!("{text}");
    assert!(direct.passed, "{direct:?}");
    assert_eq!(differ, Vec::<String>::new());
}
