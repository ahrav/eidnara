//! Seat h231: the six scopes of the source's sentence, stated in the kernel's own scope algebra as the tip holds it
//! (`kernel::scope`: a scope is at most one term for each of ten dimensions; `scope_matches` holds a scope against a
//! reader's context, `scope_subsumes` orders two scopes). No store, no daemon: the pure predicates alone.
//!
//! The layout is the seat's: an organization of ana, ben and cyd; team red (ana, cyd) and team blue (ben, cyd); the
//! project orchard that both teams work on; the task pruning inside it (ana, cyd); a pool that ana and ben share;
//! ana's own records, inside the project (the one shape the build writes today) and for ana wherever she works.
//! Membership stands in the scope, as a set of principals under the dimension `entity`.
//!
//! The expected values below are written by hand from that layout, and the program fails where a predicate answers
//! otherwise.

use kernel::{
    CanonicalScope, Dimension, MatchOutcome, ScopeMatchContext, ScopeTermSpec, UnknownGraph,
    scope_matches, scope_subsumes,
};

fn exact(dimension: Dimension, value: &str) -> ScopeTermSpec {
    ScopeTermSpec {
        dimension: dimension.as_str().to_owned(),
        operator: "exact".to_owned(),
        exact_value: Some(value.to_owned()),
        ..ScopeTermSpec::default()
    }
}

fn set(dimension: Dimension, values: &[&str]) -> ScopeTermSpec {
    ScopeTermSpec {
        dimension: dimension.as_str().to_owned(),
        operator: "set".to_owned(),
        set_values: Some(values.iter().map(|value| (*value).to_owned()).collect()),
        ..ScopeTermSpec::default()
    }
}

fn scope(terms: &[ScopeTermSpec]) -> CanonicalScope {
    CanonicalScope::from_term_specs(terms).expect("a canonical scope")
}

fn main() {
    use Dimension::{Branch, Entity, Project};
    let scopes: Vec<(&str, CanonicalScope)> = vec![
        ("personal (ana, in orchard)", scope(&[exact(Project, "orchard"), exact(Entity, "ana")])),
        ("personal (ana, anywhere)", scope(&[exact(Entity, "ana")])),
        ("task (pruning)", scope(&[exact(Project, "orchard"), exact(Branch, "pruning"), set(Entity, &["ana", "cyd"])])),
        ("project (orchard)", scope(&[exact(Project, "orchard")])),
        ("team (red)", scope(&[set(Entity, &["ana", "cyd"])])),
        ("team (blue)", scope(&[set(Entity, &["ben", "cyd"])])),
        ("shared (ana, ben)", scope(&[set(Entity, &["ana", "ben"])])),
        ("organization (acme)", scope(&[set(Entity, &["ana", "ben", "cyd"])])),
    ];
    // One context a reader and a place: who, in which project, on which branch of work.
    let places = [("project", "orchard", "main"), ("task", "orchard", "pruning"), ("second project", "vineyard", "main")];
    // By hand: the indexes of the scopes above that each reader is meant to be given at each place.
    let expected: [(&str, [&[usize]; 3]); 3] = [
        ("ana", [&[0, 1, 3, 4, 6, 7], &[0, 1, 2, 3, 4, 6, 7], &[1, 4, 6, 7]]),
        ("ben", [&[3, 5, 6, 7], &[3, 5, 6, 7], &[5, 6, 7]]),
        ("cyd", [&[3, 4, 5, 7], &[2, 3, 4, 5, 7], &[4, 5, 7]]),
    ];
    println!("reader by place: the scopes that one context matches, in one pass over the eight scopes");
    for (reader, by_place) in expected {
        for ((place, project, branch), meant) in places.iter().zip(by_place) {
            let context = ScopeMatchContext::new()
                .with_value(Entity, reader)
                .with_value(Project, *project)
                .with_value(Branch, *branch);
            let matched: Vec<usize> = (0..scopes.len())
                .filter(|&index| scope_matches(&scopes[index].1, &context, &UnknownGraph) == MatchOutcome::Matches)
                .collect();
            let names: Vec<&str> = matched.iter().map(|&index| scopes[index].0).collect();
            println!("  {reader} at the {place}: {}", names.join("; "));
            assert_eq!(matched, meant, "{reader} at the {place}");
        }
    }
    // By hand: (wider, narrower) pairs for which every reader of the narrower is a reader of the wider.
    let wider_of: [(usize, usize); 12] = [
        (3, 0), // the project holds ana's own records in it
        (1, 0), // ana anywhere holds ana in the project
        (4, 1), // team red holds ana
        (6, 1), // the shared pool holds ana
        (7, 1), // the organization holds ana
        (7, 4), // the organization holds team red
        (7, 5), // and team blue
        (7, 6), // and the shared pool
        (3, 2), // the project holds the task
        (4, 2), // team red holds the task, whose two people are its two
        (7, 2), // the organization holds the task
        (4, 0), // team red holds ana's own records in the project
    ];
    println!("order: a write from the narrower to the wider scope is a widening, which needs a named act");
    for (wider, narrower) in wider_of {
        let down = scope_subsumes(&scopes[wider].1, &scopes[narrower].1, &UnknownGraph);
        let up = scope_subsumes(&scopes[narrower].1, &scopes[wider].1, &UnknownGraph);
        println!("  {} is wider than {}: {down}; the reverse: {up}", scopes[wider].0, scopes[narrower].0);
        assert!(down && !up, "{} over {}", scopes[wider].0, scopes[narrower].0);
    }
    // By hand: pairs of which neither holds the other: a flow between them is to readers the source did not have.
    for (left, right) in [(4, 5), (3, 4), (3, 7), (0, 5), (2, 6)] {
        let either = scope_subsumes(&scopes[left].1, &scopes[right].1, &UnknownGraph)
            || scope_subsumes(&scopes[right].1, &scopes[left].1, &UnknownGraph);
        println!("  {} and {}: neither holds the other: {}", scopes[left].0, scopes[right].0, !either);
        assert!(!either, "{} and {}", scopes[left].0, scopes[right].0);
    }
    println!("all expected values held: 9 contexts, 12 ordered pairs, 5 unordered pairs");
}
