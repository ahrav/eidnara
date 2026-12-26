//! Every layout of a small grammar around a field's name and a generated value, run through
//! [`redact_durable_text`] and held to two oracles that pull against each other:
//!
//! - F1: the value planted behind the field's name stands in no output;
//! - F4: a serialized text stays whole around a replaced value: the output parses at every depth
//!   of serialization to the record the grammar built, with no member lost and no string
//!   changed that holds no planted value.
//!
//! The method is a model checker's bounded search and a compiler's grammar-based generation of
//! inputs. The grammar is small: a name, a colon, a value bare or in quotes, and what follows
//! it; that sentence as a string of a record or as a member's name with a scalar behind it; a
//! record of up to three members; five placements and five styles. It is enumerated whole, and
//! each class of failure is reported with its count and its shortest text.
//!
//! No literal of this file is a credential: the two values are made at run time.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use context_core::redaction::redact_durable_text;
use serde_json::Value;

const UPPER: &str = "ABCDEFGHJKLMNPQRSTUVWXYZ";
const LOWER: &str = "abcdefghijkmnopqrstuvwxyz";
const DIGITS: &str = "23456789";

/// A value of the kind a service issues: upper-case, lower-case and digit in turn.
fn generated(mut seed: u64, len: usize) -> String {
    let alphabets = [UPPER, LOWER, DIGITS];
    (0..len)
        .map(|at| {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let letters = alphabets[at % alphabets.len()].as_bytes();
            letters[(seed >> 33) as usize % letters.len()] as char
        })
        .collect()
}

// The field's sentence: LEAD NAME SEP VALUE TAIL, the value bare or wrapped.
const LEADS: [&str; 2] = ["", "use "];
const NAMES: [&str; 2] = ["password", "api_key"];
const SEPS: [&str; 2] = [": ", ":"];
const WRAPS: [&str; 7] = [
    "bare",
    "single",
    "double",
    "backquote",
    "paren",
    "sentence-double",
    "sentence-single",
];
const TAILS: [&str; 10] = [
    "",
    " and more",
    ".",
    ", more",
    "; more",
    "!",
    " isn't it",
    "\nmore",
    "\\",
    ")",
];
/// The tails that put words behind the value, so the value stands mid-line in every layout.
const WORDS_FOLLOW: [u8; 2] = [1, 6];

// The other members of a record. `NUMBER` is the number 1 and `BARE_VALUE` the second value.
const BYSTANDERS: [&str; 7] = [
    "1",
    "plain words",
    "Don't change it.",
    "It asks 'password: ' first.",
    "It asks \"password: \" first.",
    "<the second value>",
    "say \"hi\" twice",
];
const NUMBER: u8 = 0;
const BARE_VALUE: u8 = 5;
/// The field's sentence as a string of the record.
const FIELD: u8 = 100;
/// `FIELD_NAME + n`: the field's sentence as a member's name, with `SCALARS[n]` behind its colon.
const FIELD_NAME: u8 = 101;
const SCALARS: [&str; 4] = ["1", "true", "false", "null"];
const NONE: u8 = 255;

// Where the record stands: by itself, as a member of an outer record, serialized once into a
// string of an outer record (first or last member), or serialized twice. `plain` is the
// sentence alone, in no record.
const PLACES: [&str; 6] = ["top", "inner", "ser1", "ser1-last", "ser2", "plain"];
const PLAIN: u8 = 5;
// `blank-close` is compact but for a blank ahead of each closing bracket.
const STYLES: [&str; 5] = ["compact", "spaced", "padded", "pretty", "blank-close"];

#[derive(Clone, Copy)]
struct Field {
    lead: u8,
    name: u8,
    sep: u8,
    wrap: u8,
    tail: u8,
}

#[derive(Clone, Copy)]
struct Spec {
    place: u8,
    array: bool,
    style: u8,
    members: [u8; 3],
    field: Field,
}

impl Spec {
    /// `NONE`, `FIELD`, or `FIELD_NAME + n`: how the record holds the field's sentence.
    fn role(self) -> u8 {
        self.members
            .into_iter()
            .find(|&member| (FIELD..NONE).contains(&member))
            .unwrap_or(NONE)
    }
}

