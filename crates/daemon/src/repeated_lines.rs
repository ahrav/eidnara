//! The lines of a transient tool's results ([`crate::transient`]) that come back later in the window, word for word, in
//! what the model says, in what it gives a call or in the result of a tool that is not listed.
//!
//! A reader that keeps such a text keeps [`CUT_LINE`] in the place of the line, and the words around it. The cut is made
//! at each reader: the daemon's copy of the window stays whole, since the rows that the model is served are made of it.
//! What is stored of a block that lost a line is the place of each, by which any later pass cuts it again ([`Lost`]).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::hash::{BuildHasher, RandomState};
use std::ops::Range;
use std::sync::{Arc, LazyLock};

use memory_store::{OutputKind, ResultBlockKind};
use serde_json::Value;

use crate::transient::{REPEATS, TransientTools};
use crate::wire::{BlockKind, WireBlock, block_digest};

/// Stands in a kept text in the place of a line of a listed result. It tells neither the line's length nor its source.
pub(crate) const CUT_LINE: &str = "[line withheld]";
/// A shorter line can stand in two texts by chance, and is kept.
const LEAST_BYTES: usize = 24;
/// A longer line is looked for by this beginning, and is one where the whole of it stands there.
const MOST_BYTES: usize = 256;
/// So many places of one block are stored. Of a block with more a later process knows them only while the results are there.
const MOST_PLACES: usize = 64;

/// What a pass has found in each block that it looked at. A block stands here under a hash of its message, its index and its
/// texts, beside one of the listed results ahead of it, and no word of a line does.
pub(crate) type Looked = HashMap<u64, (u64, Option<Arc<Lost>>)>;

/// What is cut out of the blocks of one message, by their indexes.
pub(crate) type Cuts = BTreeMap<usize, Arc<Lost>>;

/// Where a text of a block holds a line of a listed result: the number of the text, as [`texts_of`] counts them, how many bytes
/// stand ahead of the line and how many it has, and of which results it is.
type Place = (usize, usize, usize, Arc<Source>);

/// The results that hold a line: the id of the newest, the tools of them all, and whether they are withheld for want of a
/// readable list alone.
type Source = (String, Vec<String>, bool);

/// What a block lost.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Lost {
    places: Vec<Place>,
    /// Whether `places` are not all, since there are too many, or are of an earlier text, which an edit made too short to hold
    /// a line. They tell the results alone then.
    is_part: bool,
    /// What stands in the place of the block's digest: [`REPEATS`] with these and a digest of what is left of the block.
    pub(crate) word: String,
}

