// Outside seat h404: a second session id whose 64-bit FNV-1a equals a given one's.
//
// The History Summarizer names its model session `eidnara-history_summarizer:<slug>:<fnv1a-64 of the session id>:<firing>`
// (`history_summarizer_producer_session_id`, crates/daemon/src/history_summarizer.rs). FNV-1a is no keyed hash and each
// of its steps can be undone (the multiplier is odd), so a string of a chosen form with the hash of a given string is
// found by meeting in the middle: 2^30 states forward from a prefix, 2^36 states backward from the target.
//
// Build: rustc -O -C target-cpu=native -o fnv-alias main.rs
// Run:   ./fnv-alias <session id> [threads]

use std::time::Instant;

const P: u64 = 0x100000001b3;
const OFFSET: u64 = 0xcbf29ce484222325;
const ALPHA: &[u8; 64] = b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ-_";
const PREFIX: &[u8] = b"s-";
/// The table: 2^31 slots of eight bytes in 128 parts, each probed inside itself.
const PART_BITS: u32 = 7;
const SLOT_BITS: u32 = 24;

fn fnv(text: &[u8]) -> u64 {
    text.iter()
        .fold(OFFSET, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(P))
}

/// The inverse of the odd `a` modulo 2^64, by Newton's step.
fn inverse(a: u64) -> u64 {
    let mut x = a;
    for _ in 0..6 {
        x = x.wrapping_mul(2u64.wrapping_sub(a.wrapping_mul(x)));
    }
    x
}

/// The five characters of the forward half that `index` names, and the state behind them.
fn forward(start: u64, index: u32) -> u64 {
    (0..5).fold(start, |hash, at| {
        let byte = ALPHA[((index >> (6 * at)) & 63) as usize];
        (hash ^ u64::from(byte)).wrapping_mul(P)
    })
}

fn place(state: u64) -> (usize, usize) {
    let mixed = state.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let part = (mixed >> (64 - PART_BITS)) as usize;
    let slot = ((mixed >> 20) & ((1 << SLOT_BITS) - 1)) as usize;
    (part, slot)
}

fn main() {
    let mut args = std::env::args().skip(1);
    let given = args.next().expect("a session id");
    let threads: usize = args.next().map_or(96, |n| n.parse().expect("a count"));
    let target = fnv(given.as_bytes());
    let start = fnv(PREFIX);
    let p_inverse = inverse(P);
    assert_eq!(P.wrapping_mul(p_inverse), 1);
    let began = Instant::now();

    let parts = 1usize << PART_BITS;
    let slots = 1usize << SLOT_BITS;
    let mut table = vec![0u64; parts * slots];
    std::thread::scope(|scope| {
        let mut owned: Vec<Vec<(usize, &mut [u64])>> = (0..threads).map(|_| Vec::new()).collect();
        for (part, chunk) in table.chunks_mut(slots).enumerate() {
            owned[part % threads].push((part, chunk));
        }
        for mine in owned {
            scope.spawn(move || {
                let mut mine = mine;
                for index in 0..(1u32 << 30) {
                    let state = forward(start, index);
                    let (part, mut slot) = place(state);
                    let Some((_, chunk)) = mine.iter_mut().find(|(held, _)| *held == part) else {
                        continue;
                    };
                    while chunk[slot] != 0 {
                        slot = (slot + 1) & (slots - 1);
                    }
                    chunk[slot] = state;
                }
            });
        }
    });
    eprintln!("forward table of 2^30 states: {:.1}s", began.elapsed().as_secs_f64());

    let table = &table;
    let found: Vec<(u64, u64)> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|worker| {
                scope.spawn(move || {
                    let mut found = Vec::new();
                    // The last five characters of the backward half, 2^30 of them, dealt by their index.
                    let mut outer = worker as u64;
                    while outer < (1 << 30) {
                        let mut state = target;
                        for at in (0..5).rev() {
                            let byte = ALPHA[((outer >> (6 * at)) & 63) as usize];
                            state = state.wrapping_mul(p_inverse) ^ u64::from(byte);
                        }
                        let base = state.wrapping_mul(p_inverse);
                        for (first, byte) in ALPHA.iter().enumerate() {
                            let state = base ^ u64::from(*byte);
                            let (part, mut slot) = place(state);
                            let chunk = &table[part * slots..(part + 1) * slots];
                            while chunk[slot] != 0 {
                                if chunk[slot] == state {
                                    found.push((state, outer << 6 | first as u64));
                                    break;
                                }
                                slot = (slot + 1) & (slots - 1);
                            }
                        }
                        outer += threads as u64;
                    }
                    found
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| worker.join().expect("a worker"))
            .collect()
    });
    eprintln!("backward walk of 2^36 states: {:.1}s, {} met", began.elapsed().as_secs_f64(), found.len());

    for (state, back) in found {
        let index = (0..(1u32 << 30)).find(|index| forward(start, *index) == state);
        let index = index.expect("the forward half");
        let mut alias = PREFIX.to_vec();
        alias.extend((0..5).map(|at| ALPHA[((index >> (6 * at)) & 63) as usize]));
        // The backward half's first character stands in the low six bits, the other five above it in their order.
        alias.push(ALPHA[(back & 63) as usize]);
        alias.extend((0..5).map(|at| ALPHA[((back >> (6 + 6 * at)) & 63) as usize]));
        let alias = String::from_utf8(alias).expect("ASCII");
        assert_eq!(fnv(alias.as_bytes()), target, "{alias}");
        println!("{given}\t{alias}\t{target:016x}\t{:016x}", fnv(alias.as_bytes()));
    }
    eprintln!("done: {:.1}s", began.elapsed().as_secs_f64());
}
