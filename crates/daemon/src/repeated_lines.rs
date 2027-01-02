//! The lines of a transient tool's results ([`crate::transient`]) that come back later in the window, word for word, in
//! what the model says, in what it gives a call or in the result of a tool that is not listed.
//!
//! A reader that keeps such a text keeps [`CUT_LINE`] in the place of the line, and the words around it. The cut is made
//! at each reader: the daemon's copy of the window stays whole, since the rows that the model is served are made of it.
//! What is stored of a block that lost a line is the place of each, by which any later pass cuts it again ([`Lost`]).

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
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
pub(crate) const LEAST_BYTES: usize = 16;
/// A longer line is looked for by this beginning, and is one where the whole of it stands there.
const MOST_BYTES: usize = 256;
/// A longer line is looked for in pieces where a part of a message is offered, since 64 KiB of the message alone stand beside it.
const MOST_PIECE: usize = 16 * 1024;

/// What a pass has found in each block that it looked at. A block stands here under a hash of its message, its index and its
/// texts, beside one of the listed results ahead of it, and no word of a line does.
pub(crate) type Looked = HashMap<u64, (u64, Option<Arc<Lost>>)>;

/// What is cut out of the blocks of one message, by their indexes.
pub(crate) type Cuts = BTreeMap<usize, Arc<Lost>>;

/// What is cut out of one message, as it stood there. A reader that has the message in another form looks for it again.
pub(crate) type Words = Arc<[Box<str>]>;

/// Where a text of a block holds a line of a listed result.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Place {
    /// The number of the text, as [`texts_of`] counts them, how many bytes stand ahead of the line there and how many it has.
    text: usize,
    from: usize,
    bytes: usize,
    /// How long the shortest line is that stands there, with its white space folded: lines of one source that overlap are one
    /// place.
    shortest: usize,
    of: Arc<Source>,
}

/// The results that hold a line: the id of the newest and the bytes of its texts, the tools of them all, and whether they are
/// withheld for want of a readable list alone.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
struct Source {
    id: String,
    bytes: usize,
    tools: Vec<String>,
    is_unread: bool,
}

