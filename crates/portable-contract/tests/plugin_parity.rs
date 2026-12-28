//! The crate's side of `fixtures/plugin-parity.json`: the vectors that the plugin's own functions run too, in
//! `packages/opencode-plugin/src/tools/eidnara-search/portable-parity.test.ts`. A vector with one expected value
//! holds the plugin and the crate together; a vector with `plugin` and `crate` holds a named difference in place.
//! The plugin reads its own copy, in `__fixtures__` beside its test, and each side checks that the two copies are
//! equal, so a change of one copy alone fails on the side whose checks the change runs.

use portable_contract::{RankEntry, expired, query_terms, rank};
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("fixtures/plugin-parity.json")).expect("the fixture parses")
}

/// The plugin's copy of the vectors is the crate's, byte for byte.
#[test]
fn the_plugin_s_copy_of_the_vectors_is_the_crate_s() {
    let plugin = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../packages/opencode-plugin/src/tools/eidnara-search/__fixtures__/plugin-parity.json"
    ))
    .expect("the plugin's copy is read");
    assert!(
        plugin == include_bytes!("fixtures/plugin-parity.json"),
        "the plugin's copy of the vectors differs from the crate's"
    );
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
/// ranking of each row's summary and rationale joined by a line feed. The vectors hold no row that capture wrote, of
/// which the plugin's scan matches less text.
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

/// The code points of a range written `U+XXXX` or `U+XXXX..U+YYYY`.
fn code_points(range: &Value) -> std::ops::RangeInclusive<u32> {
    let text = range.as_str().expect("a range is a string");
    let (from, to) = text.split_once("..").unwrap_or((text, text));
    let point = |word: &str| {
        let digits = word.strip_prefix("U+").expect("a code point begins U+");
        u32::from_str_radix(digits, 16).expect("a code point is hexadecimal")
    };
    point(from)..=point(to)
}

/// The documented class, code point by code point: between two letters the crate keeps the word whole, where
/// the plugin's side of this file shows its pattern splitting at the same code point.
#[test]
fn the_term_class() {
    let fixture = fixture();
    let class = &fixture["term_class"];
    assert!(class["why"].is_string());
    let mut count = 0;
    for range in class["ranges"].as_array().expect("ranges is a list") {
        for point in code_points(range) {
            let character = char::from_u32(point).expect("a listed code point is a character");
            let probe = format!("a{character}b");
            let terms = query_terms(&probe);
            assert_eq!(
                terms,
                [probe.to_lowercase()],
                "U+{point:04X} splits the word"
            );
            count += 1;
        }
    }
    assert_eq!(count, number(class, "count"));
}
