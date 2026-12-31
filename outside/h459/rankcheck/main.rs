// Outside seat h459: ranks five records for a query with `portable_contract::rank`, as a host could with no gateway.
use portable_contract::{RankEntry, rank};

fn main() {
    let records = [
        ("tide-table", "the harbor tide turns at nine"),
        ("crane-rota", "the harbor crane is serviced on friday"),
        ("canteen", "the canteen serves soup"),
        ("berth-0002", "the harbor crane at berth 2"),
        ("berth-0001", "the harbor crane at berth 1"),
    ];
    let entries: Vec<RankEntry<'_>> = records
        .iter()
        .map(|(key, text)| RankEntry { text, recency: 0, id: key.as_bytes() })
        .collect();
    for position in rank("harbor crane", 32, &entries) {
        println!("{}", records[position].0);
    }
}
