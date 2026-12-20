//! The crate's side of `fixtures/plugin-parity.json`: the vectors that the plugin's own functions run too, in
//! `packages/opencode-plugin/src/tools/eidnara-search/portable-parity.test.ts`. A vector with one expected value
//! holds the plugin and the crate together; a vector with `plugin` and `crate` holds a named difference in place.

use portable_contract::{RankEntry, expired, query_terms, rank};
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("fixtures/plugin-parity.json")).expect("the fixture parses")
}

fn text<'a>(value: &'a Value, field: &str) -> &'a str {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is a string in {value}"))
}

fn number(value: &Value, field: &str) -> u64 {
    value[field]
        .as_u64()
        .unwrap_or_else(|| panic!("{field} is an integer in {value}"))
}

/// The crate's expected value of a vector: `agreed` where both sides give one answer, else `crate`, which a
/// vector carries only beside `plugin` and `why`.
fn expected<'a>(vector: &'a Value, agreed: &str) -> &'a Value {
    if vector.get(agreed).is_some() {
        assert!(
            vector.get("plugin").is_none() && vector.get("crate").is_none(),
            "{vector} holds one answer and two"
        );
        return &vector[agreed];
    }
    assert!(
        vector["why"].is_string()
            && vector.get("plugin").is_some()
            && vector["plugin"] != vector["crate"],
        "{vector} states a difference with both answers and its reason"
    );
    &vector["crate"]
}

fn vectors<'a>(fixture: &'a Value, pair: &str) -> &'a [Value] {
    let vectors = fixture[pair].as_array().expect("the pair holds a list");
    assert!(!vectors.is_empty(), "{pair} holds no vector");
    vectors
}

#[test]
fn the_expiry_vectors() {
    let fixture = fixture();
    for vector in vectors(&fixture, "expiry") {
        let got = expired(
            text(vector, "category"),
            text(vector, "summary"),
            number(vector, "now_ms"),
        );
        assert_eq!(
            Value::Bool(got),
            *expected(vector, "expired"),
            "{}",
            vector["name"]
        );
    }
}

#[test]
fn the_term_vectors() {
    let fixture = fixture();
    for vector in vectors(&fixture, "terms") {
        let got = serde_json::json!(query_terms(text(vector, "query")));
        assert_eq!(got, *expected(vector, "terms"), "{}", vector["name"]);
    }
}

/// The plugin's search over rows it holds, as a provider composes it from the crate: the expiry rule, then the
/// ranking of each row's summary and rationale joined by a line feed.
#[test]
fn the_search_vectors() {
    let fixture = fixture();
    for vector in vectors(&fixture, "search") {
        let now_ms = number(vector, "now_ms");
        let rows: Vec<&Value> = vector["rows"]
            .as_array()
            .expect("rows is a list")
            .iter()
            .filter(|row| !expired(text(row, "category"), text(row, "summary"), now_ms))
            .collect();
        let texts: Vec<String> = rows
            .iter()
            .map(|row| format!("{}\n{}", text(row, "summary"), text(row, "rationale")))
            .collect();
        let entries: Vec<RankEntry<'_>> = rows
            .iter()
            .zip(&texts)
            .map(|(row, text_of_row)| RankEntry {
                text: text_of_row,
                recency: number(row, "seq"),
                id: text(row, "id").as_bytes(),
            })
            .collect();
        let limit = usize::try_from(number(vector, "limit")).expect("a limit fits");
        let got: Vec<&str> = rank(text(vector, "query"), limit, &entries)
            .into_iter()
            .map(|position| text(rows[position], "id"))
            .collect();
        assert_eq!(
            serde_json::json!(got),
            *expected(vector, "ids"),
            "{}",
            vector["name"]
        );
    }
}
