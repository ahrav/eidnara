//! Reads one answer line from its text, once and in place: a value of another kind than the defined one, a
//! string where a number is defined among them, and every value of a member no shape defines are passed over
//! with their form checked and nothing kept.
//!
//! The request decode reads here too, for a provider's log alone: with the [`Reader`] it walks a request line of
//! 64 KiB or less that holds an object at its root and that it has refused, other than unread or as no JSON, to find
//! the member at fault. How far the walk goes, the module of the requests says. The reader accepts and refuses no
//! request line.

use crate::{MAX_LINE_BYTES, WORD_BYTES};

/// The text of a line given with or without its line feed; `None` when the line holds [`MAX_LINE_BYTES`] bytes or
/// more before its line feed, is no UTF-8, or holds no object at its root, which is then not read. A line feed
/// within the line is found by the [`Reader`], which takes none as white space and none inside a string.
pub(crate) fn text(line: &[u8]) -> Option<&str> {
    let line = line.strip_suffix(b"\n").unwrap_or(line);
    if line.len() >= MAX_LINE_BYTES || line.get(blank(line, 0)) != Some(&b'{') {
        return None;
    }
    std::str::from_utf8(line).ok()
}

/// A string of the line: its text between the quotes, and the count of bytes it decodes to. Nothing is allocated
/// for it until it is taken.
#[derive(Clone, Copy)]
pub struct Text<'a> {
    raw: &'a str,
    decoded: usize,
}

impl<'a> Text<'a> {
    /// Gives `write` the decoded text in order: each run of plain text, with the escaped character behind it.
    fn decode(self, mut write: impl FnMut(&str, Option<char>)) {
        let mut rest = self.raw;
        // The escapes were read once when the string was; one that does not read stands as it is.
        while let Some((plain, escaped)) = rest.split_once('\\') {
            let (taken, character) = escape(escaped.as_bytes(), true).unwrap_or((1, '\\'));
            write(plain, Some(character));
            rest = escaped.get(taken - 1..).unwrap_or_default();
        }
        write(rest, None);
    }

    /// Whether the string holds, decoded, at least the fewest and at most the most bytes given.
    pub(crate) fn within(&self, (fewest, most): (usize, usize)) -> bool {
        (fewest..=most).contains(&self.decoded)
    }

    /// The string, in one allocation of its own size.
    pub(crate) fn into_string(self) -> String {
        if self.decoded == self.raw.len() {
            return self.raw.to_owned();
        }
        let mut text = String::with_capacity(self.decoded);
        self.decode(|plain, escaped| {
            text.push_str(plain);
            text.extend(escaped);
        });
        text
    }

    /// The string as it is compared with a word or a name, with no allocation: its own text where no escape
    /// changes it, and its decoded text, in `spelled`, where that holds at most `N` bytes. A longer string with
    /// an escape is given as it stands on the line, which is no word or name of at most `N` bytes, since it
    /// holds a backslash.
    pub(crate) fn word<'b, const N: usize>(self, spelled: &'b mut [u8; N]) -> &'b str
    where
        'a: 'b,
    {
        if self.decoded == self.raw.len() || self.decoded > N {
            return self.raw;
        }
        let mut filled = 0;
        self.decode(|plain, escaped| {
            let mut utf8 = [0; 4];
            let escaped = escaped.map_or("", |escaped| &*escaped.encode_utf8(&mut utf8));
            for piece in [plain, escaped] {
                if let Some(room) = spelled.get_mut(filled..filled + piece.len()) {
                    room.copy_from_slice(piece.as_bytes());
                }
                filled += piece.len();
            }
        });
        let word = spelled.get(..filled);
        word.and_then(|word| std::str::from_utf8(word).ok())
            .unwrap_or(self.raw)
    }
}

