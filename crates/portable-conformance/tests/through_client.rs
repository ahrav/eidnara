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
        ThroughClient::new(ScriptedProvider::new());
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
