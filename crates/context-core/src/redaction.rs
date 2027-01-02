//! Deterministic secret redaction backed by the in-tree scanner.

mod scanner;

use std::borrow::Cow;
use std::ops::Range;
use std::sync::LazyLock;

use secret_scanner::{
    ConstructionError, Finding, LimitExhausted, ScanError, ScanLimits, ScanProfile, ScanReport,
    Scanner, TextSpan,
};

pub const DETECTOR_ID: &str = "eidnara-secret-scanner";

/// Longest text `redact_durable_text` can inspect.
///
/// Above this the scan fails and the whole value is replaced by one placeholder,
/// because text that cannot be inspected cannot be shown to be secret-free. A
/// caller that must preserve its content has to reject the value at this length
/// instead of redacting it, since the placeholder is not recoverable.
pub const MAX_REDACTABLE_BYTES: usize = secret_scanner::MAX_INPUT_BYTES;

/// The placeholder of a secret whose kind no rule names, and of a whole text that is withheld.
pub const SECRET_PLACEHOLDER: &str = "<REDACTED:secret>";

const LABEL_WORDS: &[&str] = &[
    "key",
    "token",
    "secret",
    "password",
    "auth",
    "authorization",
    "bearer",
    "credential",
];
const LABEL_QUALIFIERS: &[&str] = &[
    "api",
    "access",
    // A qualifier missing here is not a cosmetic gap: a compound name whose only label word
    // is the bare `key` reduces to a structural label, and a structural label skips content
    // scanning. `signing_key` must not be read the way `target_key` is.
    "signing",
    "signature",
    "webhook",
    "encryption",
    "hmac",
    "master",
    "refresh",
    "private",
    "client",
    "auth",
    "authorization",
    "secret",
    "bearer",
    "session",
    "service",
    "x",
    "openai",
    "anthropic",
    "google",
    "github",
    "huggingface",
    "aws",
    "azure",
    // The scanner's KEY_QUALIFIERS carries these and its contract test requires names like
    // `dbapikey`, so a qualifier it recognises and this gate does not is a bypass. Only the
    // credential prefixes are mirrored: the scanner also lists payload and encoding words
    // (`hash`, `value`, `id`, `path`, `data`, `file`, `env`) for matching *after* a secret
    // word, and treating those as credential qualifiers would make `file_key` and `data_key`
    // credentials, which is the false positive the bare-`key` carve-out exists to avoid.
    "db",
    "database",
    "admin",
    "root",
    "app",
    "application",
    "consumer",
    "oauth",
    "jwt",
    "shared",
    "user",
    "vault",
    "gcp",
    "gitlab",
    "slack",
    "stripe",
    "twilio",
];
/// Payload and encoding words the scanner matches after a secret word.
/// `apikeyvalue` reads as `api_key_value`.
/// Rejecting them as label segments keeps `file_key`, `value_key`, and `keyid` structural.
const LABEL_AFFIXES: &[&str] = &[
    "b64", "base64", "data", "env", "file", "hash", "hex", "id", "name", "path", "plain", "prefix",
    "ref", "string", "text", "value",
];
/// Segments that mark a key as public, mirroring `secret_scanner`'s `NON_SECRET_KEY_MARKERS`.
/// The scanner reports no keyed finding for these markers, so `key_names_a_secret` treats
/// `public_token` as structural. Otherwise the key gate refuses a value the scanner stores.
const NON_SECRET_KEY_MARKERS: &[&str] = &["public", "pubkey", "publishable"];
/// Longest word in the three vocabularies plus a plural suffix bounds cover-scan spans.
const MAX_VOCABULARY_WORD_BYTES: usize = "authorization".len() + 1;

/// One scanner finding in the original UTF-8 input.
///
/// `offset` and `length` are byte counts, not character counts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detection {
    pub detector_id: &'static str,
    pub secret_type: String,
    pub offset: usize,
    pub length: usize,
}

/// Redacted text plus findings whose spans refer to the original input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Redaction {
    pub text: String,
    pub detections: Vec<Detection>,
}

/// Stable classification for scanner construction, limit, span, and policy failures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RedactionErrorKind {
    Construction,
    InputLimit,
    CandidateLimit,
    WorkLimit,
    /// A candidate's full match exceeded `secret_scanner::MAX_MATCH_BYTES`, so the scan stopped instead of dropping it.
    MatchLimit,
    /// A windowed scan accumulated more detections than its caller allows.
    DetectionLimit,
    InvalidSpan,
    UnknownRule,
    /// A field that must stay verbatim was found to hold a secret, so the
    /// write is refused rather than redacted: redaction would alias
    /// distinct values onto one placeholder.
    SecretDetected,
}

/// Redaction failure that omits input and secret material from diagnostics.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{}", redaction_error_message(.kind))]
pub struct RedactionError {
    pub(crate) kind: RedactionErrorKind,
}

impl RedactionError {
    #[must_use]
    pub const fn kind(self) -> RedactionErrorKind {
        self.kind
    }
}

fn redaction_error_message(kind: &RedactionErrorKind) -> &'static str {
    match kind {
        RedactionErrorKind::Construction => "secret redactor construction failed",
        RedactionErrorKind::InputLimit => "secret scan input limit exceeded",
        RedactionErrorKind::CandidateLimit => "secret scan candidate limit exceeded",
        RedactionErrorKind::WorkLimit => "secret scan work limit exceeded",
        RedactionErrorKind::MatchLimit => "secret scan match length limit exceeded",
        RedactionErrorKind::DetectionLimit => "secret scan detection limit exceeded",
        RedactionErrorKind::InvalidSpan => "secret scan produced an invalid span",
        RedactionErrorKind::UnknownRule => "secret scan produced an unclassified rule",
        RedactionErrorKind::SecretDetected => "secret-bearing field was rejected",
    }
}

impl From<ConstructionError> for RedactionError {
    fn from(_: ConstructionError) -> Self {
        Self {
            kind: RedactionErrorKind::Construction,
        }
    }
}

impl From<ScanError> for RedactionError {
    fn from(error: ScanError) -> Self {
        let kind = match error {
            ScanError::InputLimitExceeded => RedactionErrorKind::InputLimit,
            ScanError::InvalidSpan => RedactionErrorKind::InvalidSpan,
        };
        Self { kind }
    }
}

/// Produces deterministic redaction output.
pub struct Redactor {
    scanner: Scanner,
}

impl Redactor {
    /// Uses default scanner limits and reports construction failure without input data.
    pub fn new() -> Result<Self, RedactionError> {
        Self::with_limits(ScanLimits::default())
    }

    fn with_limits(limits: ScanLimits) -> Result<Self, RedactionError> {
        Ok(Self {
            scanner: Scanner::with_limits(ScanProfile::Comprehensive, limits)?,
        })
    }