/// What the grammar builds, and what the output is compared against.
enum Doc {
    Text {
        raw: String,
        planted: bool,
    },
    Number,
    /// A member of an object under the field's sentence as its name.
    Named {
        name: String,
        scalar: &'static str,
    },
    Object(Vec<Doc>),
    Array(Vec<Doc>),
    /// A record written into a string of its own.
    Serialized(Box<Doc>),
}

fn field_text(field: Field, value: &str) -> String {
    let lead = LEADS[field.lead as usize];
    let name = NAMES[field.name as usize];
    let sep = SEPS[field.sep as usize];
    let tail = TAILS[field.tail as usize];
    match WRAPS[field.wrap as usize] {
        "bare" => format!("{lead}{name}{sep}{value}{tail}"),
        "single" => format!("{lead}{name}{sep}'{value}'{tail}"),
        "double" => format!("{lead}{name}{sep}\"{value}\"{tail}"),
        "backquote" => format!("{lead}{name}{sep}`{value}`{tail}"),
        "paren" => format!("{lead}{name}{sep}({value}){tail}"),
        "sentence-double" => format!("{lead}\"{name}{sep}{value}\"{tail}"),
        "sentence-single" => format!("{lead}'{name}{sep}{value}'{tail}"),
        other => unreachable!("{other}"),
    }
}

fn document(spec: Spec, planted: &str, second: &str) -> Doc {
    let mut members: Vec<Doc> = spec
        .members
        .iter()
        .filter(|&&member| member != NONE)
        .map(|&member| match member {
            FIELD => Doc::Text {
                raw: field_text(spec.field, planted),
                planted: true,
            },
            NUMBER => Doc::Number,
            BARE_VALUE => Doc::Text {
                raw: second.to_owned(),
                planted: true,
            },
            named if named >= FIELD_NAME => Doc::Named {
                name: field_text(spec.field, planted),
                scalar: SCALARS[(named - FIELD_NAME) as usize],
            },
            other => Doc::Text {
                raw: BYSTANDERS[other as usize].to_owned(),
                planted: false,
            },
        })
        .collect();
    if spec.place == PLAIN {
        return members.remove(0);
    }
    let record = if spec.array {
        Doc::Array(members)
    } else {
        Doc::Object(members)
    };
    let serialized = |doc| Doc::Serialized(Box::new(doc));
    match PLACES[spec.place as usize] {
        "top" => record,
        "inner" => Doc::Object(vec![record, Doc::Number]),
        "ser1" => Doc::Object(vec![serialized(record), Doc::Number]),
        "ser1-last" => Doc::Object(vec![Doc::Number, serialized(record)]),
        "ser2" => Doc::Object(vec![
            serialized(Doc::Object(vec![serialized(record), Doc::Number])),
            Doc::Number,
        ]),
        other => unreachable!("{other}"),
    }
}

/// The names of the members that hold no field's sentence, by their place.
const KEYS: [&str; 3] = ["a", "b", "c"];

fn render(doc: &Doc, style: u8, out: &mut String) {
    let (open, between, colon, close) = match STYLES[style as usize] {
        "compact" => ("", ",", ":", ""),
        "spaced" => ("", ", ", ": ", ""),
        "padded" => (" ", ", ", ": ", " "),
        "pretty" => ("\n  ", ",\n  ", ": ", "\n"),
        "blank-close" => ("", ",", ":", " "),
        other => unreachable!("{other}"),
    };
    let quoted = |text: &str| serde_json::to_string(text).unwrap();
    let list = |members: &[Doc], brackets: [char; 2], keyed: bool, out: &mut String| {
        out.push(brackets[0]);
        out.push_str(open);
        for (at, member) in members.iter().enumerate() {
            if at > 0 {
                out.push_str(between);
            }
            match member {
                Doc::Named { name, scalar } => {
                    out.push_str(&quoted(name));
                    out.push_str(colon);
                    out.push_str(scalar);
                    continue;
                }
                _ if keyed => {
                    out.push_str(&quoted(KEYS[at]));
                    out.push_str(colon);
                }
                _ => {}
            }
            render(member, style, out);
        }
        out.push_str(close);
        out.push(brackets[1]);
    };
    match doc {
        Doc::Text { raw, .. } => out.push_str(&quoted(raw)),
        Doc::Number => out.push('1'),
        Doc::Named { .. } => unreachable!("a named member stands in an object"),
        Doc::Object(members) => list(members, ['{', '}'], true, out),
        Doc::Array(members) => list(members, ['[', ']'], false, out),
        Doc::Serialized(inner) => {
            let mut text = String::new();
            render(inner, style, &mut text);
            out.push_str(&quoted(&text));
        }
    }
}