/// The escape behind a backslash: the bytes it takes with its backslash, and the character it stands for. A
/// `strict` read fails on a surrogate with no partner; another read takes each `\u` escape alone, as a mark.
#[inline]
fn escape(bytes: &[u8], strict: bool) -> Option<(usize, char)> {
    // The value of four hex digits; a byte that is none sets a bit above them.
    let unit = |digits: &[u8]| {
        let digits = digits.first_chunk::<4>()?.map(|digit| match digit {
            b'0'..=b'9' => u32::from(digit - b'0'),
            b'a'..=b'f' => u32::from(digit - b'a') + 10,
            b'A'..=b'F' => u32::from(digit - b'A') + 10,
            _ => 1 << 16,
        });
        let unit = digits[0] << 12 | digits[1] << 8 | digits[2] << 4 | digits[3];
        (unit < 1 << 16).then_some(unit)
    };
    Some(match *bytes.first()? {
        plain @ (b'"' | b'\\' | b'/') => (2, char::from(plain)),
        b'b' => (2, '\u{8}'),
        b'f' => (2, '\u{c}'),
        b'n' => (2, '\n'),
        b'r' => (2, '\r'),
        b't' => (2, '\t'),
        b'u' => {
            let first = unit(&bytes[1..])?;
            match char::from_u32(first) {
                Some(character) => (6, character),
                None if !strict => (6, char::REPLACEMENT_CHARACTER),
                // A leading surrogate stands only directly ahead of the escape of its trailing one.
                None => {
                    let Some(b"\\u") = bytes.get(5..7) else {
                        return None;
                    };
                    let second = unit(&bytes[7..])?;
                    if !(0xd800..0xdc00).contains(&first) || !(0xdc00..0xe000).contains(&second) {
                        return None;
                    }
                    let scalar = 0x1_0000 + ((first - 0xd800) << 10 | (second - 0xdc00));
                    (12, char::from_u32(scalar)?)
                }
            }
        }
        _ => return None,
    })
}

/// The count of bytes of `bytes` ahead of its first quote, backslash or control character.
#[inline]
fn plain_run(bytes: &[u8]) -> usize {
    let ends = |byte: u8| byte == b'"' || byte == b'\\' || byte < 0x20;
    const ONES: u64 = u64::MAX / 255;
    let mut run = 0;
    while let Some(word) = bytes[run..].first_chunk() {
        // Behind 64 bytes of a long text, whole blocks are weighed without a branch on their bytes.
        if run == 64 {
            let blocks = bytes[run..].as_chunks::<64>().0.iter();
            let plain =
                |block: &&[u8; 64]| !block.iter().fold(false, |end, &byte| end | ends(byte));
            run += 64 * blocks.take_while(plain).count();
            if run > 64 {
                continue;
            }
        }
        // Eight bytes to a word: a byte that ends the run sets the high bit of its place in `ending`, and no
        // lower place is set without one.
        let word = u64::from_le_bytes(*word);
        let (quote, backslash) = (word ^ (ONES * 0x22), word ^ (ONES * 0x5c));
        let ending = (word.wrapping_sub(ONES * 0x20) & !word)
            | (quote.wrapping_sub(ONES) & !quote)
            | (backslash.wrapping_sub(ONES) & !backslash);
        if ending & (ONES << 7) != 0 {
            return run + (ending & (ONES << 7)).trailing_zeros() as usize / 8;
        }
        run += 8;
    }
    run + bytes[run..]
        .iter()
        .position(|&byte| ends(byte))
        .unwrap_or(bytes.len() - run)
}

/// The place of the first byte at or behind `at` that is no white space; a line feed is none, as a line has none.
#[inline]
fn blank(bytes: &[u8], mut at: usize) -> usize {
    while let Some(b' ' | b'\t' | b'\r') = bytes.get(at) {
        at += 1;
    }
    at
}

/// Reads a string from behind its opening quote, at `at`: the place of its closing quote, and the count of bytes
/// its escapes take beyond the bytes they decode to. A `strict` read fails on an escape of a surrogate with no
/// partner, and its count is exact.
#[inline]
fn quoted(bytes: &[u8], mut at: usize, strict: bool) -> Option<(usize, usize)> {
    let mut beyond = 0;
    loop {
        match *bytes.get(at)? {
            b'"' => return Some((at, beyond)),
            b'\\' => {
                let (taken, character) = escape(&bytes[at + 1..], strict)?;
                at += taken;
                beyond += taken - character.len_utf8();
            }
            // A control character.
            0..0x20 => return None,
            _ => at += plain_run(&bytes[at..]),
        }
    }
}