    /// Returns no partial output when scanning exhausts a limit or yields an invalid span.
    pub fn redact(&self, input: &str) -> Result<Redaction, RedactionError> {
        let findings = WindowScan::new(self).findings(input, 0, true)?;
        scanner::render(input, scanner::describe_findings(input, &findings, 0)?)
    }

    /// Detections are counted after overlapping findings merge; exceeding `max_detections` returns before scanning later windows or rendering.
    pub fn redact_windowed(
        &self,
        input: &str,
        max_detections: usize,
    ) -> Result<Redaction, RedactionError> {
        let replacements = WindowScan::new(self).replacements(input, max_detections)?;
        scanner::render(input, replacements)
    }

    /// Verdict-only counterpart of [`Self::redact_windowed`]: stops at the first finding and renders no output.
    pub fn detect_windowed(&self, input: &str) -> Result<bool, RedactionError> {
        let mut scan = WindowScan::new(self);
        for (start, end) in scan_windows(input) {
            if !scan
                .findings(window(input, start, end)?, start, end == input.len())?
                .is_empty()
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Detects findings in bytes that need not be UTF-8.
    ///
    /// Valid UTF-8 uses [`Self::detect_windowed`] so byte and text scans share its window policy.
    /// Invalid UTF-8 is lossily decoded per window because U+FFFD expands to three UTF-8 bytes.
    pub fn detect_windowed_bytes(&self, bytes: &[u8]) -> Result<bool, RedactionError> {
        if let Ok(text) = std::str::from_utf8(bytes) {
            return self.detect_windowed(text);
        }
        self.detect_copying(&mut WindowScan::new(self), bytes)
    }

    /// Copies each window of the lossy decoding of `bytes` into a buffer and scans it.
    fn detect_copying(
        &self,
        scan: &mut WindowScan<'_>,
        bytes: &[u8],
    ) -> Result<bool, RedactionError> {
        let mut buffer = String::with_capacity(MAX_REDACTABLE_BYTES.min(bytes.len() + 3));
        // Byte offset of `buffer[0]` in the lossy text; zero marks the text's real left edge.
        let mut start = 0usize;
        for chunk in bytes.utf8_chunks() {
            let mut valid = chunk.valid();
            while !valid.is_empty() {
                let take = char_floor(valid, MAX_REDACTABLE_BYTES - buffer.len());
                if take == 0 {
                    // Sliding a full buffer frees at least one character because `WINDOW_OVERLAP_BYTES * 2 <= MAX_REDACTABLE_BYTES`.
                    debug_assert!(window_advance(&buffer) > 0);
                    if scan.slide(&mut buffer, &mut start)? {
                        return Ok(true);
                    }
                    continue;
                }
                buffer.push_str(&valid[..take]);
                valid = &valid[take..];
            }
            if !chunk.invalid().is_empty() {
                if buffer.len() + char::REPLACEMENT_CHARACTER.len_utf8() > MAX_REDACTABLE_BYTES
                    && scan.slide(&mut buffer, &mut start)?
                {
                    return Ok(true);
                }
                buffer.push(char::REPLACEMENT_CHARACTER);
            }
        }
        Ok(!scan.findings(&buffer, start, true)?.is_empty())
    }
}

/// One pass of overlapping windows over a text, in ascending order of `start`.
///
/// Each absolute byte position is claimed by exactly one window, so a finding
/// that two windows both see whole is reported once. Findings within
/// [`EDGE_MARGIN_BYTES`] behind an artificial start, or within [`CUT_MARGIN_BYTES`] ahead of an
/// artificial end, are left to the neighbouring window.
struct WindowScan<'a> {
    redactor: &'a Redactor,
    /// Scans as the build before this one did.
    earlier: bool,
    /// Absolute end of the range earlier windows have claimed.
    claimed_to: usize,
}

impl<'a> WindowScan<'a> {
    const fn new(redactor: &'a Redactor) -> Self {
        Self {
            redactor,
            earlier: false,
            claimed_to: 0,
        }
    }

    /// `start` is the window's byte offset in the full input; `is_last` indicates whether the window reaches its end.
    fn findings(
        &mut self,
        window: &str,
        start: usize,
        is_last: bool,
    ) -> Result<Vec<Finding>, RedactionError> {
        let scanner = &self.redactor.scanner;
        let (mut report, end_margin) = if self.earlier {
            (scanner.scan_earlier(window)?, EDGE_MARGIN_BYTES)
        } else {
            (scanner.scan(window)?, CUT_MARGIN_BYTES)
        };
        refuse_a_cut_short(&report)?;
        let keep_from_rel = if start == 0 { 0 } else { EDGE_MARGIN_BYTES };
        let keep_to_rel = if is_last {
            window.len()
        } else {
            window.len().saturating_sub(end_margin)
        };
        let claimed_to_rel = self.claimed_to.saturating_sub(start);
        report.findings.retain(|finding| {
            finding.full_span.start() >= keep_from_rel
                && finding.full_span.end() <= keep_to_rel
                && finding.full_span.end() > claimed_to_rel
        });
        self.claimed_to = start + keep_to_rel;
        Ok(report.findings)
    }

    /// What [`Redactor::redact_windowed`] replaces by this scan, which has seen no window yet:
    /// merged, so in the order of the text and without an overlap.
    fn replacements(
        mut self,
        input: &str,
        max_detections: usize,
    ) -> Result<Vec<scanner::Replacement>, RedactionError> {
        let mut replacements = Vec::new();
        for (start, end) in scan_windows(input) {
            let window = window(input, start, end)?;
            let findings = self.findings(window, start, end == input.len())?;
            scanner::merge_into(
                &mut replacements,
                scanner::describe_findings(window, &findings, start)?,
            );
            if replacements.len() > max_detections {
                return Err(RedactionError {
                    kind: RedactionErrorKind::DetectionLimit,
                });
            }
        }
        Ok(replacements)
    }