#[cfg(test)]
thread_local! {
    /// How many bytes this thread has looked at for a cut, each as often as it did.
    pub(crate) static LOOKED_AT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The key of these hashes, which no other process has.
static KEYS: LazyLock<RandomState> = LazyLock::new(RandomState::new);

impl Lost {
    fn of(block: &WireBlock, mut places: Vec<Place>, is_part: bool) -> Self {
        places.sort();
        places.dedup();
        let word = String::new();
        let mut lost = Self {
            places,
            is_part,
            word,
        };
        let stored = &lost.places[..lost.places.len().min(MOST_PLACES)];
        let is_part = is_part || stored.len() < lost.places.len();
        let told = serde_json::to_string(&(digest_of(&lost.left_of(block)), stored, is_part));
        lost.word = format!("{REPEATS}:{}", told.expect("numbers and names are JSON"));
        lost
    }

    /// What `word` tells of, and the digest of what was left of the block.
    fn stored(word: &str) -> Option<(Self, String)> {
        let told = word.strip_prefix(REPEATS)?.strip_prefix(':')?;
        let (digest, places, is_part) = serde_json::from_str(told).ok()?;
        let word = word.to_owned();
        Some((
            Self {
                places,
                is_part,
                word,
            },
            digest,
        ))
    }

    /// The places in the text `number`, in their order, those that overlap as one.
    fn in_text(&self, number: usize) -> Vec<Range<usize>> {
        let mut joined = Vec::<Range<usize>>::new();
        let first = self.places.partition_point(|(text, ..)| *text < number);
        let is_here = |(text, ..): &&Place| *text == number && !self.is_part;
        for (_, from, bytes, _) in self.places[first..].iter().take_while(is_here) {
            let end = from.saturating_add(*bytes);
            match joined.last_mut().filter(|last| *from < last.end) {
                Some(last) => last.end = last.end.max(end),
                None => joined.push(*from..end),
            }
        }
        joined
    }

    /// `block` as a reader keeps it. Its ids and names stay, and so does a text in which a place does not fit.
    pub(crate) fn left_of(&self, block: &WireBlock) -> WireBlock {
        let (mut kind, mut number) = (block.kind().clone(), 0);
        each_text(&mut kind, &mut |text| {
            let (places, mut behind) = (self.in_text(number), 0);
            let pieces = places.iter().map(|place| {
                let ahead = text.get(std::mem::replace(&mut behind, place.end)..place.start)?;
                Some([ahead, CUT_LINE].concat())
            });
            let left: Option<String> = pieces.collect();
            if let Some((left, rest)) = left.zip(text.get(behind..)) {
                *text = left + rest;
            }
            number += 1;
        });
        WireBlock::bare(kind)
    }

    pub(crate) fn heap_bytes(&self) -> usize {
        size_of::<Self>() + 2 * self.word.len() + self.places.len() * size_of::<Place>()
    }
}

fn digest_of(left: &WireBlock) -> String {
    block_digest(left)[..32].to_owned()
}

/// `places` without those that a list that cannot be read has withheld alone and that `tools`, one that can be, does not name.
fn under(tools: &TransientTools, places: &[Place]) -> Vec<Place> {
    let stays = |(_, _, _, of): &&Place| {
        !of.2 || tools.is_unread() || of.1.iter().any(|tool| tools.matches(tool))
    };
    let mut kept: Vec<Place> = places.iter().filter(stays).cloned().collect();
    let named = kept.iter_mut().filter(|_| !tools.is_unread());
    named.for_each(|(_, _, _, of)| Arc::make_mut(of).2 = false);
    kept
}

/// A listed result ahead of a block: its id, the place of its tools in [`Look::tools`] and its texts.
type Ahead<'w> = (String, usize, Vec<&'w str>);

