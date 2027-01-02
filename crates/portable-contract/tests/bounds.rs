//! The crate's constants hold the values the document states, the document's refusal tables hold the crate's words,
//! the document holds the sentences that state version 2's properties, and the crate depends on `serde` and
//! `serde_json` alone (ID4); dev-dependencies stay outside that rule.

use portable_contract::{Answer, CaptureAnswer, WriteAnswer, decode_answer};
use serde::Serialize;
use serde_json::json;

#[test]
fn each_bound_holds_the_documents_value() {
    use portable_contract as c;
    assert_eq!(c::CONTRACT_VERSION, 1);
    assert_eq!(c::CONTRACT_VERSION_2, 2);
    assert_eq!(c::SERVED_VERSIONS, &[1, 2]);
    assert_eq!(c::MAX_LINE_BYTES, 16_777_216);
    assert_eq!(c::REQUEST_ID_BYTES, (1, 128));
    assert_eq!(c::HANDLE_BYTES, (1, 128));
    assert_eq!(c::NAME_BYTES, (1, 256));
    assert_eq!(c::WORD_BYTES, (1, 64));
    assert_eq!(c::MAX_DIRECTORY_BYTES, 4096);
    assert_eq!(c::MAX_LIST_ENTRIES, 16);
    assert_eq!(c::MAX_QUERY_BYTES, 4096);
    assert_eq!(c::LIMIT, (1, 32));
    assert_eq!(c::DEADLINE_MS, (1, 5000));
    assert_eq!(c::KEY_BYTES, (1, 512));
    assert_eq!(c::MAX_REVISION, 9_007_199_254_740_991);
    assert_eq!(c::MAX_CANDIDATES, 1024);
    assert_eq!(c::MAX_CANDIDATE_FIELDS, 16);
    assert_eq!(c::MAX_CANDIDATE_FIELDS_TOTAL_BYTES, 4096);
    assert_eq!(c::MAX_REFERENCE_FIELDS_TOTAL_BYTES, 512);
    assert_eq!(c::MAX_TEXT_FIELD_BYTES, 524_288);
    assert_eq!(c::WRITE_ID_BYTES, (1, 128));
    assert_eq!(c::WRITE_CATEGORY_BYTES, (1, 256));
    assert_eq!(c::MAX_WRITE_CONTENT_BYTES, 131_072);
    assert_eq!(c::MAX_OFFER_PARTS, 32);
    assert_eq!(c::PART_ID_BYTES, (1, 128));
    assert_eq!(c::MAX_OFFER_TEXT_BYTES, 65_536);
    assert_eq!(c::WORK_ID_BYTES, (1, 128));
    assert_eq!(c::MAX_WORK_SYSTEM_BYTES, 65_536);
    assert_eq!(c::MAX_WORK_PROMPT_BYTES, 262_144);
    assert_eq!(c::MAX_WORK_OUTPUT_BYTES, 131_072);
    assert_eq!(c::MAX_SOURCE_KIND_BYTES, 4096);
    assert_eq!(c::MAX_LINEAGE_BYTES, 4096);
    assert_eq!(c::CLIENT_GRACE_MS, 250);
    assert_eq!(c::MAX_CHANGED_FOLLOWS, 3);
    assert_eq!(c::RELEASE_1_CORRECTIONS_BOUND, 65_000);
}

