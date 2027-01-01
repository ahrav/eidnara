//! The lines of a transient tool's results ([`crate::transient`]) that come back later in the window, word for word, in
//! what the model says, in what it gives a call or in the result of a tool that is not listed.
//!
//! A reader that keeps such a text keeps [`CUT_LINE`] in the place of the line, and the words around it. The cut is made
//! at each reader: the daemon's copy of the window stays whole, since the rows that the model is served are made of it.

use std::collections::HashMap;
use std::hash::{BuildHasher, RandomState};
use std::ops::Range;
use std::sync::LazyLock;

use memory_store::{OutputKind, ResultBlockKind};
use serde_json::Value;

use crate::wire::{BlockKind, WireBlock};

/// Stands in a kept text in the place of a line of a listed result. It tells neither the line's length nor its source.
const CUT_LINE: &str = "[line withheld]";
/// A shorter line can stand in two texts by chance, and is kept.
const LEAST_BYTES: usize = 24;
/// A longer line is known by this beginning.
const MOST_BYTES: usize = 256;

/// Where a pass has cut each block that it looked at: the number of a text of the block, and the place in it. A block
/// stands here under a hash of its message, its index and its texts, and no word of a line does.
pub(crate) type Looked = HashMap<u64, Vec<(usize, Range<usize>)>>;

/// The look of one pass for the lines of the listed results that stand ahead of a block in its window. Ahead of it alone,
/// so that no later pass finds another line in the block.
pub(crate) struct Look<'w> {
    /// What the session's last pass found. A block that stands here is not searched again.
    known: &'w Looked,
    /// Whether the window begins as the last pass saw it, so that no compaction has taken a result.
    is_whole: bool,
    pub(crate) found: Looked,
    /// The listed results so far.
    pub(crate) ahead: Vec<&'w WireBlock>,
    /// Their lines, in batches of results that stand beside each other. They are taken apart for the first block that is
    /// new, and a batch takes in the one before where it holds as many, so that none is taken apart at each later result.
    batches: Vec<(Range<usize>, Lines<'w>)>,
}

impl<'w> Look<'w> {
    pub(crate) fn new(known: &'w Looked, is_whole: bool) -> Self {
        Self {
            known,
            is_whole,
            found: Looked::new(),
            ahead: Vec::new(),
            batches: Vec::new(),
        }
    }

    /// Whether `block`, the one at `place`, repeats a line. Its words that a reader then cuts go to `words`. Of a block that
    /// `was_cut` by a process before this one, a result that has left the window can have held a line. Then each text that
    /// is long enough to hold one is cut whole.
    pub(crate) fn cuts(
        &mut self,
        place: (&str, usize),
        block: &WireBlock,
        was_cut: bool,
        words: &mut Vec<String>,
    ) -> bool {
        static KEYS: LazyLock<RandomState> = LazyLock::new(RandomState::new);
        if self.ahead.is_empty() && self.known.is_empty() && !was_cut {
            return false;
        }
        let texts = texts_of(block);
        let long = texts.iter().enumerate();
        let long = long.filter(|(_, text)| text.len() >= LEAST_BYTES);
        let whole: Vec<_> = long.map(|(at, text)| (at, 0..text.len())).collect();
        if whole.is_empty() {
            return false;
        }
        let key = KEYS.hash_one((place, &texts));
        let mut places = match self.known.get(&key) {
            Some(places) => places.clone(),
            None if was_cut && !self.is_whole => Vec::new(),
            None => self.search(&texts),
        };
        if was_cut && places.is_empty() {
            places = whole;
        }
        let found = places.iter().map(|(text, at)| &texts[*text][at.clone()]);
        words.extend(found.map(str::to_owned));
        let cuts = !places.is_empty();
        self.found.insert(key, places);
        cuts
    }

    /// Whether `row`, one of Pi whose content is a text and of which the codec makes no block, repeats a line.
    pub(crate) fn finds(&mut self, row: Option<&Value>) -> bool {
        let text = row.and_then(|row| row.pointer("/message/content")?.as_str());
        text.is_some_and(|text| !self.search(&[text]).is_empty())
    }

