//! Outside seat h475 (explore, fields), for the source's statement O4.1; a prototype on the seat's own branch.
//!
//! The law that lets a host rank a set of its own records that one request cannot carry, held against a provider
//! through this crate's interface: over a set that fits one request, a Find of the whole set and Finds over its parts,
//! whose results are the next Find's candidates, answer the same sources, keys and revisions in the same order, alone
//! and beside the workspace's memory. No order is fixed and no oracle is asked, so a provider that ranks by a score of
//! its own passes, as long as the order of two candidates does not depend on what else the request carries. A part's
//! results go on in the order the host holds them, so the order of sending two candidates is the same in every Find.
//!
//! The scripted provider runs the lane here. The daemon crate's `portable_build` tests include this file and run
//! [`parts_from_the_whole`] on a real build.

use portable_conformance::{
    CaseResult, Memory, Provider, ScriptedProvider, Sent, Statement, run_dir,
};
use portable_contract::{
    BindBody, BindRequest, Candidate, Coverage, FindBody, FindRequest, Freshness, MemoryContent,
};

const GATEWAY: &str = "g";
const WORKSPACE: &str = "ws-parts";
const HOSTED: &str = "host_records";
const LIMIT: u32 = 32;

/// One place of an answer: the source, the key and the revision.
type Hit = (String, String, u64);

/// SplitMix64: the draws of one seed are the same on every run.
struct Draw(u64);

impl Draw {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, bound: usize) -> usize {
        usize::try_from(self.next() % bound as u64).expect("a small draw")
    }

    /// A word of `words`, the early ones far more often than the late ones, so that many records hold equally many
    /// words of a query and their order is the provider's tie.
    fn word<'w>(&mut self, words: &'w [String]) -> &'w str {
        let unit = self.below(1 << 20) as f64 / f64::from(1 << 20);
        &words[(unit * unit * unit * words.len() as f64) as usize]
    }

    fn text(&mut self, words: &[String], most: usize) -> String {
        let text: Vec<&str> = (0..3 + self.below(most))
            .map(|_| self.word(words))
            .collect();
        text.join(" ")
    }
}

/// 343 made-up words of six lower-case ASCII letters, none inside another.
fn vocabulary() -> Vec<String> {
    let syllables = ["ba", "ce", "di", "fo", "gu", "ka", "le"];
    let mut words = Vec::new();
    for first in syllables {
        for second in syllables {
            for third in syllables {
                words.push(format!("{first}{second}{third}"));
            }
        }
    }
    words
}

fn sent<T>(request: T) -> Sent<T> {
    let extra = serde_json::Map::new();
    Sent { request, extra }
}

/// One Find of `candidates` over `sources`: the places of its answer. Each source reports `complete` and `current`.
fn find<P: Provider>(
    provider: &mut P,
    handle: &str,
    sources: &[&str],
    query: &str,
    candidates: &[Candidate],
) -> Vec<Hit> {
    let request = FindRequest {
        request_id: "f".to_owned(),
        handle: handle.to_owned(),
        query: query.to_owned(),
        sources: sources.iter().map(|source| (*source).to_owned()).collect(),
        limit: LIMIT,
        deadline_ms: 5000,
        candidates: Some(candidates.to_vec()),
    };
    let answer = provider.find(GATEWAY, &sent(request));
    let FindBody::Found { results, sources } = answer.expect("the provider answers").body else {
        panic!("a Find was refused");
    };
    let whole = Coverage::Complete {
        freshness: Freshness::Current,
    };
    assert!(
        sources.iter().all(|report| report.coverage == whole),
        "{sources:?}"
    );
    let place =
        |result: portable_contract::FindResult| (result.source, result.key, result.revision);
    results.into_iter().map(place).collect()
}

/// The answer over `set` in parts of at most `part` candidates: each part is ranked by a Find of the host's records
/// alone, the candidates that were answered stay, in the order the host holds them, and the round that fits one part
/// is asked over `sources`. A part holds at least twice the limit, so each round is shorter than the one before.
fn in_parts<P: Provider>(
    provider: &mut P,
    handle: &str,
    sources: &[&str],
    query: &str,
    set: &[Candidate],
    part: usize,
) -> Vec<Hit> {
    let mut round = set.to_vec();
    while round.len() > part {
        let mut stay = Vec::new();
        for batch in round.chunks(part) {
            let won = find(provider, handle, &[HOSTED], query, batch);
            let answered =
                |candidate: &&Candidate| won.iter().any(|(_, key, _)| *key == candidate.key);
            stay.extend(batch.iter().filter(answered).cloned());
        }
        round = stay;
    }
    find(provider, handle, sources, query, &round)
}