/// `number` as the document writes it, with a comma before each group of three digits.
fn grouped(number: u64) -> String {
    let digits = number.to_string();
    let mut text = String::new();
    for (at, digit) in digits.chars().enumerate() {
        if at > 0 && (digits.len() - at).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

/// `stated` counts rows whose first cell names `field` and whose third cell starts with `bound`. The match ends at the
/// cell boundary or before a space, `:`, `;`, or `, `, so a comma-grouped number such as `1 to 32,000` does not match
/// `1 to 32`.
fn stated(document: &str, field: &str, bound: &str) -> usize {
    let name = format!("`{field}`");
    document
        .lines()
        .filter(|line| {
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            let [_, first, _, third, ..] = cells[..] else {
                return false;
            };
            let rest = third.strip_prefix(bound);
            first == name
                && rest.is_some_and(|rest| {
                    rest.is_empty() || rest.starts_with([' ', ':', ';']) || rest.starts_with(", ")
                })
        })
        .count()
}

#[test]
fn the_document_states_each_bound_with_the_constants_value() {
    use portable_contract as c;
    let document = include_str!("../../../docs/portable-contract.md");
    let (id, handle, name, key) = (
        c::REQUEST_ID_BYTES,
        c::HANDLE_BYTES,
        c::NAME_BYTES,
        c::KEY_BYTES,
    );
    let bytes =
        |(fewest, most): (usize, usize)| format!("{fewest} to {} bytes", grouped(most as u64));
    let most = |most: usize| format!("at most {} bytes", grouped(most as u64));
    let list = c::MAX_LIST_ENTRIES;
    assert_eq!(c::MAX_REVISION, 2_u64.pow(53) - 1);
    // A version is a `u32`, whose ceiling the decoder's tests in `requests.rs` hold at 2^32.
    let ceiling = format!("1 to {list} distinct entries, each a positive integer below 2^32");
    // Each row is a field, the words of its bound, and the tables' rows of that field that state the bound.
    let rows = [
        ("request_id", bytes(id), 7),
        ("handle", bytes(handle), 7),
        ("write_id", bytes(c::WRITE_ID_BYTES), 1),
        ("versions", format!("1 to {list}"), 2),
        ("versions", ceiling.clone(), 1),
        ("workspace", bytes(name), 2),
        ("principal", bytes(name), 1),
        ("host_session", bytes(name), 1),
        ("sources", format!("1 to {list} distinct source names"), 2),
        ("sources", format!("1 to {list} entries"), 1),
        // The two rules of an entry's alias, which the decoder's tests in `requests.rs` hold.
        (
            "source",
            "a source name; neither `memory` nor `host_records`, and no two entries name one"
                .to_owned(),
            1,
        ),
        // The rule of an `end`'s source, held there too.
        (
            "source",
            "a source name; neither `memory` nor `host_records`".to_owned(),
            2,
        ),
        ("operations", format!("1 to {list} distinct words"), 1),
        (
            "directory",
            format!("an absolute path of {}", most(c::MAX_DIRECTORY_BYTES)),
            2,
        ),
        (
            "query",
            format!("0 to {} bytes", grouped(c::MAX_QUERY_BYTES as u64)),
            1,
        ),
        ("limit", format!("{} to {}", c::LIMIT.0, c::LIMIT.1), 1),
        (
            "deadline_ms",
            format!(
                "{} to {}",
                c::DEADLINE_MS.0,
                grouped(c::DEADLINE_MS.1.into())
            ),
            4,
        ),
        (
            "candidates",
            format!("0 to {} entries", grouped(c::MAX_CANDIDATES as u64)),
            1,
        ),
        ("key", bytes(key), 4),
        ("revision", "0 to 2^53-1".to_owned(), 4),
        (
            "fields",
            format!(
                "0 to {} entries of {} together",
                c::MAX_CANDIDATE_FIELDS,
                most(c::MAX_CANDIDATE_FIELDS_TOTAL_BYTES)
            ),
            1,
        ),
        ("source_kind", most(c::MAX_SOURCE_KIND_BYTES), 1),
        ("lineage", most(c::MAX_LINEAGE_BYTES), 1),
    ];
    for (field, bound, count) in &rows {
        let found = stated(document, field, bound);
        assert_eq!(found, *count, "rows of `{field}` that state {bound:?}");
    }
    // The control: a row whose bounds cell states another bound no longer counts, also where the bound the row
    // should state stands elsewhere on its line.
    let limit = "| `limit` | integer | 1 to 32 | yes |";
    assert_eq!(stated(limit, "limit", "1 to 32"), 1);
    for other in [
        "| `limit` | integer | 1 to 33 | yes |",
        "| `limit` | integer | 1 to 320 | yes |",
        "| `limit` | integer | 1 to 32,000 | yes |",
        "| `limit` | 1 to 32 | 1 to 33 | yes |",
        "| `limit` | integer | 0 to 32, as 1 to 32 | yes |",
    ] {
        assert_eq!(stated(other, "limit", "1 to 32"), 0, "{other}");
    }
    let deadline = "| `deadline_ms` | integer | 1 to 5,000,000 | yes |";
    assert_eq!(
        stated(deadline, "deadline_ms", "1 to 5,000"),
        0,
        "{deadline}"
    );
    let narrowed = document.replace("below 2^32", "below 2^31");
    assert_eq!(
        stated(&narrowed, "versions", &ceiling),
        0,
        "the ceiling's row"
    );
    let text = c::MAX_TEXT_FIELD_BYTES as u64;
    let line = c::MAX_LINE_BYTES as u64;
    assert_eq!(
        c::MAX_CHANGED_FOLLOWS,
        3,
        "the document writes the number as a word"
    );
    let joined = document.split_whitespace().collect::<Vec<_>>().join(" ");
    for phrase in [
        format!("states version {} of", c::CONTRACT_VERSION),
        format!(
            "states version {}, which adds `reach`",
            c::CONTRACT_VERSION_2
        ),
        format!("are each {} of", bytes(c::WORD_BYTES)),
        format!("at most {} KiB ({} bytes)", text / 1024, grouped(text)),
        format!("`category` of {}", bytes(c::WRITE_CATEGORY_BYTES)),
        format!("`name`, a string of {}", bytes(c::PASS_BYTES)),
        format!(
            "the three together hold {}",
            most(c::MAX_WRITE_CONTENT_BYTES)
        ),
        format!("`parts`, a list of 1 to {} objects", c::MAX_OFFER_PARTS),
        format!(
            "`id`, a string of {} that no other",
            bytes(c::PART_ID_BYTES)
        ),
        format!(
            "the texts of one `offer` hold {} together",
            most(c::MAX_OFFER_TEXT_BYTES)
        ),
        format!("at most {} MiB: {} bytes", line >> 20, grouped(line)),
        format!("so at most {} bytes before it", grouped(line - 1)),
        format!("holds at most {} bytes as well", grouped(line - 1)),
        format!("a grace of {} ms", c::CLIENT_GRACE_MS),
        "at most three times".to_owned(),
        format!(
            "at most {} corrections",
            grouped(c::RELEASE_1_CORRECTIONS_BOUND.into())
        ),
    ] {
        assert!(joined.contains(&phrase), "the document holds {phrase:?}");
    }
}

/// The cells of each row of the document's table whose header row is `header`.
fn table<'a>(document: &'a str, header: &str) -> Vec<Vec<&'a str>> {
    let rows = document.lines().skip_while(|line| *line != header).skip(2);
    rows.take_while(|line| line.starts_with('|'))
        .map(|line| {
            let cells = line.trim_matches('|').split('|');
            cells.map(str::trim).collect()
        })
        .collect()
}