    /// Returns whether the scanned window held a finding.
    fn slide(&mut self, buffer: &mut String, start: &mut usize) -> Result<bool, RedactionError> {
        if !self.findings(buffer, *start, false)?.is_empty() {
            return Ok(true);
        }
        let cut = window_advance(buffer);
        buffer.drain(..cut);
        *start += cut;
        Ok(false)
    }
}

/// A scan that a limit cut short, or that skipped a candidate, does not show its text to be free
/// of secrets.
fn refuse_a_cut_short(report: &ScanReport) -> Result<(), RedactionError> {
    let kind = match report.limits_hit {
        None => return Ok(()),
        Some(LimitExhausted::Candidates) => RedactionErrorKind::CandidateLimit,
        Some(LimitExhausted::Work) => RedactionErrorKind::WorkLimit,
        Some(LimitExhausted::Match) => RedactionErrorKind::MatchLimit,
    };
    Err(RedactionError { kind })
}

/// Advances by all but the trailing `WINDOW_OVERLAP_BYTES`, cut back to a char boundary.
fn window_advance(window: &str) -> usize {
    char_floor(window, window.len().saturating_sub(WINDOW_OVERLAP_BYTES))
}

fn window(input: &str, start: usize, end: usize) -> Result<&str, RedactionError> {
    input.get(start..end).ok_or(RedactionError {
        kind: RedactionErrorKind::InvalidSpan,
    })
}

/// The overlap contains a complete maximum-size finding footprint, so at least one window scans each finding intact.
///
/// A match longer than the overlap can span two windows without either window containing the match whole;
/// the windowed scan cannot see such a match. Only matches seen whole by one window are either reported
/// or fail the scan closed with `MatchLimit`.
pub const WINDOW_OVERLAP_BYTES: usize = 96 * 1024;

const _: () = assert!(
    secret_scanner::MAX_MATCH_BYTES
        + 2 * secret_scanner::MAX_RULE_RADIUS
        + 2 * secret_scanner::MAX_LOCAL_CONTEXT_BYTES
        <= WINDOW_OVERLAP_BYTES
);
const _: () = assert!(WINDOW_OVERLAP_BYTES * 2 <= MAX_REDACTABLE_BYTES);

/// Distance from an artificial window edge within which a finding is deferred to the neighbouring window.
///
/// At an artificial end-of-slice, `\b` and `$` may match and lookarounds may observe no adjacent input,
/// and a rule's radius is clipped. The margin is the most context any rule reads past its match on one side.
pub const EDGE_MARGIN_BYTES: usize =
    secret_scanner::MAX_RULE_RADIUS + secret_scanner::MAX_LOCAL_CONTEXT_BYTES;

/// The same ahead of an artificial end. A quote that is still open there gives a shorter word, and one
/// that is open for more than the match limit ends the scan, so only a word this near the end is in
/// doubt. The scan of version 11 keeps the narrower margin that it had.
const CUT_MARGIN_BYTES: usize =
    secret_scanner::MAX_MATCH_BYTES + secret_scanner::MAX_LOCAL_CONTEXT_BYTES;

// A deferred finding lies within `MAX_MATCH_BYTES + CUT_MARGIN_BYTES` of the shared edge.
const _: () = assert!(EDGE_MARGIN_BYTES <= CUT_MARGIN_BYTES);
const _: () = assert!(
    secret_scanner::MAX_MATCH_BYTES + CUT_MARGIN_BYTES + EDGE_MARGIN_BYTES <= WINDOW_OVERLAP_BYTES
);
const _: () = assert!(EDGE_MARGIN_BYTES < MIN_WINDOW_ADVANCE_BYTES);

/// Yields `[start, end)` windows of at most `MAX_REDACTABLE_BYTES` whose starts fall on line boundaries and whose consecutive members share at least `WINDOW_OVERLAP_BYTES`.
/// A line longer than the window minus its overlap is split at a char boundary instead, so the walk always advances.
/// Input at or under `MAX_REDACTABLE_BYTES` is one window.
///
/// Each window is planned on demand, so a caller that stops at the first finding never pays for the rest.
fn scan_windows(input: &str) -> impl Iterator<Item = (usize, usize)> + '_ {
    let mut next_start = Some(0usize);
    std::iter::from_fn(move || {
        let start = next_start.take()?;
        let end = char_floor(input, start.saturating_add(MAX_REDACTABLE_BYTES));
        if end < input.len() {
            let target = char_floor(input, end - WINDOW_OVERLAP_BYTES);
            // The latest line start at or before `target` keeps the overlap at least as wide as required.
            // Only line starts at or past `floor` qualify, preventing a long line preceded by a short one from shrinking the advance to a few bytes.
            // A newline before `floor - 1` cannot qualify, and searching from byte 0 each iteration is quadratic in newline-sparse input.
            let floor = start + MIN_WINDOW_ADVANCE_BYTES;
            let search_from = char_floor(input, floor.saturating_sub(1)).min(target);
            let next = input[search_from..target]
                .rfind('\n')
                .map(|index| search_from + index + 1)
                .filter(|&line_start| line_start >= floor)
                .unwrap_or(target);
            next_start = Some(next.max(start + 1));
        }
        Some((start, end))
    })
}

/// Smallest distance one window start moves past the previous one.
const MIN_WINDOW_ADVANCE_BYTES: usize = (MAX_REDACTABLE_BYTES - WINDOW_OVERLAP_BYTES) / 2;

/// Largest char boundary at or below `index`, clamped to the input length.
fn char_floor(input: &str, index: usize) -> usize {
    let mut index = index.min(input.len());
    while !input.is_char_boundary(index) {
        index -= 1;
    }
    index
}

static REDACTOR: LazyLock<Result<Redactor, RedactionError>> = LazyLock::new(Redactor::new);

/// Transaction bodies carry many fields at once, so they scan under higher
/// candidate and work ceilings than a single durable field. Without them a
/// large transaction would exhaust the default budget and be replaced whole.
const TRANSACTION_SCAN_LIMITS: ScanLimits = ScanLimits {
    max_input_bytes: secret_scanner::MAX_INPUT_BYTES,
    max_candidates: 524_288,
    max_work_bytes: 1024 * 1024 * 1024,
};

const _: () = {
    let default = ScanLimits::DEFAULT;
    assert!(TRANSACTION_SCAN_LIMITS.max_candidates >= default.max_candidates);
    assert!(TRANSACTION_SCAN_LIMITS.max_work_bytes >= default.max_work_bytes);
    assert!(TRANSACTION_SCAN_LIMITS.max_input_bytes >= default.max_input_bytes);
};

static TRANSACTION_REDACTOR: LazyLock<Result<Redactor, RedactionError>> =
    LazyLock::new(|| Redactor::with_limits(TRANSACTION_SCAN_LIMITS));

fn redactor() -> Result<&'static Redactor, RedactionError> {
    REDACTOR.as_ref().map_err(|error| *error)
}

fn transaction_redactor() -> Result<&'static Redactor, RedactionError> {
    TRANSACTION_REDACTOR.as_ref().map_err(|error| *error)
}

/// Replaces the whole field when scanner construction or scanning fails.
pub fn redact_durable_text(input: &str) -> Redaction {
    redact_with(redactor(), input)
}

/// [`redact_durable_text`] for a caller that has to tell a failed scan from a replaced value.
pub fn try_redact_durable_text(input: &str) -> Result<Redaction, RedactionError> {
    redactor()?.redact(input)
}

fn redact_with(redactor: Result<&Redactor, RedactionError>, input: &str) -> Redaction {
    match redactor.and_then(|redactor| redactor.redact(input)) {
        Ok(redaction) => redaction,
        Err(_) => whole_placeholder(input),
    }
}

fn whole_placeholder(input: &str) -> Redaction {
    Redaction {
        text: SECRET_PLACEHOLDER.to_owned(),
        detections: vec![Detection {
            detector_id: DETECTOR_ID,
            secret_type: "secret".to_owned(),
            offset: 0,
            length: input.len(),
        }],
    }
}