/// Runs the lane on `provider`, over a store of its own with 24 memories: the cases it ran, and those in which the
/// answer in parts of 100 was not the answer of the one Find. A case is one drawn query of one to five words over one
/// drawn set of 300 or of 1,000 candidates, alone or beside the workspace's memory.
///
/// # Panics
///
/// Where the provider fails a call, refuses the Bind or a Find, or reports a source short of `complete` and `current`.
pub fn parts_from_the_whole<P: Provider>(provider: &mut P) -> (u64, u64) {
    let (words, mut draw) = (vocabulary(), Draw(475));
    provider.open(None).expect("a store opens");
    let stated = Statement::workspace(WORKSPACE);
    provider.seed(&stated).expect("the workspace is stated");
    for _ in 0..24 {
        let memory = Memory {
            content: MemoryContent {
                category: "FACT".to_owned(),
                summary: draw.text(&words, 4),
                rationale: String::new(),
            },
            writer: "assistant".to_owned(),
            lineage: "test".to_owned(),
            author: None,
            own: false,
        };
        let put = Statement::Put {
            workspace: WORKSPACE.to_owned(),
            memory,
        };
        provider.seed(&put).expect("the memory is seeded");
    }
    let bind = BindRequest {
        request_id: "b".to_owned(),
        versions: vec![1],
        workspace: WORKSPACE.to_owned(),
        principal: "p".to_owned(),
        host_session: "s".to_owned(),
        sources: vec!["memory".to_owned(), HOSTED.to_owned()],
        operations: vec!["find".to_owned()],
        directory: None,
        existing_project: false,
    };
    let bound = provider.bind(GATEWAY, &sent(bind));
    let BindBody::Bound { handle, .. } = bound.expect("the provider answers").body else {
        panic!("the Bind was refused");
    };
    let (mut cases, mut differ) = (0, 0);
    for count in [300, 1000] {
        let set: Vec<Candidate> = (0..count)
            .map(|at| Candidate {
                source: HOSTED.to_owned(),
                key: format!("{:012x}-{at}", draw.next() >> 16),
                revision: draw.next() >> 12,
                fields: (0..=draw.below(3)).map(|_| draw.text(&words, 8)).collect(),
            })
            .collect();
        for _ in 0..24 {
            let mut terms: Vec<&str> = Vec::new();
            for _ in 0..=draw.below(5) {
                let among = [words.len(), words.len() / 10][draw.below(2)];
                terms.push(&words[draw.below(among)]);
            }
            let query = terms.join(" ");
            for sources in [&[HOSTED][..], &["memory", HOSTED][..]] {
                let whole = find(provider, &handle, sources, &query, &set);
                let parts = in_parts(provider, &handle, sources, &query, &set, 100);
                cases += 1;
                differ += u64::from(parts != whole);
            }
        }
    }
    provider.close(GATEWAY).expect("the gateway closes");
    (cases, differ)
}

#[test]
fn the_scripted_provider_answers_a_set_in_parts_as_it_answers_it_whole() {
    let mut provider = ScriptedProvider::new();
    assert_eq!(parts_from_the_whole(&mut provider), (96, 0));
}

/// The seat's case files, which no file of the release holds: `host-records-beside-another-principals-own.json` is
/// `host-records-beside-hidden.json` with the hidden record made another principal's own under version 2, so a build
/// that serves no caution and no hide runs it. Its last step is the control: the record's author is answered it first.
#[must_use]
pub fn cases_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../outside-h475/cases")
}

/// Runs the seat's case files on `provider` and holds each to a pass.
///
/// # Panics
///
/// Where a file does not load, none is run, or a case does not pass.
pub fn passes_the_seats_cases(provider: &mut dyn Provider) {
    let report = run_dir(provider, &cases_dir(), "outside-h475").expect("the case files load");
    assert!(!report.cases.is_empty());
    for case in &report.cases {
        assert_eq!(case.result, CaseResult::Pass, "{}", case.name);
    }
}

#[test]
fn another_principals_own_record_takes_no_place_among_the_hosts_records_on_the_scripted_provider() {
    passes_the_seats_cases(&mut ScriptedProvider::both_versions());
}