/// Each request's table lists the request's own members, and `sources` in the form the request takes: a row that stands
/// in another request's table fails here, where the counts over the whole document hold.
#[test]
fn each_requests_table_lists_its_own_members() {
    let document = include_str!("../../../docs/portable-contract.md");
    let (all, required) = (
        "| Field | Type | Bounds | Required |",
        "| Field | Type | Bounds |",
    );
    let list = portable_contract::MAX_LIST_ENTRIES;
    let names = format!("1 to {list} distinct source names");
    let entries = format!("1 to {list} entries, below");
    #[rustfmt::skip]
    let tables = [
        (&["\n### Bind's request\n"][..], all, Some(&names),
            "request_id versions workspace principal host_session sources operations directory existing_project"),
        (&["\n## Reach\n"], all, Some(&entries), "request_id handle sources"),
        (&["\n## Reach\n", "\nEach entry is an object:\n"], all, None, "source workspace directory existing_project"),
        (&["\n## End\n"], all, None, "request_id handle source"),
        (&["\n### Find's request\n"], all, Some(&names),
            "request_id handle query sources limit deadline_ms candidates"),
        (&["\n### Read's request\n"], required, None, "request_id handle source key revision deadline_ms"),
        (&["\n### Write's request\n"], all, None, "request_id handle source write_id deadline_ms put correct retire refer pass"),
        (&["\n### Capture's request\n"], all, None, "request_id handle deadline_ms offer work result"),
    ];
    for (ahead, header, sources, members) in tables {
        let behind = |text, mark: &&str| str::split_once(text, *mark).unwrap().1;
        let rows = table(ahead.iter().fold(document, behind), header);
        let listed: Vec<String> = rows.iter().map(|row| row[0].replace('`', "")).collect();
        assert_eq!(listed.join(" "), members, "{ahead:?}");
        let stated = rows.iter().find(|row| row[0] == "`sources`");
        assert_eq!(
            stated.map(|row| row[2]),
            sources.map(String::as_str),
            "{ahead:?}"
        );
    }
}

