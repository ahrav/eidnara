//! The lines of a transient tool's results ([`crate::transient`]) that come back later in the window, word for word, in
//! what the model says, in what it gives a call or in the result of a tool that is not listed.
//!
//! A reader that keeps such a text keeps [`CUT_LINE`] in the place of the line, and the words around it. The cut is made
//! at each reader: the daemon's copy of the window stays whole, since the rows that the model is served are made of it.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};
use std::hash::{BuildHasher, RandomState};
use std::ops::Range;
use std::sync::{Arc, LazyLock};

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
    /// Whether the window holds each result that a pass has seen ahead of its blocks.
    is_whole: bool,
    found: Looked,
    /// The results so far whose lines are not in `lines` yet. They are taken apart for the first block that is new.
    ahead: Vec<&'w WireBlock>,
    /// The beginnings of the lines, by their first [`LEAST_BYTES`], and whether a line goes on behind its beginning.
    lines: HashMap<&'w [u8], BTreeMap<&'w [u8], bool>>,
}

impl<'w> Look<'w> {
    pub(crate) fn new(known: &'w Looked, is_whole: bool) -> Self {
        Self {
            known,
            is_whole,
            found: Looked::new(),
            ahead: Vec::new(),
            lines: HashMap::new(),
        }
    }

    /// Takes in `result`, a listed one. What stands behind it can repeat its lines.
    pub(crate) fn add(&mut self, result: &'w WireBlock) {
        self.ahead.push(result);
    }

    pub(crate) fn into_found(self) -> Looked {
        self.found
    }

    /// Whether `block`, the one at `place`, repeats a line. Its words that a reader then cuts go to `words`. Of a block that
    /// `was_cut` by a process before this one, a result that has left the window can have held a line. Then each text that
    /// is long enough to hold one is cut whole.
    pub(crate) fn cuts(
        &mut self,
        place: (&str, usize),
        block: &'w WireBlock,
        was_cut: bool,
        words: &mut Vec<String>,
    ) -> bool {
        static KEYS: LazyLock<RandomState> = LazyLock::new(RandomState::new);
        let has_lines = !self.ahead.is_empty() || !self.lines.is_empty();
        if !has_lines && self.known.is_empty() && !was_cut {
            return false;
        }
        let texts = texts_of(block);
        let whole = texts.iter().map(|text| 0..text.len()).enumerate();
        let whole: Vec<_> = whole
            .filter(|(_, text)| text.len() >= LEAST_BYTES)
            .collect();
        if whole.is_empty() {
            return false;
        }
        let key = KEYS.hash_one((place, &texts));
        let is_known = !was_cut || self.is_whole;
        let mut places = match self.known.get(&key) {
            Some(places) => places.clone(),
            None if is_known => self.search(&texts),
            None => Vec::new(),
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

    fn search(&mut self, texts: &[&str]) -> Vec<(usize, Range<usize>)> {
        for line in self.ahead.drain(..).flat_map(texts_of).flat_map(str::lines) {
            let line = line.trim();
            if line.len() >= LEAST_BYTES {
                let beginning = &line.as_bytes()[..line.floor_char_boundary(MOST_BYTES)];
                let lines = self.lines.entry(&beginning[..LEAST_BYTES]).or_default();
                *lines.entry(beginning).or_default() |= beginning.len() < line.len();
            }
        }
        let mut places: Vec<(usize, Range<usize>)> = Vec::new();
        for (number, text) in texts.iter().enumerate() {
            let mut line_end = 0;
            for (at, head) in text.as_bytes().windows(LEAST_BYTES).enumerate() {
                let Some((line, goes_on)) = (self.lines.get(head))
                    .and_then(|lines| longest_at_start(lines, &text.as_bytes()[at..]))
                else {
                    continue;
                };
                if goes_on && line_end <= at {
                    line_end = text[at..].find('\n').map_or(text.len(), |end| at + end);
                }
                let end = if goes_on { line_end } else { at + line };
                match places.last_mut() {
                    Some((of, place)) if *of == number && at < place.end => {
                        place.end = place.end.max(end);
                    }
                    _ => places.push((number, at..end)),
                }
            }
        }
        places
    }
}

/// The heap bytes of `looked`. A map has room for up to twice its entries.
pub(crate) fn heap_bytes(looked: &Looked) -> usize {
    let places = looked.values().map(Vec::capacity).sum::<usize>();
    2 * looked.len() * size_of::<(u64, Vec<(usize, Range<usize>)>)>()
        + places * size_of::<(usize, Range<usize>)>()
}

/// The length of the longest of `lines` with which `text` begins, and whether that line goes on. The greatest line that
/// is no greater than `text` is it, or shares with `text` what a shorter one can be.
fn longest_at_start(lines: &BTreeMap<&[u8], bool>, mut text: &[u8]) -> Option<(usize, bool)> {
    loop {
        let (line, goes_on) = lines.range(..=text).next_back()?;
        let shared = line.iter().zip(text).take_while(|(a, b)| a == b).count();
        if shared == line.len() {
            return Some((shared, *goes_on));
        }
        text = &text[..shared];
    }
}

/// The texts of `block` that a reader can keep, and of a shell line its output alone: the person typed the rest.
fn texts_of(block: &WireBlock) -> Vec<&str> {
    fn strings<'v>(value: &'v Value, texts: &mut Vec<&'v str>) {
        match value {
            Value::String(text) => texts.push(text),
            Value::Array(items) => items.iter().for_each(|item| strings(item, texts)),
            Value::Object(fields) => fields.values().for_each(|value| strings(value, texts)),
            _ => {}
        }
    }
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

/// `text` as a reader keeps it, with [`CUT_LINE`] in the place of each of `words`. A word can run over an edge into the `lead`
/// ahead of it or the `tail` behind it, where `text` is a part of a longer one.
pub(crate) fn kept<'t>(
    words: Option<&Arc<[String]>>,
    [lead, text, tail]: [&'t str; 3],
) -> Cow<'t, str> {
    let Some(words) = words else {
        return Cow::Borrowed(text);
    };
    let whole = [lead, text, tail].concat();
    let (start, end) = (lead.len(), lead.len() + text.len());
    let found = words
        .iter()
        .flat_map(|word| whole.match_indices(word.as_str()));
    let mut places: Vec<_> = found.map(|(at, word)| (at, at + word.len())).collect();
    places.retain(|(from, to)| *from < end && start < *to);
    places.sort_unstable();
    let (mut kept, mut at) = (String::new(), start);
    for (from, to) in places {
        if from >= at || at == start {
            kept += whole.get(at..from).unwrap_or_default();
            kept += CUT_LINE;
        }
        at = at.max(to.min(end));
    }
    Cow::Owned(kept + &whole[at..end])
}

/// Cuts `words` out of each text in `value`.
pub(crate) fn cut_out(words: &Arc<[String]>, value: &mut Value) {
    match value {
        Value::String(text) => *text = kept(Some(words), ["", text, ""]).into_owned(),
        Value::Array(items) => items.iter_mut().for_each(|item| cut_out(words, item)),
        Value::Object(fields) => fields.values_mut().for_each(|value| cut_out(words, value)),
        _ => {}
    }
}

/// `block` as a reader keeps it, without `words`.
pub(crate) fn block_without(words: &Arc<[String]>, block: &WireBlock) -> WireBlock {
    let mut kind = serde_json::to_value(block.kind()).expect("a block is JSON");
    cut_out(words, &mut kind);
    WireBlock::bare(serde_json::from_value(kind).expect("a cut text is a text"))
}
