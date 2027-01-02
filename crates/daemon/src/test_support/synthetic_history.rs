//! Synthetic session histories seeded straight into a real SQLite `MemoryStore`.
//!
//! A row's content, importance, and legacy flag are functions of its distance from the
//! newest row, so two sessions of different lengths share an identical newest region and a
//! fold read over either visits the same rows. Ranges and sequences still grow with the
//! absolute position, as the store requires.

use memory_store::{Claim, HistorySummarizerPhase, MemoryStore, StoredHistorySegment};

use crate::history_summarizer_citations::CLAIMS_PER_SEGMENT;

/// How often a synthetic session's user corrects an earlier value. Every claim names one of
/// `CLAIM_KEYS` keys, so a later claim supersedes an earlier one with the same key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClaimRegime {
    None,
    /// One correction per three messages, at most eight claims per row.
    EveryThirdMessage,
    /// One correction per two hundred messages (0.5%).
    HalfPercent,
}

/// Keys a synthetic claim can name, so claims of one key recur across rows.
const CLAIM_KEYS: u64 = 64;

/// Shape of one synthetic session.
#[derive(Debug, Clone)]
pub struct SyntheticHistory {
    /// Stored history_segment count, `H`.
    pub segments: usize,
    /// Distances from the newest row (1 = newest) that hold legacy rows.
    pub legacy_from_newest: Vec<usize>,
    pub seed: u64,
    /// Messages each row covers, so the session holds `span x H` messages.
    pub span: i64,
    pub claims: ClaimRegime,
}

impl SyntheticHistory {
    /// `segments` rows with legacy rows inside the newest pressure window, just past it,
    /// and older than the largest renderable index (2,484), where the session is long enough.
    pub fn mixed(segments: usize) -> Self {
        Self {
            segments,
            legacy_from_newest: [3, 120, 400, 2_600, 2_900]
                .into_iter()
                .filter(|distance| *distance <= segments)
                .collect(),
            seed: 0x5EED_0826,
            span: 2,
            claims: ClaimRegime::None,
        }
    }

    /// Rows covering `span` messages each, with claims under `claims`.
    pub fn with_claims(mut self, span: i64, claims: ClaimRegime) -> Self {
        self.span = span;
        self.claims = claims;
        self
    }

    /// The claims of the non-legacy row at `distance` from the newest, anchored on its `p1`.
    /// They are a function of the distance alone, like the rest of the row.
    fn claims_at(&self, distance: usize, end: i64, p1: &str) -> Vec<Claim> {
        // A correction falls on every multiple of `period`, counting messages back from the
        // newest; a row carries the corrections inside its span, at most the per-row cap.
        let period = match self.claims {
            ClaimRegime::None => return Vec::new(),
            ClaimRegime::EveryThirdMessage => 3,
            ClaimRegime::HalfPercent => 200,
        };
        let corrections_through = |d: i64| d * self.span / period;
        let count = (corrections_through(distance as i64)
            - corrections_through(distance as i64 - 1))
        .min(CLAIMS_PER_SEGMENT as i64) as u64;
        let anchor = p1.split(' ').next().map(str::to_string);
        (0..count)
            .map(|i| {
                let key = (distance as u64)
                    .wrapping_mul(0x9E37_79B9)
                    .wrapping_add(i.wrapping_mul(0x85EB_CA6B))
                    % CLAIM_KEYS;
                Claim {
                    key: format!("synthetic.k{key}"),
                    value: format!("v{distance}-{i}"),
                    ordinal: end,
                    anchor: anchor.clone(),
                    said: None,
                }
            })
            .collect()
    }

    /// Legacy row count, `L`.
    pub fn legacy_count(&self) -> usize {
        self.legacy_from_newest.len()
    }

    /// The row at 1-based `sequence`, oldest first.
    pub fn segment(&self, sequence: usize) -> StoredHistorySegment {
        assert!((1..=self.segments).contains(&sequence));
        let distance = self.segments + 1 - sequence;
        let mut rng = Rng::new(self.seed ^ (distance as u64).wrapping_mul(0x9E37_79B9));
        let end = self.span * sequence as i64;
        let words = |rng: &mut Rng, n: u64| {
            let count = 3 + rng.next() % n;
            (0..count)
                .map(|_| *rng.pick(&["fold", "cache", "segment", "decay", "tier", "budget"]))
                .collect::<Vec<_>>()
                .join(" ")
        };
        let title = format!("segment {distance} {}", words(&mut rng, 4));
        let base = StoredHistorySegment {
            sequence: sequence as i64,
            start_message: end - self.span + 1,
            end_message: end,
            start_message_id: format!("m{}#0", end - self.span + 1),
            end_message_id: format!("m{end}#0"),
            title,
            created_at: sequence as i64,
            ..Default::default()
        };
        if self.legacy_from_newest.contains(&distance) {
            let body = words(&mut rng, 40);
            return StoredHistorySegment {
                content: if distance.is_multiple_of(2) {
                    format!("U: {body}\nA: {body}")
                } else {
                    body
                },
                legacy: 1,
                ..base
            };
        }
        // The extremes sit inside the newest pressure window so pressure depends on them.
        let importance = match distance {
            5 | 180 => 100,
            7 | 240 => 1,
            _ => *rng.pick(&[1, 10, 30, 50, 50, 50, 75, 90, 100]),
        };
        let p1 = words(&mut rng, 60);
        StoredHistorySegment {
            claims: self.claims_at(distance, end, &p1),
            content: p1.clone(),
            p1: Some(p1),
            p2: Some(words(&mut rng, 25)),
            p3: Some(words(&mut rng, 8)),
            p4: (!distance.is_multiple_of(5)).then(|| words(&mut rng, 3)),
            importance,
            ..base
        }
    }

