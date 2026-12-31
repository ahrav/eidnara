//! The expiry rule of Find as one pure function: the reference a provider is held to by the shared fixture, applied
//! before the results are cut. In this tree the crate's own tests, the conformance crate's scripted provider and
//! its case reader, a test of the gateway's scan and the gateway call it, and the TypeScript plugins apply the rule
//! with their own code.

/// The category under which a rejected approach is stored.
pub const REJECTED_APPROACH: &str = "REJECTED_APPROACH";

/// The labels a rejected approach's text may hold, the three required ones first.
const LABELS: [&str; 11] = [
    "Trigger",
    "Rejected strategy",
    "Rejection reason",
    "Safer alternative",
    "Preconditions",
    "Attempted approach",
    "Observed failure",
    "Root cause",
    "Recovery",
    "Non-applicable when",
    "Expires at",
];

/// How many labels at the head of [`LABELS`] are required.
const REQUIRED: usize = 3;

/// The position of `Expires at`, the last of [`LABELS`].
const EXPIRES_AT: usize = LABELS.len() - 1;

/// The latest expiry, 2^53 - 1, ECMAScript's `Number.MAX_SAFE_INTEGER`: the plugins' parse refuses a larger one.
const MAX_EXPIRY_MS: u64 = (1 << 53) - 1;

/// Whether a memory has expired at `now_ms`, milliseconds since 1970-01-01T00:00:00Z. A Find passes the instant
/// the provider received the request, for every memory of that Find alike, and applies this before it ranks and
/// cuts the results.
///
/// Only a memory of category [`REJECTED_APPROACH`] expires, and only when its whole `summary` parses and holds
/// an `Expires at` line at or before `now_ms`; the rationale takes no part. The summary splits into lines at each
/// line feed, a carriage return before it dropped, and a line blank after trimming is skipped. Every other line
/// is a label before its first colon and a value after it, each trimmed; the summary does not parse when a line
/// has no colon or begins with one, a label is repeated or is not one of the eleven labels of the contract
/// document, `Trigger`, `Rejected strategy` or `Rejection reason` is missing or blank, or `Expires at` is not
/// ASCII digits alone naming an integer from 1 to 2^53-1. Leading zeros are allowed. Trimming removes what
/// ECMAScript's `String.prototype.trim` removes, as the plugins do: U+FEFF among them, and not U+0085, unlike
/// [`str::trim`].
#[must_use]
pub fn expired(category: &str, summary: &str, now_ms: u64) -> bool {
    expires_at(category, summary).is_some_and(|at| at <= now_ms)
}

/// The instant from which [`expired`] holds of a memory, in milliseconds since 1970-01-01T00:00:00Z: `None` for a
/// memory that never expires. A prototype of outside seat h478 reads it for the state that a Find's answer names.
#[must_use]
pub fn expires_at(category: &str, summary: &str) -> Option<u64> {
    (category == REJECTED_APPROACH).then(|| expiry(summary))?
}

/// The expiry a summary names: `None` when it names none or does not parse.
fn expiry(summary: &str) -> Option<u64> {
    let mut values: [Option<&str>; LABELS.len()] = [None; LABELS.len()];
    for line in summary.split('\n') {
        // Trimming also removes a carriage return before the line feed.
        if js_trim(line).is_empty() {
            continue;
        }
        let (label, value) = line.split_once(':')?;
        let label = js_trim(label);
        let slot = LABELS.iter().position(|known| *known == label)?;
        if values[slot].replace(js_trim(value)).is_some() {
            return None;
        }
    }
    if values[..REQUIRED]
        .iter()
        .any(|value| value.is_none_or(str::is_empty))
    {
        return None;
    }
    let digits = values[EXPIRES_AT]?;
    // `parse` alone would also take a leading `+`.
    if !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let at = digits.parse::<u64>().ok()?;
    (1..=MAX_EXPIRY_MS).contains(&at).then_some(at)
}

/// `text` without the leading and trailing characters that ECMAScript's `String.prototype.trim` removes: its
/// white space (U+0009, U+000B, U+000C, U+0020, U+00A0, U+FEFF and the category Zs) and its line terminators
/// (U+000A, U+000D, U+2028, U+2029). The set is listed, not derived from [`char::is_whitespace`], so that it
/// stays ECMAScript's whatever Rust's tables do.
fn js_trim(text: &str) -> &str {
    text.trim_matches(|c: char| {
        matches!(
            c,
            '\u{9}'
                | '\u{a}'
                | '\u{b}'
                | '\u{c}'
                | '\u{d}'
                | ' '
                | '\u{a0}'
                | '\u{1680}'
                | '\u{2000}'
                ..='\u{200a}'
                    | '\u{2028}'
                    | '\u{2029}'
                    | '\u{202f}'
                    | '\u{205f}'
                    | '\u{3000}'
                    | '\u{feff}'
        )
    })
}