/// The sentences in which the document states the properties that version 2's words carry, and the rows of Find's and
/// Read's outcomes that do. The first ten stand each with the property of the parent specification (#1622) that it
/// states, written out here from the ruled words on the issues #1815 and #1870, not read from the document. The last
/// fourteen are the ruled sentences of the retention classes that state a requirement or an invariant of their parent
/// specification (#2021), each with the one it states, written out from the ruled words on the issue #2055, but for
/// the last of R1, which stands in the ruled words of #2473; the sentences that only define a word are not among them. The
/// row of "Nor does a digest of one." begins at the standing
/// sentence that the ruling places it behind, which holds its subject.
const PROPERTY_SENTENCES: [(&str, &str); 24] = [
    (
        "AU1",
        "In version 2 the host alone sends `reach` and `end` as well.",
    ),
    (
        "AU1",
        "In neither version does a member of a Find or a Read change what a binding reaches: a source name selects \
         within it.",
    ),
    (
        "AU2",
        "The host alone sends it, behind Bind, on a binding of version 2 whose Bind listed `reach` among its \
         `operations`.",
    ),
    (
        "AU2",
        "It takes effect once for a binding: it maps all of its entries in one step or none, and a binding that a \
         `reach` has mapped takes no second one.",
    ),
    (
        "SC1",
        "For a Find and a Read, `denied` is decided from the binding, the operation and the source's name alone, so \
         it is the same answer for a key that was written, one that was retired and one that never was.",
    ),
    (
        "SC1",
        "| `denied` | none | a source that Bind's `sources` does not list, that the build does not serve, or that the \
         build serves for another operation than Find, or, under version 2, an alias that no `reach` has mapped, or one \
         that an `end` has ended |",
    ),
    (
        "SC1",
        "| `missing` | none | the key was never written, lies outside the memory the binding reaches, belongs to \
         another source of the binding than the one the Read names, was retired,",
    ),
    (
        "SC1",
        "| `denied` | none | the source or Read is outside the binding, the handle is unknown, no Bind came first, \
         or, under version 2, the source is an alias that no `reach` has mapped, or one that an `end` has ended |",
    ),
    (
        "SC2",
        "Under version 2, where the provider's ranking leaves two results equal, the one whose source stands earlier \
         in the Find's `sources` comes first, and of two of one source the one whose key is the lesser in byte order.",
    ),
    (
        "SC4",
        "A version 1 binding on such a build answers release 1's fixtures as release 1 does, reports each alias \
         `denied`, and answers a `reach` or an `end` `denied`, where a build that serves version 1 alone refuses the \
         line with `malformed_request` and the request id the line yields.",
    ),
    (
        "R1",
        "Under version 2 a capability can name it: `durable` for `memory`, whose records the daemon keeps, and \
         `transient` for `host_records`, of which the provider keeps nothing.",
    ),
    (
        "R1",
        "No capability lists an alias, and a mapped alias has the retention class of `memory`.",
    ),
    (
        "R1",
        "| `retention` | string | the source's retention class: `durable`, `reference` or `transient`; under version 2 \
         alone, and left out by a build that names none | no |",
    ),
    (
        "R1",
        "A host reads it in Bind's answer before it sends anything under the source; no request carries a class, and \
         a request with a member that states one is refused with `malformed_request`.",
    ),
    (
        "I3",
        "no candidate, field or result enters a log, a file or a store. Nor does a digest of one.",
    ),
    (
        "R7",
        "`complete` for such a source speaks of the candidates of this request alone: it says nothing of a record \
         that the host did not send, and nothing of the system the host took the candidates from.",
    ),
    (
        "R1",
        "In version 2 a client reads an absent `retention` member or an unknown retention word in a capability as \
         `durable`; what this document says that a provider keeps of `host_records` and `host_references` holds \
         whether or not its class is named.",
    ),
    (
        "I2",
        "Version 2 lets a build name a retention class for each source it lists.",
    ),
    (
        "I3",
        "Of a `reference` source a provider keeps identifiers and the metadata the host permits, and no content, no \
         length of content and no digest of content.",
    ),
    (
        "I3",
        "Of a `transient` source it keeps no content and no digest of it, as the section on records the host owns \
         gives for `host_records`.",
    ),
    (
        "I6",
        "A retention class says what a provider keeps, and nothing of what a host or a harness keeps itself.",
    ),
    (
        "R1",
        "On a version 2 binding, Bind's answer adds `\"retention\":\"durable\"` to the capability for `memory` and, where \
         the answer lists `host_records`, `\"retention\":\"transient\"` to its capability.",
    ),
    (
        "I1",
        "On a version 1 binding this build omits `retention`, as does the pinned build.",
    ),
    (
        "R2",
        "For a candidate returned from `host_records`, Find returns the key and revision as sent, and the host \
         rereads a selected record through its own access.",
    ),
];

