// Seat h197: the one source file of a scratch crate outside the tree (`unicode-normalization = "=0.1.25"`, edition 2024, release build).
//! Seat h197: what comparing under NFC would cost a row of a Find, beside what the reference does today.
//! Today (`lowered_for` of crates/portable-contract/src/rank.rs): a text of ASCII is lowered by bytes; any other is
//! lowered by `str::to_lowercase` (or by bytes where the terms are ASCII and the text holds neither U+0130 nor U+212A).
//! Measured: for each kind of row, nanoseconds a row for (a) today's whole lowering, (b) today's ASCII-terms path,
//! (c) a quick check that the text is NFC already, then (a), (d) NFC composed, then lowered, whatever the text.
use std::hint::black_box;
use std::time::Instant;
use unicode_normalization::{IsNormalized, UnicodeNormalization, is_nfc_quick};

fn time(name: &str, rows: &[String], work: impl Fn(&str) -> usize) -> f64 {
    let mut best = f64::MAX;
    let mut sum = 0usize;
    for _ in 0..7 {
        let start = Instant::now();
        for row in rows {
            sum = sum.wrapping_add(work(black_box(row)));
        }
        best = best.min(start.elapsed().as_secs_f64() * 1e9 / rows.len() as f64);
    }
    black_box(sum);
    println!("  {name}: {best:.0} ns a row");
    best
}

fn main() {
    let french = "User stated: Nomme chaque tâche planifiée d'après son créneau, comme « tâche-éclair », et garde le résumé à côté du fichier de référence.";
    let kinds: [(&str, String); 4] = [
        ("ASCII, 150 bytes", "User stated: Name every temporary file with the prefix zq17 and keep the changelog entry under eighty characters for each of the nightly release builds.".to_string()),
        ("French in NFC, 150 bytes", french.nfc().collect()),
        ("French in NFD, 163 bytes", french.nfd().collect()),
        ("Japanese, 150 bytes", "User stated: テストは必ず桜サーバーで実行して、結果を記録係へ報告してください。変更の前に必ず確認を取ること。".to_string()),
    ];
    for (name, text) in kinds {
        let rows: Vec<String> = (0..131_072).map(|index| format!("{text} {index}")).collect();
        println!("{name} ({} bytes with its number), 131,072 rows:", rows[0].len());
        let today = time("(a) to_lowercase", &rows, |row| row.to_lowercase().len());
        time("(b) ASCII terms: two scans and to_ascii_lowercase", &rows, |row| {
            if row.is_ascii() || (!row.contains('\u{130}') && !row.contains('\u{212A}')) {
                row.to_ascii_lowercase().len()
            } else {
                row.to_lowercase().len()
            }
        });
        let quick = time("(c) is_nfc_quick, then (a) or NFC and (a)", &rows, |row| {
            if row.is_ascii() || is_nfc_quick(row.chars()) == IsNormalized::Yes {
                row.to_lowercase().len()
            } else {
                row.nfc().collect::<String>().to_lowercase().len()
            }
        });
        let always = time("(d) NFC always, then (a)", &rows, |row| {
            if row.is_ascii() { row.to_lowercase().len() } else { row.nfc().collect::<String>().to_lowercase().len() }
        });
        println!("  a scan of 131,072 such rows: today {:.1} ms, with (c) {:.1} ms, with (d) {:.1} ms", today * 131_072.0 / 1e6, quick * 131_072.0 / 1e6, always * 131_072.0 / 1e6);
    }
}