/// What a block lost.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Lost {
    places: Vec<Place>,
    /// Whether `places` are of an earlier text, which an edit made too short to hold a line. They tell the results alone then.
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
        lost.word = lost.told(&digest_of(&lost.left_of(block)));
        lost
    }

    /// The word, which holds `digest`, each source once, and for each text and source the shortest line and the places: how far
    /// each stands behind the one ahead, and its bytes.
    fn told(&self, digest: &str) -> String {
        let sources: BTreeSet<&Source> = self.places.iter().map(|place| &*place.of).collect();
        let sources: Vec<_> = sources.into_iter().collect();
        let mut told = BTreeMap::<(usize, usize), (usize, usize, Vec<usize>)>::new();
        for place in &self.places {
            let of = sources
                .binary_search(&&*place.of)
                .expect("each stands there");
            let first = || (place.shortest, 0, Vec::new());
            let (shortest, ahead, numbers) = told.entry((place.text, of)).or_insert_with(first);
            *shortest = place.shortest.min(*shortest);
            let behind = place.from - std::mem::replace(ahead, place.from);
            numbers.extend([behind, place.bytes]);
        }
        let told = (told.into_iter()).map(|(at, (shortest, _, numbers))| (at, shortest, numbers));
        let told = (digest, sources, told.collect::<Vec<_>>(), self.is_part);
        let told = serde_json::to_string(&told).expect("numbers and names are JSON");
        format!("{REPEATS}:{told}")
    }

    /// What `word` tells of, and the digest of what was left of the block.
    fn stored(word: &str) -> Option<(Self, String)> {
        let told = word.strip_prefix(REPEATS)?.strip_prefix(':')?;
        type Told = Vec<((usize, usize), usize, Vec<usize>)>;
        let (digest, sources, told, is_part): (_, Vec<Arc<Source>>, Told, _) =
            serde_json::from_str(told).ok()?;
        let mut places = Vec::new();
        for ((text, of), shortest, numbers) in told {
            let (of, mut from) = (sources.get(of)?, 0_usize);
            let (pairs, []) = numbers.as_chunks::<2>() else {
                return None;
            };
            for numbers in pairs {
                from = from.saturating_add(numbers[0]);
                let (bytes, of) = (numbers[1], Arc::clone(of));
                places.push(Place {
                    text,
                    from,
                    bytes,
                    shortest,
                    of,
                });
            }
        }
        places.sort();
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

    /// What a word tells that cannot be read: that a line is lost, and neither which nor where.
    fn untold(word: &str) -> (Self, String) {
        let (text, from, bytes, shortest) = (0, 0, 0, LEAST_BYTES);
        let (id, tools, is_unread) = (String::new(), Vec::new(), false);
        let of = Arc::new(Source {
            id,
            bytes,
            tools,
            is_unread,
        });
        let places = vec![Place {
            text,
            from,
            bytes,
            shortest,
            of,
        }];
        let (is_part, word) = (true, word.to_owned());
        (
            Self {
                places,
                is_part,
                word,
            },
            String::new(),
        )
    }

    /// The places in the text `number`, in their order, those that overlap as one.
    pub(crate) fn in_text(&self, number: usize) -> Vec<Range<usize>> {
        let places = if self.is_part { &[][..] } else { &self.places };
        joined(places, number)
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

    /// Adds what is cut out of the block of `texts` to `words`.
    pub(crate) fn add_to(&self, words: &mut BTreeSet<Box<str>>, texts: &[&str]) {
        for (number, text) in texts.iter().enumerate() {
            add_to(words, text, self.in_text(number));
        }
    }

    pub(crate) fn heap_bytes(&self) -> usize {
        size_of::<Self>() + 2 * self.word.len() + self.places.len() * size_of::<Place>()
    }
}

/// Each of `texts` that is as long as the shortest line of a result that `gone` names, as a place. A shorter text cannot hold it.
fn whole_texts(texts: &[&str], gone: &[Place]) -> Vec<Place> {
    let mut sources = BTreeMap::new();
    for place in gone {
        let shortest = sources.entry(&place.of).or_insert(place.shortest);
        *shortest = place.shortest.min(*shortest);
    }
    let whole = sources.into_iter().flat_map(|(of, shortest)| {
        let long = texts.iter().enumerate();
        let long = long.filter(move |(_, text)| text.len() >= shortest);
        long.map(move |(text, whole)| {
            let (from, bytes, of) = (0, whole.len(), Arc::clone(of));
            Place {
                text,
                from,
                bytes,
                shortest,
                of,
            }
        })
    });
    whole.collect()
}

/// Of `places`, which stand in their order, those in the text `number`, where those that overlap are one.
fn joined(places: &[Place], number: usize) -> Vec<Range<usize>> {
    let mut joined = Vec::<Range<usize>>::new();
    let first = places.partition_point(|place| place.text < number);
    for place in places[first..]
        .iter()
        .take_while(|place| place.text == number)
    {
        let end = place.from.saturating_add(place.bytes);
        match joined.last_mut().filter(|last| place.from < last.end) {
            Some(last) => last.end = last.end.max(end),
            None => joined.push(place.from..end),
        }
    }
    joined
}

/// The places `found` in each of `texts`, [`joined`].
fn joined_in(texts: &[&str], found: &[Place]) -> Vec<Vec<Range<usize>>> {
    let mut found = found.to_vec();
    found.sort();
    (0..texts.len()).map(|text| joined(&found, text)).collect()
}

/// Whether each byte of `place` stands in one of `found`, which are [`joined`] by their text. A list that names one tool more can
/// part a place in two.
fn is_in(found: &[Vec<Range<usize>>], place: &Place) -> bool {
    let found = found.get(place.text).map_or(&[][..], Vec::as_slice);
    let at = found.partition_point(|one| one.end <= place.from);
    (found.get(at))
        .is_some_and(|one| one.start <= place.from && place.from + place.bytes <= one.end)
}

fn add_to(
    words: &mut BTreeSet<Box<str>>,
    text: &str,
    places: impl IntoIterator<Item = Range<usize>>,
) {
    for word in places.into_iter().filter_map(|place| text.get(place)) {
        let (word, _) = folded(word);
        let mut rest = &*word;
        while rest.len() >= MOST_PIECE + 2 * LEAST_BYTES {
            let (piece, behind) = rest.split_at(rest.floor_char_boundary(MOST_PIECE));
            words.insert(piece.trim_end().into());
            rest = behind.trim_start();
        }
        words.insert(rest.into());
    }
}

fn digest_of(left: &WireBlock) -> String {
    block_digest(left)[..32].to_owned()
}

/// `places` without those that a list that cannot be read has withheld alone and that `tools`, one that can be, does not name.
fn under(tools: &TransientTools, places: &[Place]) -> Vec<Place> {
    let stays = |place: &&Place| {
        let is_named = || place.of.tools.iter().any(|tool| tools.matches(tool));
        !place.of.is_unread || tools.is_unread() || is_named()
    };
    let mut kept: Vec<Place> = places.iter().filter(stays).cloned().collect();
    let named = kept.iter_mut().filter(|_| !tools.is_unread());
    named.for_each(|place| Arc::make_mut(&mut place.of).is_unread = false);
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
    /// How many bytes each listed result so far has, by its id.
    held: HashMap<String, usize>,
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
    /// Those that no block of the message fits any more, with the kind of each.
    changed: Vec<(String, Lost)>,
}

impl<'w> Look<'w> {
    pub(crate) fn new(known: &'w Looked, list: &'w TransientTools) -> Self {
        let (found, ahead) = (Looked::new(), (Vec::new(), 0));
        let (held, tools, batches) = (HashMap::new(), Vec::new(), Vec::new());
        Self {
            known,
            list,
            found,
            held,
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
        self.held
            .insert(id.clone(), texts.iter().map(|text| text.len()).sum());
        (self.ahead.0).push((id, at.unwrap_or(self.tools.len() - 1), texts));
    }

    /// Which block of `content` each of `words` is of, which a pass has stored with the kind and the index of the block: each
    /// of which it leaves what it tells of. Another can have come ahead of it, and of two that leave the same nobody can tell.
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
            let (lost, digest) = Lost::stored(word).unwrap_or_else(|| Lost::untold(word));
            let is_it = |at: &usize| {
                let (block, left) = (&content[*at], lost.left_of(&content[*at]));
                let is_free = block.kind().tag() == kind && !stored.kept.contains_key(at);
                // Where no place fits, all is left.
                let is_told = lost.is_part || left.kind() != block.kind();
                is_free && is_told && digest_of(&left) == digest
            };
            let fitting: Vec<_> = (0..content.len()).filter(is_it).collect();
            if fitting.is_empty() {
                stored.changed.push((kind.to_owned(), lost));
                continue;
            }
            let lost = Arc::new(lost);
            stored
                .kept
                .extend(fitting.into_iter().map(|at| (at, Arc::clone(&lost))));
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
    ) -> (Option<Arc<Lost>>, bool) {
        let kept = stored.kept.get(&index);
        let changed = stored
            .changed
            .iter()
            .filter(|(kind, _)| block.kind().tag() == kind);
        let mut changed: Vec<_> = changed.filter(|_| kept.is_none()).collect();
        if !changed.is_empty() && was_kept() {
            changed.clear();
        }
        if self.ahead.0.is_empty() && self.known.is_empty() && kept.is_none() && changed.is_empty()
        {
            return (None, false);
        }
        let key = key_of(mid, index, block);
        let known = self.known.get(&key);
        let is_as_before = known.is_some_and(|(ahead, _)| *ahead == self.ahead.1);
        let before = kept.or(known.and_then(|(_, lost)| lost.as_ref()));
        let is_unread =
            before.is_some_and(|lost| lost.places.iter().any(|place| place.of.is_unread));
        if is_as_before && changed.is_empty() && !is_unread {
            self.found.insert(key, (self.ahead.1, before.cloned()));
            return (before.cloned(), false);
        }
        let texts = texts_of(block);
        let found = self.search(&texts);
        // A place of a result that is still there is looked for and not taken by its number, which tells of no word.
        let (mut places, mut told) = (Vec::new(), Vec::new());
        let mut is_edited = !changed.is_empty();
        if let Some(lost) = before {
            let found = joined_in(&texts, &found);
            for place in under(self.list, &lost.places) {
                if lost.is_part {
                    told.push(place);
                } else if self.is_held(&place.of) {
                    is_edited |= !is_in(&found, &place);
                } else {
                    places.push(place);
                }
            }
        }
        for (_, old) in changed {
            let was = under(self.list, &old.places);
            let gone = was.iter().filter(|place| !self.is_held(&place.of)).cloned();
            places.extend(whole_texts(&texts, &gone.collect::<Vec<_>>()));
            told.extend(was);
        }
        places.extend(found);
        // What is told of the results alone stays so until a line has a place.
        let is_part = places.is_empty();
        let places = if is_part { told } else { places };
        let lost = (!places.is_empty()).then(|| Arc::new(Lost::of(block, places, is_part)));
        self.found.insert(key, (self.ahead.1, lost.clone()));
        (lost, is_edited)
    }

    /// Whether the result of `of` stands ahead as it did when a line of it was cut.
    fn is_held(&self, of: &Source) -> bool {
        self.held.get(&of.id) == Some(&of.bytes)
    }

    /// Whether `block`, which stands at `index`, is the one of which a pass has `stored` what it lost. Where a result is still
    /// there its lines have to stand in their places: what is left alone is the same for another text of that length.
    pub(crate) fn has(&mut self, stored: &Stored, index: usize, block: &WireBlock) -> bool {
        let Some(lost) = stored.kept.get(&index) else {
            return false;
        };
        // What is told of an earlier text alone has no place in this one, whose own digest is stored.
        if lost.is_part {
            return true;
        }
        let texts = texts_of(block);
        let found = self.search(&texts);
        let found = joined_in(&texts, &found);
        let mut held = lost.places.iter().filter(|place| self.is_held(&place.of));
        held.all(|place| is_in(&found, place))
    }

    /// Adds the lines in `text`, which is no text of a block, to `words`.
    pub(crate) fn add_to(&mut self, words: &mut BTreeSet<Box<str>>, text: &str) {
        let places = self.search(&[text]).into_iter();
        add_to(
            words,
            text,
            places.map(|place| place.from..place.from + place.bytes),
        );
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
                // The newest place of each source, which a run of one line goes on.
                let mut newest = HashMap::new();
                lines.each_in(text, |at, of, bytes| {
                    let last = newest.get(&of).map(|last: &usize| &mut places[*last]);
                    if let Some(last) = last.filter(|last| at.start < last.from + last.bytes) {
                        last.bytes = last.bytes.max(at.end - last.from);
                        last.shortest = last.shortest.min(bytes);
                        return;
                    }
                    newest.insert(of, places.len());
                    let of = sources
                        .entry(of)
                        .or_insert_with(|| Arc::new(self.source(of)));
                    places.push(Place {
                        text: number,
                        from: at.start,
                        bytes: at.len(),
                        shortest: bytes,
                        of: Arc::clone(of),
                    });
                });
            }
        }
        places
    }

    /// What is told of a line whose newest result is the one with the number `newest`, by a bit for each of its tools.
    fn source(&self, (newest, tools): Of) -> Source {
        let of = self.tools.iter().enumerate();
        let of = of
            .filter(|(at, _)| tools >> at.min(&127) & 1 == 1)
            .map(|(_, of)| of);
        let is_unread = of.clone().all(|(_, is_unread)| *is_unread);
        let tools: BTreeSet<_> = of.flat_map(|(tools, _)| tools).cloned().collect();
        let id = self.ahead.0[newest].0.clone();
        let (bytes, tools) = (self.held[&id], tools.into_iter().collect());
        Source {
            id,
            bytes,
            tools,
            is_unread,
        }
    }
}