/// The property sentences that do not stand whole and once in `document`, whose runs of white space are single spaces.
fn lost(document: &str) -> Vec<&'static str> {
    let sentences = PROPERTY_SENTENCES.iter().map(|(_, sentence)| *sentence);
    sentences
        .filter(|sentence| document.matches(sentence).count() != 1)
        .collect()
}

/// The document holds each sentence whole, at one place. A document that drops one, or turns a word of it, fails here:
/// one that no longer says that the host alone sends `reach` and `end`, that a mapped binding takes no second one, that `denied`
/// is one answer for a written, a retired and an unwritten key, or that a key of another source answers `missing`; and
/// of the retention classes, one that no longer says that no digest of a candidate is kept, that `complete` speaks of
/// this request's candidates alone, or that a client reads an unknown class as `durable`. The
/// control takes the word at the middle of each sentence from the document and finds that sentence alone lost, so no
/// sentence is held by another's words.
#[test]
fn the_document_holds_the_sentences_that_state_version_2s_properties() {
    let document = include_str!("../../../docs/portable-contract.md");
    let joined = document.split_whitespace().collect::<Vec<_>>().join(" ");
    assert_eq!(lost(&joined), [""; 0]);
    for (property, sentence) in PROPERTY_SENTENCES {
        let mut words: Vec<&str> = sentence.split(' ').collect();
        words.remove(words.len() / 2);
        let edited = joined.replace(sentence, &words.join(" "));
        assert_eq!(lost(&edited), [sentence], "{property}");
    }
}