/// The most of a longer text that [`redact_durable_fragment`] is given on each side of a
/// fragment: more than the longest match the scanner reports, and all that a rule reads around
/// one.
pub const FRAGMENT_CONTEXT_BYTES: usize = 64 * 1024;

const _: () =
    assert!(secret_scanner::MAX_MATCH_BYTES + EDGE_MARGIN_BYTES <= FRAGMENT_CONTEXT_BYTES);

/// Redacts `text`, a fragment of a longer text that stands there between `lead` and `tail`.
///
/// The three are scanned together, so a finding that the cut runs through leaves its
/// placeholder in the fragment on each side of the cut and none of its bytes in either.
/// Detections are positioned in `text`. The whole fragment is replaced when a scan fails, or
/// when a candidate that is over the match limit can reach into it. What a scan of `text` alone
/// finds is replaced as well, so no byte is kept that was withheld without the text beside it.
///
/// A `tail` at its bound can end inside the longer text. A named value whose quote is still open
/// there closes further on, and counts as a candidate that goes on to the end of `tail`.
///
/// Two credentials that a scan of the whole text withholds can still be stored in part. One runs
/// on for more than [`FRAGMENT_CONTEXT_BYTES`] behind the header or the name that shows it: a
/// fragment past that sees neither. The other stands in a row of candidates with no gap between
/// them that begins ahead of `lead`: the search begins inside the row, and can take every second
/// candidate where in the whole text it takes the others.
pub fn redact_durable_fragment(lead: &str, text: &str, tail: &str) -> Redaction {
    if lead.is_empty() && tail.is_empty() {
        return redact_durable_text(text);
    }
    let whole = [lead, text, tail].concat();
    let range = lead.len()..lead.len() + text.len();
    let reaches_in = |span: &TextSpan| span.start() < range.end && span.end() > range.start;
    // A character has four bytes at most, so a side that was cut is short of its bound by three at
    // most.
    let is_cut = tail.len() + 3 >= FRAGMENT_CONTEXT_BYTES;
    let redact = |redactor: &Redactor| {
        let report = if is_cut {
            redactor.scanner.scan_cut(&whole)?
        } else {
            redactor.scanner.scan(&whole)?
        };
        if report.limits_hit != Some(LimitExhausted::Match) || report.skipped.iter().any(reaches_in)
        {
            refuse_a_cut_short(&report)?;
        }
        let mut replacements = scanner::describe_findings(&whole, &report.findings, 0)?;
        let alone = redactor.scanner.scan(text)?;
        refuse_a_cut_short(&alone)?;
        replacements.extend(scanner::describe_findings(
            text,
            &alone.findings,
            lead.len(),
        )?);
        scanner::render(text, scanner::within(replacements, range.clone()))
    };
    redactor()
        .and_then(redact)
        .unwrap_or_else(|_| whole_placeholder(text))
}

/// Hands `write` the `text` as [`redact_windowed_durable_text`] left it in the build before this
/// one, whose scanner found less, or gives the error that it gave. The pieces can hold a
/// credential, so they serve to recognize what that build stored and are never stored
/// themselves. They come one by one, so a payload at the cap is not held a second time. On an
/// error what was written is no whole text.
pub fn write_earlier_windowed_durable_text(
    text: &str,
    max_detections: usize,
    write: impl FnMut(&str),
) -> Result<(), RedactionError> {
    let scan = WindowScan {
        earlier: true,
        ..WindowScan::new(redactor()?)
    };
    scanner::write_merged(text, &scan.replacements(text, max_detections)?, write)
}

/// The same for a `text` that one window holds, in one piece, as [`redact_durable_text`] left it:
/// where the scan failed, one placeholder.
pub fn earlier_durable_text(text: &str) -> String {
    debug_assert!(text.len() <= MAX_REDACTABLE_BYTES);
    let mut stored = String::with_capacity(text.len());
    match write_earlier_windowed_durable_text(text, usize::MAX, |piece| stored.push_str(piece)) {
        Ok(()) => stored,
        Err(_) => whole_placeholder(text).text,
    }
}

/// Redacts a transaction body under the transaction ceilings. Fails closed
/// the same way `redact_durable_text` does.
pub fn redact_transaction_durable_text(input: &str) -> Redaction {
    redact_with(transaction_redactor(), input)
}

/// Windowed redaction for content that is stored as itself, so no placeholder may stand in for the input on failure; callers must refuse the write on `Err`.
///
/// Input length is unbounded on this path; only the merged detection count is capped, at `max_detections`.
/// A match longer than [`WINDOW_OVERLAP_BYTES`] that straddles two windows is seen whole by neither and goes unreported.
pub fn redact_windowed_durable_text(
    input: &str,
    max_detections: usize,
) -> Result<Redaction, RedactionError> {
    redactor()?.redact_windowed(input, max_detections)
}

/// What scans of one text found, ahead of any mark. A text can be scanned in more than one setting, as by itself and
/// behind its name. A mark that the first scan sets can hide a larger secret from the second one, so the findings of all
/// of them are joined and the marks are set once. They stand in the order of their places, and no two overlap.
#[derive(Debug, Default)]
pub struct Findings(Vec<scanner::Replacement>);

impl Findings {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// What was found inside `range`, for the text that stands there by itself. A finding that reaches out of it is cut.
    #[must_use]
    pub fn within(&self, range: Range<usize>) -> Self {
        let found = scanner::reaching_into(&self.0, &range).iter();
        Self(found.filter_map(|found| found.within(&range)).collect())
    }

    /// The same findings in another spelling of the text, in which the byte at an offset stands `to` another one, and a later
    /// byte behind it.
    #[must_use]
    pub fn moved(self, to: impl Fn(usize) -> usize) -> Self {
        Self((self.0.into_iter().map(|found| found.moved(&to))).collect())
    }

    #[must_use]
    pub fn join(mut self, more: Self) -> Self {
        self.0.extend(more.0);
        Self(scanner::merge(self.0))
    }

    /// `input`, the text of the findings, with one mark for each group of them that overlap.
    pub fn mark(self, input: &str) -> Result<Redaction, RedactionError> {
        scanner::render(input, self.0)
    }
}

/// The findings by which [`redact_windowed_durable_text`] marks `input`, under no limit of their number.
pub fn find_windowed_durable_text(input: &str) -> Result<Findings, RedactionError> {
    let found = WindowScan::new(redactor()?).replacements(input, usize::MAX)?;
    Ok(Findings(found))
}

/// Windowed detection verdict; `Err` means the scan could not prove the input secret-free.
///
/// Input length is unbounded on this path; the walk stops at the first finding.
/// `Ok(false)` carries the [`WINDOW_OVERLAP_BYTES`] caveat: a match longer than the overlap that straddles two windows is not seen.
pub fn detect_windowed_durable_text(input: &str) -> Result<bool, RedactionError> {
    redactor()?.detect_windowed(input)
}