/// The look of one pass for the lines of the listed results that stand ahead of a block in its window. Ahead of it alone,
/// so that no later pass finds another line in the block.
pub(crate) struct Look<'w> {
    /// What the session's last pass found. A block that stands here behind the same results is not searched again.
    known: &'w Looked,
    list: &'w TransientTools,
    pub(crate) found: Looked,
    /// The listed results so far, and a hash of them.
    ahead: (Vec<Ahead<'w>>, u64),
    /// The tools of each, and whether they are withheld for want of a readable list alone.
    tools: Vec<(Vec<String>, bool)>,
    /// Their lines, in batches of results that stand beside each other. They are taken apart for the first block that is
    /// new, and a batch takes in the one before where it holds as many, so that none is taken apart at each later result.
    batches: Vec<(Range<usize>, Lines<'w>)>,
}

/// What a pass has stored of the blocks of one message that lost a line.
#[derive(Default)]
pub(crate) struct Stored {
    /// By the place where the block stands now.
    kept: BTreeMap<usize, Arc<Lost>>,
    /// Those that no block of the message fits any more, with the kind and the digest of each.
    changed: Vec<(String, Lost, String)>,
}

impl<'w> Look<'w> {
    pub(crate) fn new(known: &'w Looked, list: &'w TransientTools) -> Self {
        let (found, ahead) = (Looked::new(), (Vec::new(), 0));
        let (tools, batches) = (Vec::new(), Vec::new());
        Self {
            known,
            list,
            found,
            ahead,
            tools,
            batches,
        }
    }

    /// Takes in a listed result with its id, its `texts` and its `tools`, for the blocks behind it.
    pub(crate) fn pass_by(&mut self, id: String, texts: Vec<&'w str>, tools: (Vec<String>, bool)) {
        self.ahead.1 = KEYS.hash_one((self.ahead.1, &id, &texts, &tools));
        let at = self.tools.iter().position(|one| *one == tools);
        self.tools.extend(at.is_none().then_some(tools));
        (self.ahead.0).push((id, at.unwrap_or(self.tools.len() - 1), texts));
    }

    /// Which block of `content` each of `words` is of, which a pass has stored with the kind and the index of the block: the one
    /// of which it leaves what it tells of. Another can have come ahead of it.
    pub(crate) fn stored<'s>(
        &self,
        mid: &str,
        content: &[WireBlock],
        words: impl Iterator<Item = (usize, &'s str, &'s str)>,
    ) -> Stored {
        let mut stored = Stored::default();
        for (index, kind, word) in words {
            let block = content.get(index);
            let known = block.and_then(|block| self.known.get(&key_of(mid, index, block)));
            let known = known.and_then(|(_, lost)| lost.clone());
            if let Some(lost) = known.filter(|lost| lost.word == word) {
                stored.kept.insert(index, lost);
                continue;
            }
            let Some((lost, digest)) = Lost::stored(word) else {
                continue;
            };
            let is_it = |at: &usize| {
                let (block, left) = (&content[*at], lost.left_of(&content[*at]));
                let is_free = block.kind().tag() == kind && !stored.kept.contains_key(at);
                // Where no place fits, all is left.
                is_free && left.kind() != block.kind() && digest_of(&left) == digest
            };
            let first = block.map(|_| index).into_iter();
            match first.chain(0..content.len()).find(is_it) {
                Some(at) => _ = stored.kept.insert(at, Arc::new(lost)),
                None => stored.changed.push((kind.to_owned(), lost, digest)),
            }
        }
        stored
    }

    /// What `block`, which stands at `index` of the message `mid`, has lost, and whether it was changed since a pass stored that.
    /// What is `stored` of it is cut again, whatever became of the result, and so is each line of a result ahead of it. Of one
    /// that was changed each line is found again as long as the results are there, and else each text goes whole that is long
    /// enough to hold one. One that `was_kept` whole is none of these.
    pub(crate) fn lost(
        &mut self,
        (mid, index): (&str, usize),
        block: &WireBlock,
        stored: &Stored,
        was_kept: impl Fn() -> bool,
    ) -> Option<(Arc<Lost>, bool)> {
        let kept = stored.kept.get(&index);
        let changed = stored
            .changed
            .iter()
            .filter(|(kind, ..)| block.kind().tag() == kind);
        let mut changed: Vec<_> = changed.filter(|_| kept.is_none()).collect();
        if !changed.is_empty() && was_kept() {
            changed.clear();
        }
        if self.ahead.0.is_empty() && self.known.is_empty() && kept.is_none() && changed.is_empty()
        {
            return None;
        }
        let key = key_of(mid, index, block);
        let known = self.known.get(&key);
        let is_as_before = known.is_some_and(|(ahead, _)| *ahead == self.ahead.1);
        let before = kept.or(known.and_then(|(_, lost)| lost.as_ref()));
        let is_unread = before.is_some_and(|lost| lost.places.iter().any(|(_, _, _, of)| of.2));
        if is_as_before && changed.is_empty() && !is_unread {
            self.found.insert(key, (self.ahead.1, before.cloned()));
            return before.map(|lost| (Arc::clone(lost), false));
        }
        let texts = texts_of(block);
        let found = self.search(&texts);
        let mut places = before.map_or(Vec::new(), |lost| under(self.list, &lost.places));
        let (mut is_edited, mut is_part) = (false, false);
        for (_, old, digest) in changed {
            let left = || Lost::of(block, found.clone(), false).left_of(block);
            let is_same = old.is_part && digest_of(&left()) == *digest;
            // Of one that is told in part nobody can tell once the results have left.
            is_edited |= !is_same && (!old.is_part || self.holds_each(&old.places, false));
            let was = under(self.list, &old.places);
            let is_found = is_same && !found.is_empty();
            if was.is_empty() || is_found || !old.is_part && self.holds_each(&was, true) {
                continue;
            }
            let long = texts
                .iter()
                .enumerate()
                .filter(|(_, text)| text.len() >= LEAST_BYTES);
            let whole = was.iter().flat_map(|(_, _, _, of)| {
                long.clone()
                    .map(|(number, text)| (number, 0, text.len(), Arc::clone(of)))
            });
            let behind = places.len();
            places.extend(whole);
            if places.len() == behind {
                (places, is_part) = (was, true);
            }
        }
        places.extend(found);
        let lost = (!places.is_empty()).then(|| Arc::new(Lost::of(block, places, is_part)));
        self.found.insert(key, (self.ahead.1, lost.clone()));
        lost.map(|lost| (lost, is_edited))
    }

    /// Whether each result of `places` stands ahead and, where `has_lines` is asked, still holds a line of each length.
    fn holds_each(&self, places: &[Place], has_lines: bool) -> bool {
        places.iter().all(|(_, _, bytes, of)| {
            let mut ahead = self.ahead.0.iter().filter(|(id, ..)| *id == of.0);
            let is_it = |text: &&str| lines_of(text).any(|line| line.len() == *bytes);
            ahead.any(|(_, _, texts)| !has_lines || texts.iter().any(is_it))
        })
    }

    fn search(&mut self, texts: &[&str]) -> Vec<Place> {
        let (newest, end) = (self.batches.last(), self.ahead.0.len());
        let mut from = newest.map_or(0, |(of, _)| of.end);
        if from < end {
            while let Some((of, _)) = self.batches.pop_if(|(of, _)| end - from >= of.len()) {
                from = of.start;
            }
            let lines = self.ahead.0[from..].iter().zip(from..);
            let lines = lines.flat_map(|((_, tools, texts), number)| {
                let lines = texts.iter().flat_map(|text| lines_of(text));
                lines.map(move |line| (line, number, *tools))
            });
            self.batches.push((from..end, Lines::of(lines)));
        }
        let (mut places, mut sources) = (Vec::<Place>::new(), HashMap::new());
        for (number, text) in texts.iter().enumerate() {
            for (_, lines) in &self.batches {
                let first = places.len();
                lines.each_in(text, |at, of| {
                    let of = sources
                        .entry(of)
                        .or_insert_with(|| Arc::new(self.source(of)));
                    let last = places[first..].last_mut();
                    // A run of one line is one place.
                    match last.filter(|(_, from, bytes, by)| at.start < from + bytes && by == of) {
                        Some((_, from, bytes, _)) => *bytes = (*bytes).max(at.end - *from),
                        None => places.push((number, at.start, at.len(), Arc::clone(of))),
                    }
                });
            }
        }
        places
    }

    /// What is told of a line whose newest result is the one with the number `newest`, by a bit for each of its tools.
    fn source(&self, (newest, tools): Of) -> Source {
        let of = self.tools.iter().enumerate();
        let of = of
            .filter(|(at, _)| tools >> at.min(&63) & 1 == 1)
            .map(|(_, of)| of);
        let is_unread = self.tools.len() < 64 && of.clone().all(|(_, is_unread)| *is_unread);
        let tools: BTreeSet<_> = of.flat_map(|(tools, _)| tools).cloned().collect();
        (
            self.ahead.0[newest].0.clone(),
            tools.into_iter().collect(),
            is_unread,
        )
    }
}

