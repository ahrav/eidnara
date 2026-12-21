//! Prototype: which terms of a query a row holds, and each term's weight among the rows one scan ranked.
//!
//! A term that few of the ranked rows hold tells a wanted row from the others; a term that most of them hold, as
//! `the` or `of`, tells nothing. A search engine and a database's full-text ranking weigh a term by its inverse
//! document frequency for that reason. Find's scan reads every row it ranks, so it counts the rows that hold each
//! term as it goes and needs no index: the weights are a function of the rows ranked and the query alone, in whole
//! numbers, so equal rows ranked and an equal query give equal weights on every machine.

/// The terms of a query that one row holds: bit `t % 64` of word `t / 64` is set where the row holds term `t`.
pub(crate) type Held = Box<[u64]>;

/// Marks in `held`, one word for each 64 of `terms`, the terms among `terms`, the `query_terms` of a query, that the
/// lowered `text` contains, and no other: the terms that the contract crate's `matched_terms` counts.
pub(crate) fn hold(terms: &[String], text: &str, held: &mut [u64]) {
    let text = text.to_lowercase();
    held.fill(0);
    for (position, term) in terms.iter().enumerate() {
        if text.contains(term.as_str()) {
            held[position / 64] |= 1 << (position % 64);
        }
    }
}

/// The positions of the terms `held` names, ascending: each word's set bits, lowest first.
fn positions(held: &[u64]) -> impl Iterator<Item = usize> {
    held.iter().enumerate().flat_map(|(word, &bits)| {
        let rest = |bits: &u64| Some(bits & (bits - 1)).filter(|&rest| rest != 0);
        std::iter::successors(Some(bits).filter(|&bits| bits != 0), rest)
            .map(move |bits| word * 64 + bits.trailing_zeros() as usize)
    })
}

/// What one scan counts for its weights: the rows it ranked, and for each term the rows among them that hold it.
pub(crate) struct Counts {
    rows: u64,
    holders: Vec<u64>,
}

impl Counts {
    /// The counts of a scan that has ranked no row yet, for a query of `terms` terms.
    pub(crate) fn of(terms: usize) -> Self {
        Self {
            rows: 0,
            holders: vec![0; terms],
        }
    }

    /// Counts one ranked row, which holds the terms `held` names; a row that holds no term counts as a row.
    pub(crate) fn count(&mut self, held: &[u64]) {
        self.rows += 1;
        for position in positions(held) {
            self.holders[position] += 1;
        }
    }

    /// The weight of each term: one more than the whole number of times its holders double before they pass the
    /// rows ranked, `1 + floor(log2(rows / holders))` with the quotient cut to a whole number. A term that more
    /// than half of the rows hold weighs 1, one that more than a quarter and at most half hold weighs 2, and a term
    /// that one row of 131,072 holds weighs 18. A row counts once for each term it holds, so a term's holders never
    /// pass the rows and the quotient is at least 1. A term no row holds weighs nothing, and no row's weight
    /// counts it.
    pub(crate) fn weights(&self) -> Vec<u64> {
        self.holders
            .iter()
            .map(|&holders| match self.rows.checked_div(holders) {
                Some(share) => 1 + u64::from(share.ilog2()),
                None => 0,
            })
            .collect()
    }
}

/// The weight of a row that holds the terms `held` names: the sum of their `weights`. A row that holds a term
/// weighs at least 1, and a row that holds every term another holds weighs no less than it.
pub(crate) fn weight(weights: &[u64], held: &[u64]) -> u64 {
    positions(held).map(|position| weights[position]).sum()
}

#[cfg(test)]
#[path = "weigh_tests.rs"]
mod tests;