/// Windowed detection verdict over the lossy decoding of `bytes`; `Err` means the scan could not prove the input secret-free.
///
/// Input length is unbounded on this path; the walk stops at the first finding.
pub fn detect_windowed_durable_bytes(bytes: &[u8]) -> Result<bool, RedactionError> {
    redactor()?.detect_windowed_bytes(bytes)
}

/// Identifies the detector build that produced a redaction, for the audit
/// receipt a durable write records alongside it.
pub fn detector_revision() -> String {
    redactor().map_or_else(
        |_| "unavailable".to_owned(),
        |redactor| {
            let revision = redactor.scanner.revision();
            format!(
                "{}:{}:{}",
                revision.crate_version, revision.semantic_digest_version, revision.upstream_commit
            )
        },
    )
}

/// Digest of the rule semantics behind `redact_durable_text`, the windowed
/// paths, and `reject_secret_text`, or `None` when the detector could not be
/// built.
///
/// The digest covers the scan limits, so a receipt for a transaction-path
/// redaction records [`transaction_detector_semantic_digest`] instead.
pub fn detector_semantic_digest() -> Option<[u8; 32]> {
    semantic_digest_of(redactor())
}

/// Digest of the rule semantics behind `redact_transaction_durable_text` and
/// `reject_transaction_secret_text`, or `None` when the detector could not be
/// built.
pub fn transaction_detector_semantic_digest() -> Option<[u8; 32]> {
    semantic_digest_of(transaction_redactor())
}

fn semantic_digest_of(redactor: Result<&Redactor, RedactionError>) -> Option<[u8; 32]> {
    redactor
        .ok()
        .map(|redactor| redactor.scanner.semantic_digest())
}

/// Refuses `input` when the scanner classifies any of it as secret. Used
/// for fields that must stay verbatim, such as lookup keys and dedup
/// identities, where substituting a placeholder would merge distinct
/// values.
pub fn reject_secret_text(input: &str) -> Result<(), RedactionError> {
    reject(redact_durable_text(input))
}

/// Transaction-ceiling counterpart of `reject_secret_text`.
pub fn reject_transaction_secret_text(input: &str) -> Result<(), RedactionError> {
    reject(redact_transaction_durable_text(input))
}

fn reject(redaction: Redaction) -> Result<(), RedactionError> {
    if redaction.detections.is_empty() {
        Ok(())
    } else {
        Err(RedactionError {
            kind: RedactionErrorKind::SecretDetected,
        })
    }
}

/// Label for a key whose name alone marks its value secret, so a value
/// written under it is replaced even when the scanner finds nothing in it.
/// `None` when the name carries no secret word or carries one of
/// `NON_SECRET_KEY_MARKERS`, as in `public_token`.
pub fn secret_key_label(key: &str) -> Option<String> {
    key_names_a_secret(key).then(|| redaction_type_for_key(key))
}

/// `key` and `keys` name JSON map entries rather than secrets. They are excluded
/// case-insensitively; `api_key` remains protected.
///
/// Recognition matches [`secret_shaped_json_key`], so a separator-free compound such as
/// `apikey` is protected too. A narrower test leaves that value neither substituted nor
/// refused, because the leaf scanner sees only the value and gains no key context from it.
pub fn protected_json_key_label(key: &str) -> Option<String> {
    secret_shaped_json_key(key).then(|| redaction_type_for_key(key))
}

/// Returns a label only when `key` has a credential qualifier.
///
/// `api_key` and `private_key` carry one.
/// `target_key` and `model_key` reduce to the bare `key` label and name structural rows.
pub fn qualified_secret_key_label(key: &str) -> Option<String> {
    secret_key_label(key).filter(|label| !is_bare_key_label(label))
}

/// Whether a redaction label is the bare `key`/`keys`, which names a JSON map entry rather than a credential.
fn is_bare_key_label(label: &str) -> bool {
    label.eq_ignore_ascii_case("key") || label.eq_ignore_ascii_case("keys")
}

/// Whether a JSON field name has the shape the keyed scanner rules anchor on.
///
/// Keyed rules accept compound keys, unlike [`secret_key_label`].
/// Matching covers segments and the separator-free spelling of the same name.
/// Whole label words only: a substring test reads `author` as `auth`.
/// A substring test also misses `passWord`, whose split `pass_word` holds no label word.
///
/// `key` and `keys` are excluded case-insensitively, as in [`protected_json_key_label`].
pub fn secret_shaped_json_key(key: &str) -> bool {
    if is_bare_key_label(key) {
        return false;
    }
    if key_names_a_secret(key) {
        // A name whose label reduces to the bare `key` carries no credential qualifier, so
        // it names a structural row: `target_key` and `stream_key`, not `api_key`. Reading
        // it as a credential refuses ordinary vocabulary, and disagreeing with
        // `qualified_secret_key_label` would make one name structural to the identity gate
        // and secret to this one.
        return !is_bare_key_label(&redaction_type_for_key(key));
    }
    let joined = separate_words(key)
        .to_lowercase()
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect::<String>();
    undelimited_names_a_credential(&joined)
}

/// A full vocabulary cover must hold a label word and a non-`key` label segment.
///
/// A qualifier can precede the label and an affix can follow it.
/// [`vocabulary_reach`] searches both ends so `apikeyvalue` is classified like `api_key_value`.
/// A prefix-only walk classifies `apikeyvalue` as structural.
///
/// Affixes cover a name without qualifying it, so `keyvalue` and `keyid` stay structural
/// exactly as `key_value` and `key_id` do.
fn undelimited_names_a_credential(joined: &str) -> bool {
    if !LABEL_WORDS.iter().any(|word| joined.contains(word)) {
        return false;
    }
    let from_start = vocabulary_reach(joined, false);
    if !from_start[joined.len()] {
        return false;
    }
    let to_end = vocabulary_reach(joined, true);
    let mut names_a_label = false;
    let mut names_a_qualified_segment = false;
    for start in 0..joined.len() {
        if !from_start[start] {
            continue;
        }
        let last = (start + MAX_VOCABULARY_WORD_BYTES).min(joined.len());
        for end in start + 1..=last {
            if !to_end[end] {
                continue;
            }
            let word = &joined[start..end];
            if !names_a_vocabulary_word(word) {
                continue;
            }
            names_a_label |= names_a_label_word(word);
            names_a_qualified_segment |= is_label_segment(word) && plural_stem(word) != "key";
        }
    }
    names_a_label && names_a_qualified_segment
}