fn key_of(mid: &str, index: usize, block: &WireBlock) -> u64 {
    KEYS.hash_one((mid, index, texts_of(block)))
}

/// The lines of `text` that count.
fn lines_of(text: &str) -> impl Iterator<Item = &str> {
    let lines = text.lines().map(str::trim);
    lines.filter(|line| line.len() >= LEAST_BYTES)
}

/// Of which results a line is: the number of the newest, and a bit for the tools of each.
type Of = (usize, u64);

/// A line to find, or the beginning of longer ones.
struct Line<'l> {
    begins: &'l str,
    /// The place behind that of the longest one that this one begins with, or 0.
    shorter: usize,
    /// Set where it is a line.
    of: Option<Of>,
    /// The longer lines that begin so, by their lengths, each under its [`Hashed::of`].
    longer: BTreeMap<usize, HashMap<u64, Of>>,
}

/// Lines to find in a text.
struct Lines<'l> {
    sorted: Vec<Line<'l>>,
    /// Where those stand that share their first [`LEAST_BYTES`].
    heads: HashMap<&'l [u8], Range<usize>>,
    /// By [`mark_of`], whether a line begins so. It spares most places of a text the look into `heads`.
    marks: Vec<bool>,
}

/// A hash of the first bytes of `text`, which has [`LEAST_BYTES`] or more.
fn mark_of(text: &[u8]) -> usize {
    let first = u64::from_le_bytes(text[..8].try_into().expect("eight bytes"));
    (first.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 48) as usize
}