/// Bind's refusal table holds the seven words in the order Bind checks them, `daemon_busy` last, each a word the
/// crate decodes, and the callers' table calls a word's action retryable in the rows of `daemon_unreachable` and
/// `daemon_busy` and in no other row of the table, as `retryable` has it. A word's row there names `reach` exactly where
/// the crate reads the word on the answer to one, as a refusal or as an outcome. A table that loses a word's row, and a
/// row that loses or gains the mark or `reach`, fail here; the words, their order, the two marked rows and the rows
/// that name `reach`, `end`, `write` or `capture` are written out from the document's own rule, not read from the crate.
#[test]
fn the_documents_refusal_tables_hold_the_crates_words_and_their_retry() {
    use portable_contract::{EndAnswer, ReachAnswer, Refusal};
    let document = include_str!("../../../docs/portable-contract.md");
    let words = [
        "`malformed_request`",
        "`already_bound`",
        "`unsupported_version`",
        "`directory_unresolved`",
        "`reserved_path_present`",
        "`daemon_unreachable`",
        "`daemon_busy`",
    ];
    let refusals = table(document, "| Refusal | When |");
    let named: Vec<&str> = refusals.iter().map(|row| row[0]).collect();
    assert_eq!(named, words, "the rows of Bind's refusal table");
    let actions = table(document, "| Word | Where | What the caller does |");
    // The rows of the whole table, in its order, whose action calls its word retryable in any case of letters; "not
    // retryable" is no such mark.
    let marked: Vec<&str> = actions
        .iter()
        .filter(|row| {
            let action = row.last().unwrap().to_lowercase();
            action.replace("not retryable", "").contains("retryable")
        })
        .map(|row| row[0])
        .collect();
    assert_eq!(marked, ["`daemon_unreachable`", "`daemon_busy`"]);
    for word in words {
        let refusal: Refusal = serde_json::from_str(&word.replace('`', "\"")).unwrap();
        assert_ne!(refusal, Refusal::Unrecognized, "{word}");
        let rows = actions.iter().filter(|row| row[0] == word).count();
        assert_eq!(rows, 1, "the callers' table's rows for {word}");
        assert_eq!(refusal.retryable(), marked.contains(&word), "{word}");
    }
    let with_reach = [
        "`reached`",
        "`denied`",
        "an unknown outcome",
        "`malformed_request`",
        "`directory_unresolved`",
        "`reserved_path_present`",
        "`daemon_unreachable`",
        "`daemon_busy`",
        "an unknown refusal",
    ];
    let reaching = rows_naming::<ReachAnswer>("`reach`", &actions, &words);
    assert_eq!(reaching, with_reach);
    let with_end = [
        "`ended`",
        "`denied`",
        "an unknown outcome",
        "`malformed_request`",
        "an unknown refusal",
    ];
    let ending = rows_naming::<EndAnswer>("`end`", &actions, &words);
    assert_eq!(ending, with_end);
    // The two words of a `write` alone stand in no table of Bind's.
    let of_write = ["`write_id_reused`", "`record_protected`"];
    for word in of_write {
        let rows: Vec<_> = actions.iter().filter(|row| row[0] == word).collect();
        assert!(rows.len() == 1 && rows[0][1] == "`write`", "{word}");
    }
    let with_write = [
        "`changed`",
        "`missing`",
        "`written`",
        "`begun`",
        "`closed`",
        "`partial`",
        "`miscounted`",
        "`denied`",
        "`unavailable`",
        "an unknown outcome",
        "`malformed_request`",
        "`write_id_reused`",
        "`record_protected`",
        "an unknown refusal",
    ];
    let refusals = [&words[..], &of_write].concat();
    let writing = rows_naming::<WriteAnswer>("`write`", &actions, &refusals);
    assert_eq!(writing, with_write);
    let with_capture = [
        "`denied`",
        "`unavailable`",
        "an unknown outcome",
        "`malformed_request`",
        "`accepted`",
        "`idle`",
        "`work`",
        "`taken`",
        "`expired`",
        "`unsupported_use`",
        "an unknown refusal",
    ];
    let refusals = [&refusals[..], &["`unsupported_use`"]].concat();
    let capturing = rows_naming::<CaptureAnswer>("`capture`", &actions, &refusals);
    assert_eq!(capturing, with_capture);
}