/// Returns positions reachable by a vocabulary cover from either end of `joined`.
/// A position both walks reach is a word boundary of some cover.
fn vocabulary_reach(joined: &str, reverse: bool) -> Vec<bool> {
    let length = joined.len();
    let mut reach = vec![false; length + 1];
    reach[if reverse { length } else { 0 }] = true;
    for step in 0..=length {
        let at = if reverse { length - step } else { step };
        if !reach[at] {
            continue;
        }
        for span in 1..=MAX_VOCABULARY_WORD_BYTES {
            let (start, end) = if reverse {
                match at.checked_sub(span) {
                    Some(start) => (start, at),
                    None => break,
                }
            } else if at + span <= length {
                (at, at + span)
            } else {
                break;
            };
            if names_a_vocabulary_word(&joined[start..end]) {
                reach[if reverse { start } else { end }] = true;
            }
        }
    }
    reach
}

/// Stemming `aws` yields `aw`, which no vocabulary holds, so a qualifier matches whole.
fn names_a_vocabulary_word(word: &str) -> bool {
    let stem = plural_stem(word);
    LABEL_WORDS.contains(&stem)
        || LABEL_QUALIFIERS.contains(&word)
        || LABEL_AFFIXES.contains(&word)
        || LABEL_AFFIXES.contains(&stem)
}

/// Whether `word` is a label word, tolerating a plural suffix as the segment test does.
fn names_a_label_word(word: &str) -> bool {
    LABEL_WORDS.contains(&plural_stem(word))
}

fn plural_stem(word: &str) -> &str {
    word.strip_suffix('s').unwrap_or(word)
}

fn key_names_a_secret(key: &str) -> bool {
    let lowered = separate_words(key).to_lowercase();
    let mut segments = lowered.split(|character: char| !character.is_ascii_alphanumeric());
    if segments
        .clone()
        .any(|segment| NON_SECRET_KEY_MARKERS.contains(&segment))
    {
        return false;
    }
    segments.any(|segment| {
        let stem = segment.strip_suffix('s').unwrap_or(segment);
        LABEL_WORDS.contains(&stem)
    })
}

/// Substrings that identify the `<LABEL_REDACTED>` and `<REDACTED:label>` marker shapes.
pub const REDACTION_TOKEN_MARKERS: &[&str] = &["_REDACTED>", "<REDACTED:"];

/// Recognizes both supported redaction marker shapes without validating labels.
#[must_use]
pub fn contains_redaction_token(text: &str) -> bool {
    REDACTION_TOKEN_MARKERS
        .iter()
        .any(|marker| text.contains(marker))
}

/// `text` with a blank in the place of each redaction marker of either shape, for a caller that asks what a text is about:
/// the words of a marker say nothing of that. A marker that was cut stays.
#[must_use]
pub fn without_redaction_tokens(text: &str) -> Cow<'_, str> {
    blank_redaction_tokens(text, |_| 1)
}

/// [`without_redaction_tokens`] with a blank for each byte of a marker, so that what stands behind it keeps its place.
#[must_use]
pub fn blanked_redaction_tokens(text: &str) -> Cow<'_, str> {
    blank_redaction_tokens(text, |length| length)
}

/// `text` with `blanks` of its length in the place of each redaction marker.
fn blank_redaction_tokens(text: &str, blanks: impl Fn(usize) -> usize) -> Cow<'_, str> {
    let mut kept = String::new();
    let mut from = 0;
    for (start, _) in text.match_indices('<') {
        let Some(length) = redaction_token_length(&text[start..]) else {
            continue;
        };
        kept.push_str(&text[from..start]);
        kept.extend(std::iter::repeat_n(' ', blanks(length)));
        from = start + length;
    }
    if from == 0 {
        return Cow::Borrowed(text);
    }
    kept.push_str(&text[from..]);
    Cow::Owned(kept)
}

/// The byte at which the first redaction marker of `text` begins.
#[must_use]
pub fn first_redaction_token(text: &str) -> Option<usize> {
    let mut starts = text.match_indices('<').map(|(start, _)| start);
    starts.find(|&start| redaction_token_length(&text[start..]).is_some())
}

/// The length of the redaction marker that `text` begins with.
fn redaction_token_length(text: &str) -> Option<usize> {
    let body = text.strip_prefix('<')?;
    let end = body.find(|character: char| {
        !character.is_ascii_alphanumeric() && !matches!(character, '_' | ':')
    })?;
    let name = &body[..end];
    let label = name
        .strip_prefix("REDACTED:")
        .or_else(|| name.strip_suffix("_REDACTED"))?;
    (body[end..].starts_with('>') && !label.is_empty() && !label.contains(':')).then_some(end + 2)
}

/// Maximum UTF-8 byte length of a key-derived redaction label.
pub const MAX_REDACTION_LABEL_BYTES: usize = 64;

/// The most bytes of the marker that stands for one finding. A finding has a byte at the least, so a text grows by no more
/// than this factor behind its scan.
pub const MAX_REDACTION_MARKER_BYTES: usize = "<REDACTED:>".len() + MAX_REDACTION_LABEL_BYTES;

fn redaction_type_for_key(key: &str) -> String {
    let label = separate_words(key)
        .to_lowercase()
        .split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|segment| is_label_segment(segment))
        .collect::<Vec<_>>()
        .join("_");
    if label.is_empty() {
        return "secret".to_owned();
    }
    if label.len() <= MAX_REDACTION_LABEL_BYTES {
        return label;
    }
    // Truncate on a segment boundary so the label stays a `_`-joined run of whole label
    // words. Cutting mid-segment would invent a word that no key contained.
    match label[..=MAX_REDACTION_LABEL_BYTES].rfind('_') {
        Some(boundary) if boundary > 0 => label[..boundary].to_owned(),
        _ => "secret".to_owned(),
    }
}

/// Splits camel case so `apiKey` yields the same segments as `api_key`.
fn separate_words(key: &str) -> String {
    let characters = key.chars().collect::<Vec<_>>();
    let mut separated = String::with_capacity(key.len() + 8);
    for (index, character) in characters.iter().copied().enumerate() {
        let previous = index.checked_sub(1).map(|earlier| characters[earlier]);
        let lower_to_upper = character.is_ascii_uppercase()
            && previous
                .is_some_and(|earlier| earlier.is_ascii_lowercase() || earlier.is_ascii_digit());
        // `URLToken` ends an acronym at the last capital of the run, so the boundary sits
        // before a capital whose successor is lowercase. Without it the key stays one
        // segment, `urltoken`, and no label word matches.
        let acronym_to_word = character.is_ascii_uppercase()
            && previous.is_some_and(|earlier| earlier.is_ascii_uppercase())
            && characters
                .get(index + 1)
                .is_some_and(|next| next.is_ascii_lowercase());
        if lower_to_upper || acronym_to_word {
            separated.push('_');
        }
        separated.push(character);
    }
    separated
}

