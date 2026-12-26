// What the contract crate's decoding makes of each row of the differential (rows.tsv, written by gen.ts).
#[test]
fn the_crates_reading_of_each_row() {
    use portable_contract::{BindAnswer, FindAnswer, ReadAnswer, decode_answer, decode_request};

    let rows = std::fs::read(std::env::var("ROWS").expect("ROWS names rows.tsv")).unwrap();
    let mut out = String::new();
    for row in rows.split(|b| *b == b'\n') {
        if row.is_empty() {
            continue;
        }
        let mut parts = row.splitn(3, |b| *b == b'\t');
        let kind = std::str::from_utf8(parts.next().unwrap()).unwrap();
        let name = std::str::from_utf8(parts.next().unwrap()).unwrap();
        let line = parts.next().unwrap();
        let json = |v: Option<String>| v.unwrap_or_else(|| "undecodable".to_owned());
        let got = match kind {
            "bind" => json(decode_answer::<BindAnswer>(line).map(|a| serde_json::to_string(&a).unwrap_or_else(|_| format!("debug {a:?}")))),
            "find" => json(decode_answer::<FindAnswer>(line).map(|a| serde_json::to_string(&a).unwrap_or_else(|_| format!("debug {a:?}")))),
            "read" => json(decode_answer::<ReadAnswer>(line).map(|a| serde_json::to_string(&a).unwrap_or_else(|_| format!("debug {a:?}")))),
            "request" => match decode_request(line) {
                Ok(request) => format!("ok {}", serde_json::to_string(&request).unwrap()),
                Err(malformed) => format!("malformed {malformed:?}"),
            },
            other => panic!("no kind {other}"),
        };
        out.push_str(&format!("{kind}\t{name}\t{got}\n"));
    }
    std::fs::write(std::env::var("OUT").expect("OUT names the output"), out).unwrap();
}
