//! The UTC time at the head of a line of the daemon's log.

/// The text of `line` behind a time `YYYY-MM-DDTHH:MM:SSZ` and a space, or `None` where the line begins otherwise.
pub fn text_of(line: &str) -> Option<&str> {
    let (time, text) = line.split_once(' ')?;
    let digits_as_zero = |c: char| if c.is_ascii_digit() { '0' } else { c };
    let shape: String = time.chars().map(digits_as_zero).collect();
    (shape == "0000-00-00T00:00:00Z").then_some(text)
}

/// `log` with each line's time left out. Panics on a line that has none.
pub fn texts_of(log: &str) -> String {
    let text = |line| text_of(line).unwrap_or_else(|| panic!("no time heads {line:?}"));
    log.split_inclusive('\n').map(text).collect()
}