    /// Every row, oldest first.
    pub fn rows(&self) -> Vec<StoredHistorySegment> {
        (1..=self.segments)
            .map(|sequence| self.segment(sequence))
            .collect()
    }

    /// Inserts every row into `session_id` in one fenced transaction.
    pub fn seed(&self, store: &MemoryStore, session_id: &str) {
        store
            .with_fenced_conn_for_test(|tx| {
                let mut insert = tx.prepare_cached(
                    "INSERT INTO history_segments
                       (session_id, sequence, start_message, end_message, start_message_id,
                        end_message_id, start_date, end_date, title, content, p1, p2, p3, p4,
                        importance, episode_type, legacy, created_at, claims)
                     VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19)",
                )?;
                for sequence in 1..=self.segments {
                    let c = self.segment(sequence);
                    insert.execute(rusqlite::params![
                        session_id,
                        c.sequence,
                        c.start_message,
                        c.end_message,
                        c.start_message_id,
                        c.end_message_id,
                        c.start_date,
                        c.end_date,
                        c.title,
                        c.content,
                        c.p1,
                        c.p2,
                        c.p3,
                        c.p4,
                        c.importance,
                        c.episode_type,
                        c.legacy,
                        c.created_at,
                        serde_json::to_string(&c.claims).expect("claims serialize"),
                    ])?;
                }
                Ok(())
            })
            .expect("seed synthetic history");
    }
}

/// Writes `count` rows into each of `temporal_marks`, `user_hints`, and `channel1_appends`
/// under block ids `overlay-{n}#0`, none of which a synthetic window carries.
pub fn seed_overlays(store: &MemoryStore, session_id: &str, count: usize) {
    store
        .with_fenced_conn_for_test(|tx| {
            for (table, text) in [
                ("temporal_marks", "marker_text, created_at"),
                ("user_hints", "hint_text, created_at"),
                ("channel1_appends", "reminder_text, fired_at_ms"),
            ] {
                let mut insert = tx.prepare(&format!(
                    "INSERT INTO {table} (session_id, block_id, {text}) VALUES (?1, ?2, ?3, ?4)"
                ))?;
                for n in 0..count {
                    insert.execute(rusqlite::params![
                        session_id,
                        format!("overlay-{n}#0"),
                        format!("{table} {n}"),
                        n as i64,
                    ])?;
                }
            }
            Ok(())
        })
        .expect("seed overlays");
}

/// Commits session metadata with a history_summarizer firing awaiting its producer.
pub fn seed_active_summarizer(store: &MemoryStore, session_id: &str) {
    let loaded = store.load(session_id).expect("load");
    let mut meta = loaded.meta.clone();
    meta.initialized = true;
    meta.history_summarizer.state = HistorySummarizerPhase::AwaitingProducer;
    meta.history_summarizer.firing_seq = 1;
    meta.history_summarizer.producer_run_id = Some("synthetic-run".to_string());
    meta.history_summarizer
        .history_segment_set_generation
        .max_sequence = store
        .max_history_segment_seq(session_id)
        .expect("max sequence");
    store
        .commit(session_id, loaded.row_version, &loaded.core, &meta)
        .expect("commit active summarizer");
}

/// Deterministic xorshift64* generator for synthetic row content.
///
/// This generator is reproducible, not cryptographically secure.
struct Rng(u64);

impl Rng {
    /// Creates a generator, mapping seed zero to one to avoid the absorbing state.
    fn new(seed: u64) -> Self {
        Self(seed.max(1))
    }

    /// Advances the generator and returns the next 64-bit value.
    fn next(&mut self) -> u64 {
        // xorshift64* — deterministic, dependency-free.
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Selects one item with modulo reduction.
    ///
    /// # Panics
    ///
    /// Panics when `items` is empty.
    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[(self.next() as usize) % items.len()]
    }
}
