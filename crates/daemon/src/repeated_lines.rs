//! The lines of a transient tool's results ([`crate::transient`]) that come back later in the window, word for word, in
//! what the model says, in what it gives a call or in the result of a tool that is not listed.
//!
//! A reader that keeps such a text keeps [`CUT_LINE`] in the place of the line, and the words around it. The cut is made
//! at each reader: the daemon's copy of the window stays whole, since the rows that the model is served are made of it.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::hash::{BuildHasher, RandomState};
use std::ops::Range;
use std::sync::LazyLock;

use memory_store::{OutputKind, ResultBlockKind};
use serde_json::Value;

use crate::transient::REPEATS;
use crate::wire::{BlockKind, WireBlock, block_digest};

/// Stands in a kept text in the place of a line of a listed result. It tells neither the line's length nor its source.
pub(crate) const CUT_LINE: &str = "[line withheld]";
/// A shorter line can stand in two texts by chance, and is kept.
const LEAST_BYTES: usize = 24;
/// So many lines of one block, and all ways to take some of them, are compared with what an earlier list left of it.
const MOST_GROWN: usize = 6;
/// A longer line is known by this beginning.
pub(crate) const MOST_BYTES: usize = 256;

/// How far a cut goes from the place where a line begins.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Reach {
    Line,
    /// A longer line goes on behind the beginning by which it is known.
    LinesEnd,
    /// A text that is withheld whole is known by its beginning too.
    TextsEnd,
}

/// What a reader cuts out of a text, by the first [`MOST_BYTES`] of it at most.
pub(crate) type Cut = (String, Reach);

/// What is cut out of the blocks of one message, by their indexes.
pub(crate) type Cuts = BTreeMap<usize, Vec<Cut>>;

/// Where a block holds what is cut out of it: the number of a text of the block, and the place in it.
type Place = (usize, Range<usize>, Reach);

/// What a pass has found in each block that it looked at, each line at one of its places. A block stands here under a hash of
/// its message, its index and its texts, beside one of the listed results ahead of it, and no word of a line does.
pub(crate) type Looked = HashMap<u64, (u64, Vec<Place>)>;

/// What a look finds in one block.
pub(crate) struct Found {
    pub(crate) cuts: Vec<Cut>,
    /// What stands in the place of the block's digest: [`REPEATS`], with a digest of what is left of it where that is known.
    pub(crate) word: String,
    /// Whether the block was changed since a pass stored its word.
    pub(crate) is_edited: bool,
    /// Whether `cuts` are all that an earlier pass cut, so that the block is known to be the one of that word.
    pub(crate) is_all: bool,
}