fn is_label_segment(segment: &str) -> bool {
    let stem = segment.strip_suffix('s').unwrap_or(segment);
    LABEL_WORDS.contains(&stem) || LABEL_QUALIFIERS.contains(&segment)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each part of a text has the findings that stand in it, in whatever order the scans were joined. Rejects a join that
    /// leaves the later scan's findings behind the earlier one's, which a look for one place passes over.
    #[test]
    fn a_part_keeps_its_findings_whatever_order_they_were_joined_in() {
        let parts = ["lantern", "harbor", "mapleoar"].map(|word| {
            let secret = [word, "!kq7-9"].concat();
            format!("{word} GPG_PASSPHRASE={secret} set ")
        });
        let starts = [0, parts[0].len(), parts[0].len() + parts[1].len()];
        let mut joined = Findings::default();
        for at in [1, 2, 0] {
            let found = find_windowed_durable_text(&parts[at]).unwrap();
            joined = joined.join(found.moved(|place| place + starts[at]));
        }
        for (part, start) in parts.iter().zip(starts) {
            let marked = joined.within(start..start + part.len()).mark(part).unwrap();
            let word = part.split(' ').next().unwrap();
            let shown = format!("{word} GPG_PASSPHRASE=<REDACTED:password> set ");
            assert_eq!(marked.text, shown);
        }
        assert!(joined.within(0..starts[1] - 5).within(0..8).is_empty());
    }

    #[test]
    fn a_marker_of_either_shape_leaves_a_text_without_its_words() {
        for (text, plain) in [
            ("a KEY=<REDACTED:api_key>, b", "a KEY= , b"),
            ("a<GITHUB_PAT_REDACTED>b<REDACTED:password>", "a b "),
            ("<<JWT_REDACTED>>", "< >"),
        ] {
            assert_eq!(without_redaction_tokens(text), plain);
            let blanked = blanked_redaction_tokens(text);
            assert_eq!(blanked.len(), text.len());
            assert_eq!(
                blanked.split_whitespace().collect::<Vec<_>>(),
                plain.split_whitespace().collect::<Vec<_>>()
            );
        }
        assert_eq!(first_redaction_token("<a><<JWT_REDACTED>>"), Some(4));
        assert_eq!(first_redaction_token("a <REDACTED:pass"), None);
        for text in [
            "",
            "a < b, <REDACTED>, <_REDACTED>, <REDACTED:>",
            "<REDACTED:a b>, <REDACTED:pass",
            "a redacted password: <é_REDACTED>",
        ] {
            assert!(matches!(without_redaction_tokens(text), Cow::Borrowed(same) if same == text));
        }
    }

    fn check_windows(input: &str) -> Vec<(usize, usize)> {
        let windows = scan_windows(input).collect::<Vec<_>>();
        assert_eq!(windows[0].0, 0);
        assert_eq!(windows.last().unwrap().1, input.len());
        for pair in windows.windows(2) {
            let (first, second) = (pair[0], pair[1]);
            assert!(first.1 - first.0 <= MAX_REDACTABLE_BYTES);
            assert!(second.0 > first.0, "window start regressed: {pair:?}");
            assert!(
                first.1 - second.0 >= WINDOW_OVERLAP_BYTES,
                "overlap too small: {pair:?}"
            );
            assert!(
                second.0 - first.0 >= MIN_WINDOW_ADVANCE_BYTES,
                "advance too small: {pair:?}"
            );
            assert!(input.is_char_boundary(second.0));
        }
        windows
    }

    #[test]
    fn windows_start_on_line_boundaries_and_overlap_when_lines_are_short() {
        let input = "0123456789abcdef\n".repeat((3 * MAX_REDACTABLE_BYTES) / 17);
        let windows = check_windows(&input);
        assert!(windows.len() >= 3);
        for &(start, _) in &windows[1..] {
            assert_eq!(&input[start - 1..start], "\n");
        }
    }

    #[test]
    fn a_single_long_line_still_advances_by_the_minimum() {
        let mut input = "short\n".to_owned();
        input.push_str(&"y".repeat(2 * MAX_REDACTABLE_BYTES));
        let windows = check_windows(&input);
        assert!(windows.len() <= 2 * MAX_REDACTABLE_BYTES / MIN_WINDOW_ADVANCE_BYTES + 2);
    }

    #[test]
    fn windows_never_split_a_multibyte_char() {
        check_windows(&"π".repeat(MAX_REDACTABLE_BYTES));
        check_windows(&"\u{fffd}".repeat(MAX_REDACTABLE_BYTES));
    }

    #[test]
    fn short_input_uses_a_single_window() {
        assert_eq!(scan_windows("a\nb").collect::<Vec<_>>(), [(0, 3)]);
        assert_eq!(scan_windows("").collect::<Vec<_>>(), [(0, 0)]);
    }

    #[test]
    fn scanner_is_the_only_redaction_path() {
        let redaction = redact_durable_text("π password=hunter-two");
        assert_eq!(redaction.text, "π password=<REDACTED:password>");
        assert!(
            redaction
                .detections
                .iter()
                .all(|detection| detection.detector_id == DETECTOR_ID)
        );
    }

    /// The detector id is written into durable evidence rows, so its literal
    /// value is pinned here rather than compared with itself.
    #[test]
    fn detector_id_is_the_recorded_literal() {
        assert_eq!(DETECTOR_ID, "eidnara-secret-scanner");
    }

    #[test]
    fn each_redaction_path_reports_its_own_semantic_digest() {
        let default = detector_semantic_digest().unwrap();
        let transaction = transaction_detector_semantic_digest().unwrap();
        assert_ne!(default, transaction);
        assert_eq!(default, Redactor::new().unwrap().scanner.semantic_digest());
        assert_eq!(
            transaction,
            Redactor::with_limits(TRANSACTION_SCAN_LIMITS)
                .unwrap()
                .scanner
                .semantic_digest()
        );
    }

    #[test]
    fn established_key_labels_remain_stable() {
        for (key, expected) in [
            ("x_auth_token", "x_auth_token"),
            ("client_secret", "client_secret"),
            ("aws_secret", "aws_secret"),
            ("apiKey", "api_key"),
            ("apikey", "secret"),
        ] {
            assert_eq!(redaction_type_for_key(key), expected, "{key}");
        }
    }

    #[test]
    fn scanner_limits_fail_closed() {
        let redactor = Redactor::with_limits(ScanLimits {
            max_work_bytes: 1,
            ..ScanLimits::default()
        })
        .unwrap();
        assert_eq!(
            redactor.redact("password=secret").unwrap_err().kind(),
            RedactionErrorKind::WorkLimit
        );
    }

    #[test]
    fn diagnostics_never_include_input() {
        let sentinel = "privacy-sentinel-password=secret";
        let input = format!("{sentinel}{}", "x".repeat(secret_scanner::MAX_INPUT_BYTES));
        let error = Redactor::new()
            .unwrap()
            .redact(&input)
            .unwrap_err()
            .to_string();
        assert!(!error.contains(sentinel));
        assert!(!error.contains("secret="));
    }

    #[test]
    fn secret_shaped_keys_match_whole_label_words() {
        for key in [
            "passWord",
            "apikey",
            "authtoken",
            "api_key",
            "client_secret",
            "Authorization",
            "bearerToken",
        ] {
            assert!(
                secret_shaped_json_key(key),
                "expected {key} to be protected"
            );
        }
        for key in [
            "author",
            "authored_by",
            "key",
            "keys",
            "monkey",
            "keyboard",
            "display_path",
        ] {
            assert!(
                !secret_shaped_json_key(key),
                "expected {key} to stay writable"
            );
        }
    }

    #[test]
    fn only_qualified_key_names_mark_a_credential() {
        for key in [
            "api_key",
            "private_key",
            "access_key",
            "apiKey",
            "aws_secret_access_key",
        ] {
            assert!(
                qualified_secret_key_label(key).is_some(),
                "expected {key} to name a credential"
            );
        }
        for key in [
            "key",
            "keys",
            "last_model_key",
            "lineage_descent_target_key",
            "lineage_descent_source_key",
        ] {
            assert!(
                qualified_secret_key_label(key).is_none(),
                "expected {key} to name a structural row"
            );
        }
    }

    #[test]
    fn an_acronym_boundary_still_separates_label_words() {
        for key in ["URLToken", "SQLSecret", "APISecret", "AWSSecretKey"] {
            assert!(
                secret_shaped_json_key(key),
                "expected {key} to be protected"
            );
        }
    }
}