// What a layout's output can show. The first two are F1, the next four F4.
const IN_CLEAR: u8 = 1;
const IN_PART: u8 = 2;
const UNPARSED: u8 = 4;
const RESHAPED: u8 = 8;
const BYSTANDER: u8 = 16;
/// A string with a planted value changed otherwise than by a mark in the value's place.
const MANGLED: u8 = 32;
/// The mark took letters or digits beside the value.
const OVERREACH: u8 = 64;
const FAULTS: [&str; 7] = [
    "in-clear",
    "in-part",
    "unparsed",
    "reshaped",
    "bystander",
    "mangled",
    "overreach",
];
const F1: u8 = IN_CLEAR | IN_PART;
const F4: u8 = UNPARSED | RESHAPED | BYSTANDER | MANGLED;

fn fault_names(faults: u8) -> String {
    let names: Vec<&str> = FAULTS
        .iter()
        .enumerate()
        .filter(|(bit, _)| faults & (1 << bit) != 0)
        .map(|(_, name)| *name)
        .collect();
    if names.is_empty() {
        "none".to_owned()
    } else {
        names.join("+")
    }
}

/// A string of the record against what the output holds in its place.
fn text_faults(raw: &str, planted: bool, got: &str, values: [&str; 2]) -> u8 {
    if got == raw {
        return 0;
    }
    if !planted {
        return BYSTANDER;
    }
    let (raw_bytes, got_bytes) = (raw.as_bytes(), got.as_bytes());
    let shorter = raw_bytes.len().min(got_bytes.len());
    let prefix = (0..shorter)
        .find(|&at| raw_bytes[at] != got_bytes[at])
        .unwrap_or(shorter);
    let suffix = (0..shorter - prefix)
        .find(|&at| raw_bytes[raw_bytes.len() - 1 - at] != got_bytes[got_bytes.len() - 1 - at])
        .unwrap_or(shorter - prefix);
    let removed = &raw_bytes[prefix..raw_bytes.len() - suffix];
    let inserted = &got_bytes[prefix..got_bytes.len() - suffix];
    let is_mark = inserted.first() == Some(&b'<')
        && inserted.last() == Some(&b'>')
        && inserted.windows(8).any(|window| window == b"REDACTED");
    if !is_mark {
        return MANGLED;
    }
    let mut rest = String::from_utf8_lossy(removed).into_owned();
    for value in values {
        rest = rest.replace(value, "");
    }
    if rest.bytes().any(|byte| byte.is_ascii_alphanumeric()) {
        OVERREACH
    } else {
        0
    }
}