/// The hash of each beginning of a text, by which that of any part of it is known in one step. So a long line is not compared
/// at each place of a run with which it begins.
struct Hashed(Vec<(u64, u64)>);

impl Hashed {
    const PRIME: u64 = (1 << 61) - 1;

    fn times(a: u64, b: u64) -> u64 {
        (u128::from(a) * u128::from(b) % u128::from(Self::PRIME)) as u64
    }

    /// Beside each hash stands the base to the power of its length. No text can be made for a base that no other process has.
    fn of(text: &str) -> Self {
        static BASE: LazyLock<u64> = LazyLock::new(|| KEYS.hash_one(0) % Hashed::PRIME);
        let next = |(hash, power): &mut (u64, u64), byte| {
            *hash = (Self::times(*hash, *BASE) + u64::from(byte) + 1) % Self::PRIME;
            *power = Self::times(*power, *BASE);
            Some((*hash, *power))
        };
        let hashes = text.bytes().scan((0, 1), next);
        Self(std::iter::once((0, 1)).chain(hashes).collect())
    }

    fn part(&self, from: usize, bytes: usize) -> u64 {
        let ahead = Self::times(self.0[from].0, self.0[bytes].1);
        (self.0[from + bytes].0 + Self::PRIME - ahead) % Self::PRIME
    }
}