    fn search(&mut self, texts: &[&str]) -> Vec<(usize, Range<usize>)> {
        let (newest, end) = (self.batches.last(), self.ahead.len());
        let mut from = newest.map_or(0, |(of, _)| of.end);
        if from < end {
            while let Some((of, _)) = self.batches.pop_if(|(of, _)| end - from >= of.len()) {
                from = of.start;
            }
            let lines = self.ahead[from..].iter();
            let lines = lines.flat_map(|result| texts_of(result));
            let lines = lines.flat_map(str::lines).map(str::trim);
            let lines = lines.filter(|line| line.len() >= LEAST_BYTES).map(|line| {
                let beginning = &line[..line.floor_char_boundary(MOST_BYTES)];
                (beginning, beginning.len() < line.len())
            });
            self.batches.push((from..end, Lines::of(lines)));
        }
        let found = texts.iter().enumerate().flat_map(|(number, text)| {
            let batches = self.batches.iter();
            let places = batches.flat_map(|(_, lines)| lines.places_in(text));
            let places = joined(places.collect()).into_iter();
            places.map(move |place| (number, place))
        });
        found.collect()
    }
}

/// Lines to find in a text. Each is known by its bytes, and one that `goes_on` by its beginning alone.
pub(crate) struct Lines<'l> {
    /// In their order, each with the place behind that of the longest one that it begins with, or 0.
    sorted: Vec<(&'l [u8], bool, usize)>,
    /// Where those stand that share their first [`LEAST_BYTES`].
    heads: HashMap<&'l [u8], Range<usize>>,
    /// By [`mark_of`], whether a line begins so. It spares most places of a text the look into `heads`.
    marks: Vec<bool>,
}

/// `places` in their order, those that overlap as one.
fn joined(mut places: Vec<Range<usize>>) -> Vec<Range<usize>> {
    places.sort_by_key(|place| place.start);
    places.dedup_by(|next, last| {
        let joins = next.start < last.end;
        last.end = last.end.max(if joins { next.end } else { 0 });
        joins
    });
    places
}

/// A hash of the first bytes of `text`, which has [`LEAST_BYTES`] or more.
fn mark_of(text: &[u8]) -> usize {
    let first = u64::from_le_bytes(text[..8].try_into().expect("eight bytes"));
    (first.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 48) as usize
}