fn doc_faults(doc: &Doc, got: &Value, values: [&str; 2]) -> u8 {
    match (doc, got) {
        (Doc::Text { raw, planted }, Value::String(got)) => text_faults(raw, *planted, got, values),
        (Doc::Number, Value::Number(number)) if number.as_u64() == Some(1) => 0,
        (Doc::Object(members), Value::Object(got)) => {
            if got.len() != members.len() {
                return RESHAPED;
            }
            let mut faults = 0;
            for (at, member) in members.iter().enumerate() {
                faults |= match member {
                    Doc::Named { name, scalar } => {
                        // The one name of the output that no other member bears.
                        let mut names = got.iter().filter(|(key, _)| !KEYS.contains(&key.as_str()));
                        match (names.next(), names.next()) {
                            (Some((key, value)), None)
                                if serde_json::from_str(scalar)
                                    .is_ok_and(|scalar: Value| *value == scalar) =>
                            {
                                text_faults(name, true, key, values)
                            }
                            _ => RESHAPED,
                        }
                    }
                    member => got
                        .get(KEYS[at])
                        .map_or(RESHAPED, |got| doc_faults(member, got, values)),
                };
            }
            faults
        }
        (Doc::Array(members), Value::Array(got)) => {
            if got.len() != members.len() {
                return RESHAPED;
            }
            members.iter().zip(got).fold(0, |faults, (member, got)| {
                faults | doc_faults(member, got, values)
            })
        }
        (Doc::Serialized(inner), Value::String(got)) => match serde_json::from_str::<Value>(got) {
            Ok(got) => doc_faults(inner, &got, values),
            Err(_) => UNPARSED,
        },
        _ => RESHAPED,
    }
}

/// One layout: its text, the output, and what the two oracles say of it.
fn run(spec: Spec, values: [&str; 2]) -> (String, String, u8) {
    let doc = document(spec, values[0], values[1]);
    let mut text = String::new();
    match &doc {
        Doc::Text { raw, .. } => text.push_str(raw),
        record => {
            render(record, spec.style, &mut text);
            assert!(serde_json::from_str::<Value>(&text).is_ok(), "{text}");
        }
    }
    let output = redact_durable_text(&text).text;
    let mut faults = match &doc {
        Doc::Text { raw, planted } => text_faults(raw, *planted, &output, values),
        record => match serde_json::from_str::<Value>(&output) {
            Ok(got) => doc_faults(record, &got, values),
            Err(_) => UNPARSED,
        },
    };
    if spec.role() != NONE {
        let planted = values[0];
        if output.contains(planted) {
            faults |= IN_CLEAR;
        } else if (0..=planted.len() - 8).any(|at| output.contains(&planted[at..at + 8])) {
            faults |= IN_PART;
        }
    }
    (text, output, faults)
}

/// Every layout of the grammar: all of it, or the part a standing test can afford.
fn specs(whole: bool) -> Vec<Spec> {
    let (leads, names, most_members) = if whole { (2, 2, 3) } else { (1, 1, 2) };
    let mut fields = Vec::new();
    for lead in 0..leads {
        for name in 0..names {
            for sep in 0..SEPS.len() as u8 {
                for wrap in 0..WRAPS.len() as u8 {
                    for tail in 0..TAILS.len() as u8 {
                        fields.push(Field {
                            lead,
                            name,
                            sep,
                            wrap,
                            tail,
                        });
                    }
                }
            }
        }
    }
    let options: Vec<u8> = (0..BYSTANDERS.len() as u8)
        .chain(FIELD..FIELD_NAME + SCALARS.len() as u8)
        .collect();
    let mut specs = Vec::new();
    for count in 1..=most_members {
        for code in 0..options.len().pow(count as u32) {
            let mut members = [NONE; 3];
            let mut rest = code;
            for member in members.iter_mut().take(count) {
                *member = options[rest % options.len()];
                rest /= options.len();
            }
            let sentences = members
                .iter()
                .filter(|&&member| (FIELD..NONE).contains(&member))
                .count();
            if sentences > 1 {
                continue;
            }
            let named = members
                .iter()
                .any(|&member| (FIELD_NAME..NONE).contains(&member));
            let no_field = [fields[0]];
            let these: &[Field] = if sentences == 1 { &fields } else { &no_field };
            for &field in these {
                let spec = |place, array, style| Spec {
                    place,
                    array,
                    style,
                    members,
                    field,
                };
                if count == 1 && members[0] != NUMBER && !named {
                    specs.push(spec(PLAIN, false, 0));
                }
                for place in 0..PLAIN {
                    for array in [false, true] {
                        // A member's name stands in an object alone.
                        if array && named {
                            continue;
                        }
                        for style in 0..STYLES.len() as u8 {
                            specs.push(spec(place, array, style));
                        }
                    }
                }
            }
        }
    }
    specs
}