fn key_of(mid: &str, index: usize, block: &WireBlock) -> u64 {
    // What no text of the block tells, as a number in an argument, tells of an edit too.
    let whole = match block.kind() {
        BlockKind::Text { .. } => None,
        BlockKind::ToolResult { output, .. } if matches!(output.kind, OutputKind::Text { .. }) => {
            None
        }
        kind => serde_json::to_string(kind).ok(),
    };
    KEYS.hash_one((mid, index, texts_of(block), whole))
}

/// The lines of `text` that count.
fn lines_of(text: &str) -> impl Iterator<Item = Cow<'_, str>> {
    let lines = text.lines().map(|line| folded(line).0);
    lines.filter(|line| line.len() >= LEAST_BYTES)
}

/// `text` with one space in the place of each run of white space and none at its ends, so that a line which comes back wrapped
/// or with another indent is the same. Beside it stands from which byte on a part of it stands at another one in `text`, and at which.
fn folded(text: &str) -> (Cow<'_, str>, Vec<(usize, usize)>) {
    if !text.contains("  ")
        && text.trim() == text
        && !text.contains(|one: char| one != ' ' && one.is_whitespace())
    {
        return (Cow::Borrowed(text), Vec::new());
    }
    let (mut folded, mut moved) = (String::with_capacity(text.len()), Vec::new());
    let mut behind = 0;
    for word in text.split_whitespace() {
        if !folded.is_empty() {
            folded.push(' ');
        }
        let at = word.as_ptr().addr() - text.as_ptr().addr();
        if at - folded.len() != behind {
            behind = at - folded.len();
            moved.push((folded.len(), at));
        }
        folded.push_str(word);
    }
    (Cow::Owned(folded), moved)
}