/// The rows of the callers' table that name `operation`, in its order. A row of a word names it, one of two where the
/// word has two, exactly where the crate keeps the word on the answer `A` to one: a word that it never answers reads as
/// unknown there, which does not encode.
fn rows_naming<'a, A: Answer + Serialize>(
    operation: &str,
    actions: &[Vec<&'a str>],
    refusals: &[&str],
) -> Vec<&'a str> {
    let names = |row: &&Vec<&str>| row[1].split(", ").any(|place| place == operation);
    for row in actions.iter().filter(|row| row[0].starts_with('`')) {
        let word = row[0].trim_matches('`');
        let is_refusal = refusals.contains(&row[0]);
        let member = if is_refusal { "refusal" } else { "outcome" };
        let mut line = json!({"request_id": "h-1", member: word});
        // The words of a `write` that carry a pair.
        if operation == "`write`" && ["written", "changed"].contains(&word) {
            line["key"] = json!("k");
            line["revision"] = json!(1);
        }
        if operation == "`write`" && ["closed", "partial"].contains(&word) {
            line["retired"] = json!(1);
        }
        if operation == "`write`" && word == "miscounted" {
            line["named"] = json!(1);
        }
        if operation == "`capture`" && word == "work" {
            for text in ["work_id", "system", "prompt"] {
                line[text] = json!("t");
            }
            line["max_output_tokens"] = json!(1);
            line["lease_ms"] = json!(1);
        }
        let answer: A = decode_answer(line.to_string().as_bytes()).unwrap();
        let keeps = serde_json::to_value(&answer).is_ok_and(|kept| kept == line);
        let named = (actions.iter().filter(|other| other[0] == row[0])).any(|row| names(&row));
        assert_eq!(named, keeps, "{word} on the answer to {operation}");
    }
    actions.iter().filter(names).map(|row| row[0]).collect()
}

#[test]
fn the_crate_depends_on_serde_and_serde_json_alone() {
    let output = std::process::Command::new(env!("CARGO"))
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
            "--manifest-path",
        ])
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let metadata: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let package = metadata["packages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|package| package["name"] == "portable-contract")
        .unwrap();
    let mut normal: Vec<(&str, &str)> = package["dependencies"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|dependency| dependency["kind"] != "dev")
        .map(|dependency| {
            (
                dependency["name"].as_str().unwrap(),
                dependency["source"].as_str().unwrap_or("a path"),
            )
        })
        .collect();
    normal.sort_unstable();
    assert_eq!(
        normal,
        [
            (
                "serde",
                "registry+https://github.com/rust-lang/crates.io-index"
            ),
            (
                "serde_json",
                "registry+https://github.com/rust-lang/crates.io-index"
            ),
        ]
    );
}

#[test]
fn the_resolved_graph_of_the_crate_reaches_no_package_of_a_path() {
    let output = std::process::Command::new(env!("CARGO"))
        .args([
            "tree",
            "-p",
            "portable-contract",
            "--edges",
            "normal,build",
            "--locked",
            "--offline",
            "--prefix",
            "none",
            "--format",
            "{p}",
            "--target",
            "all",
            "--all-features",
            "--manifest-path",
        ])
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let tree = String::from_utf8(output.stdout).unwrap();
    let mut packages = tree.lines();
    // The crate's own line is the control: it names a path, so the check below can see one.
    let root = packages.next().unwrap();
    assert!(root.starts_with("portable-contract "));
    assert!(names_a_path(root), "{root}");
    let reached: Vec<&str> = packages.collect();
    assert!(
        reached
            .iter()
            .any(|package| package.starts_with("serde_json "))
    );
    for package in reached {
        assert!(!names_a_path(package), "{package} resolves to a path");
    }
    for line in [
        "serde v1.0.229 (/w/crates/serde)",
        "shim v0.1.0 (proc-macro) (/w/crates/shim)",
        r"serde v1.0.229 (C:\w\serde)",
        r"serde v1.0.229 (\\host\share\serde)",
        "serde v1.0.229 (file:///w/crates/serde)",
    ] {
        assert!(names_a_path(line), "{line}");
    }
    for line in [
        "syn v3.0.4 (*)",
        "serde_derive v1.0.229 (proc-macro)",
        "x v0.1.0 (https://example.com/x?rev=1#0123abcd)",
    ] {
        assert!(!names_a_path(line), "{line}");
    }
}

/// Whether a line of `cargo tree` names a package's source as a path: absolute, with a drive, or as a file URL.
fn names_a_path(package: &str) -> bool {
    package.split(" (").skip(1).any(|source| {
        let drive = matches!(source.as_bytes().get(1..3), Some(b":\\" | b":/"));
        source.starts_with(['/', '\\']) || source.starts_with("file:") || drive
    })
}