/// The layouts that fail alike, by where the record stands and what surrounds the value.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Class {
    faults: u8,
    place: u8,
    array: bool,
    style: u8,
    role: u8,
    sep: u8,
    wrap: u8,
    tail: u8,
    /// The members, for a class of F4 alone: the finer table of the report.
    members: Option<[u8; 3]>,
}

#[derive(Default)]
struct Tally {
    layouts: usize,
    with_field: usize,
    records: usize,
    f1: usize,
    f4: usize,
    by_fault: [usize; FAULTS.len()],
    /// Count and shortest text, with its output, of each class.
    classes: HashMap<Class, (usize, String, String)>,
}

impl Tally {
    fn add(&mut self, spec: Spec, faults: u8, text: &str, output: &str) {
        self.layouts += 1;
        self.with_field += usize::from(spec.role() != NONE);
        self.records += usize::from(spec.place != PLAIN);
        self.f1 += usize::from(faults & F1 != 0);
        self.f4 += usize::from(faults & F4 != 0);
        for (bit, count) in self.by_fault.iter_mut().enumerate() {
            *count += usize::from(faults & (1 << bit) != 0);
        }
        let coarse = Class {
            faults,
            place: spec.place,
            array: spec.array,
            style: spec.style,
            role: spec.role(),
            sep: spec.field.sep,
            wrap: spec.field.wrap,
            tail: spec.field.tail,
            members: None,
        };
        let fine = (faults & F4 != 0).then_some(Class {
            members: Some(spec.members),
            ..coarse
        });
        for class in [Some(coarse), fine].into_iter().flatten() {
            self.note(class, 1, text, output);
        }
    }

    fn note(&mut self, class: Class, count: usize, text: &str, output: &str) {
        let entry = self
            .classes
            .entry(class)
            .or_insert_with(|| (0, text.to_owned(), output.to_owned()));
        entry.0 += count;
        if (text.len(), text) < (entry.1.len(), entry.1.as_str()) {
            entry.1 = text.to_owned();
            entry.2 = output.to_owned();
        }
    }

    fn merge(&mut self, other: Tally) {
        self.layouts += other.layouts;
        self.with_field += other.with_field;
        self.records += other.records;
        self.f1 += other.f1;
        self.f4 += other.f4;
        for (count, more) in self.by_fault.iter_mut().zip(other.by_fault) {
            *count += more;
        }
        for (class, (count, text, output)) in other.classes {
            self.note(class, count, &text, &output);
        }
    }
}

fn census(specs: &[Spec]) -> Tally {
    let length = std::env::var("FIELD_LAYOUTS_VALUE_BYTES")
        .ok()
        .and_then(|bytes| bytes.parse().ok())
        .unwrap_or(12);
    let (planted, second) = (generated(1, length), generated(2, length));
    assert!(!planted.contains(&second) && !second.contains(&planted));
    let values = [planted.as_str(), second.as_str()];
    let next = AtomicUsize::new(0);
    let workers = std::thread::available_parallelism().map_or(1, usize::from);
    let mut whole = Tally::default();
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..workers)
            .map(|_| {
                scope.spawn(|| {
                    let mut tally = Tally::default();
                    loop {
                        let start = next.fetch_add(1024, Ordering::Relaxed);
                        if start >= specs.len() {
                            return tally;
                        }
                        for &spec in &specs[start..specs.len().min(start + 1024)] {
                            let (text, output, faults) = run(spec, values);
                            tally.add(spec, faults, &text, &output);
                        }
                    }
                })
            })
            .collect();
        for handle in handles {
            whole.merge(handle.join().unwrap());
        }
    });
    whole
}

fn role_name(role: u8) -> String {
    match role {
        NONE => "-".to_owned(),
        FIELD => "string".to_owned(),
        named => format!("name:{}", SCALARS[(named - FIELD_NAME) as usize]),
    }
}