/// Of which results a line is: the number of the newest, and a bit for the tools of each.
type Of = (usize, u128);

/// A line to find, or the beginning of longer ones.
struct Line<'l> {
    begins: Cow<'l, str>,
    /// The place behind that of the longest one that this one begins with, or 0.
    shorter: usize,
    /// Set where it is a line.
    of: Option<Of>,
    /// The longer lines that begin so, by their lengths, each under its [`Hashed::of`].
    longer: BTreeMap<usize, HashMap<u64, Of>>,
}

/// Lines to find in a text.
pub(crate) struct Lines<'l> {
    sorted: Vec<Line<'l>>,
    /// Where those stand that share their first [`LEAST_BYTES`].
    heads: HashMap<[u8; LEAST_BYTES], Range<usize>>,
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
    fn of(lines: impl Iterator<Item = (Cow<'l, str>, usize, usize)>) -> Self {
        let mut all: Vec<_> = lines.collect();
        all.sort_unstable();
        let (mut sorted, mut heads) = (Vec::<Line>::new(), HashMap::<_, Range<usize>>::new());
        let (mut marks, mut nested) = (vec![false; 1 << 16], Vec::<usize>::new());
        for (line, newest, tools) in all {
            let begins = &line[..line.floor_char_boundary(MOST_BYTES)];
            if sorted.last().is_none_or(|last| *last.begins != *begins) {
                let at = sorted.len();
                while nested
                    .pop_if(|one| !begins.starts_with(&*sorted[*one].begins))
                    .is_some()
                {}
                let shorter = nested.last().map_or(0, |one| one + 1);
                nested.push(at);
                let head = *begins.as_bytes().first_chunk().expect("a line is as long");
                heads.entry(head).or_insert(at..at).end = at + 1;
                marks[mark_of(&head)] = true;
                let begins = match &line {
                    Cow::Borrowed(line) => Cow::Borrowed(&line[..begins.len()]),
                    Cow::Owned(_) => Cow::Owned(begins.to_owned()),
                };
                sorted.push(Line {
                    begins,
                    shorter,
                    of: None,
                    longer: BTreeMap::new(),
                });
            }
            let last = sorted.last_mut().expect("one was pushed");
            let of = match line.len() == last.begins.len() {
                true => last.of.get_or_insert((newest, 0)),
                false => {
                    let hash = Hashed::of(&line).part(0, line.len());
                    let of_length = last.longer.entry(line.len()).or_default();
                    of_length.entry(hash).or_insert((newest, 0))
                }
            };
            *of = (of.0.max(newest), of.1 | 1 << tools.min(127));
        }
        Self {
            sorted,
            heads,
            marks,
        }
    }

    pub(crate) fn of_words(words: impl Iterator<Item = &'l str>) -> Self {
        Self::of(words.map(|word| (Cow::Borrowed(word), 0, 0)))
    }

    /// The places in `text` where a line stands, in their order, those that meet as one.
    pub(crate) fn places_in(&self, text: &str) -> Vec<Range<usize>> {
        let mut places = Vec::<Range<usize>>::new();
        self.each_in(text, |at, _, _| {
            match places.last_mut().filter(|last| at.start <= last.end) {
                Some(last) => last.end = last.end.max(at.end),
                None => places.push(at),
            }
        });
        places
    }

    /// Cuts the lines out of each string of `value`.
    pub(crate) fn cut_out_of(&self, value: &mut Value) {
        each_string(value, &mut |text| *text = self.cut(text));
    }

    pub(crate) fn cut(&self, text: &str) -> String {
        without(&self.places_in(text), text, 0..text.len())
    }

    /// Gives each place in `text` where a line stands, in their order, with the newest result that holds it and the tools of
    /// all that do. Of lines that begin at one place and are of the same results the longest is given alone.
    /// Beside each stands its length with its white space folded.
    fn each_in(&self, text: &str, mut give: impl FnMut(Range<usize>, Of, usize)) {
        #[cfg(test)]
        LOOKED_AT.set(LOOKED_AT.get() + text.len());
        let (text, moved) = folded(text);
        let origin = |at: usize| {
            let moved = moved[..moved.partition_point(|(from, _)| *from <= at)].last();
            moved.map_or(at, |(from, origin)| origin + at - from)
        };
        let mut hashed = None;
        for (at, head) in text.as_bytes().windows(LEAST_BYTES).enumerate() {
            let is_marked = self.marks[mark_of(head)];
            let Some(alike) = is_marked.then(|| self.heads.get(head)).flatten() else {
                continue;
            };
            let mut behind = self.longest_of(alike, &text.as_bytes()[at..]);
            let mut given = Vec::new();
            while behind > 0 {
                let line = &self.sorted[behind - 1];
                let longer = line.longer.iter().rev();
                let longer = longer.filter(|(bytes, _)| at + **bytes <= text.len());
                let longer = longer.filter_map(|(bytes, of)| {
                    let hash = hashed
                        .get_or_insert_with(|| Hashed::of(&text))
                        .part(at, *bytes);
                    Some((at + bytes, *of.get(&hash)?))
                });
                let own = line.of.map(|of| (at + line.begins.len(), of));
                for (end, of) in longer.chain(own) {
                    if !given.contains(&of) {
                        given.push(of);
                        give(origin(at)..origin(end), of, end - at);
                    }
                }
                behind = line.shorter;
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

/// The part `at` of `text` with [`CUT_LINE`] in the place of each of `places`, or of its part there. A few bytes of a line at an
/// edge go without it, so that no part grows.
pub(crate) fn without(places: &[Range<usize>], text: &str, at: Range<usize>) -> String {
    let (mut kept, mut behind) = (String::new(), at.start);
    let first = places.partition_point(|place| place.end <= at.start);
    for place in places[first..]
        .iter()
        .take_while(|place| place.start < at.end)
    {
        let (from, to) = (place.start.max(at.start), place.end.min(at.end));
        kept += &text[behind..from];
        kept += if to - from >= CUT_LINE.len() {
            CUT_LINE
        } else {
            ""
        };
        behind = to;
    }
    kept + &text[behind..at.end]
}

/// Whether `text`, one that lost a line, holds nothing but what stands in the place of lines.
pub(crate) fn is_bare(text: &str) -> bool {
    text.replace(CUT_LINE, "").trim().is_empty()
}

pub(crate) fn heap_bytes_of(words: &Words) -> usize {
    words
        .iter()
        .map(|word| size_of_val(word) + word.len())
        .sum()
}

/// The heap bytes of `looked`. A map has room for up to twice its entries.
pub(crate) fn heap_bytes(looked: &Looked) -> usize {
    let lost = looked.values().filter_map(|(_, lost)| lost.as_ref());
    2 * looked.len() * size_of::<(u64, (u64, Option<Arc<Lost>>))>()
        + lost.map(|lost| lost.heap_bytes()).sum::<usize>()
}

/// Adds each string of `value` and each name of a member, at any depth, to `texts`.
pub(crate) fn strings<'v>(value: &'v Value, texts: &mut Vec<&'v str>) {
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

/// [`strings`] to change. Where two members have the same name then, the later one has a number too.
pub(crate) fn each_string(value: &mut Value, change: &mut dyn FnMut(&mut String)) {
    match value {
        Value::String(text) => change(text),
        Value::Array(items) => items.iter_mut().for_each(|item| each_string(item, change)),
        Value::Object(fields) => {
            let fields_ahead = std::mem::take(fields);
            let names: HashSet<String> = fields_ahead.keys().cloned().collect();
            for (name, mut value) in fields_ahead {
                let mut own = name.clone();
                change(&mut own);
                each_string(&mut value, change);
                let (cut, mut number) = (own.clone(), 1);
                while own != name && (names.contains(&own) || fields.contains_key(&own)) {
                    number += 1;
                    own = format!("{cut} {number}");
                }
                fields.insert(own, value);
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
            lines in prop::collection::vec((pieces(60), LEAST_BYTES..400), 1..6),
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
            let lost = look.lost(("m", 0), &text, &Stored::default(), || false).0.unwrap();
            let left = plainly(&lines, text_of(&text));
            let found = lost.left_of(&text);
            prop_assert_eq!(text_of(&found), &*left);
            let anew = Look::new(&known, &list);
            let content = [block(&left), text];
            let stored = anew.stored("m", &content, [(0, "text", &*lost.word)].into_iter());
            let found = stored.kept[&1].left_of(&content[1]);
            prop_assert_eq!(text_of(&found), &*left);
        }
    }

    /// Each of two lines that begin at one place goes with its own result, so a list that lets go of the longer one's keeps the
    /// shorter one out and gives back the rest. An unread list can have withheld more tools than a number has bits.
    #[test]
    fn a_line_within_a_longer_one_stays_with_its_own_tool() {
        let (short, long) = (
            "amber lantern folds maps",
            "amber lantern folds maps and keys",
        );
        let text = block(&format!("It is {long}."));
        let known = Looked::new();
        for others in [0, 70] {
            let all = TransientTools::every();
            let mut look = Look::new(&known, &all);
            let others: Vec<_> = (0..others)
                .map(|number| (format!("o{number}"), block("made")))
                .collect();
            let (one, other) = (block(short), block(long));
            look.pass_by(
                "r#0".to_owned(),
                texts_of(&one),
                (vec!["a".to_owned()], true),
            );
            for (id, made) in &others {
                look.pass_by(id.clone(), texts_of(made), (vec![id.clone()], true));
            }
            look.pass_by(
                "r#1".to_owned(),
                texts_of(&other),
                (vec!["b".to_owned()], true),
            );
            let lost = look
                .lost(("m", 0), &text, &Stored::default(), || false)
                .0
                .unwrap();
            for (tool, left) in [
                ("a", "It is [line withheld] and keys."),
                ("b", "It is [line withheld]."),
                ("c", ""),
            ] {
                let listed = serde_json::json!({ "retention": { "transient_tools": [tool] } });
                let list = TransientTools::read(Some(&listed)).unwrap();
                let places = under(&list, &lost.places);
                let found = Lost::of(&text, places.clone(), false).left_of(&text);
                match left {
                    "" => assert!(places.is_empty(), "{places:?}"),
                    _ => assert_eq!(text_of(&found), left),
                }
            }
        }
    }

    /// Two lines that overlap are one place where one tool printed both, and two where another did too. No byte of the text is
    /// another then, and none is edited.
    #[test]
    fn a_place_that_another_tool_parts_is_no_edit() {
        let (text, known) = (block("abcdefghijklmnopqrstuvwx"), Looked::default());
        let (both, second) = (
            block("abcdefghijklmnop\nijklmnopqrstuvwx"),
            block("ijklmnopqrstuvwx"),
        );
        let list = TransientTools::default();
        let mut first = Look::new(&known, &list);
        first.pass_by(
            "r#0".to_owned(),
            texts_of(&both),
            (vec!["a".to_owned()], false),
        );
        let lost = first
            .lost(("m", 0), &text, &Stored::default(), || false)
            .0
            .unwrap();
        assert_eq!(lost.places.len(), 1);
        let mut later = Look::new(&known, &list);
        later.pass_by(
            "r#0".to_owned(),
            texts_of(&both),
            (vec!["a".to_owned()], false),
        );
        later.pass_by(
            "r#1".to_owned(),
            texts_of(&second),
            (vec!["b".to_owned()], false),
        );
        let content = [text];
        let stored = later.stored("m", &content, [(0, "text", &*lost.word)].into_iter());
        let (parted, is_edited) = later.lost(("m", 0), &content[0], &stored, || false);
        assert_eq!((parted.unwrap().places.len(), is_edited), (2, false));
    }

    /// A number in a result is no text of it, and a change of it alone is an edit all the same.
    #[test]
    fn a_changed_number_beside_a_line_is_an_edit() {
        let line = "the line of the made result";
        let made = |count: u64| {
            let value = serde_json::json!({ "line": line, "count": count });
            let output = serde_json::json!({ "kind": { "type": "json", "value": value } });
            let block = serde_json::json!({ "type": "tool_result", "id": "c", "tool_name": "read", "output": output });
            WireBlock::bare(serde_json::from_value(block).unwrap())
        };
        let (result, list, mut known) = (block(line), TransientTools::default(), Looked::new());
        let mut word = String::new();
        for (count, edited) in [(1, false), (1, false), (2, true)] {
            let mut look = Look::new(&known, &list);
            look.pass_by("r#0".to_owned(), texts_of(&result), (Vec::new(), false));
            let content = [made(count)];
            let words = Some((0, "tool_result", &*word)).filter(|(.., word)| !word.is_empty());
            let stored = look.stored("m", &content, words.into_iter());
            let (lost, is_edited) = look.lost(("m", 0), &content[0], &stored, || false);
            assert_eq!(is_edited, edited, "{count}");
            word = lost.unwrap().word.clone();
            known = look.found;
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
            let left = lost.0.unwrap().left_of(&text);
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
        let found = (
            places.len(),
            places[0].from,
            places[0].bytes,
            places[0].shortest,
        );
        assert_eq!(found, (1, 0, 100_000, 24));
    }
}