/// Reads a number at `at`, checking its form alone: the place behind it.
#[inline]
fn number(bytes: &[u8], start: usize) -> Option<usize> {
    let digits = |mut at: usize| {
        let from = at;
        while bytes.get(at).is_some_and(u8::is_ascii_digit) {
            at += 1;
        }
        (at > from).then_some(at)
    };
    let first = start + usize::from(bytes.get(start) == Some(&b'-'));
    let mut at = digits(first)?;
    // A number of several digits starts with none that is zero.
    if at > first + 1 && bytes[first] == b'0' {
        return None;
    }
    if bytes.get(at) == Some(&b'.') {
        at = digits(at + 1)?;
    }
    if let Some(b'e' | b'E') = bytes.get(at) {
        let signed = matches!(bytes.get(at + 1), Some(b'+' | b'-'));
        at = digits(at + 1 + usize::from(signed))?;
    }
    Some(at)
}

/// Reads a number or one of the names `true`, `false` and `null` at `at`: the place behind it.
#[inline]
fn scalar(bytes: &[u8], at: usize) -> Option<usize> {
    let name: &[u8] = match bytes.get(at)? {
        b't' => b"true",
        b'f' => b"false",
        b'n' => b"null",
        _ => return number(bytes, at),
    };
    bytes[at..].starts_with(name).then_some(at + name.len())
}

/// Passes over a member's name, which is not read as text, and its colon: the place behind the colon.
#[inline]
fn name(bytes: &[u8], at: usize) -> Option<usize> {
    let at = blank(bytes, at);
    if bytes.get(at) != Some(&b'"') {
        return None;
    }
    let colon = blank(bytes, quoted(bytes, at + 1, false)?.0 + 1);
    (bytes.get(colon) == Some(&b':')).then_some(colon + 1)
}

/// Passes over one value of any kind and depth, from `at` or the white space there, and checks its form alone:
/// the place behind it. A member's name and a string are not read as text, so an escape of an unpaired surrogate
/// passes, and a number may be one no type holds. It keeps one bit for each list or object open around the place
/// it reads, and allocates for them beyond the first 64.
fn pass(bytes: &[u8], mut at: usize) -> Option<usize> {
    // The lowest bit of `inner` stands for the innermost open list or object and is set for an object; the bits
    // above it stand for those around it, back to the last whole 64, and each whole 64 is a word of `outer`,
    // put there when the next one opens and taken back when it has closed.
    let (mut inner, mut depth, mut outer) = (0u64, 0usize, Vec::new());
    loop {
        at = blank(bytes, at);
        let opened = match bytes.get(at)? {
            b'"' => {
                at = quoted(bytes, at + 1, false)?.0 + 1;
                None
            }
            b'{' => Some(true),
            b'[' => Some(false),
            _ => {
                at = scalar(bytes, at)?;
                None
            }
        };
        if let Some(object) = opened {
            at = blank(bytes, at + 1);
            if bytes.get(at) != Some(if object { &b'}' } else { &b']' }) {
                if depth > 0 && depth % 64 == 0 {
                    outer.push(inner);
                }
                inner = inner << 1 | u64::from(object);
                depth += 1;
                if object {
                    at = name(bytes, at)?;
                }
                continue;
            }
            at += 1;
        }
        // A value is read to its end: each list or object that ends behind it is closed, up to a comma.
        loop {
            if depth == 0 {
                return Some(at);
            }
            let object = inner & 1 == 1;
            at = blank(bytes, at);
            match bytes.get(at)? {
                b',' => {
                    at += 1;
                    if object {
                        at = name(bytes, at)?;
                    }
                    break;
                }
                b'}' if object => {}
                b']' if !object => {}
                _ => return None,
            }
            at += 1;
            depth -= 1;
            inner = if depth > 0 && depth % 64 == 0 {
                outer.pop()?
            } else {
                inner >> 1
            };
        }
    }
}

/// A place in a line's text. Each read fails with `None` on a text that is no JSON, and the line is then
/// undecodable under the shape in hand.
#[derive(Clone)]
pub struct Reader<'a> {
    text: &'a str,
    at: usize,
}

impl<'a> Reader<'a> {
    pub(crate) fn new(text: &'a str) -> Self {
        Self { text, at: 0 }
    }

    /// The next byte that is no white space, left unread.
    pub(crate) fn peek(&mut self) -> Option<u8> {
        self.at = blank(self.text.as_bytes(), self.at);
        self.text.as_bytes().get(self.at).copied()
    }

    /// Reads `byte` where it is the next byte behind white space.
    fn take(&mut self, byte: u8) -> bool {
        let taken = self.peek() == Some(byte);
        self.at += usize::from(taken);
        taken
    }

    /// Whether nothing but white space is left.
    pub(crate) fn ended(&mut self) -> bool {
        self.peek().is_none()
    }