impl<'l> Lines<'l> {
    /// Of each line, the number of the result that holds it, the newest last, and that of the result's tools.
    fn of(lines: impl Iterator<Item = (&'l str, usize, usize)>) -> Self {
        let mut all: Vec<_> = lines.collect();
        all.sort_unstable();
        let (mut sorted, mut heads) = (Vec::<Line>::new(), HashMap::<_, Range<usize>>::new());
        let (mut marks, mut nested) = (vec![false; 1 << 16], Vec::<usize>::new());
        for (line, newest, tools) in all {
            let begins = &line[..line.floor_char_boundary(MOST_BYTES)];
            if sorted.last().is_none_or(|last| last.begins != begins) {
                let at = sorted.len();
                while nested
                    .pop_if(|one| !begins.starts_with(sorted[*one].begins))
                    .is_some()
                {}
                let shorter = nested.last().map_or(0, |one| one + 1);
                nested.push(at);
                let head = &begins.as_bytes()[..LEAST_BYTES];
                heads.entry(head).or_insert(at..at).end = at + 1;
                marks[mark_of(head)] = true;
                sorted.push(Line {
                    begins,
                    shorter,
                    of: None,
                    longer: BTreeMap::new(),
                });
            }
            let last = sorted.last_mut().expect("one was pushed");
            let of = match line.len() == begins.len() {
                true => last.of.get_or_insert((newest, 0)),
                false => {
                    let hash = Hashed::of(line).part(0, line.len());
                    let of_length = last.longer.entry(line.len()).or_default();
                    of_length.entry(hash).or_insert((newest, 0))
                }
            };
            *of = (of.0.max(newest), of.1 | 1 << tools.min(63));
        }
        Self {
            sorted,
            heads,
            marks,
        }
    }

    /// Gives each place in `text` where a line stands, in their order, as far as the longest one there goes, with the newest
    /// result that holds that one and the tools of all that stand there.
    fn each_in(&self, text: &str, mut give: impl FnMut(Range<usize>, Of)) {
        #[cfg(test)]
        LOOKED_AT.set(LOOKED_AT.get() + text.len());
        let mut hashed = None;
        for (at, head) in text.as_bytes().windows(LEAST_BYTES).enumerate() {
            let is_marked = self.marks[mark_of(head)];
            let Some(alike) = is_marked.then(|| self.heads.get(head)).flatten() else {
                continue;
            };
            let (mut behind, mut found) = (self.longest_of(alike, &text.as_bytes()[at..]), None);
            while behind > 0 {
                let line = &self.sorted[behind - 1];
                let longer = line.longer.iter().rev();
                let longer = longer.filter(|(bytes, _)| at + **bytes <= text.len());
                let longer = longer.filter_map(|(bytes, of)| {
                    let hash = hashed
                        .get_or_insert_with(|| Hashed::of(text))
                        .part(at, *bytes);
                    Some((at + bytes, *of.get(&hash)?))
                });
                let own = line.of.map(|of| (at + line.begins.len(), of));
                for (end, (newest, tools)) in longer.chain(own) {
                    let (_, of) = found.get_or_insert((end, (newest, 0)));
                    of.1 |= tools;
                }
                behind = line.shorter;
            }
            if let Some((end, of)) = found {
                give(at..end, of);
            }
        }
    }

    /// The place behind that of the longest beginning of `alike` with which `text` begins, or 0. The greatest that is no greater
    /// than `text` begins with each such one.
    fn longest_of(&self, alike: &Range<usize>, text: &[u8]) -> usize {
        let text = &text[..text.len().min(MOST_BYTES)];
        let lines = &self.sorted[alike.clone()];
        let mut behind = alike.start + lines.partition_point(|line| line.begins.as_bytes() <= text);
        if behind == alike.start {
            return 0;
        }
        let greatest = self.sorted[behind - 1].begins.as_bytes();
        let shared = greatest
            .iter()
            .zip(text)
            .take_while(|(a, b)| a == b)
            .count();
        #[cfg(test)]
        LOOKED_AT.set(LOOKED_AT.get() + shared);
        while behind > 0 && self.sorted[behind - 1].begins.len() > shared {
            behind = self.sorted[behind - 1].shorter;
        }
        behind
    }
}

/// The heap bytes of `looked`. A map has room for up to twice its entries.
pub(crate) fn heap_bytes(looked: &Looked) -> usize {
    let lost = looked.values().filter_map(|(_, lost)| lost.as_ref());
    2 * looked.len() * size_of::<(u64, (u64, Option<Arc<Lost>>))>()
        + lost.map(|lost| lost.heap_bytes()).sum::<usize>()
}

/// Adds each string of `value` and each name of a member, at any depth, to `texts`.
fn strings<'v>(value: &'v Value, texts: &mut Vec<&'v str>) {
    match value {
        Value::String(text) => texts.push(text),
        Value::Array(items) => items.iter().for_each(|item| strings(item, texts)),
        Value::Object(fields) => fields.iter().for_each(|(name, value)| {
            texts.push(name);
            strings(value, texts);
        }),
        _ => {}
    }
}