impl<'l> Lines<'l> {
    fn of(lines: impl Iterator<Item = (&'l str, bool)>) -> Self {
        let lines = lines.map(|(line, goes_on)| (line.as_bytes(), goes_on, 0));
        let mut sorted: Vec<_> = lines.collect();
        // Of two that are equal the one that goes on comes first, and stays.
        sorted.sort_unstable_by(|a, b| a.0.cmp(b.0).then(b.1.cmp(&a.1)));
        sorted.dedup_by_key(|line| line.0);
        let (mut heads, mut marks) = (HashMap::<_, Range<usize>>::new(), vec![false; 1 << 16]);
        let mut shorter: Vec<usize> = Vec::new();
        for at in 0..sorted.len() {
            let line = sorted[at].0;
            let is_no_part = |one: &usize| !line.starts_with(sorted[*one].0);
            while shorter.last().is_some_and(is_no_part) {
                shorter.pop();
            }
            sorted[at].2 = shorter.last().map_or(0, |one| one + 1);
            shorter.push(at);
            heads.entry(&line[..LEAST_BYTES]).or_insert(at..at).end = at + 1;
            marks[mark_of(line)] = true;
        }
        Self {
            sorted,
            heads,
            marks,
        }
    }

    /// What `words` cuts out of a text.
    pub(crate) fn of_words(words: &'l [String]) -> Self {
        Self::of(words.iter().map(|word| (word.as_str(), false)))
    }

    /// The places in `text` where a line stands. Within one that is longer than a listed line is known by, and so a place
    /// that a look has joined before, no other is looked for.
    fn places_in(&self, text: &str) -> Vec<Range<usize>> {
        let (mut places, mut line_end, mut from) = (Vec::new(), 0, 0);
        for (at, head) in text.as_bytes().windows(LEAST_BYTES).enumerate() {
            let is_marked = at >= from && self.marks[mark_of(head)];
            let Some(alike) = is_marked.then(|| self.heads.get(head)).flatten() else {
                continue;
            };
            let Some((line, goes_on)) = self.longest_of(alike, &text.as_bytes()[at..]) else {
                continue;
            };
            if goes_on && line_end <= at {
                line_end = text[at..].find('\n').map_or(text.len(), |end| at + end);
            }
            let end = if goes_on { line_end } else { at + line };
            from = if line > MOST_BYTES { end } else { from };
            places.push(at..end);
        }
        places
    }

    /// The length of the longest line `alike` with which `text` begins, and whether it goes on. The greatest that is no
    /// greater than `text` begins with each such line.
    fn longest_of(&self, alike: &Range<usize>, text: &[u8]) -> Option<(usize, bool)> {
        let lines = &self.sorted[alike.clone()];
        let mut behind = alike.start + lines.partition_point(|line| line.0 <= text);
        if behind == alike.start {
            return None;
        }
        let greatest = self.sorted[behind - 1].0;
        let shared = greatest.iter().zip(text);
        let shared = shared.take_while(|(a, b)| a == b).count();
        while behind > 0 {
            let (line, goes_on, shorter) = self.sorted[behind - 1];
            if line.len() <= shared {
                return Some((line.len(), goes_on));
            }
            behind = shorter;
        }
        None
    }

    /// The part `at` of `text` as a reader keeps it, with [`CUT_LINE`] in the place of each line, or of its part there.
    pub(crate) fn cut(&self, text: &str, at: Range<usize>) -> String {
        let (mut kept, mut behind) = (String::new(), at.start);
        for place in joined(self.places_in(text)) {
            let (from, to) = (place.start.max(at.start), place.end.min(at.end));
            if from < to {
                kept += &text[behind..from];
                kept += CUT_LINE;
                behind = to;
            }
        }
        kept + &text[behind..at.end]
    }

    /// Cuts the lines out of each text in `value`.
    pub(crate) fn cut_out_of(&self, value: &mut Value) {
        match value {
            Value::String(text) => *text = self.cut(text, 0..text.len()),
            Value::Array(items) => items.iter_mut().for_each(|item| self.cut_out_of(item)),
            Value::Object(fields) => fields.values_mut().for_each(|value| self.cut_out_of(value)),
            _ => {}
        }
    }
}

/// The heap bytes of `looked`. A map has room for up to twice its entries.
pub(crate) fn heap_bytes(looked: &Looked) -> usize {
    let places = looked.values().map(Vec::capacity).sum::<usize>();
    2 * looked.len() * size_of::<(u64, Vec<(usize, Range<usize>)>)>()
        + places * size_of::<(usize, Range<usize>)>()
}

/// Adds each string of `value`, at any depth, to `texts`.
pub(crate) fn strings<'v>(value: &'v Value, texts: &mut Vec<&'v str>) {
    match value {
        Value::String(text) => texts.push(text),
        Value::Array(items) => items.iter().for_each(|item| strings(item, texts)),
        Value::Object(fields) => fields.values().for_each(|value| strings(value, texts)),
        _ => {}
    }
}

/// The texts of `block` that a reader can keep, and of a shell line its output alone: the person typed the rest.
pub(crate) fn texts_of(block: &WireBlock) -> Vec<&str> {
    let mut texts = Vec::new();
    match block.kind() {
        BlockKind::Text { text } => match block.shell_output.clone() {
            Some(output) => texts.extend(text.get(output)),
            None => texts.push(text),
        },
        BlockKind::Reasoning { text, .. } => texts.push(text),
        BlockKind::ToolCall { input, .. } => strings(input, &mut texts),
        BlockKind::ToolResult { output, .. } => match &output.kind {
            OutputKind::Text { text } | OutputKind::ErrorText { text } => texts.push(text),
            OutputKind::Json { value } | OutputKind::ErrorJson { value } => {
                strings(value, &mut texts);
            }
            OutputKind::ExecutionDenied { reason } => texts.extend(reason.as_deref()),
            OutputKind::Content { blocks } | OutputKind::ErrorContent { blocks } => {
                texts.extend(blocks.iter().filter_map(|block| match &block.kind {
                    ResultBlockKind::Text { text } => Some(text.as_str()),
                    _ => None,
                }));
            }
        },
        _ => {}
    }
    texts
}

/// `block` as a reader keeps it, without `words`.
pub(crate) fn block_without(words: &[String], block: &WireBlock) -> WireBlock {
    let mut kind = serde_json::to_value(block.kind()).expect("a block is JSON");
    Lines::of_words(words).cut_out_of(&mut kind);
    WireBlock::bare(serde_json::from_value(kind).expect("a cut text is a text"))
}