    /// Reads a list and calls `entry` for each entry; `false` for a value that is no list, which is passed over.
    pub(crate) fn list(&mut self, mut entry: impl FnMut(&mut Self) -> Option<()>) -> Option<bool> {
        if !self.take(b'[') {
            return self.pass().map(|()| false);
        }
        if self.take(b']') {
            return Some(true);
        }
        loop {
            entry(self)?;
            if self.take(b']') {
                return Some(true);
            }
            if !self.take(b',') {
                return None;
            }
        }
    }

    /// Moves to the value, in the list or the object that stands ahead, that holds the place `at`: it begins at it or
    /// ahead and ends at it or behind, or is no JSON from there on. Gives the value's name, which an entry of a list has not;
    /// `None` where no value holds the place, and for a value that is no list and no object.
    pub(crate) fn enter(&mut self, at: usize) -> Option<Option<Text<'a>>> {
        let end = match self.peek()? {
            b'{' => b'}',
            b'[' => b']',
            _ => return None,
        };
        self.at += 1;
        while self.peek()? != end {
            let mut name = None;
            if end == b'}' {
                name = Some(self.take(b'"').then(|| self.quoted())??);
                if !self.take(b':') {
                    return None;
                }
            }
            self.peek()?;
            let value = self.at;
            if value > at {
                return None;
            }
            if self.pass().is_none() || self.at >= at {
                self.at = value;
                return Some(name);
            }
            if !self.take(b',') {
                return None;
            }
        }
        None
    }

    /// Passes over one value of any kind and depth, checking its form alone.
    fn pass(&mut self) -> Option<()> {
        self.at = pass(self.text.as_bytes(), self.at)?;
        Some(())
    }

    /// Reads an object and calls `member` to read the value of each member whose name `names` holds, with the
    /// name's place there; every other member's value is passed over, and so is a value that is no object, which
    /// reads as an object with no member. Each name is read as text, so an escaped spelling of a name is that
    /// name. `None` also where a name is no Unicode text or a name of `names` stands twice.
    pub(crate) fn object<const N: usize>(
        &mut self,
        names: &[&str; N],
        mut member: impl FnMut(&mut Self, usize) -> Option<()>,
    ) -> Option<()> {
        // One bit of `seen` for each name.
        const { assert!(N <= u32::BITS as usize) };
        let mut seen = 0u32;
        if !self.take(b'{') {
            return self.pass();
        }
        if self.take(b'}') {
            return Some(());
        }
        loop {
            let name = self.take(b'"').then(|| self.quoted())??;
            if !self.take(b':') {
                return None;
            }
            // An escaped spelling is decoded only where it has a defined name's length.
            let defined = |defined: &&str| {
                let escaped = name.raw.len() > name.decoded && name.decoded == defined.len();
                name.raw == *defined || (escaped && name.word(&mut [0; WORD_BYTES.1]) == *defined)
            };
            match names.iter().position(defined) {
                Some(place) if seen & 1 << place != 0 => return None,
                Some(place) => {
                    seen |= 1 << place;
                    member(self, place)?;
                }
                None => self.pass()?,
            }
            if self.take(b'}') {
                return Some(());
            }
            if !self.take(b',') {
                return None;
            }
        }
    }

    /// Reads a string from behind its opening quote; one that is no Unicode text fails the read.
    fn quoted(&mut self) -> Option<Text<'a>> {
        let (end, beyond) = quoted(self.text.as_bytes(), self.at, true)?;
        let raw = self.text.get(self.at..end)?;
        self.at = end + 1;
        let decoded = raw.len() - beyond;
        Some(Text { raw, decoded })
    }

    /// Reads a member's string; `None` within stands for a value of another kind, which is passed over.
    pub(crate) fn string(&mut self) -> Option<Option<Text<'a>>> {
        if self.take(b'"') {
            return self.quoted().map(Some);
        }
        self.pass().map(|()| None)
    }

    /// Passes over the next value and gives its text as it stands on the line. A member defined as a number or a
    /// boolean is parsed from this text: of the texts that pass, `u32` and `u64` parse only a whole number that
    /// they hold, written with its digits alone, and `bool` only `true` and `false`. A string parses as neither
    /// whatever it holds, since its quotes are of its text.
    pub(crate) fn raw(&mut self) -> Option<&'a str> {
        self.peek()?;
        let from = self.at;
        self.pass()?;
        self.text.get(from..self.at)
    }
}