fn member_names(members: [u8; 3]) -> String {
    let names: Vec<String> = members
        .iter()
        .filter(|&&member| member != NONE)
        .map(|&member| match member {
            NUMBER => "number".to_owned(),
            BARE_VALUE => "value".to_owned(),
            2 => "apostrophe".to_owned(),
            3 => "name-in-single".to_owned(),
            4 => "name-in-double".to_owned(),
            6 => "double-inside".to_owned(),
            field if field >= FIELD => format!("FIELD-{}", role_name(field)),
            _ => "words".to_owned(),
        })
        .collect();
    names.join(",")
}

/// One line a class, tab-separated: table, faults, place, container, style, role, separator,
/// wrap, tail, members, count, shortest text, its output.
fn report(tally: &Tally) -> String {
    let mut classes: Vec<_> = tally.classes.iter().collect();
    classes.sort();
    let mut lines = String::new();
    for (class, (count, text, output)) in classes {
        let of_field = |part: String| {
            if class.role == NONE {
                "-".to_owned()
            } else {
                part
            }
        };
        lines.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{count}\t{text:?}\t{output:?}\n",
            if class.members.is_some() {
                "fine"
            } else {
                "coarse"
            },
            fault_names(class.faults),
            PLACES[class.place as usize],
            if class.array { "array" } else { "object" },
            STYLES[class.style as usize],
            role_name(class.role),
            of_field(format!("{:?}", SEPS[class.sep as usize])),
            of_field(WRAPS[class.wrap as usize].to_owned()),
            of_field(format!("{:?}", TAILS[class.tail as usize])),
            class.members.map_or_else(|| "-".to_owned(), member_names),
        ));
    }
    lines
}

fn summary(tally: &Tally, seconds: f64) -> String {
    let faults: Vec<String> = FAULTS
        .iter()
        .zip(tally.by_fault)
        .map(|(name, count)| format!("{name} {count}"))
        .collect();
    format!(
        "layouts {} in {seconds:.1} s; F1 fails {} of {} with a field; F4 fails {} of {} records; {}",
        tally.layouts,
        tally.f1,
        tally.with_field,
        tally.f4,
        tally.records,
        faults.join(", ")
    )
}

/// Words behind the value put it mid-line in every layout, whatever the record around it: the
/// value is replaced where it is bare or in quotes, and no record loses a quote or a member.
/// A clause that takes a quoted section with the closing quote of the string around it, or
/// that lets an apostrophe behind a quoted name run over the members of a record, fails here.
#[test]
fn a_value_that_words_follow_is_replaced_and_its_record_stays_whole() {
    let specs: Vec<Spec> = specs(false)
        .into_iter()
        .filter(|spec| {
            spec.role() == NONE
                || (WORDS_FOLLOW.contains(&spec.field.tail)
                    && SEPS[spec.field.sep as usize] == ": ")
        })
        .collect();
    let started = Instant::now();
    let tally = census(&specs);
    println!("{}", summary(&tally, started.elapsed().as_secs_f64()));
    let replaced = |wrap: u8| !matches!(WRAPS[wrap as usize], "backquote" | "paren");
    let failing = tally
        .classes
        .keys()
        .any(|class| class.faults & F4 != 0 || (class.faults & F1 != 0 && replaced(class.wrap)));
    let lines: String = report(&tally)
        .lines()
        .filter(|line| !line.starts_with("coarse\tnone\t") && !line.contains("\tbackquote\t"))
        .filter(|line| !line.contains("\tparen\t"))
        .take(12)
        .map(|line| format!("{line}\n"))
        .collect();
    assert!(!failing, "the first classes that fail:\n{lines}");
}

#[test]
#[ignore = "the census of the whole grammar; run it with --ignored --nocapture"]
fn census_of_every_layout_of_the_grammar() {
    let started = Instant::now();
    let tally = census(&specs(true));
    println!("{}", summary(&tally, started.elapsed().as_secs_f64()));
    if let Ok(path) = std::env::var("FIELD_LAYOUTS_REPORT") {
        std::fs::write(path, report(&tally)).unwrap();
    }
}