#[cfg(test)]
mod qualifier_chain_tests {
    use super::*;

    /// The bare-`key` carve-out must only exempt names with no credential qualifier. A
    /// qualifier absent from `LABEL_QUALIFIERS` makes a credential name reduce to the
    /// structural label `key`, and a structural label skips content scanning entirely.
    /// Both gates must agree on every name.
    #[test]
    fn a_credential_qualifier_keeps_a_key_name_scanned() {
        for key in [
            "api_key",
            "session_key",
            "private_key",
            "client_secret",
            "signing_key",
            "signingKey",
            "webhook_key",
            "encryption_key",
            "hmac_key",
            "master_key",
            "refresh_token",
            "signature_key",
        ] {
            assert!(
                secret_shaped_json_key(key),
                "{key} carries a credential qualifier and must be scanned"
            );
            assert!(
                qualified_secret_key_label(key).is_some(),
                "{key} must resolve to a qualified label"
            );
        }

        // The carve-out itself must survive: these carry no credential qualifier.
        for key in [
            "target_key",
            "stream_key",
            "primary_key",
            "key_id",
            "last_model_key",
            "key",
        ] {
            assert!(
                !secret_shaped_json_key(key),
                "{key} names a structural row and must stay writable"
            );
            assert!(qualified_secret_key_label(key).is_none(), "{key}");
        }
    }

    /// An undelimited name can chain several qualifiers before its label word, so stripping
    /// only the first leaves a remainder that matches nothing.
    #[test]
    fn chained_qualifiers_still_reach_the_label_word() {
        for key in ["awssecretaccesskey", "awsaccesskey", "clientsecretkey"] {
            assert!(secret_shaped_json_key(key), "{key} must be scanned");
        }
    }

    /// This gate keeps its own qualifier vocabulary, so it can silently fall behind the
    /// scanner's. These names are the ones `secret-scanner`'s own contract test requires
    /// the scanner to flag; a name the scanner treats as a credential must not be structural
    /// here, because structural means the value skips content scanning entirely.
    #[test]
    fn the_key_gate_agrees_with_the_scanner_contract_vocabulary() {
        for key in [
            "dbapikey",
            "databasepassword",
            "adminpassword",
            "rootpassword",
            "oauthtoken",
            "jwtsecret",
            "sharedsecret",
            "usertoken",
            "mastertoken",
            "servicekey",
            "vaultsecret",
            "slacktoken",
            "APIKEYVALUE",
            "tokenvalue",
            "secretname",
            "passwordhash",
        ] {
            assert!(
                secret_shaped_json_key(key),
                "the scanner flags {key}; this gate must not treat it as structural"
            );
        }

        // A payload word does not qualify a label word when it precedes or follows it.
        for key in [
            "file_key",
            "data_key",
            "env_key",
            "path_key",
            "value_key",
            "keyvalue",
            "keyid",
            "keyfile",
        ] {
            assert!(
                !secret_shaped_json_key(key),
                "{key} carries no credential qualifier and must stay writable"
            );
        }
    }

    /// Undelimited names follow delimiter-separated field-name semantics.
    /// A trailing qualifier is covered as well as a leading one.
    #[test]
    fn an_undelimited_name_is_gated_like_its_delimited_spelling() {
        for (delimited, undelimited) in [
            ("api_key_value", "apikeyvalue"),
            ("api_key_value", "APIKEYVALUE"),
            ("token_value", "tokenvalue"),
            ("secret_name", "secretname"),
            ("password_hash", "passwordhash"),
            ("aws_secret_access_key", "awssecretaccesskey"),
            ("api_keys", "apikeys"),
            ("key_value", "keyvalue"),
            ("key_id", "keyid"),
            ("key_file", "keyfile"),
            ("value_key", "valuekey"),
            ("file_key", "filekey"),
            ("data_key", "datakey"),
            ("public_key", "publickey"),
            ("public_token", "publictoken"),
            ("publishable_key", "publishablekey"),
        ] {
            assert_eq!(
                secret_shaped_json_key(delimited),
                secret_shaped_json_key(undelimited),
                "{delimited} and {undelimited} name the same field"
            );
        }
    }

    /// The scanner's `NON_SECRET_KEY_MARKERS` exclude a key from keyed findings, so the key
    /// gates must not read it as a credential either.
    #[test]
    fn public_marked_keys_are_structural_in_every_gate() {
        for key in [
            "public_token",
            "publicToken",
            "PUBLIC_SECRET",
            "publishable_key",
            "stripe_publishable_key",
            "pubkey_token",
        ] {
            assert!(!secret_shaped_json_key(key), "{key}");
            assert_eq!(secret_key_label(key), None, "{key}");
            assert_eq!(qualified_secret_key_label(key), None, "{key}");
            assert_eq!(protected_json_key_label(key), None, "{key}");
        }
        for key in ["api_token", "client_secret", "publicity_token"] {
            assert!(secret_shaped_json_key(key), "{key}");
            assert!(secret_key_label(key).is_some(), "{key}");
        }
    }

    /// The cover scan stops at [`MAX_VOCABULARY_WORD_BYTES`].
    #[test]
    fn the_vocabulary_stays_within_the_scan_bound() {
        for word in LABEL_WORDS
            .iter()
            .chain(LABEL_QUALIFIERS)
            .chain(LABEL_AFFIXES)
        {
            assert!(
                word.len() < MAX_VOCABULARY_WORD_BYTES,
                "{word} plus a plural exceeds the cover-scan span"
            );
        }
    }
}

#[cfg(test)]
mod credential_form_tests;