/// [`strings`] to change. A member whose name is changed is taken out.
fn each_string(value: &mut Value, change: &mut dyn FnMut(&mut String)) {
    match value {
        Value::String(text) => change(text),
        Value::Array(items) => items.iter_mut().for_each(|item| each_string(item, change)),
        Value::Object(fields) => {
            for (name, mut value) in std::mem::take(fields) {
                let mut own = name.clone();
                change(&mut own);
                each_string(&mut value, change);
                if own == name {
                    fields.insert(name, value);
                }
            }
        }
        _ => {}
    }
}

/// The texts of `block` that a reader can keep, and of a shell line or of a text with a given file what that brought: the person typed the rest.
pub(crate) fn texts_of(block: &WireBlock) -> Vec<&str> {
    let mut texts = Vec::new();
    match block.kind() {
        BlockKind::Text { text } => match block.result_place().cloned() {
            Some(output) => texts.extend(text.get(output)),
            None => texts.push(text),
        },
        BlockKind::Reasoning { text, .. } => texts.push(text),
        BlockKind::ToolCall { input, .. } => strings(input, &mut texts),
        BlockKind::Media(media) => texts.extend(media.filename.as_deref()),
        BlockKind::ToolResult { output, .. } => match &output.kind {
            OutputKind::Text { text } | OutputKind::ErrorText { text } => texts.push(text),
            OutputKind::Json { value } | OutputKind::ErrorJson { value } => {
                strings(value, &mut texts)
            }
            OutputKind::ExecutionDenied { reason } => texts.extend(reason.as_deref()),
            OutputKind::Content { blocks } | OutputKind::ErrorContent { blocks } => {
                texts.extend(blocks.iter().filter_map(|block| match &block.kind {
                    ResultBlockKind::Text { text } => Some(text.as_str()),
                    ResultBlockKind::Media { media } => media.filename.as_deref(),
                    ResultBlockKind::Opaque { .. } => None,
                }));
            }
        },
        _ => {}
    }
    texts
}