#[cfg(test)]
thread_local! {
    /// How many bytes this thread has looked at for a cut, each as often as it did.
    pub(crate) static LOOKED_AT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The key of these hashes, which no other process has.
static KEYS: LazyLock<RandomState> = LazyLock::new(RandomState::new);

/// The look of one pass for the lines of the listed results that stand ahead of a block in its window. Ahead of it alone,
/// so that no later pass finds another line in the block.
pub(crate) struct Look<'w> {
    /// What the session's last pass found. A block that stands here behind the same results is not searched again.
    known: &'w Looked,
    pub(crate) found: Looked,
    /// The listed results so far, and a hash of them.
    ahead: (Vec<Vec<&'w str>>, u64),
    /// Their lines, in batches of results that stand beside each other. They are taken apart for the first block that is
    /// new, and a batch takes in the one before where it holds as many, so that none is taken apart at each later result.
    batches: Vec<(Range<usize>, Lines<'w>)>,
}

impl<'w> Look<'w> {
    pub(crate) fn new(known: &'w Looked) -> Self {
        Self {
            known,
            found: Looked::new(),
            ahead: (Vec::new(), 0),
            batches: Vec::new(),
        }
    }

    /// Whether no listed result stands ahead.
    pub(crate) fn is_first(&self) -> bool {
        self.ahead.0.is_empty()
    }

    /// Takes in a listed result, which holds `texts`, for the blocks behind it.
    pub(crate) fn pass_by(&mut self, texts: Vec<&'w str>) {
        self.ahead.1 = KEYS.hash_one((self.ahead.1, &texts));
        self.ahead.0.push(texts);
    }

    /// Where in `content`, the blocks of the message `mid`, the one stands that the last pass of this process saw at `index`:
    /// another can have come ahead of it. One that was changed in its place stands there.
    pub(crate) fn place_of(
        &self,
        (mid, index): (&str, usize),
        content: &[WireBlock],
    ) -> Option<usize> {
        let (was, _) = self.known.get(&KEYS.hash_one((mid, index)))?;
        let is_it = |block: &WireBlock| KEYS.hash_one(texts_of(block)) == *was;
        let stays = content.get(index).is_some_and(is_it);
        let moved = (!stays).then(|| content.iter().position(is_it)).flatten();
        Some(moved.unwrap_or(index))
    }

    /// What is cut out of the `block` at `place`, which holds `texts`, where it repeats a line. A line that an earlier pass of
    /// this process found stays out, whatever became of the result. `stored` is the word that a pass has stored of a block that
    /// it cut. The result can have left the window since. So what another process cut, or what stood in another text, is found
    /// again only where it leaves what the word tells of, and else each text that is long enough to hold a line is cut whole.
    pub(crate) fn cuts(
        &mut self,
        place: (&str, usize),
        (texts, block): (&[&str], Option<&WireBlock>),
        stored: Option<&str>,
    ) -> Option<Found> {
        if self.ahead.0.is_empty() && self.known.is_empty() && stored.is_none() {
            return None;
        }
        let (at, key) = (KEYS.hash_one(place), KEYS.hash_one((place, texts)));
        let text = KEYS.hash_one(texts);
        let was_another = (self.known.get(&at)).is_some_and(|(earlier, _)| *earlier != text);
        let long = texts.iter().enumerate();
        let long = long.filter(|(_, text)| text.len() >= LEAST_BYTES);
        let whole = long.map(|(number, text)| {
            let (known_by, reach) = beginning_of(text, Reach::TextsEnd);
            (number, 0..known_by.len(), reach)
        });
        let whole: Vec<Place> = whole.collect();
        let known = self.known.get(&key);
        let places = known.into_iter().flat_map(|(_, places)| places.clone());
        let mut places: HashSet<Place> = places.collect();
        let is_as_before = known.is_some_and(|(ahead, _)| *ahead == self.ahead.1);
        if !is_as_before && !whole.is_empty() {
            places.extend(self.search(texts));
        }
        let mut places = Vec::from_iter(places);
        let cuts_of = |places: &[Place]| -> Vec<Cut> {
            let found = places.iter();
            let found = found.map(|(text, at, reach)| (texts[*text][at.clone()].into(), *reach));
            BTreeSet::from_iter(found).into_iter().collect()
        };
        let left_by = |cuts: &[Cut]| {
            let lines = Lines::of_cuts(cuts);
            let left = texts.iter().map(|text| lines.cut(text, 0..text.len()));
            let block = block.map(|block| block_digest(&block_without(cuts, block)));
            let left = format!("{:?}", (left.collect::<Vec<_>>(), block));
            format!("{REPEATS}:{}", &crate::sha256_hex(left.as_bytes())[..32])
        };
        let mut cuts = cuts_of(&places);
        // A list that grew since has more lines than the word tells of.
        let some_leave = |word: &str| {
            let some = |which: usize| {
                let some = cuts.iter().enumerate();
                let some = some.filter(|(number, _)| which >> number & 1 == 1);
                left_by(&some.map(|(_, cut)| cut.clone()).collect::<Vec<_>>()) == word
            };
            left_by(&cuts) == word || cuts.len() <= MOST_GROWN && (1..1 << cuts.len()).any(some)
        };
        let is_all =
            stored.is_none_or(|word| !cuts.is_empty() && (known.is_some() || some_leave(word)));
        let tells = stored.is_some_and(|word| word != REPEATS);
        let is_edited = stored.is_some() && (was_another || !is_all && tells && !cuts.is_empty());
        if !is_all {
            (cuts, places) = (cuts_of(&whole), whole.clone());
        }
        let is_whole = whole.iter().all(|place| places.contains(place));
        let word = match stored {
            _ if is_edited => REPEATS.to_owned(),
            Some(word) if !is_all || is_as_before || is_whole => word.to_owned(),
            _ => left_by(&cuts),
        };
        let is_cut = stored.is_some() || !cuts.is_empty();
        self.found.insert(key, (self.ahead.1, places));
        if is_cut {
            self.found.insert(at, (text, Vec::new()));
        }
        is_cut.then_some(Found {
            cuts,
            word,
            is_edited,
            is_all,
        })
    }

    fn search(&mut self, texts: &[&str]) -> Vec<Place> {
        let (newest, end) = (self.batches.last(), self.ahead.0.len());
        let mut from = newest.map_or(0, |(of, _)| of.end);
        if from < end {
            while let Some((of, _)) = self.batches.pop_if(|(of, _)| end - from >= of.len()) {
                from = of.start;
            }
            let lines = self.ahead.0[from..].iter();
            let lines = lines.flatten().copied();
            let lines = lines.flat_map(str::lines).map(str::trim);
            let lines = lines.filter(|line| line.len() >= LEAST_BYTES);
            let lines = lines.map(|line| beginning_of(line, Reach::LinesEnd));
            self.batches.push((from..end, Lines::of(lines)));
        }
        let mut found = BTreeMap::new();
        for (number, text) in texts.iter().enumerate() {
            for (batch, (_, lines)) in self.batches.iter().enumerate() {
                for (at, line) in lines.found_in(text) {
                    let (begins, reach, _) = lines.sorted[line];
                    let place = (number, at..at + begins.len(), reach);
                    found.entry((number, batch, line)).or_insert(place);
                }
            }
        }
        found.into_values().collect()
    }
}

/// Lines to find in a text.
pub(crate) struct Lines<'l> {
    /// In their order, each with the place behind that of the longest one that it begins with, or 0.
    sorted: Vec<(&'l str, Reach, usize)>,
    /// Where those stand that share their first [`LEAST_BYTES`].
    heads: HashMap<&'l [u8], Range<usize>>,
    /// By [`mark_of`], whether a line begins so. It spares most places of a text the look into `heads`.
    marks: Vec<bool>,
}

/// What `text` is known by, and how far it is cut: to `reach` where it is longer.
fn beginning_of(text: &str, reach: Reach) -> (&str, Reach) {
    let known_by = &text[..text.floor_char_boundary(MOST_BYTES)];
    let is_whole = known_by.len() == text.len();
    (known_by, if is_whole { Reach::Line } else { reach })
}

/// A hash of the first bytes of `text`, which has [`LEAST_BYTES`] or more.
fn mark_of(text: &[u8]) -> usize {
    let first = u64::from_le_bytes(text[..8].try_into().expect("eight bytes"));
    (first.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 48) as usize
}

impl<'l> Lines<'l> {
    fn of(lines: impl Iterator<Item = (&'l str, Reach)>) -> Self {
        let mut sorted: Vec<_> = lines.map(|(line, reach)| (line, reach, 0)).collect();
        // Of two that are equal the one that reaches further comes first, and stays.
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
            if let Some(one) = shorter.last() {
                // Where this one stands the shorter one does too, and its cut can go further.
                (sorted[at].1, sorted[at].2) = (sorted[at].1.max(sorted[*one].1), one + 1);
            }
            shorter.push(at);
            let head = &line.as_bytes()[..LEAST_BYTES];
            heads.entry(head).or_insert(at..at).end = at + 1;
            marks[mark_of(head)] = true;
        }
        Self {
            sorted,
            heads,
            marks,
        }
    }

    /// What `cuts` leave out of a text.
    pub(crate) fn of_cuts(cuts: impl IntoIterator<Item = &'l Cut>) -> Self {
        Self::of(
            cuts.into_iter()
                .map(|(line, reach)| (line.as_str(), *reach)),
        )
    }

    /// Each place in `text` at which a line begins, in their order, with the longest one that does.
    fn found_in(&self, text: &str) -> impl Iterator<Item = (usize, usize)> {
        let heads = text.as_bytes().windows(LEAST_BYTES).enumerate();
        heads.filter_map(|(at, head)| {
            let is_marked = self.marks[mark_of(head)];
            let alike = is_marked.then(|| self.heads.get(head)).flatten()?;
            Some((at, self.longest_of(alike, &text.as_bytes()[at..])?))
        })
    }

    /// The places that are cut out of `text`, in their order, those that overlap as one.
    pub(crate) fn places_in(&self, text: &str) -> Vec<Range<usize>> {
        #[cfg(test)]
        LOOKED_AT.set(LOOKED_AT.get() + text.len());
        let (mut places, mut line_end) = (Vec::<Range<usize>>::new(), 0);
        for (at, line) in self.found_in(text) {
            let (begins, reach, _) = self.sorted[line];
            if reach == Reach::LinesEnd && line_end <= at {
                line_end = text[at..].find('\n').map_or(text.len(), |end| at + end);
                #[cfg(test)]
                LOOKED_AT.set(LOOKED_AT.get() + line_end - at);
            }
            let end = match reach {
                Reach::Line => at + begins.len(),
                Reach::LinesEnd => line_end,
                Reach::TextsEnd => text.len(),
            };
            match places.last_mut().filter(|last| at < last.end) {
                Some(last) => last.end = last.end.max(end),
                None => places.push(at..end),
            }
        }
        places
    }

    /// Which is the longest line of `alike` with which `text` begins. The greatest that is no greater than `text` begins with
    /// each such line.
    fn longest_of(&self, alike: &Range<usize>, text: &[u8]) -> Option<usize> {
        let lines = &self.sorted[alike.clone()];
        let mut behind = alike.start + lines.partition_point(|line| line.0.as_bytes() <= text);
        if behind == alike.start {
            return None;
        }
        let greatest = self.sorted[behind - 1].0.as_bytes();
        let shared = greatest.iter().zip(text);
        let shared = shared.take_while(|(a, b)| a == b).count();
        #[cfg(test)]
        LOOKED_AT.set(LOOKED_AT.get() + shared);
        while behind > 0 {
            let (line, _, shorter) = self.sorted[behind - 1];
            if line.len() <= shared {
                return Some(behind - 1);
            }
            behind = shorter;
        }
        None
    }

    /// [`without`] the places that are cut out of `text`.
    pub(crate) fn cut(&self, text: &str, at: Range<usize>) -> String {
        without(&self.places_in(text), text, at)
    }

    /// Cuts the lines out of each text in the members `fields` of `value`.
    pub(crate) fn cut_out_of(&self, value: &mut Value, fields: &[&str]) {
        for field in fields {
            self.cut_each(value.pointer_mut(field).unwrap_or(&mut Value::Null));
        }
    }

    fn is_in(&self, text: &str) -> bool {
        text.len() >= LEAST_BYTES && !self.places_in(text).is_empty()
    }

    fn cut_each(&self, value: &mut Value) {
        match value {
            Value::String(text) => *text = self.cut(text, 0..text.len()),
            Value::Array(items) => items.iter_mut().for_each(|item| self.cut_each(item)),
            // Two names that are cut would be one, so the object goes whole.
            Value::Object(fields) if fields.keys().any(|name| self.is_in(name)) => {
                *value = CUT_LINE.into();
            }
            Value::Object(fields) => fields.values_mut().for_each(|value| self.cut_each(value)),
            _ => {}
        }
    }
}

/// The part `at` of `text` as a reader keeps it, with [`CUT_LINE`] in the place of each of `places`, or of its part there.
pub(crate) fn without(places: &[Range<usize>], text: &str, at: Range<usize>) -> String {
    let (mut kept, mut behind) = (String::new(), at.start);
    for place in places {
        let (from, to) = (place.start.max(at.start), place.end.min(at.end));
        if from < to {
            kept += &text[behind..from];
            kept += CUT_LINE;
            behind = to;
        }
    }
    kept + &text[behind..at.end]
}

/// The heap bytes of `looked`. A map has room for up to twice its entries.
pub(crate) fn heap_bytes(looked: &Looked) -> usize {
    let places = looked.values().map(|(_, places)| places.capacity());
    2 * looked.len() * size_of::<(u64, (u64, Vec<Place>))>()
        + places.sum::<usize>() * size_of::<Place>()
}

/// The heap bytes of `cuts`, whose nodes have room for up to eleven messages' worth of a block each.
pub(crate) fn heap_bytes_of(cuts: &Cuts) -> usize {
    let lines = cuts.values().flatten();
    11 * size_of::<(usize, Vec<Cut>)>() * cuts.len().div_ceil(5)
        + lines
            .map(|(line, _)| 2 * size_of::<Cut>() + line.len())
            .sum::<usize>()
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
                strings(value, &mut texts);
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

/// `block` as a reader keeps it, without `cuts`. Its ids and names stay.
pub(crate) fn block_without(cuts: &[Cut], block: &WireBlock) -> WireBlock {
    let mut kind = serde_json::to_value(block.kind()).expect("a block is JSON");
    Lines::of_cuts(cuts).cut_out_of(&mut kind, &["/text", "/input", "/output", "/filename"]);
    WireBlock::bare(serde_json::from_value(kind).expect("a cut text is a text"))
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    /// What is cut out of `text` by a plain look for each line at each place, by the definition of [`Reach`].
    fn plainly(lines: &[(String, Reach)], text: &str) -> Vec<Range<usize>> {
        let mut is_cut = vec![0; text.len()];
        let mut group = 0;
        for at in 0..text.len() {
            let here = &text.as_bytes()[at..];
            let ends = lines
                .iter()
                .filter(|(line, _)| here.starts_with(line.as_bytes()));
            let ends = ends.map(|(line, reach)| match reach {
                Reach::Line => at + line.len(),
                Reach::LinesEnd => at + text[at..].find('\n').unwrap_or(here.len()),
                Reach::TextsEnd => text.len(),
            });
            let Some(end) = ends.max() else { continue };
            group += usize::from(is_cut[at] == 0);
            is_cut[at..end].fill(group);
        }
        let groups = (1..=group).map(|group| {
            let from = is_cut.iter().position(|one| *one == group).unwrap();
            from..1 + is_cut.iter().rposition(|one| *one == group).unwrap()
        });
        groups.collect()
    }

    /// A text of few letters, so that lines begin with each other, overlap and come back.
    fn pieces(most: usize) -> impl Strategy<Value = String> {
        let piece = prop::sample::select(vec![
            "a",
            "b",
            "€",
            "ab",
            "aaaaaaaaaaaa",
            "abababababab",
            "\n",
        ]);
        prop::collection::vec(piece, 0..most).prop_map(|pieces| pieces.concat())
    }

    proptest! {
        /// The expected places come from a look with no table, no order and no shared beginnings.
        #[test]
        fn a_scan_finds_what_a_plain_look_finds(
            lines in prop::collection::vec((pieces(60), 0..3usize, 24..80usize), 1..6),
            around in prop::collection::vec((pieces(12), any::<prop::sample::Index>()), 1..8),
        ) {
            let reaches = [Reach::Line, Reach::LinesEnd, Reach::TextsEnd];
            // Beside each line stands a beginning of it, which can reach further.
            let lines = lines.iter().flat_map(|(line, reach, shorter)| {
                let line = line.replace('\n', "");
                [(MOST_BYTES, *reach), (*shorter, (*reach + 1) % 3)].map(|(most, reach)| {
                    (line[..line.floor_char_boundary(most)].to_owned(), reaches[reach])
                })
            });
            let lines: Vec<_> = lines.filter(|(line, _)| line.len() >= LEAST_BYTES).collect();
            prop_assume!(!lines.is_empty());
            let text = around.iter().map(|(text, line)| text.clone() + &line.get(&lines).0);
            let text: String = text.collect();
            prop_assert_eq!(Lines::of_cuts(&lines).places_in(&text), plainly(&lines, &text));
        }
    }

    /// Each of many results has a block behind it. A block repeats a line of the oldest result, of one in the middle and of the
    /// newest, so a look that forgets a batch misses one. The batches stay few, and no result is taken apart for each block.
    #[test]
    fn many_results_stand_in_few_batches() {
        let line = |number: usize| format!("the line of the made result {number}");
        let block = |text: &str| -> WireBlock {
            serde_json::from_value(serde_json::json!({ "kind": { "type": "text", "text": text } }))
                .unwrap()
        };
        let results: Vec<_> = (0..100).map(|number| block(&line(number))).collect();
        let known = Looked::new();
        let mut look = Look::new(&known);
        for (number, result) in results.iter().enumerate() {
            look.pass_by(texts_of(result));
            let text = [0, number / 2, number].map(line).join("; ");
            let cuts = look.cuts(("m", number), (&[&text], None), None);
            let cuts = cuts.unwrap().cuts;
            let lines = Lines::of_cuts(&cuts);
            assert_eq!(lines.cut(&text, 0..text.len()), [CUT_LINE; 3].join("; "));
            assert!(look.batches.len() <= 7, "{number}: {}", look.batches.len());
        }
    }

    /// A run of one letter repeats its line at each place. They are one place, and not one for each letter.
    #[test]
    fn places_that_overlap_are_joined_as_they_are_found() {
        let lines = [("c".repeat(24), Reach::Line)];
        let run = "c".repeat(100_000);
        let places = Lines::of_cuts(&lines).places_in(&run);
        assert_eq!((places.len(), &places[0]), (1, &(0..run.len())));
    }
}