/// [`texts_of`] the block of `kind` to change, in the same order.
fn each_text(kind: &mut BlockKind, change: &mut dyn FnMut(&mut String)) {
    match kind {
        BlockKind::Text { text } | BlockKind::Reasoning { text, .. } => change(text),
        BlockKind::ToolCall { input, .. } => each_string(input, change),
        BlockKind::Media(media) => media.filename.iter_mut().for_each(change),
        BlockKind::ToolResult { output, .. } => match &mut output.kind {
            OutputKind::Text { text } | OutputKind::ErrorText { text } => change(text),
            OutputKind::Json { value } | OutputKind::ErrorJson { value } => {
                each_string(value, change)
            }
            OutputKind::ExecutionDenied { reason } => reason.iter_mut().for_each(change),
            OutputKind::Content { blocks } | OutputKind::ErrorContent { blocks } => {
                let texts = blocks.iter_mut().filter_map(|block| match &mut block.kind {
                    ResultBlockKind::Text { text } => Some(text),
                    ResultBlockKind::Media { media } => media.filename.as_mut(),
                    ResultBlockKind::Opaque { .. } => None,
                });
                texts.for_each(change);
            }
        },
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    /// `text` with the mark in the place of each run of bytes that one of `lines` covers, where two that overlap are one.
    fn plainly(lines: &[String], text: &str) -> String {
        let mut places = Vec::<Range<usize>>::new();
        for at in (0..text.len()).filter(|at| text.is_char_boundary(*at)) {
            let here = lines.iter().filter(|line| text[at..].starts_with(&***line));
            let Some(bytes) = here.map(String::len).max() else {
                continue;
            };
            match places.last_mut().filter(|last| at < last.end) {
                Some(last) => last.end = last.end.max(at + bytes),
                None => places.push(at..at + bytes),
            }
        }
        let mut left = text.to_owned();
        places
            .into_iter()
            .rev()
            .for_each(|place| left.replace_range(place, CUT_LINE));
        left
    }

    fn block(text: &str) -> WireBlock {
        WireBlock::bare(BlockKind::Text {
            text: text.to_owned(),
        })
    }

    fn text_of(block: &WireBlock) -> &str {
        texts_of(block)[0]
    }

    /// A text of few letters, so that lines begin with each other, overlap and come back.
    fn pieces(most: usize) -> impl Strategy<Value = String> {
        let pieces = ["a", "b", "€", "ab", "aaaaaaaaaaaa", "abababababab", "\n"];
        let piece = prop::sample::select(pieces.to_vec());
        prop::collection::vec(piece, 0..most).prop_map(|pieces| pieces.concat())
    }

    proptest! {
        /// The expected text comes from a look with no table, no order and no shared beginnings. A new process that has the places
        /// alone leaves the same.
        #[test]
        fn a_look_finds_what_a_plain_look_finds(
            lines in prop::collection::vec((pieces(60), 24..400usize), 1..6),
            around in prop::collection::vec((pieces(12), any::<prop::sample::Index>()), 1..8),
        ) {
            // Beside each line stands a beginning of it.
            let lines = lines.iter().flat_map(|(line, shorter)| {
                let line = line.replace('\n', "");
                let begins = line[..line.floor_char_boundary(*shorter)].to_owned();
                [line, begins]
            });
            let lines: Vec<_> = lines.filter(|line| line.len() >= LEAST_BYTES).collect();
            prop_assume!(!lines.is_empty());
            let text = around.iter().map(|(text, line)| text.clone() + line.get(&lines));
            let (text, result) = (block(&text.collect::<String>()), block(&lines.join("\n")));
            let (known, list) = (Looked::new(), TransientTools::default());
            let mut look = Look::new(&known, &list);
            look.pass_by("r#0".to_owned(), texts_of(&result), (Vec::new(), false));
            let (lost, _) = look.lost(("m", 0), &text, &Stored::default(), || false).unwrap();
            let left = plainly(&lines, text_of(&text));
            let found = lost.left_of(&text);
            prop_assert_eq!(text_of(&found), &*left);
            if lost.places.len() <= MOST_PLACES {
                let anew = Look::new(&known, &list);
                let content = [block(&left), text];
                let stored = anew.stored("m", &content, [(0, "text", &*lost.word)].into_iter());
                let found = stored.kept[&1].left_of(&content[1]);
                prop_assert_eq!(text_of(&found), &*left);
            }
        }
    }

    /// Each of many results has a block behind it. A block repeats a line of the oldest result, of one in the middle and of the
    /// newest, so a look that forgets a batch misses one. The batches stay few, and no result is taken apart for each block.
    #[test]
    fn many_results_stand_in_few_batches() {
        let line = |number: usize| format!("the line of the made result {number}");
        let results: Vec<_> = (0..100).map(|number| block(&line(number))).collect();
        let (known, list) = (Looked::new(), TransientTools::default());
        let mut look = Look::new(&known, &list);
        for (number, result) in results.iter().enumerate() {
            look.pass_by(format!("r#{number}"), texts_of(result), (Vec::new(), false));
            let text = block(&[0, number / 2, number].map(line).join("; "));
            let lost = look.lost(("m", number), &text, &Stored::default(), || false);
            let left = lost.unwrap().0.left_of(&text);
            assert_eq!(text_of(&left), [CUT_LINE; 3].join("; "));
            assert!(look.batches.len() <= 7, "{number}: {}", look.batches.len());
        }
    }

    /// A run of one letter repeats its line at each place. They are one place, and not one for each letter.
    #[test]
    fn places_that_overlap_are_joined_as_they_are_found() {
        let (line, run) = (block(&"c".repeat(24)), block(&"c".repeat(100_000)));
        let (known, list) = (Looked::new(), TransientTools::default());
        let mut look = Look::new(&known, &list);
        look.pass_by("r#0".to_owned(), texts_of(&line), (Vec::new(), false));
        let places = look.search(&texts_of(&run));
        assert_eq!((places.len(), places[0].1, places[0].2), (1, 0, 100_000));
    }
}
