use std::sync::LazyLock;

use aho_corasick::{AhoCorasick, AhoCorasickBuilder, AhoCorasickKind, MatchKind};
use regex::bytes::{Captures, Regex};

use crate::MAX_LOCAL_CONTEXT_BYTES;
use crate::api::REVISION;
use crate::rules::CredentialForm;
use crate::rules::{
    CodeReferenceGate, EntropySpec, LocalContextSpec, OfflineValidationKind, OfflineValidationSpec,
    RULES_THIS_BUILD_ADDS, Rule, RuleSet, TOKEN_GROUP,
};
use crate::{
    Finding, LimitExhausted, MAX_MATCH_BYTES, RuleSource, ScanError, ScanLimits, ScanProfile,
    ScanReport, TextSpan,
};

#[derive(Debug)]
enum Abort {
    Work,
    /// The candidate is over [`MAX_MATCH_BYTES`]. What it withholds ends at this offset or ahead of it.
    Match(usize),
    Invalid(ScanError),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CandidateSpans {
    full: TextSpan,
    value: TextSpan,
    reported: TextSpan,
    key: Option<TextSpan>,
}

impl From<ScanError> for Abort {
    fn from(error: ScanError) -> Self {
        Self::Invalid(error)
    }
}

pub(crate) fn evaluate(
    rules: &RuleSet,
    profile: ScanProfile,
    limits: ScanLimits,
    semantic_digest: [u8; 32],
    input: &str,
) -> Result<ScanReport, ScanError> {
    evaluate_as(
        rules,
        profile,
        limits,
        semantic_digest,
        Build::Current,
        input,
    )
}

/// Adds to `report`, of the scan of an `input` that is cut at its end, each named value in quotes that
/// is still open there. It has no closing quote and so no match. Where it began more than
/// [`MAX_MATCH_BYTES`] ahead of the end, it is a candidate over that limit wherever it closes.
pub(crate) fn skip_open_values(
    rules: &RuleSet,
    profile: ScanProfile,
    limits: ScanLimits,
    input: &str,
    report: &mut ScanReport,
) -> Result<(), ScanError> {
    let bytes = input.as_bytes();
    for rule in rules.preselect(profile, bytes) {
        let Some(regex) = &rule.open_regex else {
            continue;
        };
        if add_work(&mut report.work_bytes, bytes.len(), limits.max_work_bytes).is_err() {
            report.limits_hit = Some(LimitExhausted::Work);
            break;
        }
        let Some(captures) = regex.captures(bytes) else {
            continue;
        };
        let key_group = rule.declaration.key_group.as_deref();
        let names_a_secret = key_group
            .and_then(|group| captures.name(group))
            .is_none_or(|key| has_secret_key_token(key.as_bytes()));
        if let Some(value) = captures.get(0)
            && value.len() > MAX_MATCH_BYTES
            && names_a_secret
        {
            report.limits_hit.get_or_insert(LimitExhausted::Match);
            record_skipped(&mut report.skipped, input, value.start(), value.end())?;
        }
    }
    Ok(())
}

/// The build whose scan an evaluation makes.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Build {
    Current,
    /// The build with scanner version 11, whose replays are recognized: without [`RULES_THIS_BUILD_ADDS`],
    /// with the edges that the corpus gives a token, with the words around a token asked for by
    /// each rule that mirrors the corpus, and with a field's value left where more text follows it
    /// on its line.
    Earlier,
}

impl Build {
    pub(crate) fn lacks(self, rule: &Rule) -> bool {
        self == Self::Earlier && RULES_THIS_BUILD_ADDS.contains(&rule.declaration.name.as_str())
    }

    /// The second pattern of `rule`, searched for behind the first. The first is the corpus's own,
    /// so whatever the build before found is found, wherever a match of the second one ends.
    fn edged(self, rule: &Rule) -> Option<&regex::bytes::Regex> {
        rule.edged_regex.as_ref().filter(|_| self == Self::Current)
    }

    /// The words around a token say nothing about it. Around a value that reads as a name, they
    /// are what tells that it is one. Such a value is left alone without them where only the wider
    /// edges end it ([`is_left_alone`]).
    fn asks_the_context(self, rule: &Rule, value: &[u8]) -> bool {
        !rule.declaration.known_by_shape || self == Self::Earlier || reads_as_a_name(value)
    }
}

pub(crate) fn evaluate_as(
    rules: &RuleSet,
    profile: ScanProfile,
    limits: ScanLimits,
    semantic_digest: [u8; 32],
    build: Build,
    input: &str,
) -> Result<ScanReport, ScanError> {
    if input.len() > limits.max_input_bytes {
        return Err(ScanError::InputLimitExceeded);
    }
    let bytes = input.as_bytes();
    let mut findings = Vec::new();
    let mut candidates = 0usize;
    let mut work = 0usize;
    let mut limits_hit = None;
    let mut searched_twice = false;
    let mut skipped = Vec::new();

    // Charge input bytes before preselection so `max_work_bytes` bounds preselection.
    if add_work(&mut work, bytes.len(), limits.max_work_bytes).is_err() {
        return Ok(ScanReport {
            findings,
            revision: REVISION,
            semantic_digest,
            candidates_evaluated: candidates,
            work_bytes: work,
            limits_hit: Some(LimitExhausted::Work),
            skipped,
        });
    }

    let input_is_ascii = input.is_ascii();
    let mut literal_starts = LiteralStarts::new(bytes);

    'rules: for rule in rules.preselect(profile, bytes) {
        if build.lacks(rule) {
            continue;
        }
        if add_work(&mut work, bytes.len(), limits.max_work_bytes).is_err() {
            limits_hit = Some(LimitExhausted::Work);
            break 'rules;
        }
        if let Some(byte) = rule.required_byte
            && memchr::memchr(byte, bytes).is_none()
        {
            continue;
        }
        if input_is_ascii && let Some(form) = KeyedForm::for_rule(&rule.declaration.name) {
            let mut cursor = 0;
            while let Some(at) =
                memchr::memchr(form.anchor(), &bytes[cursor..]).map(|offset| cursor + offset)
            {
                match form.probe(input, at, cursor)? {
                    Probe::Candidate(spans) => {
                        cursor = spans.full.end();
                        if candidates >= limits.max_candidates {
                            limits_hit = Some(LimitExhausted::Candidates);
                            break 'rules;
                        }
                        candidates += 1;
                        // `candidate_spans` counts an empty value as a candidate and skips it; the fast path must charge the same candidate budget.
                        if spans.value.is_empty() {
                            continue;
                        }
                        let start = spans.full.start();
                        match evaluate_candidate_spans(
                            rules, build, rule, spans, input, &mut work, limits,
                        ) {
                            Ok(Some(finding)) => findings.push(finding),
                            Ok(None) => {}
                            Err(Abort::Work) => {
                                limits_hit = Some(LimitExhausted::Work);
                                break 'rules;
                            }
                            Err(Abort::Match(end)) => {
                                limits_hit.get_or_insert(LimitExhausted::Match);
                                record_skipped(&mut skipped, input, start, end)?;
                            }
                            Err(Abort::Invalid(error)) => return Err(error),
                        }
                    }
                    Probe::Skip(next) => {
                        debug_assert!(next > at, "a probe must advance past its anchor");
                        cursor = next;
                    }
                }
            }
            continue;
        }
        if let Some(literals) = rule.line_literals {
            let gated = LineGatedCaptures::new(&rule.regex, literals, &mut literal_starts);
            for captures in gated {
                if candidates >= limits.max_candidates {
                    limits_hit = Some(LimitExhausted::Candidates);
                    break 'rules;
                }
                candidates += 1;
                match evaluate_candidate(rules, build, rule, &captures, input, &mut work, limits) {
                    Ok(Some(finding)) => findings.push(finding),
                    Ok(None) => {}
                    Err(Abort::Work) => {
                        limits_hit = Some(LimitExhausted::Work);
                        break 'rules;
                    }
                    Err(Abort::Match(end)) => {
                        limits_hit.get_or_insert(LimitExhausted::Match);
                        let start = captures.get(0).map_or(0, |whole| whole.start());
                        record_skipped(&mut skipped, input, start, end)?;
                    }
                    Err(Abort::Invalid(error)) => return Err(error),
                }
            }
            continue;
        }
        let edged = build.edged(rule);
        if edged.is_some() {
            searched_twice = true;
            // The charge above is for one search of the input.
            if add_work(&mut work, bytes.len(), limits.max_work_bytes).is_err() {
                limits_hit = Some(LimitExhausted::Work);
                break 'rules;
            }
        }
        let tokens = edged.into_iter().flat_map(|regex| Tokens {
            regex,
            input: bytes,
            at: 0,
        });
        for captures in rule.regex.captures_iter(bytes).chain(tokens) {
            if candidates >= limits.max_candidates {
                limits_hit = Some(LimitExhausted::Candidates);
                break 'rules;
            }
            candidates += 1;
            if let Some(token) = edged_token(rule, &captures) {
                // The search behind this token reads it once more.
                if add_work(&mut work, token.len(), limits.max_work_bytes).is_err() {
                    limits_hit = Some(LimitExhausted::Work);
                    break 'rules;
                }
            }
            match evaluate_candidate(rules, build, rule, &captures, input, &mut work, limits) {
                Ok(Some(finding)) => findings.push(finding),
                Ok(None) => {}
                Err(Abort::Work) => {
                    limits_hit = Some(LimitExhausted::Work);
                    break 'rules;
                }
                Err(Abort::Match(end)) => {
                    limits_hit.get_or_insert(LimitExhausted::Match);
                    let start = captures.get(0).map_or(0, |whole| whole.start());
                    record_skipped(&mut skipped, input, start, end)?;
                }
                Err(Abort::Invalid(error)) => return Err(error),
            }
        }
    }
    if searched_twice {
        keep_one_finding_of_a_token(&mut findings);
    }
    findings.sort_by(|left, right| {
        (
            left.full_span.start(),
            left.value_span.start(),
            left.rule_source,
            left.rule_id.as_str(),
            left.full_span.end(),
            left.value_span.end(),
        )
            .cmp(&(
                right.full_span.start(),
                right.value_span.start(),
                right.rule_source,
                right.rule_id.as_str(),
                right.full_span.end(),
                right.value_span.end(),
            ))
    });

    Ok(ScanReport {
        findings,
        revision: REVISION,
        semantic_digest,
        candidates_evaluated: candidates,
        work_bytes: work,
        limits_hit,
        skipped,
    })
}

/// The matches of an edged pattern. Behind one the search goes on inside its token, one byte
/// behind the start: a match can end at a full stop inside the next token, whose start then lies
/// in it. Each of these patterns wants an edge ahead of a token, so none finds the same one again.
/// The byte or the escape that ends a token can begin the next.
struct Tokens<'r, 'h> {
    regex: &'r regex::bytes::Regex,
    input: &'h [u8],
    at: usize,
}

impl<'h> Iterator for Tokens<'_, 'h> {
    type Item = Captures<'h>;

    fn next(&mut self) -> Option<Captures<'h>> {
        let captures = self.regex.captures_at(self.input, self.at)?;
        self.at = captures.name(TOKEN_GROUP)?.start() + 1;
        Some(captures)
    }
}

/// The token of a match of the edged pattern of `rule`; the corpus's own patterns have no such
/// group.
fn edged_token<'h>(rule: &Rule, captures: &Captures<'h>) -> Option<regex::bytes::Match<'h>> {
    rule.edged_regex
        .as_ref()
        .and_then(|_| captures.name(TOKEN_GROUP))
}

/// Whether a match that the wider edges add is left alone. What is left alone is stored. What the
/// corpus's own pattern finds stays a finding.
///
/// One that reads as a name is, where no part of it has more than 20 characters. The beginning of
/// a Stripe key is two parts of a name by itself, so its body alone decides, and one in a single
/// case reads as a word. A body like that of 20 characters or fewer is still left alone.
///
/// So is one of the rule for Square's tokens inside one unbroken run of base64 that goes on for 256
/// characters or more on either side: the bytes of a program spell that rule's `EAAA`. The path of
/// a URL is such a run as well, and a token with that much of one on both sides is taken for the
/// bytes of a program. No finding of another rule was counted there, so those are reported, and so
/// is a match nearer to an end of the run.
fn is_left_alone(rule: &Rule, input: &[u8], token: regex::bytes::Match<'_>) -> bool {
    const LONGEST_WORD: usize = 20;
    const BESIDE: usize = 256;
    let run = token
        .start()
        .checked_sub(BESIDE)
        .and_then(|from| input.get(from..token.end() + BESIDE));
    reads_as_a_name(token.as_bytes())
        && name_parts(token.as_bytes()).all(|part| part.len() <= LONGEST_WORD)
        || rule.declaration.name == "square-access-token"
            && run.is_some_and(|run| {
                run.iter()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'/'))
            })
}

/// A token that both patterns of a rule find is one finding, the one that was made first.
fn keep_one_finding_of_a_token(findings: &mut Vec<Finding>) {
    findings.sort_by(|left, right| {
        (left.rule_source, &left.rule_id, left.value_span).cmp(&(
            right.rule_source,
            &right.rule_id,
            right.value_span,
        ))
    });
    findings.dedup_by(|later, first| {
        later.rule_id == first.rule_id && later.value_span == first.value_span
    });
}

/// `MAX_MATCH_BYTES` skips only the candidate; scanning continues, and `limits_hit` records that
/// the report may omit a secret. A later global stop (`Work`, `Candidates`) overwrites the marker.
///
/// A candidate that overlaps the last is joined to it, so a rule adds no more spans than such
/// candidates fit side by side.
fn record_skipped(
    skipped: &mut Vec<TextSpan>,
    input: &str,
    start: usize,
    end: usize,
) -> Result<(), ScanError> {
    let span = TextSpan::snapped(input, start, end)?;
    match skipped.last_mut() {
        Some(last) if last.start() <= span.start() && span.start() < last.end() => {
            *last = TextSpan::new(input, last.start(), last.end().max(span.end()))?;
        }
        _ => skipped.push(span),
    }
    Ok(())
}

/// Start offsets of line literals in one scan's input under ASCII case folding, cached per
/// literal on its first query.
struct LiteralStarts<'h> {
    input: &'h [u8],
    folded: Option<Vec<u8>>,
    found: Vec<(&'static str, Vec<usize>)>,
}

impl<'h> LiteralStarts<'h> {
    fn new(input: &'h [u8]) -> Self {
        Self {
            input,
            folded: None,
            found: Vec::new(),
        }
    }

    /// The first start at or after `from` of any of `literals`, each lower case.
    fn first(&mut self, literals: &[&'static str], from: usize) -> Option<usize> {
        literals
            .iter()
            .filter_map(|literal| {
                let starts = self.starts(literal);
                starts
                    .get(starts.partition_point(|start| *start < from))
                    .copied()
            })
            .min()
    }

    /// Every start of `literal`, overlapping ones included, in ascending order.
    fn starts(&mut self, literal: &'static str) -> &[usize] {
        let index = match self.found.iter().position(|(known, _)| *known == literal) {
            Some(index) => index,
            None => {
                let input = self.input;
                let folded = self
                    .folded
                    .get_or_insert_with(|| input.to_ascii_lowercase());
                let finder = memchr::memmem::Finder::new(literal.as_bytes());
                let mut starts = Vec::new();
                let mut from = 0;
                while let Some(offset) = finder.find(&folded[from..]) {
                    starts.push(from + offset);
                    from += offset + 1;
                }
                self.found.push((literal, starts));
                self.found.len() - 1
            }
        };
        &self.found[index].1
    }
}

/// The gated search extends its window through the next literal's line when the literal
/// starts within `GATED_LINE_GAP` bytes of the current window end.
const GATED_LINE_GAP: usize = 1024;

/// `gated_window` returns `(start, end)`. `start` begins the line containing the first
/// literal start at or after `from`. The exclusive `end` points to the final line's `\n` or
/// equals `input.len()`.
fn gated_window(
    starts: &mut LiteralStarts<'_>,
    literals: &[&'static str],
    from: usize,
) -> Option<(usize, usize)> {
    let input = starts.input;
    let line_end =
        |at: usize| memchr::memchr(b'\n', &input[at..]).map_or(input.len(), |end| at + end);
    let hit = starts.first(literals, from)?;
    let start = memchr::memrchr(b'\n', &input[..hit]).map_or(0, |at| at + 1);
    let mut end = line_end(hit);
    while let Some(next) = starts
        .first(literals, end)
        .filter(|next| next - end <= GATED_LINE_GAP)
    {
        // Each extension at least doubles `end - start` or reaches `input.len()`, keeping the extension query count logarithmic in the final window span.
        end = line_end(next.max(end.saturating_add(end - start)).min(input.len()));
    }
    Some((start, end))
}

/// The captures of `regex` over the input in `captures_iter` order, for a pattern whose every
/// match fits on one line and contains one of `literals`. The pattern runs on the lines that
/// contain a literal, with the input before each line as look-behind context.
struct LineGatedCaptures<'s, 'h> {
    regex: &'s regex::bytes::Regex,
    literals: &'static [&'static str],
    starts: &'s mut LiteralStarts<'h>,
    /// The next match starts at or after this offset.
    at: usize,
    /// The search can skip `at..clear` and preserve the next match.
    clear: usize,
    /// End of the lines under search: the offset of a line feed or the end of the input.
    line_end: Option<usize>,
}

impl<'s, 'h> LineGatedCaptures<'s, 'h> {
    fn new(
        regex: &'s regex::bytes::Regex,
        literals: &'static [&'static str],
        starts: &'s mut LiteralStarts<'h>,
    ) -> Self {
        Self {
            regex,
            literals,
            starts,
            at: 0,
            clear: 0,
            line_end: None,
        }
    }
}

impl<'h> Iterator for LineGatedCaptures<'_, 'h> {
    type Item = Captures<'h>;

    fn next(&mut self) -> Option<Captures<'h>> {
        let input: &'h [u8] = self.starts.input;
        loop {
            let line_end = match self.line_end {
                Some(end) => end,
                None => {
                    let (line_start, end) = gated_window(self.starts, self.literals, self.clear)?;
                    self.at = self.at.max(line_start);
                    self.line_end = Some(end);
                    end
                }
            };
            match self.regex.captures_at(&input[..line_end], self.at) {
                Some(captures) => {
                    self.at = captures.get(0).map_or(line_end, |whole| whole.end());
                    return Some(captures);
                }
                None => {
                    self.clear = line_end;
                    self.line_end = None;
                }
            }
        }
    }
}

fn evaluate_candidate(
    rules: &RuleSet,
    build: Build,
    rule: &Rule,
    captures: &Captures<'_>,
    input: &str,
    work: &mut usize,
    limits: ScanLimits,
) -> Result<Option<Finding>, Abort> {
    let Some(spans) = candidate_spans(rule, captures, input)? else {
        return Ok(None);
    };
    // A match over the limit goes on: it is reported as one that was not read.
    if spans.full.len() <= MAX_MATCH_BYTES
        && edged_token(rule, captures)
            .is_some_and(|token| is_left_alone(rule, input.as_bytes(), token))
    {
        return Ok(None);
    }
    evaluate_candidate_spans(rules, build, rule, spans, input, work, limits)
}

fn candidate_spans(
    rule: &Rule,
    captures: &Captures<'_>,
    input: &str,
) -> Result<Option<CandidateSpans>, Abort> {
    let full_match = captures.get(0).ok_or(ScanError::InvalidSpan)?;
    // A nonparticipating declared value, secret, or key group skips the candidate, rather than aborting the whole scan, reporting the whole match, or silently skipping the gate keyed on that group.
    let (selected, value_match) = if let Some(token) = edged_token(rule, captures) {
        (None, token)
    } else if let Some(name) = rule.declaration.value_group.as_deref() {
        match captures.name(name) {
            Some(value) => (None, value),
            None => return Ok(None),
        }
    } else if let Some(group) = rule.declaration.secret_group {
        match captures.get(usize::from(group)) {
            Some(value) => (None, value),
            None => return Ok(None),
        }
    } else if let Some((index, alternative)) = first_unnamed_capture(rule, captures) {
        (Some(index), alternative)
    } else {
        (None, full_match)
    };
    if value_match.is_empty() {
        return Ok(None);
    }
    let gated = unquoted(rule, captures, value_match);
    let quoted = matches!(selected, Some(index) if rule.quoted_capture == Some(index));
    let reported = if quoted {
        (value_match.start() + 1, value_match.end() - 1)
    } else {
        (gated.start(), gated.end())
    };
    if reported.0 >= reported.1 {
        return Ok(None);
    }
    let key_match = match rule.declaration.key_group.as_deref() {
        Some(name) => match captures.name(name) {
            Some(key) => Some(key),
            None => return Ok(None),
        },
        None => None,
    };

    let full_span = TextSpan::snapped(input, full_match.start(), full_match.end())?;
    let value_span = TextSpan::snapped(input, gated.start(), gated.end())?;
    let reported_span = if quoted {
        TextSpan::snapped(input, reported.0, reported.1)?
    } else {
        value_span
    };
    let key_span = key_match
        .map(|value| TextSpan::snapped(input, value.start(), value.end()))
        .transpose()?;
    if !full_span.contains(value_span)
        || !value_span.contains(reported_span)
        || key_span.is_some_and(|span| !full_span.contains(span))
    {
        return Err(ScanError::InvalidSpan.into());
    }
    Ok(Some(CandidateSpans {
        full: full_span,
        value: value_span,
        reported: reported_span,
        key: key_span,
    }))
}

fn evaluate_candidate_spans(
    rules: &RuleSet,
    build: Build,
    rule: &Rule,
    spans: CandidateSpans,
    input: &str,
    work: &mut usize,
    limits: ScanLimits,
) -> Result<Option<Finding>, Abort> {
    let spans = match rule.declaration.credential_form {
        Some(form) => match form.word_spans(build, spans, input, work, limits)? {
            Some(spans) => spans,
            None => return Ok(None),
        },
        None => spans,
    };
    let CandidateSpans {
        full: full_span,
        value: value_span,
        reported,
        key: key_span,
    } = spans;
    if full_span.len() > MAX_MATCH_BYTES {
        // The field form reads the word to its end and may report a part of it: the text behind
        // that part is not withheld.
        let end = match rule.declaration.credential_form {
            Some(CredentialForm::FieldValue) => value_span.end(),
            _ => full_span.end(),
        };
        return Err(Abort::Match(end));
    }
    let value = input
        .as_bytes()
        .get(value_span.start()..value_span.end())
        .ok_or(ScanError::InvalidSpan)?;
    if let Some(key) = key_span {
        let key = input
            .as_bytes()
            .get(key.start()..key.end())
            .ok_or(ScanError::InvalidSpan)?;
        // `has_secret_key_token` reads every key byte, so charge its cost before rejecting the key.
        add_work(work, key.len(), limits.max_work_bytes)?;
        if !has_secret_key_token(key) {
            return Ok(None);
        }
    }
    let value = match rule.declaration.credential_form {
        Some(form) => {
            // The work budget charges `value.len()` because `admitted_text` makes a bounded number of reads per byte.
            add_work(work, value.len(), limits.max_work_bytes)?;
            let key = key_span.and_then(|key| input.as_bytes().get(key.start()..key.end()));
            add_work(work, key.map_or(0, <[u8]>::len), limits.max_work_bytes)?;
            match form.admitted_text(key, value) {
                Some(text) => text,
                None => return Ok(None),
            }
        }
        None => value,
    };
    if rule.declaration.reject_scalars && is_scalar(value)
        || rule.declaration.reject_names
            && (reads_as_a_name(value) || names_a_host_or_a_file(input.as_bytes(), value_span))
    {
        return Ok(None);
    }
    if rule
        .code_reference_gate
        .is_some_and(|gate| names_code(gate, value))
    {
        return Ok(None);
    }

    let mut radius = rule.declaration.radius;
    if let Some(two_phase) = &rule.declaration.two_phase {
        let seed_start = full_span.start().saturating_sub(two_phase.seed_radius);
        let seed_end = full_span
            .end()
            .saturating_add(two_phase.seed_radius)
            .min(input.len());
        let seed = input
            .as_bytes()
            .get(seed_start..seed_end)
            .ok_or(ScanError::InvalidSpan)?;
        add_work(work, seed.len(), limits.max_work_bytes)?;
        let mut confirmed = false;
        for item in &two_phase.confirm_any {
            if contains_charged_ignore_case(seed, item.as_bytes(), work, limits)? {
                confirmed = true;
                break;
            }
        }
        if !confirmed {
            return Ok(None);
        }
        radius = radius.max(two_phase.full_radius);
    }

    let window_start = full_span.start().saturating_sub(radius);
    let window_end = full_span.end().saturating_add(radius).min(input.len());
    let window = input
        .as_bytes()
        .get(window_start..window_end)
        .ok_or(ScanError::InvalidSpan)?;
    add_work(work, window.len(), limits.max_work_bytes)?;

    if let Some(needle) = &rule.declaration.must_contain
        && !contains_charged_ignore_case(window, needle.as_bytes(), work, limits)?
    {
        return Ok(None);
    }
    if let Some(keywords) = &rule.declaration.keywords_any
        && !contains_any_charged_ignore_case(
            window,
            keywords,
            rule.keyword_matcher.as_ref(),
            work,
            limits,
        )?
    {
        return Ok(None);
    }
    if let Some(values) = &rule.declaration.value_suppressors_any
        && contains_any_charged_ignore_case(
            value,
            values,
            rule.suppressor_matcher.as_ref(),
            work,
            limits,
        )?
    {
        return Ok(None);
    }

    let char_class = rule.declaration.char_class.as_ref().or_else(|| {
        rule.declaration
            .entropy
            .as_ref()
            .and_then(|entropy| (entropy.min_bits_per_byte >= 3.0).then_some(&DEFAULT_CHAR_CLASS))
    });
    if char_class.is_some_and(|spec| {
        window.len() >= usize::from(spec.min_window_len)
            && lowercase_percent(window) > usize::from(spec.max_lower_pct)
    }) {
        return Ok(None);
    }

    let entropy_measured = if let Some(spec) = &rule.declaration.entropy {
        match entropy_allows(spec, value) {
            EntropyOutcome::Failed => return Ok(None),
            EntropyOutcome::Bypassed => false,
            EntropyOutcome::Passed => true,
        }
    } else {
        false
    };
    if (rule.source == RuleSource::Upstream || rule.declaration.upstream_parity)
        && ((build.asks_the_context(rule, value) && rules.context_is_safelisted(window))
            || rules.value_is_safelisted(value)
            || (!rule.declaration.uuid_format_secret && is_uuid(value)))
    {
        return Ok(None);
    }
    if rule
        .declaration
        .local_context
        .as_ref()
        .map(|spec| local_context_allows(spec, input.as_bytes(), value_span, work, limits))
        .transpose()?
        .is_some_and(|allowed| !allowed)
    {
        return Ok(None);
    }

    let offline = rule
        .declaration
        .offline_validation
        .as_ref()
        .map(|spec| offline_verdict(spec, value));
    if matches!(offline, Some(OfflineVerdict::Invalid)) {
        return Ok(None);
    }
    if confidence(rule, entropy_measured, offline) < minimum_confidence(rule, entropy_measured) {
        return Ok(None);
    }

    Ok(Some(Finding {
        rule_id: rule.declaration.name.clone(),
        rule_source: rule.source,
        full_span,
        value_span: reported,
        key_span,
    }))
}

fn confidence(rule: &Rule, entropy_measured: bool, offline: Option<OfflineVerdict>) -> i8 {
    let mut confidence = rule.confidence_bonus;
    if entropy_measured {
        confidence += 1;
    }
    if rule.declaration.keywords_any.is_some() {
        confidence += 2;
    }
    if matches!(offline, Some(OfflineVerdict::Valid)) {
        confidence += 5;
    }
    confidence
}

// The confidence threshold requires entropy only when measured; otherwise values below `entropy.min_len` bypass entropy and create an undeclared credential minimum.
fn minimum_confidence(rule: &Rule, entropy_measured: bool) -> i8 {
    rule.declaration.min_confidence.unwrap_or({
        if rule.declaration.keywords_any.is_some() && entropy_measured {
            3
        } else if rule.declaration.keywords_any.is_some() {
            2
        } else {
            0
        }
    })
}

/// Parses the ASCII subset of one keyed overlay rule without regex matching.
///
/// Each variant mirrors one embedded `magic-keyed-*` regex. For ASCII input
/// `probe` must report exactly the candidates `Regex::captures_iter` reports
/// for that regex.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KeyedForm {
    /// `key = value`, the value ending at a separator or shell delimiter.
    Assignment,
    /// `key = "value"`.
    AssignmentQuoted { value_quote: u8 },
    /// `"key": "value"`.
    QuotedKeyed { key_quote: u8, value_quote: u8 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Probe {
    Candidate(CandidateSpans),
    /// No candidate is anchored in `at..next`; the next probe starts at `next`.
    Skip(usize),
}

impl KeyedForm {
    fn for_rule(name: &str) -> Option<Self> {
        match name {
            "magic-keyed-assignment" => Some(Self::Assignment),
            "magic-keyed-assignment-double-quoted" => {
                Some(Self::AssignmentQuoted { value_quote: b'"' })
            }
            "magic-keyed-assignment-single-quoted" => {
                Some(Self::AssignmentQuoted { value_quote: b'\'' })
            }
            "magic-keyed-double-quoted" => Some(Self::QuotedKeyed {
                key_quote: b'"',
                value_quote: b'"',
            }),
            "magic-keyed-single-quoted" => Some(Self::QuotedKeyed {
                key_quote: b'\'',
                value_quote: b'\'',
            }),
            "magic-keyed-double-single" => Some(Self::QuotedKeyed {
                key_quote: b'"',
                value_quote: b'\'',
            }),
            "magic-keyed-single-double" => Some(Self::QuotedKeyed {
                key_quote: b'\'',
                value_quote: b'"',
            }),
            _ => None,
        }
    }

    /// The byte every candidate of this form contains.
    fn anchor(self) -> u8 {
        match self {
            Self::Assignment | Self::AssignmentQuoted { .. } => b'=',
            Self::QuotedKeyed { key_quote, .. } => key_quote,
        }
    }

    /// Probes for the candidate anchored at `at`.
    ///
    /// `floor` is where `captures_iter` would resume after the previous
    /// candidate, so no reported span starts before it.
    fn probe(self, input: &str, at: usize, floor: usize) -> Result<Probe, ScanError> {
        let bytes = input.as_bytes();
        match self {
            Self::Assignment => {
                let Some((key_start, key_end)) = assignment_key(bytes, at, floor) else {
                    return Ok(Probe::Skip(at + 1));
                };
                let value_start = skip_rule_spaces(bytes, at + 1);
                let value_end = unquoted_value_end(bytes, value_start);
                if value_start == value_end {
                    return Ok(Probe::Skip(at + 1));
                }
                candidate(
                    input,
                    (key_start, value_end),
                    (value_start, value_end),
                    (key_start, key_end),
                )
            }
            Self::AssignmentQuoted { value_quote } => {
                let Some((key_start, key_end)) = assignment_key(bytes, at, floor) else {
                    return Ok(Probe::Skip(at + 1));
                };
                let value_quote_start = skip_rule_spaces(bytes, at + 1);
                if bytes.get(value_quote_start) != Some(&value_quote) {
                    return Ok(Probe::Skip(at + 1));
                }
                let value_start = value_quote_start + 1;
                match quoted_end(bytes, value_start, value_quote) {
                    Ok(value_end) => candidate(
                        input,
                        (key_start, value_end + 1),
                        (value_start, value_end),
                        (key_start, key_end),
                    ),
                    // An `=` inside this unclosed value opens its own value at a quote this walk consumed as escaped, so that value cannot close before `resume` either.
                    Err(resume) => Ok(Probe::Skip(resume)),
                }
            }
            Self::QuotedKeyed {
                key_quote,
                value_quote,
            } => {
                let key_start = at + 1;
                let key_end = match quoted_end(bytes, key_start, key_quote) {
                    Ok(end) => end,
                    // A key opening at an escaped quote inside this one is parsed in step with it, so it cannot close before `resume` either.
                    Err(resume) => return Ok(Probe::Skip(resume)),
                };
                // A key opening at an escaped quote inside this one is a suffix of this key that shares its closing quote, so it fails the same checks; the closing quote itself may open the next key.
                let skip = Probe::Skip(key_end);
                if !quoted_key_contains_keyword(&bytes[key_start..key_end]) {
                    return Ok(skip);
                }
                let separator = skip_rule_spaces(bytes, key_end + 1);
                if bytes.get(separator) != Some(&b':') {
                    return Ok(skip);
                }
                let value_quote_start = skip_rule_spaces(bytes, separator + 1);
                if bytes.get(value_quote_start) != Some(&value_quote) {
                    return Ok(skip);
                }
                let value_start = value_quote_start + 1;
                let Ok(value_end) = quoted_end(bytes, value_start, value_quote) else {
                    return Ok(skip);
                };
                candidate(
                    input,
                    (at, value_end + 1),
                    (value_start, value_end),
                    (key_start, key_end),
                )
            }
        }
    }
}

fn candidate(
    input: &str,
    (full_start, full_end): (usize, usize),
    (value_start, value_end): (usize, usize),
    (key_start, key_end): (usize, usize),
) -> Result<Probe, ScanError> {
    let value = TextSpan::snapped(input, value_start, value_end)?;
    Ok(Probe::Candidate(CandidateSpans {
        full: TextSpan::snapped(input, full_start, full_end)?,
        value,
        reported: value,
        key: Some(TextSpan::snapped(input, key_start, key_end)?),
    }))
}

/// Finds the key that `(?-u:\b)(?P<key>[A-Za-z0-9_.-]*(?:keyword)[A-Za-z0-9_.-]*)[sep]*=`
/// reports before the `=` at `equals` when the search starts at `floor`.
fn assignment_key(bytes: &[u8], equals: usize, floor: usize) -> Option<(usize, usize)> {
    let mut key_end = equals;
    while key_end > floor && is_rule_space_byte(bytes[key_end - 1]) {
        key_end -= 1;
    }
    let mut run_start = key_end;
    while run_start > floor && is_key_byte(bytes[run_start - 1]) {
        run_start -= 1;
    }
    // `\b` holds at a word byte only when the byte before it is not one; the byte before `floor` counts even though the search does not start there.
    let key_start = (run_start..key_end).find(|&index| {
        is_word_byte(bytes[index]) && (index == 0 || !is_word_byte(bytes[index - 1]))
    })?;
    contains_keyed_keyword(&bytes[key_start..key_end]).then_some((key_start, key_end))
}

fn skip_rule_spaces(bytes: &[u8], mut index: usize) -> usize {
    while bytes.get(index).copied().is_some_and(is_rule_space_byte) {
        index += 1;
    }
    index
}

/// Extends `(?:[^SEP'"`;&|<>()$\\]|\\.)+` from `start` and returns where it stops.
fn unquoted_value_end(bytes: &[u8], start: usize) -> usize {
    let mut end = start;
    while let Some(&byte) = bytes.get(end) {
        match byte {
            // `.` never matches a newline, so a backslash before one, or at the end of input, escapes nothing and ends the value.
            b'\\' => match bytes.get(end + 1) {
                None | Some(b'\n') => break,
                Some(_) => end += 2,
            },
            b'\'' | b'"' | b'`' | b';' | b'&' | b'|' | b'<' | b'>' | b'(' | b')' | b'$' => break,
            _ if is_rule_space_byte(byte) => break,
            _ => end += 1,
        }
    }
    end
}

/// Finds the unescaped `quote` that closes `(?:[^QUOTE\\]|\\.)*` starting at `start`.
///
/// `Err(resume)` means no closing quote exists, and no section opening at a
/// quote inside `start..resume` closes either: those quotes are escaped, so a
/// section opening there is parsed in step with this one and stops where it
/// stopped. `.` never matches a newline, so a backslash before one, or at the
/// end of input, ends the section without closing it.
fn quoted_end(bytes: &[u8], start: usize, quote: u8) -> Result<usize, usize> {
    let mut cursor = start;
    while let Some(&byte) = bytes.get(cursor) {
        if byte == b'\\' {
            match bytes.get(cursor + 1) {
                None => return Err(bytes.len()),
                Some(b'\n') => return Err(cursor + 2),
                Some(_) => cursor += 2,
            }
        } else if byte == quote {
            return Ok(cursor);
        } else {
            cursor += 1;
        }
    }
    Err(bytes.len())
}

// The keyed overlay rules spell their separator and value-terminator class as `[\t\n\x0B\f\r ...]`, and `u8::is_ascii_whitespace` omits `\x0B`.
// These helpers run only for ASCII input, so the non-ASCII spellings in that class are unreachable here.
fn is_rule_space_byte(byte: u8) -> bool {
    matches!(byte, b'\t' | b'\n' | 0x0B | b'\x0C' | b'\r' | b' ')
}

fn is_key_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b'-')
}

fn is_word_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

const KEYED_KEYWORDS: [&str; 7] = [
    "auth",
    "bearer",
    "credential",
    "key",
    "password",
    "secret",
    "token",
];

/// Case-insensitive automaton over `KEYED_KEYWORDS`. Its prefilter avoids
/// scanning keyword-free quoted spans byte by byte.
static KEYED_KEYWORD_AUTOMATON: LazyLock<AhoCorasick> = LazyLock::new(|| {
    AhoCorasickBuilder::new()
        .match_kind(MatchKind::LeftmostFirst)
        .ascii_case_insensitive(true)
        .kind(Some(AhoCorasickKind::DFA))
        .build(KEYED_KEYWORDS)
        .expect("keyed keyword automaton")
});

fn contains_keyed_keyword(key: &[u8]) -> bool {
    KEYED_KEYWORD_AUTOMATON.is_match(key)
}

// `(?:[^QUOTE\\]|\\.)*` parses left to right into single bytes and `\x` pairs, so the keyword alternation can only start on one of those unit boundaries.
fn quoted_key_contains_keyword(key: &[u8]) -> bool {
    if !KEYED_KEYWORD_AUTOMATON.is_match(key) {
        return false;
    }
    // Without a backslash every byte starts a unit, so any occurrence qualifies.
    if memchr::memchr(b'\\', key).is_none() {
        return true;
    }
    let mut index = 0;
    while index < key.len() {
        if key[index] == b'\\' {
            index += 2;
            continue;
        }
        if keyed_keyword_at(key, index) {
            return true;
        }
        index += 1;
    }
    false
}

fn keyed_keyword_at(key: &[u8], index: usize) -> bool {
    let rest = &key[index..];
    KEYED_KEYWORDS.iter().any(|keyword| {
        rest.get(..keyword.len())
            .is_some_and(|window| window.eq_ignore_ascii_case(keyword.as_bytes()))
    })
}

// Unnamed captures hold secrets; named captures mark header fields. Ignore named captures so header-only rules return their whole match.
// Fallback rules treat an unnamed capture spanning the quoted interior as the secret; declared value and secret groups take precedence.
fn unquoted<'a>(
    rule: &Rule,
    captures: &Captures<'a>,
    selected: regex::bytes::Match<'a>,
) -> regex::bytes::Match<'a> {
    if rule.declaration.value_group.is_some() || rule.declaration.secret_group.is_some() {
        return selected;
    }
    let bytes = selected.as_bytes();
    let quoted = bytes.len() >= 2
        && matches!(bytes[0], b'\'' | b'"' | b'`')
        && bytes[bytes.len() - 1] == bytes[0];
    if !quoted {
        return selected;
    }
    rule.unnamed_captures
        .iter()
        .filter_map(|&index| captures.get(index))
        .find(|inner| inner.start() == selected.start() + 1 && inner.end() == selected.end() - 1)
        .unwrap_or(selected)
}

fn first_unnamed_capture<'a>(
    rule: &Rule,
    captures: &Captures<'a>,
) -> Option<(usize, regex::bytes::Match<'a>)> {
    rule.unnamed_captures
        .iter()
        .filter_map(|&index| Some((index, captures.get(index)?)))
        .find(|(_, value)| !value.is_empty())
}

fn add_work(total: &mut usize, amount: usize, limit: usize) -> Result<(), Abort> {
    *total = total.checked_add(amount).ok_or(Abort::Work)?;
    if *total > limit {
        return Err(Abort::Work);
    }
    Ok(())
}

// Corpus and overlay lists spell each keyword and suppressor in lowercase and
// uppercase by hand, so a case-sensitive search misses the mixed-case spelling
// of both: it drops a secret keyed `ApiKey` and reports a value of `ChangeMe`.
fn contains_charged_ignore_case(
    haystack: &[u8],
    needle: &[u8],
    work: &mut usize,
    limits: ScanLimits,
) -> Result<bool, Abort> {
    add_work(work, haystack.len(), limits.max_work_bytes)?;
    Ok(find_ignore_ascii_case(haystack, needle))
}

fn contains_any_charged_ignore_case(
    haystack: &[u8],
    needles: &[String],
    matcher: Option<&AhoCorasick>,
    work: &mut usize,
    limits: ScanLimits,
) -> Result<bool, Abort> {
    let Some(matcher) = matcher else {
        return contains_any_charged_ignore_case_scalar(haystack, needles, work, limits);
    };
    let Some(full_charge) = haystack.len().checked_mul(needles.len()) else {
        return contains_any_charged_ignore_case_scalar(haystack, needles, work, limits);
    };
    if work
        .checked_add(full_charge)
        .is_none_or(|total| total > limits.max_work_bytes)
    {
        return contains_any_charged_ignore_case_scalar(haystack, needles, work, limits);
    }

    // Pattern 0 is the lowest possible index, so no later overlap can change `first_match`.
    let mut first_match: Option<usize> = None;
    for found in matcher.find_overlapping_iter(haystack) {
        let index = found.pattern().as_usize();
        if first_match.is_none_or(|lowest| index < lowest) {
            first_match = Some(index);
        }
        if index == 0 {
            break;
        }
    }
    let probes = first_match.map_or(needles.len(), |index| index + 1);
    *work += haystack.len() * probes;
    Ok(first_match.is_some())
}

fn contains_any_charged_ignore_case_scalar(
    haystack: &[u8],
    needles: &[String],
    work: &mut usize,
    limits: ScanLimits,
) -> Result<bool, Abort> {
    for needle in needles {
        if contains_charged_ignore_case(haystack, needle.as_bytes(), work, limits)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn find_ignore_ascii_case(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() || needle.len() > haystack.len() {
        return false;
    }
    let lower = needle[0].to_ascii_lowercase();
    let upper = needle[0].to_ascii_uppercase();
    let limit = haystack.len() - needle.len() + 1;
    let mut offset = 0;
    while offset < limit {
        let found = if lower == upper {
            memchr::memchr(lower, &haystack[offset..limit])
        } else {
            memchr::memchr2(lower, upper, &haystack[offset..limit])
        };
        let Some(position) = found else {
            return false;
        };
        let start = offset + position;
        if haystack[start..start + needle.len()].eq_ignore_ascii_case(needle) {
            return true;
        }
        offset = start + 1;
    }
    false
}

pub(crate) const SECRET_KEY_WORDS: &[&str] = &[
    "key",
    "keys",
    "token",
    "tokens",
    "secret",
    "secrets",
    "password",
    "passwords",
    "auth",
    "authorization",
    "bearer",
    "credential",
    "credentials",
];

// KEY_QUALIFIERS limits undelimited matches around a secret word: `monkey` and `whiskey` do not match because `mon` and `whis` are not qualifiers, and `keyboard` and `keywords` do not because `board` and `words` are not. `public` is excluded because public keys are not credentials.
const KEY_QUALIFIERS: &[&[u8]] = &[
    b"access",
    b"admin",
    b"api",
    b"app",
    b"application",
    b"auth",
    b"aws",
    b"azure",
    b"bearer",
    b"client",
    b"consumer",
    b"database",
    b"db",
    b"encryption",
    b"gcp",
    b"github",
    b"gitlab",
    b"hmac",
    b"jwt",
    b"master",
    b"oauth",
    b"private",
    b"refresh",
    b"root",
    b"secret",
    b"service",
    b"session",
    b"shared",
    b"signing",
    b"slack",
    b"stripe",
    b"twilio",
    b"user",
    b"vault",
    b"webhook",
    b"b64",
    b"base64",
    b"data",
    b"env",
    b"file",
    b"hash",
    b"hashes",
    b"hex",
    b"id",
    b"ids",
    b"name",
    b"names",
    b"path",
    b"plain",
    b"prefix",
    b"ref",
    b"string",
    b"text",
    b"value",
    b"values",
];

// A key naming the public half of a keypair is not a credential, and the marker
// has to apply across delimited tokens too: `public_key` splits into `public` and
// `key`, so excluding `public` from the qualifiers only covers `publickey`.
const NON_SECRET_KEY_MARKERS: &[&[u8]] = &[b"public", b"pubkey", b"publishable"];

fn has_secret_key_token(key: &[u8]) -> bool {
    if key_tokens(key).any(|token| {
        NON_SECRET_KEY_MARKERS
            .iter()
            .any(|marker| token.eq_ignore_ascii_case(marker))
    }) {
        return false;
    }
    key_tokens(key).any(|token| token_matches_any_key_name(token, SECRET_KEY_WORDS))
}

// Both qualifier walks run once per token rather than once per candidate split, so cost stays linear in the token length instead of quadratic.
fn token_matches_any_key_name<Name: AsRef<[u8]>>(token: &[u8], names: &[Name]) -> bool {
    if names
        .iter()
        .any(|name| token.eq_ignore_ascii_case(name.as_ref()))
    {
        return true;
    }
    // A name has to occur inside the token before any qualifier chain can frame
    // it, and most tokens on a line hold none, so the two reach walks are skipped
    // for them.
    if !names
        .iter()
        .any(|name| find_ignore_ascii_case(token, name.as_ref()))
    {
        return false;
    }
    let from_start = qualifier_reach(token, false);
    let to_end = qualifier_reach(token, true);
    names.iter().any(|name| {
        let name = name.as_ref();
        let Some(last) = token.len().checked_sub(name.len()) else {
            return false;
        };
        (0..=last).any(|start| {
            from_start.get(start)
                && to_end.get(start + name.len())
                && token[start..start + name.len()].eq_ignore_ascii_case(name)
        })
    })
}

/// Positions of a token a qualifier chain reaches, as a bit set; positions
/// past the inline capacity spill to the heap.
struct Reach {
    inline: [u64; 2],
    spill: Vec<bool>,
}

impl Reach {
    const INLINE_BITS: usize = 128;

    fn new(len: usize) -> Self {
        Self {
            inline: [0; 2],
            spill: if len >= Self::INLINE_BITS {
                vec![false; len + 1 - Self::INLINE_BITS]
            } else {
                Vec::new()
            },
        }
    }

    fn set(&mut self, at: usize) {
        if at < Self::INLINE_BITS {
            self.inline[at / 64] |= 1u64 << (at % 64);
        } else {
            self.spill[at - Self::INLINE_BITS] = true;
        }
    }

    fn get(&self, at: usize) -> bool {
        if at < Self::INLINE_BITS {
            self.inline[at / 64] & (1u64 << (at % 64)) != 0
        } else {
            self.spill[at - Self::INLINE_BITS]
        }
    }
}

/// `Standard` match kind with overlapping iteration reports nested qualifiers
/// too (`app` inside `application`, `id` inside `ids`), which the reach walk
/// needs as separate spans.
static KEY_QUALIFIER_AUTOMATON: LazyLock<AhoCorasick> = LazyLock::new(|| {
    AhoCorasickBuilder::new()
        .match_kind(MatchKind::Standard)
        .ascii_case_insensitive(true)
        .kind(Some(AhoCorasickKind::DFA))
        .build(KEY_QUALIFIERS)
        .expect("key qualifier automaton")
});

/// Visiting spans in end order is a topological order for both directions:
/// forward, a span's start is reached from position 0 or through spans ending
/// there, which end earlier; backward, its end is reached from the token end
/// or through spans starting there, which end later.
fn qualifier_reach(token: &[u8], reverse: bool) -> Reach {
    let mut reach = Reach::new(token.len());
    reach.set(if reverse { token.len() } else { 0 });
    let mut spans: Vec<(usize, usize)> = KEY_QUALIFIER_AUTOMATON
        .find_overlapping_iter(token)
        .map(|hit| (hit.start(), hit.end()))
        .collect();
    spans.sort_unstable_by_key(|&(_, end)| end);
    if reverse {
        for &(start, end) in spans.iter().rev() {
            if reach.get(end) {
                reach.set(start);
            }
        }
    } else {
        for &(start, end) in &spans {
            if reach.get(start) {
                reach.set(end);
            }
        }
    }
    reach
}

fn key_tokens(key: &[u8]) -> impl Iterator<Item = &[u8]> {
    key.split(|byte| !byte.is_ascii_alphanumeric())
        .flat_map(|part| CamelTokens { remaining: part })
        .filter(|part| !part.is_empty())
}

struct CamelTokens<'a> {
    remaining: &'a [u8],
}

impl<'a> Iterator for CamelTokens<'a> {
    type Item = &'a [u8];

    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining.is_empty() {
            return None;
        }
        let split = (1..self.remaining.len()).find(|&index| {
            self.remaining[index].is_ascii_uppercase()
                && (self.remaining[index - 1].is_ascii_lowercase()
                    || self
                        .remaining
                        .get(index + 1)
                        .is_some_and(u8::is_ascii_lowercase))
        });
        let (token, remaining) = split.map_or((self.remaining, &[][..]), |index| {
            self.remaining.split_at(index)
        });
        self.remaining = remaining;
        Some(token)
    }
}

static DEFAULT_CHAR_CLASS: crate::rules::CharClassSpec = crate::rules::CharClassSpec {
    max_lower_pct: 95,
    min_window_len: 32,
};

fn lowercase_percent(bytes: &[u8]) -> usize {
    if bytes.is_empty() {
        return 0;
    }
    bytes
        .iter()
        .filter(|byte| byte.is_ascii_lowercase())
        .count()
        .saturating_mul(100)
        / bytes.len()
}

enum EntropyOutcome {
    Failed,
    Bypassed,
    Passed,
}

fn entropy_allows(spec: &EntropySpec, value: &[u8]) -> EntropyOutcome {
    if value.len() < spec.min_len {
        return EntropyOutcome::Bypassed;
    }
    let value = &value[..value.len().min(spec.max_len)];
    let mut counts = [0usize; 256];
    for byte in value {
        counts[usize::from(*byte)] += 1;
    }
    let len = value.len() as f32;
    let mut shannon = 0.0f32;
    let mut max_count = 0usize;
    for count in counts.into_iter().filter(|count| *count > 0) {
        let probability = count as f32 / len;
        shannon -= probability * probability.log2();
        max_count = max_count.max(count);
    }
    if spec.digit_penalty && value.iter().all(u8::is_ascii_digit) && len > 1.0 {
        shannon -= 1.2 / len.log2();
    }
    if shannon < spec.min_bits_per_byte {
        return EntropyOutcome::Failed;
    }
    if spec
        .min_entropy_bits_per_byte
        .is_some_and(|minimum| len.log2() - (max_count as f32).log2() < minimum)
    {
        return EntropyOutcome::Failed;
    }
    EntropyOutcome::Passed
}

// `is_scalar` ignores ASCII case because languages capitalize null-like and boolean values differently; otherwise `password=None` is reported as a secret. The non-finite spellings carry their own sign because the decimal parser below never reaches them.
const SCALAR_KEYWORDS: &[&str] = &[
    "true",
    "false",
    "null",
    "undefined",
    "none",
    "nil",
    "nan",
    ".nan",
    "inf",
    "+inf",
    "-inf",
    ".inf",
    "+.inf",
    "-.inf",
    "infinity",
    "+infinity",
    "-infinity",
    "~",
];

// A number with a time unit is a duration, as in `access_token_ttl=900s`.
const DURATION_UNITS: &[&str] = &["ns", "us", "ms", "s", "m", "h", "d", "w"];

// Quoted overlay rules keep `\\.` sequences as content, so a value spelled `\n` arrives as two bytes that `trim` leaves in place.
fn is_blank_with_escapes(text: &str) -> bool {
    let bytes = text.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index].is_ascii_whitespace() {
            index += 1;
            continue;
        }
        let escaped = bytes[index] == b'\\'
            && bytes
                .get(index + 1)
                .is_some_and(|byte| matches!(byte, b'n' | b't' | b'r' | b'f' | b'v' | b'0' | b' '));
        if !escaped {
            return false;
        }
        index += 2;
    }
    true
}

// Hex-encoded credentials are also `0x`-prefixed, so a longer digit run stays a
// candidate: an Ethereum private key carries 64 hex digits. Modes, masks, and
// flags fit inside this bound.
const MAX_RADIX_SCALAR_DIGITS: usize = 8;

// A separator only counts between digits, so `1_000` is a literal while `_1`,
// `1_`, and `1__0` are not.
fn consume_digit_run(
    bytes: &[u8],
    index: &mut usize,
    digits: &mut usize,
    accepts: fn(&u8) -> bool,
) {
    while let Some(byte) = bytes.get(*index) {
        if accepts(byte) {
            *index += 1;
            *digits += 1;
            continue;
        }
        let separated = *byte == b'_' && *digits > 0 && bytes.get(*index + 1).is_some_and(accepts);
        if !separated {
            return;
        }
        *index += 1;
    }
}

fn is_radix_scalar(bytes: &[u8]) -> bool {
    let bytes = match bytes.first() {
        Some(b'+' | b'-') => &bytes[1..],
        _ => bytes,
    };
    if bytes.first() != Some(&b'0') {
        return false;
    }
    let Some(radix) = bytes.get(1) else {
        return false;
    };
    let digits = &bytes[2..];
    let accepts: fn(&u8) -> bool = match radix.to_ascii_lowercase() {
        b'x' => u8::is_ascii_hexdigit,
        b'o' => |byte: &u8| (b'0'..=b'7').contains(byte),
        b'b' => |byte: &u8| matches!(byte, b'0' | b'1'),
        _ => return false,
    };
    let mut index = 0usize;
    let mut count = 0usize;
    consume_digit_run(digits, &mut index, &mut count, accepts);
    index == digits.len() && count > 0 && count <= MAX_RADIX_SCALAR_DIGITS
}

fn is_scalar(value: &[u8]) -> bool {
    let Ok(text) = std::str::from_utf8(value) else {
        return false;
    };
    let text = text.trim();
    if SCALAR_KEYWORDS
        .iter()
        .any(|keyword| text.eq_ignore_ascii_case(keyword))
    {
        return true;
    }
    if is_blank_with_escapes(text) {
        return true;
    }
    let bytes = text.as_bytes();
    if is_radix_scalar(bytes) {
        return true;
    }
    let mut index = usize::from(matches!(bytes.first(), Some(b'+' | b'-')));
    // Digits are counted across the point rather than required on its left, because `.5` and `5.` are decimal literals a configuration file can hold.
    let mut digits = 0usize;
    consume_digit_run(bytes, &mut index, &mut digits, u8::is_ascii_digit);
    if bytes.get(index) == Some(&b'.') {
        index += 1;
        consume_digit_run(bytes, &mut index, &mut digits, u8::is_ascii_digit);
    }
    if digits == 0 {
        return false;
    }
    if DURATION_UNITS
        .iter()
        .any(|unit| bytes[index..].eq_ignore_ascii_case(unit.as_bytes()))
    {
        return true;
    }
    if matches!(bytes.get(index), Some(b'e' | b'E')) {
        index += 1;
        if matches!(bytes.get(index), Some(b'+' | b'-')) {
            index += 1;
        }
        let exponent_start = index;
        while bytes.get(index).is_some_and(u8::is_ascii_digit) {
            index += 1;
        }
        if index == exponent_start {
            return false;
        }
    }
    index == bytes.len()
}

// Longer segments are left to the secret rules: a random body such as a vendor token's dotted payload runs past this, while member names stay well under it.
const MAX_CODE_SEGMENT_BYTES: usize = 32;

// Digest widths such as `sha256` need three digits; a four-digit suffix is usually a year.
const MAX_CODE_SUFFIX_DIGITS: usize = 3;

fn names_code(gate: CodeReferenceGate, value: &[u8]) -> bool {
    if is_code_reference(value) {
        return true;
    }
    match gate {
        CodeReferenceGate::Assignment => false,
        // The upstream rule allowlists `^[a-zA-Z_.-]+$`, since a credential this generic carries a digit.
        CodeReferenceGate::GenericApiKey => {
            value
                .iter()
                .all(|byte| byte.is_ascii_alphabetic() || matches!(byte, b'_' | b'.' | b'-'))
                || value
                    .iter()
                    .position(|byte| *byte == b'=')
                    .is_some_and(|equals| {
                        let (name, rest) = (&value[..equals], &value[equals + 1..]);
                        // An empty right side is Base64 padding, as in `QxWvErTy4=`, and `is_scalar` admits blanks.
                        !rest.is_empty()
                            && is_identifier_path(name, 1)
                            && (is_scalar(rest) || is_code_reference(rest))
                    })
        }
    }
}

/// A qualified name such as `event.id` or `self.config.api_key`, a call or index
/// whose unquoted value stops at `(` or a quote (`request.headers.get`,
/// `os.environ[`), or a `{name}` template such as `{pipeline_name}_{YYYYMMDD}`.
/// One bare word is not a reference, because `password=hunter` is a literal.
fn is_code_reference(value: &[u8]) -> bool {
    let value = value.strip_suffix(b".").unwrap_or(value);
    let value = value.strip_suffix(b"[").unwrap_or(value);
    is_identifier_path(value, 2) || is_template(value)
}

fn is_identifier_path(value: &[u8], min_segments: usize) -> bool {
    let mut segments = 0usize;
    let mut rest = value;
    loop {
        let end = rest
            .iter()
            .position(|byte| matches!(byte, b'.' | b':'))
            .unwrap_or(rest.len());
        if !is_identifier(&rest[..end]) {
            return false;
        }
        segments += 1;
        rest = match &rest[end..] {
            [] => return segments >= min_segments,
            [b'.', tail @ ..] | [b':', b':', tail @ ..] => tail,
            _ => return false,
        };
    }
}

/// Digits may only close a segment, since a digit inside a word marks a random body.
/// A digit suffix must also be short and follow a lowercase word (`sha256`, `api_v2`),
/// because a capitalized or year-numbered word such as `River2024` is how people build passwords.
fn is_identifier(segment: &[u8]) -> bool {
    let Some(first) = segment.first() else {
        return false;
    };
    let word_end = segment
        .iter()
        .rposition(|byte| !byte.is_ascii_digit())
        .map_or(0, |index| index + 1);
    let (word, suffix) = segment.split_at(word_end);
    segment.len() <= MAX_CODE_SEGMENT_BYTES
        && (first.is_ascii_alphabetic() || *first == b'_')
        && word
            .iter()
            .all(|byte| byte.is_ascii_alphabetic() || *byte == b'_')
        && (suffix.is_empty()
            || (suffix.len() <= MAX_CODE_SUFFIX_DIGITS && !word.iter().any(u8::is_ascii_uppercase)))
}

fn is_template(value: &[u8]) -> bool {
    let mut placeholders = 0usize;
    let mut rest = value;
    while let Some(open) = rest.iter().position(|byte| *byte == b'{') {
        if !rest[..open].iter().all(is_template_literal_byte) {
            return false;
        }
        let Some(close) = rest[open..].iter().position(|byte| *byte == b'}') else {
            return false;
        };
        if !is_identifier(&rest[open + 1..open + close]) {
            return false;
        }
        placeholders += 1;
        rest = &rest[open + close + 1..];
    }
    placeholders > 0 && rest.iter().all(is_template_literal_byte)
}

fn is_template_literal_byte(byte: &u8) -> bool {
    matches!(byte, b'_' | b'-' | b'.' | b'/' | b':')
}

fn local_context_allows(
    spec: &LocalContextSpec,
    input: &[u8],
    value: TextSpan,
    work: &mut usize,
    limits: ScanLimits,
) -> Result<bool, Abort> {
    let start = value.start().saturating_sub(spec.lookbehind);
    let end = value.end().saturating_add(spec.lookahead).min(input.len());
    let Some(window) = input.get(start..end) else {
        return Ok(false);
    };
    let value_start = value.start() - start;
    let value_end = value.end() - start;
    if spec.require_quoted {
        let quoted = value_start
            .checked_sub(1)
            .and_then(|before| window.get(before).copied())
            .zip(window.get(value_end).copied())
            .is_some_and(|(left, right)| left == right && matches!(left, b'\'' | b'"' | b'`'));
        if !quoted {
            return Ok(false);
        }
    }
    let line_start = window[..value_start]
        .iter()
        .rposition(|byte| *byte == b'\n')
        .map_or(0, |position| position + 1);
    let before = &window[line_start..value_start];
    if spec.require_same_line_assignment
        && !before.iter().any(|byte| matches!(byte, b'=' | b':' | b'>'))
    {
        return Ok(false);
    }
    if let Some(keys) = &spec.key_names_any {
        add_work(work, before.len(), limits.max_work_bytes)?;
        // Compared per identifier token rather than as a substring, so the `key` inside `monkey` and the `auth` inside `author` do not satisfy the gate.
        let matched = key_tokens(before).any(|token| token_matches_any_key_name(token, keys));
        return Ok(matched);
    }
    Ok(true)
}

/// Whether a value reads as a slug or a file name: three parts or more between `-`, `_` and `.`,
/// each a word, a number, or at most four characters long. In a random body each part would have
/// to be of one kind by chance.
fn reads_as_a_name(value: &[u8]) -> bool {
    name_parts(value).count() >= 3 && name_parts(value).all(is_a_word_or_a_number)
}

fn name_parts(value: &[u8]) -> impl Iterator<Item = &[u8]> {
    value
        .split(|byte| matches!(byte, b'-' | b'_' | b'.'))
        .filter(|part| !part.is_empty())
}

fn is_a_word_or_a_number(part: &[u8]) -> bool {
    let all = |kind: fn(&u8) -> bool| part.iter().all(kind);
    part.len() <= 4 && all(u8::is_ascii_alphanumeric)
        || all(u8::is_ascii_digit)
        || all(u8::is_ascii_uppercase)
        || part[0].is_ascii_alphabetic() && part[1..].iter().all(u8::is_ascii_lowercase)
}

/// Whether the value at `span` names a host or a file that is no name to [`reads_as_a_name`].
/// Either has a dot and a letter behind it: one more label, or an extension.
///
/// A host stands directly behind `://`, in labels of 63 characters at most. An `@` ahead of the
/// end of the authority makes it the user of a URL instead, and where that end is not seen within
/// 256 bytes it is no host.
///
/// A file is 64 characters or more in parts of any number, each a word or a number as there, or
/// letters of which a third at most are capitals. A random body of that length has digits among
/// its letters, and about half of the letters are capitals. One in a single case ahead of a full
/// stop and a letter is taken for a file all the same.
fn names_a_host_or_a_file(input: &[u8], span: TextSpan) -> bool {
    const LONG: usize = 64;
    const LONGEST_LABEL: usize = 63;
    const AUTHORITY: usize = 256;
    let (ahead, rest) = input.split_at(span.start());
    let (value, behind) = rest.split_at(span.len());
    let words = |part: &[u8]| {
        let capitals = part.iter().filter(|byte| byte.is_ascii_uppercase()).count();
        part.iter().all(u8::is_ascii_alphabetic) && 3 * capitals <= part.len()
    };
    let ends = |byte: &u8| byte.is_ascii_whitespace() || b"@/?#\\\"<>`".contains(byte);
    let is_a_host = || {
        ahead.ends_with(b"://")
            && value
                .split(|byte| *byte == b'.')
                .all(|label| (1..=LONGEST_LABEL).contains(&label.len()))
            && match behind.iter().take(AUTHORITY).position(ends) {
                Some(end) => behind[end] != b'@',
                None => behind.len() <= AUTHORITY,
            }
    };
    matches!(behind, [b'.', letter, ..] if letter.is_ascii_alphabetic())
        && (is_a_host()
            || value.len() >= LONG
                && name_parts(value).all(|part| is_a_word_or_a_number(part) || words(part)))
}

fn is_uuid(value: &[u8]) -> bool {
    value.len() == 36
        && value.iter().enumerate().all(|(index, byte)| {
            matches!(index, 8 | 13 | 18 | 23) && *byte == b'-'
                || !matches!(index, 8 | 13 | 18 | 23) && byte.is_ascii_hexdigit()
        })
}

#[derive(Clone, Copy)]
enum OfflineVerdict {
    Valid,
    Invalid,
    Indeterminate,
}

fn offline_verdict(spec: &OfflineValidationSpec, value: &[u8]) -> OfflineVerdict {
    match spec.kind {
        OfflineValidationKind::Crc32Base62 => {
            let (Some(skip), Some(payload_len), Some(checksum_len)) =
                (spec.prefix_skip, spec.payload_len, spec.checksum_len)
            else {
                return OfflineVerdict::Indeterminate;
            };
            validate_crc32_base62(
                value,
                usize::from(skip),
                usize::from(payload_len),
                usize::from(checksum_len),
            )
        }
        OfflineValidationKind::GithubFineGrainedPat => {
            if value.len() < 93 || !starts_with_ignore_ascii_case(value, b"github_pat_") {
                OfflineVerdict::Indeterminate
            } else {
                crc_verdict(&value[..87], &value[87..93])
            }
        }
        // Compared case-insensitively because the rule pattern uses `(?i)`. A case-sensitive test returns `Indeterminate` for `GLSA_…`, which does not reject.
        OfflineValidationKind::GrafanaServiceAccount => {
            if value.len() < 46
                || !starts_with_ignore_ascii_case(value, b"glsa_")
                || value.get(37) != Some(&b'_')
            {
                OfflineVerdict::Indeterminate
            } else {
                checksum_verdict(&value[..37], parse_hex_u32(&value[38..46]))
            }
        }
        OfflineValidationKind::AwsAccessKey => validate_aws(value),
        OfflineValidationKind::SentryOrgToken => validate_sentry(value),
        OfflineValidationKind::PypiToken => validate_pypi(value),
        OfflineValidationKind::SlackToken => validate_slack(value),
    }
}

fn validate_crc32_base62(
    value: &[u8],
    skip: usize,
    payload: usize,
    checksum: usize,
) -> OfflineVerdict {
    let Some(required) = skip
        .checked_add(payload)
        .and_then(|size| size.checked_add(checksum))
    else {
        return OfflineVerdict::Indeterminate;
    };
    let Some(body) = value.get(skip..skip + payload) else {
        return OfflineVerdict::Indeterminate;
    };
    let Some(encoded) = value.get(skip + payload..required) else {
        return OfflineVerdict::Indeterminate;
    };
    crc_verdict(body, encoded)
}

fn crc_verdict(body: &[u8], encoded: &[u8]) -> OfflineVerdict {
    checksum_verdict(body, base62_u32(encoded))
}

// A checksum that does not decode as `u32` cannot represent a CRC32, so malformed or overflowing base-62 fields are invalid rather than unverifiable.
fn checksum_verdict(body: &[u8], expected: Option<u32>) -> OfflineVerdict {
    match expected {
        Some(expected) if crc32(body) == expected => OfflineVerdict::Valid,
        Some(_) | None => OfflineVerdict::Invalid,
    }
}

fn starts_with_ignore_ascii_case(value: &[u8], prefix: &[u8]) -> bool {
    value
        .get(..prefix.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
}

fn base62_u32(bytes: &[u8]) -> Option<u32> {
    let mut value = 0u64;
    for byte in bytes {
        let digit = match byte {
            b'0'..=b'9' => u64::from(byte - b'0'),
            b'A'..=b'Z' => u64::from(byte - b'A' + 10),
            b'a'..=b'z' => u64::from(byte - b'a' + 36),
            _ => return None,
        };
        value = value.checked_mul(62)?.checked_add(digit)?;
    }
    u32::try_from(value).ok()
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = u32::MAX;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb8_8320 & 0u32.wrapping_sub(crc & 1));
        }
    }
    !crc
}

fn parse_hex_u32(bytes: &[u8]) -> Option<u32> {
    if bytes.len() != 8 {
        return None;
    }
    let mut value = 0u32;
    for byte in bytes {
        let digit = match byte {
            b'0'..=b'9' => u32::from(byte - b'0'),
            b'a'..=b'f' => u32::from(byte - b'a' + 10),
            b'A'..=b'F' => u32::from(byte - b'A' + 10),
            _ => return None,
        };
        value = value.checked_mul(16)?.checked_add(digit)?;
    }
    Some(value)
}

fn validate_aws(value: &[u8]) -> OfflineVerdict {
    if value.len() < 20 {
        return OfflineVerdict::Indeterminate;
    }
    let key = &value[..20];
    if !(key.starts_with(b"AKIA")
        || key.starts_with(b"ASIA")
        || key.starts_with(b"ABIA")
        || key.starts_with(b"ACCA")
        || key.starts_with(b"A3T"))
    {
        return OfflineVerdict::Indeterminate;
    }
    if key[4..]
        .iter()
        .all(|byte| byte.is_ascii_uppercase() || (b'2'..=b'7').contains(byte))
    {
        OfflineVerdict::Valid
    } else {
        OfflineVerdict::Invalid
    }
}

fn validate_sentry(value: &[u8]) -> OfflineVerdict {
    if !value.starts_with(b"sntrys_") {
        return OfflineVerdict::Indeterminate;
    }
    let body = &value[7..];
    let Some(separator) = body.iter().rposition(|byte| *byte == b'_') else {
        return OfflineVerdict::Indeterminate;
    };
    if body.len().saturating_sub(separator + 1) < 43 {
        return OfflineVerdict::Indeterminate;
    }
    if base64_prefix(&body[..separator], b"{\"iat\":") {
        OfflineVerdict::Valid
    } else {
        OfflineVerdict::Invalid
    }
}

fn validate_pypi(value: &[u8]) -> OfflineVerdict {
    const HEADER: &[u8] = b"\x02\x01\x08pypi.org\x02";
    if !value.starts_with(b"pypi-") || value.len() < 21 {
        return OfflineVerdict::Indeterminate;
    }
    if base64url_prefix(&value[5..], HEADER) {
        OfflineVerdict::Valid
    } else {
        OfflineVerdict::Invalid
    }
}

// Unsupported prefixes and unparsable `xoxe` values return Indeterminate; malformed shapes for supported prefixes return Invalid. `xapp` requires only its first segment to start with a digit, while `xoxa` and `xoxr` allow one alphanumeric segment.
// The other prefixes check only the all-digit segments every Slack rule regex fixes before the opaque tail: one for `xoxb` and the `xoxe.xox` config token, three for `xoxp`, `xoxo`, and `xoxs`, and for `xoxe` one in its two-segment refresh shape and three otherwise. The tail may hold `-`, so the verdict never depends on where a hyphen falls in it.
fn validate_slack(value: &[u8]) -> OfflineVerdict {
    if value.len() < 10 {
        return OfflineVerdict::Indeterminate;
    }
    let prefix = &value[..4];
    let config_access = starts_with_ignore_ascii_case(value, b"xoxe.xox");
    let body_start = if value.get(4) == Some(&b'-') {
        5
    } else if config_access {
        match value.iter().position(|byte| *byte == b'-') {
            Some(dash) => dash + 1,
            None => return OfflineVerdict::Indeterminate,
        }
    } else {
        return OfflineVerdict::Indeterminate;
    };
    let body = &value[body_start..];
    let mut segments = body.split(|byte| *byte == b'-');
    let shaped = if matches!(prefix, b"xoxa" | b"xoxr") {
        segments.next().is_some_and(|segment| {
            !segment.is_empty() && segment.iter().all(u8::is_ascii_alphanumeric)
        })
    } else if prefix.eq_ignore_ascii_case(b"xapp") {
        segments
            .next()
            .is_some_and(|segment| segment.first().is_some_and(u8::is_ascii_digit))
    } else if config_access || prefix == b"xoxb" {
        after_digit_segments(body, 1).is_some()
    } else if matches!(prefix, b"xoxp" | b"xoxo" | b"xoxs") {
        after_digit_segments(body, 3).is_some()
    } else if prefix.eq_ignore_ascii_case(b"xoxe") {
        // The two-segment refresh shape holds exactly one `-` in its body.
        after_digit_segments(body, 1).is_some_and(|rest| {
            after_digit_segments(rest, 2).is_some() || memchr::memchr(b'-', rest).is_none()
        })
    } else {
        return OfflineVerdict::Indeterminate;
    };
    if shaped {
        OfflineVerdict::Valid
    } else {
        OfflineVerdict::Invalid
    }
}

fn after_digit_segments(mut body: &[u8], count: usize) -> Option<&[u8]> {
    for _ in 0..count {
        let digits = body.iter().take_while(|byte| byte.is_ascii_digit()).count();
        if digits == 0 || body.get(digits) != Some(&b'-') {
            return None;
        }
        body = &body[digits + 1..];
    }
    Some(body)
}

fn base64_prefix(input: &[u8], prefix: &[u8]) -> bool {
    decode_prefix(input, prefix, false)
}

fn base64url_prefix(input: &[u8], prefix: &[u8]) -> bool {
    decode_prefix(input, prefix, true)
}

fn decode_prefix(input: &[u8], prefix: &[u8], url: bool) -> bool {
    let mut bits = 0u32;
    let mut bit_count = 0u8;
    let mut output = 0usize;
    for byte in input {
        let value = match byte {
            b'A'..=b'Z' => u32::from(byte - b'A'),
            b'a'..=b'z' => u32::from(byte - b'a' + 26),
            b'0'..=b'9' => u32::from(byte - b'0' + 52),
            b'+' if !url => 62,
            b'/' if !url => 63,
            b'-' if url => 62,
            b'_' if url => 63,
            b'=' if !url => continue,
            _ => return false,
        };
        bits = (bits << 6) | value;
        bit_count += 6;
        while bit_count >= 8 {
            bit_count -= 8;
            let decoded = (bits >> bit_count) as u8;
            if prefix.get(output) != Some(&decoded) {
                return false;
            }
            output += 1;
            if output == prefix.len() {
                return true;
            }
            bits &= (1u32 << bit_count) - 1;
        }
    }
    false
}

fn is_separator(character: char) -> bool {
    is_blank(character) || is_line_break(character)
}

fn is_line_break(character: char) -> bool {
    matches!(
        character,
        '\n' | '\x0B' | '\x0C' | '\r' | '\u{2028}' | '\u{2029}'
    )
}

fn is_blank(character: char) -> bool {
    matches!(
        character,
        '\t' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}'
    )
}

/// `WordReader` measures work in UTF-8 bytes.
struct WordReader<'a> {
    input: &'a str,
    at: usize,
    read: usize,
    allowance: usize,
}

impl WordReader<'_> {
    fn peek(&self) -> Option<char> {
        self.input[self.at..].chars().next()
    }

    fn advance(&mut self, character: char) -> Result<(), Abort> {
        let len = character.len_utf8();
        if len > self.allowance {
            return Err(Abort::Work);
        }
        self.allowance -= len;
        self.read += len;
        self.at += len;
        Ok(())
    }

    /// Ends the reading of a word or a quoted section at the match limit. Neither goes on behind a
    /// line break, so the candidate ends with its line or ahead of that. The way there is charged,
    /// and [`Abort::Work`] where the budget ends on it: how far the candidate goes is not known then.
    fn over_the_limit(&mut self) -> Abort {
        match self.run(usize::MAX, |character| !is_line_break(character)) {
            Ok(_) => Abort::Match(self.at),
            Err(abort) => abort,
        }
    }

    fn quoted_section(&mut self) -> Result<bool, Abort> {
        let rest = &self.input.as_bytes()[self.at..];
        let (quote, serialized) = match rest {
            [b'\\', b'"', ..] => ('"', true),
            [b'"', ..] => ('"', false),
            [b'\'', ..] => ('\'', false),
            [b'`', ..] => ('`', false),
            _ => return Ok(false),
        };
        let start = self.at;
        if serialized {
            self.advance('\\')?;
        }
        self.advance(quote)?;
        let mut backslashes = 0usize;
        let closed = loop {
            if self.at - start > MAX_MATCH_BYTES {
                return Err(self.over_the_limit());
            }
            let Some(character) = self.peek().filter(|next| !is_line_break(*next)) else {
                break false;
            };
            self.advance(character)?;
            if character == '\\' {
                backslashes += 1;
                continue;
            }
            let run = std::mem::take(&mut backslashes);
            if character != quote {
                continue;
            }
            if serialized {
                match run % 4 {
                    1 => break true,
                    3 => {}
                    _ => break false,
                }
            } else if run.is_multiple_of(2) {
                break true;
            }
        };
        if !closed {
            self.at = start;
        }
        Ok(closed)
    }
}

struct Word {
    start: usize,
    plain_start: usize,
    end: usize,
    /// Where the value ends: `end`, except where the field form reports a part of the word.
    value_end: usize,
}

fn read_word(reader: &mut WordReader<'_>, ends_at_serialized_break: bool) -> Result<Word, Abort> {
    let start = reader.at;
    while reader.quoted_section()? {}
    let plain_start = reader.at;
    while let Some(character) = reader.peek().filter(|next| !is_separator(*next)) {
        if reader.at - start > MAX_MATCH_BYTES {
            return Err(reader.over_the_limit());
        }
        if ends_at_serialized_break && ends_an_assignment_run(&reader.input[reader.at..]) {
            break;
        }
        reader.advance(character)?;
        if character == '\\'
            && let Some(escaped) = reader
                .peek()
                .filter(|next| is_blank(*next) || *next == '\\')
        {
            reader.advance(escaped)?;
        }
    }
    Ok(Word {
        start,
        plain_start,
        end: reader.at,
        value_end: reader.at,
    })
}

/// Reads the value behind a quote that nothing closes: the rest of its line, up to the next quote of any kind or a line break
/// that serialized text writes. A name with a quote behind it is a member's, and has to fill its quotes. Of a line over the
/// match limit the first word is the value: the whole line would cost the text, where the quote is most often a slip.
fn read_open_quoted(
    reader: &mut WordReader<'_>,
    key: Option<TextSpan>,
) -> Result<Option<Word>, Abort> {
    let (text, start) = (reader.input, reader.at);
    let input = text.as_bytes();
    let closing = quoted_end(input, start, input[start - 1]);
    let (Ok(read) | Err(read)) = closing;
    reader.read += read - start;
    if read - start > reader.allowance {
        return Err(Abort::Work);
    }
    let (Err(_), Some(key)) = (closing, key) else {
        return Ok(None);
    };
    let fills_its_quotes = match input[key.end()] {
        quote @ (b'"' | b'\'') => input[..key.start()].last() == Some(&quote),
        _ => true,
    };
    let mut escaped = false;
    let end = text[start..].char_indices().find(|&(at, next)| {
        let ends = is_line_break(next)
            || !escaped && matches!(next, '"' | '\'' | '`')
            || !escaped && opens_a_serialized_line_break(&input[start + at..]);
        escaped = !escaped && next == '\\';
        ends
    });
    let end = end.map_or(text.len(), |(at, _)| start + at);
    reader.read += end - start;
    let mut value = text[start..end].trim_end_matches(is_blank);
    if start + value.len() - key.start() > MAX_MATCH_BYTES {
        value = value.split(is_separator).next().unwrap_or_default();
    }
    let end = start + value.len();
    let has_value = fills_its_quotes && value.starts_with(char::is_alphanumeric);
    Ok(has_value.then_some(Word {
        start,
        plain_start: start,
        end,
        value_end: end,
    }))
}

/// Returns whether the run of the password-assignment pattern ends before `rest`, which
/// begins at an unpaired position of the word: at `\n`, `\r`, and at a `\u` that the
/// pattern's alternatives leave unread (`\u000a`, `\u000d`, and a `\u` whose next four
/// characters hold a separator or a backslash before a character that is no `0`).
fn ends_an_assignment_run(rest: &str) -> bool {
    let mut characters = rest.chars();
    if characters.next() != Some('\\') {
        return false;
    }
    match characters.next() {
        Some('n' | 'r') => true,
        Some('u') => {
            for zeros in 0..4 {
                match characters.next() {
                    Some('0') if zeros < 3 => {}
                    Some('a' | 'A' | 'd' | 'D') if zeros == 3 => return true,
                    Some(next) => return next == '\\' || is_separator(next),
                    None => return true,
                }
            }
            false
        }
        _ => false,
    }
}

fn ends_its_line(reader: &mut WordReader<'_>) -> Result<bool, Abort> {
    let word_end = reader.at;
    loop {
        let Some(character) = reader.peek().filter(|next| !is_line_break(*next)) else {
            return Ok(true);
        };
        if !is_blank(character) {
            let rest = &reader.input.as_bytes()[reader.at..];
            let backslashes = rest
                .iter()
                .take(8)
                .take_while(|byte| **byte == b'\\')
                .count();
            return Ok(reader.at > word_end
                && (character == '#'
                    || (backslashes > 0
                        && opens_a_serialized_line_break(&rest[backslashes - 1..]))));
        }
        reader.advance(character)?;
        if reader.at - word_end >= MAX_FORM_CONTEXT_BYTES {
            return Ok(true);
        }
    }
}

/// Where the value of a field's `word` ends when more text follows the word on its line, or `None`
/// where the word is left: its text holds no mixed run, or it begins with a quoted section that
/// holds a quote of the other kind, or with no section and has two double quotes ahead of the run.
/// An apostrophe behind the name opens a section that runs over the end of a serialized string to
/// the next apostrophe, and two double quotes can close one string and open the next. Each byte is
/// read a bounded number of times, and `read_word` has charged it. A section in backquotes has an end
/// here, and `admitted_text` leaves it as a command.
fn mid_line_value_end(word: &[u8]) -> Option<usize> {
    let ValueText { text, quote, .. } = value_text(word);
    mixed_run_start(text)?;
    if quote == Quote::Bare {
        let (ahead, value) = word.split_at(mixed_run_start(word)?);
        let quotes = (0..ahead.len()).filter(|at| opens_with_a_double_quote(&ahead[*at..]));
        if quotes.count() >= 2 {
            return None;
        }
        let closing = (0..value.len())
            .find(|at| value[*at] == b'\'' || opens_with_a_double_quote(&value[*at..]));
        return Some(closing.map_or(word.len(), |at| {
            ahead.len() + trim_end(&value[..at], |byte| byte == b'\\').len()
        }));
    }
    let holds_the_other_kind = (0..text.len()).any(|at| match word[0] {
        b'\'' => opens_with_a_double_quote(&text[at..]),
        _ => text[at] == b'\'',
    });
    let quote_len = if word[0] == b'\\' { 2 } else { 1 };
    (!holds_the_other_kind).then_some(quote_len + text.len() + quote_len)
}

/// Whether `text` begins with a double quote, as a character or as some serializers write one in a
/// string. An apostrophe closes no string of a record, so it counts as a character alone.
fn opens_with_a_double_quote(text: &[u8]) -> bool {
    text.starts_with(b"\"") || text.starts_with(b"\\u0022")
}

/// A working value: 12 spares the type names of 10 and 11 characters that a user writes in a
/// sentence.
const MIN_MIXED_RUN_BYTES: usize = 12;

/// The runs of `text` as group 1. The letters of a JSON escape are no part of one: a serialized tab
/// ahead of a number with an exponent would make one. `\u002B` counts as the `+` that it writes, since
/// some serializers write a base64 value so. An escaped slash or equals sign ends a run: no gate
/// would spare a path written with one. Any count of backslashes stands ahead of an escape, as text
/// serialized twice writes a tab as `\\t`.
static RUNS: LazyLock<Regex> = LazyLock::new(|| {
    let plus = PLUS.as_str();
    let runs = format!(r"((?:[A-Za-z0-9_+/=]|{plus})+)|\\+(?:[bfnrt]|u[0-9A-Fa-f]{{4}})");
    Regex::new(&runs).unwrap()
});
static PLUS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\+u002[Bb]").unwrap());

/// Where the first run that a generated value is told by begins in `text`.
fn mixed_run_start(text: &[u8]) -> Option<usize> {
    let runs = RUNS.captures_iter(text).filter_map(|found| found.get(1));
    let mut mixed = runs.filter(|run| {
        let run = PLUS.replace_all(run.as_bytes(), b"+");
        run.len() >= MIN_MIXED_RUN_BYTES
            && run.iter().any(u8::is_ascii_digit)
            && run.iter().any(u8::is_ascii_uppercase)
            && run.iter().any(u8::is_ascii_lowercase)
    });
    mixed.next().map(|run| run.start())
}

const MAX_OPTION_BLANKS: usize = 8;
/// The bytes a form reads past its match, which with the escape it tests there stay within
/// `MAX_LOCAL_CONTEXT_BYTES`.
const MAX_FORM_CONTEXT_BYTES: usize = MAX_LOCAL_CONTEXT_BYTES - 16;
const MAX_KEY_BLANKS: usize = 256;
const MAX_KEY_HEADER_LINES: usize = 4;
const MAX_KEY_HEADER_BYTES: usize = 232;
const MIN_KEY_LINE_BYTES: usize = 16;

impl WordReader<'_> {
    fn run(&mut self, limit: usize, accepts: impl Fn(char) -> bool) -> Result<usize, Abort> {
        let start = self.at;
        while self.at - start < limit
            && let Some(character) = self.peek().filter(|next| accepts(*next))
        {
            self.advance(character)?;
        }
        Ok(self.at - start)
    }

    fn line_break(&mut self) -> Result<bool, Abort> {
        let input = self.input;
        let rest = &input.as_bytes()[self.at..];
        let carriage_return = match rest {
            [b'\r', ..] => 1,
            [b'\\', b'r', ..] => 2,
            [b'\\', b'u', b'0', b'0', b'0', b'd' | b'D', ..] => 6,
            _ => 0,
        };
        let line_feed = match &rest[carriage_return..] {
            [b'\n', ..] => 1,
            [b'\\', b'n', ..] => 2,
            [b'\\', b'u', b'0', b'0', b'0', b'a' | b'A', ..] => 6,
            _ => return Ok(false),
        };
        for byte in &rest[..carriage_return + line_feed] {
            self.advance(char::from(*byte))?;
        }
        Ok(true)
    }

    fn rewind(&mut self, at: usize) {
        self.at = at;
    }

    /// Counts the Base64 characters of a run. `\/` is one character: a JSON serializer that
    /// escapes `/` writes it as those two bytes.
    fn base64_run(&mut self) -> Result<usize, Abort> {
        let start = self.at;
        let mut escapes = 0;
        loop {
            self.run(usize::MAX, is_base64)?;
            if !self.input.as_bytes()[self.at..].starts_with(b"\\/") {
                break;
            }
            self.advance('\\')?;
            self.advance('/')?;
            escapes += 1;
        }
        Ok(self.at - start - escapes)
    }
}

fn is_key_blank(character: char) -> bool {
    matches!(character, '\t' | ' ')
}

fn is_base64(character: char) -> bool {
    character.is_ascii_alphanumeric() || matches!(character, '+' | '/' | '=')
}

fn key_line_break(reader: &mut WordReader<'_>) -> Result<bool, Abort> {
    let at = reader.at;
    reader.run(MAX_KEY_BLANKS, is_key_blank)?;
    if reader.line_break()? {
        reader.run(MAX_KEY_BLANKS, is_key_blank)?;
        return Ok(true);
    }
    reader.rewind(at);
    Ok(false)
}

fn key_header_line(reader: &mut WordReader<'_>) -> Result<bool, Abort> {
    let at = reader.at;
    let name = reader.run(31, |character| {
        character.is_ascii_alphanumeric() || character == '-'
    })?;
    let named =
        name > 0 && reader.input.as_bytes()[at].is_ascii_alphabetic() && reader.peek() == Some(':');
    if named {
        reader.advance(':')?;
        loop {
            if key_line_break(reader)? {
                return Ok(true);
            }
            let left = MAX_KEY_HEADER_BYTES.saturating_sub(reader.at - at);
            if left == 0 {
                break;
            }
            if reader.run(left, is_key_blank)? == 0 {
                match reader.peek().filter(|next| !is_line_break(*next)) {
                    Some(character) => reader.advance(character)?,
                    None => break,
                }
            }
        }
    }
    reader.rewind(at);
    Ok(false)
}

fn read_key_body(reader: &mut WordReader<'_>) -> Result<Option<Word>, Abort> {
    if !key_line_break(reader)? {
        return Ok(None);
    }
    let first_line = reader.at;
    for _ in 0..MAX_KEY_HEADER_LINES {
        if !key_header_line(reader)? {
            break;
        }
    }
    key_line_break(reader)?;
    let under_header_lines = reader.at > first_line;
    match read_key_lines(reader)? {
        None if under_header_lines => {
            reader.rewind(first_line);
            read_key_lines(reader)
        }
        body => Ok(body),
    }
}

/// Reads the lines of a key to their end, also behind the match limit, so that a key over the limit
/// takes no text behind it along.
fn read_key_lines(reader: &mut WordReader<'_>) -> Result<Option<Word>, Abort> {
    let start = reader.at;
    let mut end = start;
    loop {
        let length = reader.base64_run()?;
        let line_end = reader.at;
        if length >= MIN_KEY_LINE_BYTES {
            end = line_end;
            if key_line_break(reader)? {
                continue;
            }
        } else if length > 0 && end > start {
            reader.run(MAX_KEY_BLANKS, is_key_blank)?;
            let input = reader.input;
            let whole_line = match &input.as_bytes()[reader.at..] {
                [] | [b'"' | b'\'' | b'`', ..] | [b'\\', b'"' | b'\'' | b'`', ..] => true,
                _ => reader.line_break()?,
            };
            if whole_line {
                end = line_end;
            }
        }
        break;
    }
    Ok((end > start).then_some(Word {
        start,
        plain_start: start,
        end,
        value_end: end,
    }))
}

fn read_basic_credentials(reader: &mut WordReader<'_>) -> Result<Option<Word>, Abort> {
    let start = reader.at;
    let body = reader.run(usize::MAX, |character| {
        character.is_ascii_alphanumeric() || matches!(character, '+' | '/' | '_' | '-')
    })?;
    reader.run(2, |character| character == '=')?;
    Ok((body >= 4).then_some(Word {
        start,
        plain_start: start,
        end: reader.at,
        value_end: reader.at,
    }))
}

fn digits_end_the_assigned_word(reader: &mut WordReader<'_>) -> Result<bool, Abort> {
    let digits_end = reader.at;
    loop {
        if reader.at - digits_end >= MAX_FORM_CONTEXT_BYTES {
            return Ok(false);
        }
        let rest = &reader.input[reader.at..];
        let Some(character) = rest
            .chars()
            .next()
            .filter(|next| !is_separator(*next) && *next != '&')
        else {
            return Ok(true);
        };
        if opens_a_serialized_line_break(rest.as_bytes()) {
            return Ok(true);
        }
        let closes = match character {
            '"' | '\'' | '`' | ',' | ';' | ')' | ']' | '}' => true,
            '\\' => rest.as_bytes().get(1) == Some(&b'"'),
            _ => false,
        };
        if !closes {
            return Ok(false);
        }
        reader.advance(character)?;
    }
}

fn digits_stand_between_one_kind_of_quote(input: &str, digits: TextSpan) -> bool {
    let (before, after) = (
        &input.as_bytes()[..digits.start()],
        &input.as_bytes()[digits.end()..],
    );
    [&b"\\\""[..], b"\"", b"'"].iter().any(|quote| {
        before.ends_with(quote)
            && after.starts_with(quote)
            && (quote.len() == 2 || !before.ends_with(b"\\\""))
    })
}

impl CredentialForm {
    fn word_spans(
        self,
        build: Build,
        spans: CandidateSpans,
        input: &str,
        work: &mut usize,
        limits: ScanLimits,
    ) -> Result<Option<CandidateSpans>, Abort> {
        let mut reader = WordReader {
            input,
            at: spans.value.end(),
            read: 0,
            allowance: limits.max_work_bytes.saturating_sub(*work),
        };
        let word = self.read(build, spans, &mut reader);
        *work += reader.read;
        let Some(word) = word? else {
            return Ok(None);
        };
        let value = TextSpan::new(input, word.start, word.value_end)?;
        Ok(Some(CandidateSpans {
            // The match ends with the word that was read, also where a part of it is the value: a
            // window that cuts the word then leaves the finding to the next one.
            full: TextSpan::new(input, spans.full.start(), word.end.max(spans.full.end()))?,
            value,
            reported: value,
            key: spans.key,
        }))
    }

    fn read(
        self,
        build: Build,
        spans: CandidateSpans,
        reader: &mut WordReader<'_>,
    ) -> Result<Option<Word>, Abort> {
        let input = reader.input;
        let matched = Word {
            start: spans.value.start(),
            plain_start: spans.value.start(),
            end: spans.value.end(),
            value_end: spans.value.end(),
        };
        let (blanks, dash_opens_an_option) = match self {
            Self::UrlPassword => return Ok(Some(matched)),
            Self::Digits => return Ok(digits_end_the_assigned_word(reader)?.then_some(matched)),
            Self::DigitsQuoted => {
                return Ok(
                    digits_stand_between_one_kind_of_quote(input, spans.value).then_some(matched)
                );
            }
            Self::BasicAuthorization => return read_basic_credentials(reader),
            Self::PrivateKeyBody => return read_key_body(reader),
            Self::OpenQuoted => return read_open_quoted(reader, spans.key),
            Self::OptionValue => (0, true),
            Self::ClientPasswordOption => (MAX_OPTION_BLANKS, true),
            Self::FieldValue | Self::PasswordAssignment | Self::ClientPassword => (0, false),
        };
        for _ in 0..blanks {
            match reader.peek().filter(|next| is_blank(*next)) {
                Some(blank) => reader.advance(blank)?,
                None => break,
            }
        }
        let word = read_word(reader, self == Self::PasswordAssignment)?;
        if word.end == word.start || (dash_opens_an_option && input[word.start..].starts_with('-'))
        {
            return Ok(None);
        }
        if self == Self::FieldValue {
            let plain = &input.as_bytes()[word.plain_start..word.end];
            if plain.len() > reader.allowance {
                return Err(Abort::Work);
            }
            reader.allowance -= plain.len();
            reader.read += plain.len();
            let holds_a_break =
                (0..plain.len()).any(|at| opens_a_serialized_line_break(&plain[at..]));
            if !holds_a_break && !ends_its_line(reader)? {
                let value = match build {
                    Build::Current => mid_line_value_end(&input.as_bytes()[word.start..word.end]),
                    Build::Earlier => None,
                };
                return Ok(value.map(|len| Word {
                    value_end: word.start + len,
                    ..word
                }));
            }
        }
        Ok(Some(word))
    }

    /// Returns the text of `word` that the rule's later gates read, or `None` when the
    /// text stands in for a credential.
    ///
    /// `word` is the reported span of the candidate. The returned text is a slice of
    /// `word`, so each later gate reads bytes within the reported span. A rule without a key
    /// group names passwords alone, so without a `key` a PIN is a value.
    fn admitted_text<'a>(self, key: Option<&[u8]>, word: &'a [u8]) -> Option<&'a [u8]> {
        match self {
            Self::Digits | Self::DigitsQuoted => {
                return word.iter().all(u8::is_ascii_digit).then_some(word);
            }
            Self::BasicAuthorization => {
                return matches!(validate_basic_credentials(word), OfflineVerdict::Valid)
                    .then_some(word);
            }
            Self::PrivateKeyBody => return Some(word),
            // What stands behind the first word can be the value or what was written behind it, so that word tells. A number
            // is one up to a blank: a value can begin with one and a sign.
            Self::OpenQuoted => {
                let ends = |next: char| is_separator(next) || ";&|<>()$\\".contains(next);
                let text = std::str::from_utf8(word).ok()?;
                let (whole, first) = (text.split(is_separator).next()?, text.split(ends).next()?);
                let memorized = key.is_some_and(ends_in_memorized_secret_word);
                return (!is_count(whole.as_bytes(), memorized)).then_some(first.as_bytes());
            }
            _ => {}
        }
        let ValueText {
            text,
            quote,
            closed_by_punctuation,
        } = value_text(word);
        if is_blank_text(text) || quote == Quote::Command {
            return None;
        }
        let text = match self {
            Self::PasswordAssignment => before_serialized_line_break(text),
            _ => text,
        };
        let bare = quote == Quote::Bare;
        let stands_in = |text: &[u8]| match self {
            Self::Digits
            | Self::DigitsQuoted
            | Self::BasicAuthorization
            | Self::PrivateKeyBody
            | Self::OpenQuoted => false,
            Self::OptionValue => {
                key.is_some_and(is_negated_switch)
                    || is_count(text, key.is_none_or(ends_in_memorized_secret_word))
                    || is_placeholder_shape(text)
                    || (bare && is_code_reference(text))
            }
            Self::FieldValue => {
                is_count(text, key.is_none_or(ends_in_memorized_secret_word))
                    || is_placeholder_shape(text)
                    || (bare
                        && (closed_by_punctuation
                            || is_code_reference(text)
                            || is_program_text(text)
                            || is_non_null_scalar_type(text)))
            }
            Self::PasswordAssignment => {
                is_count(text, true)
                    || is_reference_shape(text)
                    || (bare && is_code_reference(text))
            }
            Self::ClientPassword | Self::ClientPasswordOption => {
                is_count(text, true) || is_port_mapping(text) || is_placeholder_shape(text)
            }
            Self::UrlPassword => is_placeholder_shape(text),
        };
        let argument = if bare && self.reads_a_command() {
            before_attached_operator(text)
        } else {
            text
        };
        let argument_stands_in = argument.len() == text.len() || stands_in(argument);
        if stands_in(text) && argument_stands_in {
            return None;
        }
        Some(if argument_stands_in { text } else { argument })
    }

    fn reads_a_command(self) -> bool {
        matches!(
            self,
            Self::OptionValue
                | Self::PasswordAssignment
                | Self::ClientPassword
                | Self::ClientPasswordOption
        )
    }
}

/// Returns the part of a bare command word before the first shell operator (`&`, `|`, `<`,
/// `>`) or serialized tab that follows its first character. Backslashes are read in
/// pairs from the left, so an escaped operator is text of the argument, and a leading
/// `<name>` slot is text of the argument up to its `>`.
fn before_attached_operator(text: &[u8]) -> &[u8] {
    let slot = match text {
        [b'<', ..] => memchr::memchr(b'>', text).map_or(0, |close| close + 1),
        _ => 0,
    };
    let mut at = if opens_a_template(&text[..slot]) {
        slot
    } else {
        0
    };
    while at < text.len() {
        match text[at] {
            b'\\' if at > 0 && text.get(at + 1) == Some(&b't') => return &text[..at],
            b'\\' => at += 2,
            b'&' | b'|' | b'<' | b'>' if at > 0 => return &text[..at],
            _ => at += 1,
        }
    }
    text
}

/// Blanks and the escapes serialized text writes for a line break or a tab.
fn is_blank_text(text: &[u8]) -> bool {
    let mut at = 0;
    while at < text.len() {
        at += match &text[at..] {
            [b' ' | b'\t', ..] => 1,
            [b'\\', b'n' | b'r' | b't', ..] => 2,
            [b'\\', b'u', b'0', b'0', b'0', b'a' | b'A' | b'd' | b'D', ..] => 6,
            _ => return false,
        };
    }
    true
}

/// How the text of a value word was quoted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Quote {
    /// A bare word.
    Bare,
    /// One pair of double or single quotes, plain or as serialized text writes them, so the text is a literal.
    Literal,
    /// One pair of backquotes, which the shell runs as a command.
    Command,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ValueText<'a> {
    text: &'a [u8],
    quote: Quote,
    /// A bare text stood directly before `,`, `;`, `)`, `]`, or `}`.
    closed_by_punctuation: bool,
}

/// The text of a value word that the gates of a credential form read.
///
/// For a word with a leading quoted section, the gates read the text that `leading_section`
/// returns. For any other word, the text is the word up to its first serialized line break
/// or string-closing quote. `value_text` strips closing punctuation, then trailing
/// backticks and one unpaired final backslash, then one leading escaped double quote,
/// double quote, or single quote.
fn value_text(word: &[u8]) -> ValueText<'_> {
    if let Some(section) = leading_section(word) {
        return section;
    }
    let head = before_serialized_line_break(word);
    let body = string_closing_quote(head).map_or(head, |quote| &head[..quote]);
    let closed = before_closing_punctuation(body);
    let unclosed = trim_end(closed, |byte| byte == b'`');
    let escapes = unclosed
        .iter()
        .rev()
        .take_while(|byte| **byte == b'\\')
        .count();
    let unclosed = &unclosed[..unclosed.len() - escapes % 2];
    let text = [&b"\\\""[..], b"\"", b"'"]
        .iter()
        .find_map(|quote| unclosed.strip_prefix(*quote))
        .unwrap_or(unclosed);
    ValueText {
        text,
        quote: Quote::Bare,
        closed_by_punctuation: unclosed.len() == closed.len() && closed.len() != body.len(),
    }
}

fn leading_section(word: &[u8]) -> Option<ValueText<'_>> {
    let mut reader = WordReader {
        input: std::str::from_utf8(word).ok()?,
        at: 0,
        read: 0,
        allowance: usize::MAX,
    };
    if !matches!(reader.quoted_section(), Ok(true)) {
        return None;
    }
    let quote = if word[0] == b'\\' { 2 } else { 1 };
    Some(ValueText {
        text: &word[quote..reader.at - quote],
        quote: if word[0] == b'`' {
            Quote::Command
        } else {
            Quote::Literal
        },
        closed_by_punctuation: false,
    })
}

fn string_closing_quote(head: &[u8]) -> Option<usize> {
    let mut backslashes = 0usize;
    for (at, byte) in head.iter().enumerate() {
        if *byte == b'\\' {
            backslashes += 1;
            continue;
        }
        let run = std::mem::take(&mut backslashes);
        let closes = match byte {
            b'"' => run.is_multiple_of(2) || run % 4 == 1,
            b'\'' => run.is_multiple_of(2),
            _ => false,
        };
        if !closes {
            continue;
        }
        let after = &head[at + 1..];
        let punctuation = after
            .iter()
            .take_while(|next| matches!(next, b',' | b';' | b':' | b')' | b']' | b'}'))
            .count();
        let structure = after.is_empty()
            || (punctuation > 0
                && matches!(
                    &after[punctuation..],
                    [] | [b'"' | b'\'' | b'{' | b'[', ..] | [b'\\', b'"', ..]
                ));
        if structure {
            return Some(at - usize::from(run % 4 == 1 && *byte == b'"'));
        }
    }
    None
}

fn trim_end(bytes: &[u8], closes: fn(u8) -> bool) -> &[u8] {
    let end = bytes
        .iter()
        .rposition(|byte| !closes(*byte))
        .map_or(0, |index| index + 1);
    &bytes[..end]
}

/// `before_closing_punctuation` treats trailing `,` and `;` and surplus trailing closing
/// brackets as surrounding syntax. A bracket is surplus when `head` holds more of it than of
/// its opening bracket, so `{name}` keeps its brace and `"$NAME")` loses its parenthesis.
fn before_closing_punctuation(head: &[u8]) -> &[u8] {
    let surplus = |open: u8, close: u8| {
        let count = |wanted: u8| head.iter().filter(|byte| **byte == wanted).count();
        count(close).saturating_sub(count(open))
    };
    let mut surplus = [
        (b')', surplus(b'(', b')')),
        (b']', surplus(b'[', b']')),
        (b'}', surplus(b'{', b'}')),
    ];
    let mut end = head.len();
    while let Some(&last) = end.checked_sub(1).and_then(|index| head.get(index)) {
        let closes = matches!(last, b',' | b';')
            || surplus.iter_mut().any(|(close, left)| {
                let closes = *close == last && *left > 0;
                *left -= usize::from(closes);
                closes
            });
        if !closes {
            break;
        }
        end -= 1;
    }
    &head[..end]
}

fn before_serialized_line_break(word: &[u8]) -> &[u8] {
    &word[..serialized_line_break(word).unwrap_or(word.len())]
}

/// `serialized_line_break` returns the byte offset of the first escaped line break in
/// once-serialized text: `\n`, `\r`, `\u000a`, or `\u000d` (uppercase hex digits also match).
/// The scan consumes each backslash and its following byte together from the left, so the
/// `n` after an escaped backslash (`\\n`) is a letter.
fn serialized_line_break(word: &[u8]) -> Option<usize> {
    let mut at = 0;
    while at < word.len() {
        if word[at] != b'\\' {
            at += 1;
            continue;
        }
        if opens_a_serialized_line_break(&word[at..]) {
            return Some(at);
        }
        at += 2;
    }
    None
}

fn opens_a_serialized_line_break(text: &[u8]) -> bool {
    matches!(
        text,
        [b'\\', b'n' | b'r', ..] | [b'\\', b'u', b'0', b'0', b'0', b'a' | b'A' | b'd' | b'D', ..]
    )
}

/// A scalar where the key names a count, a flag, or a length. Under a key that names a
/// password or a secret, or after a client's password option, a PIN is the value itself.
fn is_count(text: &[u8], memorized: bool) -> bool {
    is_scalar(text) && !(memorized && is_pin(text))
}

/// Key words whose value a person chooses or memorizes, so it can be all digits.
/// A number under `token` or `key` is a count or an index, as in `max_tokens=4096`.
const MEMORIZED_SECRET_WORDS: &[&[u8]] = &[b"password", b"secret"];

/// Whether the last word of `key` is `password` or `secret`, alone or joined to the letters
/// before it (`PGPASSWORD`). `password_length` and `secret_version` end in a word that names
/// a number.
fn ends_in_memorized_secret_word(key: &[u8]) -> bool {
    key_tokens(key).last().is_some_and(|token| {
        MEMORIZED_SECRET_WORDS.iter().any(|word| {
            token
                .len()
                .checked_sub(word.len())
                .is_some_and(|start| token[start..].eq_ignore_ascii_case(word))
        })
    })
}

/// The shortest personal identification number in common use has four digits (ISO 9564-1).
/// Shorter numbers under a password key are lengths, counts, and flags.
const MIN_PIN_DIGITS: usize = 4;

fn is_pin(text: &[u8]) -> bool {
    text.len() >= MIN_PIN_DIGITS && text.iter().all(u8::is_ascii_digit)
}

/// `--no-password` switches the prompt off and takes no value, so the word after it is the
/// next argument.
fn is_negated_switch(key: &[u8]) -> bool {
    key_tokens(key)
        .next()
        .is_some_and(|token| token.eq_ignore_ascii_case(b"no"))
}

/// Whether `text` has the shape of text that stands where a credential would go.
///
/// - A plain word, which a metavariable (`PASSWORD`), a type name (`string`), and a word of
///   prose all are; a generated credential carries an ASCII digit or symbol.
/// - A reference, a template, or a mask ([`is_reference_shape`]).
/// - A port followed by a property list (`1433;database=sales`).
/// - A file path or a URL, which names where the credential is kept or issued.
/// - An attribute list (`id=npm,src=.npmrc`), which describes the secret an option names.
fn is_placeholder_shape(text: &[u8]) -> bool {
    is_plain_word(text)
        || is_reference_shape(text)
        || is_file_path(text)
        || is_url(text)
        || is_attribute(text)
        || is_port_and_properties(text)
}

/// Text that names a credential kept elsewhere or hides one.
///
/// - A mask: a run of `***`, or punctuation alone (`...`).
/// - A reference: a leading `$`, a leading backquote (the command-substitution marker),
///   `%NAME%`, or a trailing upper-case name that itself names a secret
///   (`os.environ/DB_PASSWORD`).
/// - A template: text that opens with `<`, `{`, or `[` and holds the closing bracket, or `%`
///   and one letter.
fn is_reference_shape(text: &[u8]) -> bool {
    let Some(&first) = text.first() else {
        return true;
    };
    is_mask(text)
        || matches!(first, b'$' | b'`')
        || names_a_secret_variable(text)
        || opens_a_template(text)
        || matches!(text, [b'%', verb] if verb.is_ascii_alphabetic())
        || is_environment_reference(text)
}

/// `<password>`, `<file>|<text>`, `{name}`, `[options]`: bracketed names with punctuation
/// between and after them name a slot for the value. A letter or digit outside the brackets
/// (`<a>Zx9`) makes `opens_a_template` return `false`.
fn opens_a_template(text: &[u8]) -> bool {
    if !matches!(text.first(), Some(b'<' | b'{' | b'[')) {
        return false;
    }
    let mut open = [0u8; 8];
    let mut depth = 0usize;
    for byte in text {
        match byte {
            b'<' | b'{' | b'[' => {
                let Some(slot) = open.get_mut(depth) else {
                    return false;
                };
                *slot = match byte {
                    b'<' => b'>',
                    b'{' => b'}',
                    _ => b']',
                };
                depth += 1;
            }
            b'>' | b'}' | b']' if depth > 0 => {
                if open[depth - 1] != *byte {
                    return false;
                }
                depth -= 1;
            }
            _ if depth == 0 && !byte.is_ascii_punctuation() => return false,
            _ if depth > 0
                && !(byte.is_ascii_alphanumeric()
                    || matches!(byte, b'_' | b'-' | b'.' | b' ' | b'\t')) =>
            {
                return false;
            }
            _ => {}
        }
    }
    depth == 0
}

/// `%DB_PASSWORD%`: a variable name between two `%`, as the Windows shell writes a reference.
fn is_environment_reference(text: &[u8]) -> bool {
    text.strip_prefix(b"%")
        .and_then(|rest| rest.strip_suffix(b"%"))
        .is_some_and(|name| {
            name.first()
                .is_some_and(|byte| byte.is_ascii_alphabetic() || *byte == b'_')
                && name
                    .iter()
                    .all(|byte| byte.is_ascii_alphanumeric() || *byte == b'_')
        })
}

/// `1433;database=sales`: a port and the property list a JDBC URL writes after it.
fn is_port_and_properties(text: &[u8]) -> bool {
    let digits = text.iter().take_while(|byte| byte.is_ascii_digit()).count();
    let Some(properties) = text[digits..].strip_prefix(b";") else {
        return false;
    };
    let properties = properties.strip_suffix(b";").unwrap_or(properties);
    digits > 0
        && properties.split(|byte| *byte == b';').all(|segment| {
            let name = segment
                .iter()
                .take_while(|byte| byte.is_ascii_alphanumeric() || **byte == b'_')
                .count();
            name > 0 && segment.get(name) == Some(&b'=')
        })
}

/// `8080:80`, `127.0.0.1:5432:5432`: numbers joined by `:` are a port mapping, which `-p`
/// takes under `docker run` and `ssh`.
fn is_port_mapping(text: &[u8]) -> bool {
    text.contains(&b':')
        && text
            .iter()
            .all(|byte| byte.is_ascii_digit() || matches!(byte, b':' | b'.' | b'/'))
}

/// The built-in scalar types of the GraphQL specification in their non-null spelling.
const NON_NULL_SCALAR_TYPES: &[&str] = &["String!", "ID!", "Int!", "Float!", "Boolean!"];

/// `password: String!` in a schema declares a field of a built-in scalar type.
fn is_non_null_scalar_type(text: &[u8]) -> bool {
    NON_NULL_SCALAR_TYPES
        .iter()
        .any(|name| text == name.as_bytes())
}

/// A bare field value that a YAML plain scalar cannot be, or that holds the punctuation of
/// a type or a call: `token: &str`, `secret: Option<String>`, `password: getpass()`.
///
/// A YAML plain scalar begins with none of the indicators `& * ! | > % @ #` and a
/// backquote, and holds no flow indicator (`[`, `]`, `{`, `}`, `,`). Angle brackets,
/// parentheses, and `;` are the punctuation of the program text that writes `name: type`.
/// A quoted value is a literal and is read by the other gates alone.
fn is_program_text(text: &[u8]) -> bool {
    text.first()
        .is_some_and(|first| matches!(first, b'&' | b'*' | b'!' | b'|' | b'>' | b'%' | b'@' | b'#'))
        || text.iter().any(|byte| {
            matches!(
                byte,
                b'[' | b']' | b'{' | b'}' | b',' | b'<' | b'>' | b'(' | b')' | b';' | b'`'
            )
        })
}

/// `token: https://example.org/settings/tokens` names where a credential is issued.
/// A URL that carries a password in its userinfo is a finding of its own rule.
fn is_url(text: &[u8]) -> bool {
    let scheme_end = text
        .iter()
        .position(|byte| !(byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'.' | b'-')))
        .unwrap_or(text.len());
    text.first().is_some_and(u8::is_ascii_alphabetic) && text[scheme_end..].starts_with(b"://")
}

/// `id=npm,src=.npmrc`: a lower-case name, `=`, and more text is an attribute of the thing the
/// option names, as in `docker build --secret id=npm`. Base64 padding ends its value or doubles
/// the `=`, and its body mixes case.
fn is_attribute(text: &[u8]) -> bool {
    text.split(|byte| *byte == b',').all(|attribute| {
        let name_end = attribute
            .iter()
            .position(|byte| !(byte.is_ascii_lowercase() || *byte == b'_'))
            .unwrap_or(attribute.len());
        name_end > 0
            && attribute.get(name_end) == Some(&b'=')
            && attribute
                .get(name_end + 1)
                .is_some_and(|byte| *byte != b'=')
    })
}

/// Letters of any script, `_`, `-`, and whitespace, before the closing punctuation a synopsis
/// or a sentence adds (`[--password PASSWORD]`, `the --token value.`).
fn is_plain_word(text: &[u8]) -> bool {
    let word = trim_end(text, |byte| {
        matches!(byte, b']' | b')' | b'}' | b',' | b'.' | b':')
    });
    std::str::from_utf8(word).is_ok_and(|word| {
        word.chars().all(|character| {
            character.is_ascii_alphabetic()
                || matches!(character, '_' | '-')
                || character.is_ascii_whitespace()
                || (!character.is_ascii() && !is_typed_symbol(character))
        })
    })
}

fn is_typed_symbol(character: char) -> bool {
    matches!(
        character,
        '\u{a1}'..='\u{bf}' | '\u{d7}' | '\u{f7}' | '\u{20a0}'..='\u{20cf}'
    )
}

fn is_mask(text: &[u8]) -> bool {
    text.windows(3).any(|window| window == b"***")
        || !text
            .iter()
            .any(|byte| byte.is_ascii_alphanumeric() || !byte.is_ascii())
}

/// `os.environ/DB_PASSWORD`, `env:API_TOKEN`: the text ends in an upper-case name, set off
/// from what precedes it, that the key gate reads as naming a secret.
fn names_a_secret_variable(text: &[u8]) -> bool {
    let start = text
        .iter()
        .rposition(|byte| !(byte.is_ascii_uppercase() || byte.is_ascii_digit() || *byte == b'_'))
        .map_or(0, |index| index + 1);
    let name = &text[start..];
    let set_off = start == 0 || matches!(text[start - 1], b'/' | b':' | b'.');
    set_off && name.first().is_some_and(u8::is_ascii_uppercase) && has_secret_key_token(name)
}

/// A path relative to the home or working directory, or an absolute path whose last segment
/// carries a file extension. Base64 text can begin with `/`, so an absolute path needs the
/// extension.
fn is_file_path(text: &[u8]) -> bool {
    if text.starts_with(b"~/") || text.starts_with(b"./") || text.starts_with(b"../") {
        return true;
    }
    if text.first() != Some(&b'/') {
        return false;
    }
    let name = text.rsplit(|byte| *byte == b'/').next().unwrap_or(text);
    name.iter()
        .rposition(|byte| *byte == b'.')
        .is_some_and(|dot| {
            let extension = &name[dot + 1..];
            (1..=5).contains(&extension.len())
                && extension
                    .iter()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        })
}

/// RFC 7617 credentials are the Base64 of `user-id ":" password` in the charset the server
/// expects, so the value has to decode to bytes that hold a `:` and are free of ASCII control
/// characters. A word after `Basic` in prose (`Authorization: Basic authentication`) decodes
/// to bytes that fail one of the two.
fn validate_basic_credentials(value: &[u8]) -> OfflineVerdict {
    // `echo user:password | base64` encodes the line break `echo` adds.
    let credentials = decode_base64(value).filter(|decoded| {
        let text = decoded
            .strip_suffix(b"\r\n")
            .or_else(|| decoded.strip_suffix(b"\n"))
            .unwrap_or(decoded);
        text.contains(&b':') && !text.iter().any(u8::is_ascii_control)
    });
    match credentials {
        Some(_) => OfflineVerdict::Valid,
        None => OfflineVerdict::Invalid,
    }
}

/// Decodes the standard or the URL-safe alphabet, padded or bare.
/// `None` when a byte is outside both alphabets or the length leaves a lone sextet.
fn decode_base64(input: &[u8]) -> Option<Vec<u8>> {
    let body_len = input
        .iter()
        .rposition(|byte| *byte != b'=')
        .map_or(0, |index| index + 1);
    let body = &input[..body_len];
    if body.len() % 4 == 1 {
        return None;
    }
    let mut output = Vec::with_capacity(body.len() / 4 * 3 + 2);
    let mut bits = 0u32;
    let mut bit_count = 0u8;
    for byte in body {
        let value = match byte {
            b'A'..=b'Z' => u32::from(byte - b'A'),
            b'a'..=b'z' => u32::from(byte - b'a' + 26),
            b'0'..=b'9' => u32::from(byte - b'0' + 52),
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => return None,
        };
        bits = (bits << 6) | value;
        bit_count += 6;
        if bit_count >= 8 {
            bit_count -= 8;
            output.push((bits >> bit_count) as u8);
            bits &= (1u32 << bit_count) - 1;
        }
    }
    Some(output)
}

#[cfg(test)]
mod kernels;

#[cfg(test)]
mod credential_forms;

#[cfg(test)]
mod line_gate;

#[cfg(test)]
mod tests {
    use super::*;

    /// Every part is of one kind, and there are three or more.
    #[test]
    fn a_value_reads_as_a_name_by_its_parts() {
        for name in [
            "glimt-2-1-rosenborg-highlights",
            "ya29.Release-Notes-for-2026-v2",
            "sk_test_yourownkey",
            "A--B__C",
        ] {
            assert!(reads_as_a_name(name.as_bytes()), "{name}");
        }
        for value in [
            "",
            "a-b",
            "glpat-yesterdayeveningshow",
            "glpat-q8Zt3Kp1-Lm9X-w2Vb",
            "notes-for-the-q8Zt3Kp1Lm9Xw2Vb7Ny4",
            "one-two-thr/ee",
        ] {
            assert!(!reads_as_a_name(value.as_bytes()), "{value}");
        }
    }

    #[test]
    fn scalar_classifier_is_closed() {
        for scalar in [
            "0",
            "-1.5",
            "+2e10",
            ".5",
            "-.25",
            "+.5",
            ".5e3",
            "5.",
            "-5.",
            "true",
            "false",
            "null",
            "undefined",
            "True",
            "FALSE",
            "None",
            "nil",
            "NaN",
            "~",
            "",
            "   ",
            "\t\n",
            "\\n",
            "\\t",
            "\\r\\n",
            " \\n ",
            "0x10",
            "0X1F",
            "0o755",
            "0b1010",
            "-0x10",
            "0xdeadbeef",
            "900s",
            "86400s",
            "250ms",
            "1.5h",
            "90d",
        ] {
            assert!(is_scalar(scalar.as_bytes()), "{scalar:?}");
        }
        for secret in [
            "12x",
            "900x",
            "9s9",
            "s",
            "hunter2",
            "true-blue",
            "nilpotent",
            "nonement",
            ".",
            "-.",
            ".x",
            "5.5.5",
            "0x",
            "0xz",
            "0o8",
            "0b2",
            "0x123456789",
            "0xdeadbeefcafe1234",
            "\\\\",
            "\\nhunter2",
            "\\x",
        ] {
            assert!(!is_scalar(secret.as_bytes()), "{secret:?}");
        }
    }

    #[test]
    fn code_reference_gate_is_closed() {
        for gate in [
            CodeReferenceGate::Assignment,
            CodeReferenceGate::GenericApiKey,
        ] {
            for code in [
                "event.id",
                "self.config.api_key",
                "settings::DB_PASSWORD",
                "refreshedClaims.TenantRoles",
                "os.environ[",
                "partition_epoch.id.",
                "self.hashes.sha256",
                "client.oauth2.token",
                "settings.api_v2",
                "{pipeline_name}_{YYYYMMDD}",
            ] {
                assert!(names_code(gate, code.as_bytes()), "{gate:?} {code:?}");
            }
            for secret in [
                "hunter2",
                "aB3xZ9qL.Kp4mN2vT",
                "Cobalt.River2024",
                "Cobalt.River123",
                "cobalt.river2024",
                "QxWvErTyUiOpAsDfGhJkLz4=",
                "{user}_Xk39fJ2qLp0Z",
            ] {
                assert!(!names_code(gate, secret.as_bytes()), "{gate:?} {secret:?}");
            }
        }
        for code in [
            "access_token_ttl=900",
            "active_membership_id.",
            "name=event.id",
        ] {
            assert!(
                names_code(CodeReferenceGate::GenericApiKey, code.as_bytes()),
                "{code:?}"
            );
        }
    }

    #[test]
    fn crc32_matches_standard_vector() {
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
    }

    /// The semantic digest does not cover these tables, so a change here must also bump `REVISION.semantic_digest_version`; update the pinned digest in the same change.
    #[test]
    fn evaluator_constants_are_pinned() {
        let mut encoded = Vec::new();
        fn push_table<T: AsRef<[u8]>>(encoded: &mut Vec<u8>, table: &[T]) {
            for entry in table {
                encoded.extend_from_slice(entry.as_ref());
                encoded.push(0);
            }
            encoded.push(0xff);
        }
        push_table(&mut encoded, SECRET_KEY_WORDS);
        push_table(&mut encoded, KEY_QUALIFIERS);
        push_table(&mut encoded, NON_SECRET_KEY_MARKERS);
        push_table(&mut encoded, SCALAR_KEYWORDS);
        push_table(&mut encoded, DURATION_UNITS);
        push_table(&mut encoded, &KEYED_KEYWORDS);
        encoded.extend_from_slice(&(MAX_MATCH_BYTES as u64).to_le_bytes());
        encoded.extend_from_slice(&(MAX_RADIX_SCALAR_DIGITS as u64).to_le_bytes());
        encoded.extend_from_slice(&(MAX_CODE_SEGMENT_BYTES as u64).to_le_bytes());
        encoded.extend_from_slice(&(MAX_CODE_SUFFIX_DIGITS as u64).to_le_bytes());
        encoded.push(DEFAULT_CHAR_CLASS.max_lower_pct);
        encoded.extend_from_slice(&DEFAULT_CHAR_CLASS.min_window_len.to_le_bytes());
        assert_eq!(
            crate::rules::digest_hex(&encoded),
            "2ed72f2b8587f32df348793829c9594bdd251f700ef805bc3c8c75d0c8e0587e",
            "evaluator constants changed: bump REVISION.semantic_digest_version and re-pin"
        );
    }

    fn alternation_rule(declaration: &str) -> Rule {
        let declaration: crate::rules::RuleDeclaration = serde_json::from_str(declaration).unwrap();
        crate::rules::compile_rule(RuleSource::ConservativeOverlay, declaration).unwrap()
    }

    const KEYED_RULE_NAMES: [&str; 7] = [
        "magic-keyed-assignment",
        "magic-keyed-assignment-double-quoted",
        "magic-keyed-assignment-single-quoted",
        "magic-keyed-double-quoted",
        "magic-keyed-single-quoted",
        "magic-keyed-double-single",
        "magic-keyed-single-double",
    ];

    const RULE_SPACE_BYTES: [u8; 6] = [b'\t', b'\n', 0x0B, b'\x0C', b'\r', b' '];

    const UNQUOTED_VALUE_TERMINATORS: [u8; 11] = *b"'\"`;&|<>()$";

    fn embedded_rule<'a>(rules: &'a RuleSet, name: &str) -> &'a Rule {
        rules
            .active(ScanProfile::Comprehensive)
            .find(|rule| rule.declaration.name == name)
            .unwrap_or_else(|| panic!("no embedded rule named {name}"))
    }

    /// Every regex match, including the empty-value ones `candidate_spans` counts but does not evaluate.
    fn regex_candidates(rule: &Rule, input: &str) -> Vec<CandidateSpans> {
        rule.regex
            .captures_iter(input.as_bytes())
            .map(|captures| {
                let group = |name: &str| {
                    let found = captures.name(name).unwrap();
                    TextSpan::snapped(input, found.start(), found.end()).unwrap()
                };
                let full = captures.get(0).unwrap();
                let value = group("value");
                let spans = CandidateSpans {
                    full: TextSpan::snapped(input, full.start(), full.end()).unwrap(),
                    value,
                    reported: value,
                    key: Some(group("key")),
                };
                let evaluated = candidate_spans(rule, &captures, input).unwrap();
                assert_eq!(evaluated, (!spans.value.is_empty()).then_some(spans));
                spans
            })
            .collect()
    }

    /// Replays the probe loop in `evaluate` and reports the candidates with the number of probes it took.
    fn fast_path_candidates(form: KeyedForm, input: &str) -> (Vec<CandidateSpans>, usize) {
        let bytes = input.as_bytes();
        let mut candidates = Vec::new();
        let mut probes = 0;
        let mut cursor = 0;
        while let Some(at) =
            memchr::memchr(form.anchor(), &bytes[cursor..]).map(|offset| cursor + offset)
        {
            probes += 1;
            match form.probe(input, at, cursor).unwrap() {
                Probe::Candidate(spans) => {
                    cursor = spans.full.end();
                    candidates.push(spans);
                }
                Probe::Skip(next) => {
                    assert!(next > at, "{form:?} did not advance past {at} in {input:?}");
                    cursor = next;
                }
            }
        }
        (candidates, probes)
    }

    fn assert_fast_path_replays_embedded_regex(rules: &RuleSet, input: &str) {
        for name in KEYED_RULE_NAMES {
            let rule = embedded_rule(rules, name);
            let form = KeyedForm::for_rule(name).unwrap();
            let (actual, _) = fast_path_candidates(form, input);
            assert_eq!(actual, regex_candidates(rule, input), "{name} on {input:?}");
        }
    }

    /// Every `magic-keyed-*` rule in the overlay has a fast path, and every fast path names an overlay rule.
    #[test]
    fn keyed_forms_and_embedded_keyed_rules_correspond() {
        let rules = RuleSet::from_embedded().unwrap();
        let mut embedded: Vec<_> = rules
            .active(ScanProfile::Comprehensive)
            .map(|rule| rule.declaration.name.as_str())
            .filter(|name| name.starts_with("magic-keyed"))
            .collect();
        embedded.sort_unstable();
        let mut forms = KEYED_RULE_NAMES.to_vec();
        forms.sort_unstable();
        assert_eq!(embedded, forms);
        for name in KEYED_RULE_NAMES {
            assert!(
                KeyedForm::for_rule(name).is_some(),
                "{name} has no fast path"
            );
        }
    }

    // `KeyedForm::probe` hand-codes each regex below, so a change to one of them must be paired with a change to the fast path.
    #[test]
    fn keyed_rule_regexes_are_pinned_to_the_fast_path() {
        let rules = RuleSet::from_embedded().unwrap();
        for (name, regex) in [
            (
                "magic-keyed-assignment",
                r#"(?i)(?-u:\b)(?P<key>[A-Za-z0-9_.-]*(?:key|token|secret|password|auth|bearer|credential)[A-Za-z0-9_.-]*)[\t\n\x0B\f\r \x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}\x{feff}]*=[\t\n\x0B\f\r \x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}\x{feff}]*(?P<value>(?:[^\t\n\x0B\f\r \x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}\x{feff}'"`;&|<>()$\\]|\\.)+)"#,
            ),
            (
                "magic-keyed-assignment-double-quoted",
                r#"(?i)(?-u:\b)(?P<key>[A-Za-z0-9_.-]*(?:key|token|secret|password|auth|bearer|credential)[A-Za-z0-9_.-]*)[\t\n\x0B\f\r \x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}\x{feff}]*=[\t\n\x0B\f\r \x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}\x{feff}]*"(?P<value>(?:[^"\\]|\\.)*)""#,
            ),
            (
                "magic-keyed-assignment-single-quoted",
                r#"(?i)(?-u:\b)(?P<key>[A-Za-z0-9_.-]*(?:key|token|secret|password|auth|bearer|credential)[A-Za-z0-9_.-]*)[\t\n\x0B\f\r \x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}\x{feff}]*=[\t\n\x0B\f\r \x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}\x{feff}]*'(?P<value>(?:[^'\\]|\\.)*)'"#,
            ),
            (
                "magic-keyed-double-quoted",
                r#"(?i)"(?P<key>(?:[^"\\]|\\.)*(?:key|token|secret|password|auth|bearer|credential)(?:[^"\\]|\\.)*)"[\t\n\x0B\f\r \x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}\x{feff}]*:[\t\n\x0B\f\r \x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}\x{feff}]*"(?P<value>(?:[^"\\]|\\.)*)""#,
            ),
            (
                "magic-keyed-single-quoted",
                r#"(?i)'(?P<key>(?:[^'\\]|\\.)*(?:key|token|secret|password|auth|bearer|credential)(?:[^'\\]|\\.)*)'[\t\n\x0B\f\r \x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}\x{feff}]*:[\t\n\x0B\f\r \x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}\x{feff}]*'(?P<value>(?:[^'\\]|\\.)*)'"#,
            ),
            (
                "magic-keyed-double-single",
                r#"(?i)"(?P<key>(?:[^"\\]|\\.)*(?:key|token|secret|password|auth|bearer|credential)(?:[^"\\]|\\.)*)"[\t\n\x0B\f\r \x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}\x{feff}]*:[\t\n\x0B\f\r \x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}\x{feff}]*'(?P<value>(?:[^'\\]|\\.)*)'"#,
            ),
            (
                "magic-keyed-single-double",
                r#"(?i)'(?P<key>(?:[^'\\]|\\.)*(?:key|token|secret|password|auth|bearer|credential)(?:[^'\\]|\\.)*)'[\t\n\x0B\f\r \x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}\x{feff}]*:[\t\n\x0B\f\r \x{a0}\x{1680}\x{2000}-\x{200a}\x{2028}\x{2029}\x{202f}\x{205f}\x{3000}\x{feff}]*"(?P<value>(?:[^"\\]|\\.)*)""#,
            ),
        ] {
            assert_eq!(
                embedded_rule(&rules, name).declaration.regex,
                regex,
                "{name} changed; update `KeyedForm::probe` and its differential tests"
            );
        }
    }

    #[test]
    fn keyed_fast_paths_replay_embedded_regex_spans() {
        let rules = RuleSet::from_embedded().unwrap();
        for input in [
            "password=hunter2",
            "API_TOKEN = Ab3fGh1jKlMnOpQrStUv",
            "prefix password=abc\\ def next",
            "password=first token=second",
            "monkey=value",
            "xpassword=value",
            ".token=value",
            "-token=value",
            "a.password=value",
            "a-.password=value",
            "1.2.token=value",
            "token=one;password=two",
            "token=\"quoted\"",
            "token=single'quoted",
            "token=",
            "key=\"\"",
            "token=''",
            "\"key\":\"\"",
            "token=one\\",
            "token=\\",
            "token=one\\ two key=three",
            "token=abcdefghij12345\\\nplaceholder",
            "token=abcdefghij12345\\\nmore",
            "token=abcdefghij12345\\\rmore",
            "password = token = abcdefghij12345",
            "k=key = key = v",
            "password\x0B=secret",
            "password=\x0Bsecret",
            "api_key = \"secret\\\"value\" token=\"next\"",
            "api_key = 'secret\\'value' token='next'",
            "api_key = \"abcdefghij12345\\\nmore\"",
            "api_key = 'abcdefghij12345\\\nmore'",
            "api_key = \"abc\\",
            "api_key = \"abc",
            "password=\"\\\"password=\\\"password=\\\"",
            "\"api\\\"key\": \"secret\\\"value\" \"token\":\"next\"",
            "'api\\'key': 'secret\\'value' 'token':'next'",
            "\"api\\\"key\": 'secret\\'value' \"token\":'next'",
            "'api\\'key': \"secret\\\"value\" 'token':\"next\"",
            "\"a\\key\": \"Ab3fGh1jKlMnOpQrStUv\"",
            "\"\\\\key\": \"Ab3fGh1jKlMnOpQrStUv\"",
            "\"key\": \"AAAA\\\nBBBB\"password\": \"AbCdEf1234567890x\"",
            "\"a\\\n\"key\":\"v\"",
            "\"x\" \"password\":\"v\"",
            "\"x\\\" \"key\":\"v\"",
            "\"key\": x \"key\": x \"key\": \"v\"",
            "\"key\"\x0B:\"v\"",
            "\"key\": \"\\\"\\\"\\\"",
            "\"\\\"\\\"\\\"key\": x",
            "'password':\"v\" \"password\":'v'",
        ] {
            assert_fast_path_replays_embedded_regex(&rules, input);
        }
    }

    // Each rule's separators, keywords, and terminators are hand-coded in the fast path; the embedded regex is the oracle.
    #[test]
    fn keyed_fast_paths_accept_every_keyword_and_separator_the_rules_accept() {
        let rules = RuleSet::from_embedded().unwrap();
        let secret = "hunter2AbCdEf123456";
        for keyword in KEYED_KEYWORDS {
            for separator in RULE_SPACE_BYTES {
                let gap = char::from(separator);
                for (form, input) in [
                    (
                        "magic-keyed-assignment",
                        format!("x_{keyword}{gap}=x{secret}"),
                    ),
                    (
                        "magic-keyed-assignment",
                        format!("{keyword}={gap}x{secret}"),
                    ),
                    (
                        "magic-keyed-assignment-double-quoted",
                        format!("{keyword}={gap}\"x{secret}\""),
                    ),
                    (
                        "magic-keyed-assignment-single-quoted",
                        format!("{keyword}={gap}'x{secret}'"),
                    ),
                    (
                        "magic-keyed-double-quoted",
                        format!("\"{keyword}\"{gap}:\"x{secret}\""),
                    ),
                    (
                        "magic-keyed-single-quoted",
                        format!("'{keyword}'{gap}:'x{secret}'"),
                    ),
                    (
                        "magic-keyed-double-single",
                        format!("\"{keyword}\":{gap}'x{secret}'"),
                    ),
                    (
                        "magic-keyed-single-double",
                        format!("'{keyword}':{gap}\"x{secret}\""),
                    ),
                ] {
                    let rule = embedded_rule(&rules, form);
                    let expected = regex_candidates(rule, &input);
                    assert_eq!(expected.len(), 1, "{form} does not match {input:?}");
                    assert_fast_path_replays_embedded_regex(&rules, &input);
                    let report = evaluate(
                        &rules,
                        ScanProfile::Conservative,
                        ScanLimits::default(),
                        [0u8; 32],
                        &input,
                    )
                    .unwrap();
                    let reported: Vec<_> = report
                        .findings
                        .iter()
                        .filter(|finding| finding.rule_id == form)
                        .map(|finding| finding.value_span)
                        .collect();
                    assert_eq!(reported, [expected[0].value], "{form} on {input:?}");
                }
            }
        }
    }

    #[test]
    fn keyed_fast_path_stops_unquoted_values_at_every_terminator_the_rule_stops_at() {
        let rules = RuleSet::from_embedded().unwrap();
        let rule = embedded_rule(&rules, "magic-keyed-assignment");
        for terminator in UNQUOTED_VALUE_TERMINATORS
            .into_iter()
            .chain(RULE_SPACE_BYTES)
        {
            let input = format!("password=hunter2AbCdEf{}tail", char::from(terminator));
            let expected = regex_candidates(rule, &input);
            assert_eq!(expected.len(), 1, "{input:?}");
            assert_eq!(
                &input[expected[0].value.start()..expected[0].value.end()],
                "hunter2AbCdEf",
                "{input:?}"
            );
            assert_fast_path_replays_embedded_regex(&rules, &input);
        }
        for content in *b"#,./:=@\\" {
            let input = format!("password=hunter2{}AbCdEf", char::from(content));
            let expected = regex_candidates(rule, &input);
            assert_eq!(expected.len(), 1, "{input:?}");
            assert_fast_path_replays_embedded_regex(&rules, &input);
        }
    }

    // A probe that restarts one byte after a rejected anchor rescans every escaped quote in the rejected region, which is quadratic in the input.
    #[test]
    fn keyed_fast_paths_probe_each_rejected_region_once() {
        let rules = RuleSet::from_embedded().unwrap();
        let escaped_quotes = "\\\"".repeat(2_000);
        for (name, input, max_probes) in [
            (
                "magic-keyed-double-quoted",
                format!("\"key\"{escaped_quotes}"),
                3,
            ),
            (
                "magic-keyed-double-quoted",
                format!("\"key\": \"{escaped_quotes}"),
                4,
            ),
            (
                "magic-keyed-double-quoted",
                format!("\"{escaped_quotes}key\": x"),
                3,
            ),
            (
                "magic-keyed-assignment-double-quoted",
                format!("password=\"{}", "\\\"password=".repeat(2_000)),
                1,
            ),
            (
                "magic-keyed-double-quoted",
                format!("\"a\\\n{}", "\"key\": x".repeat(2_000)),
                4_001,
            ),
        ] {
            let form = KeyedForm::for_rule(name).unwrap();
            let (actual, probes) = fast_path_candidates(form, &input);
            assert!(
                probes <= max_probes,
                "{name} took {probes} probes on {input:.40?}"
            );
            assert_eq!(
                actual,
                regex_candidates(embedded_rule(&rules, name), &input)
            );
        }
    }

    // Pieces that exercise every keyword, separator, quote, escape, and terminator the keyed rules distinguish.
    const KEYED_INPUT_PIECES: [&str; 18] = [
        "key", "TOKEN", "Password", "=", ":", "\"", "'", "\\", "\n", "\x0B", " ", ";", "$", ".",
        "-", "_", "a", "Z9",
    ];

    proptest::proptest! {
        #![proptest_config(proptest::prelude::ProptestConfig::with_cases(2_000))]
        #[test]
        fn keyed_fast_paths_replay_embedded_regex_spans_on_generated_input(
            pieces in proptest::collection::vec(0..KEYED_INPUT_PIECES.len(), 0..24)
        ) {
            let input: String = pieces.iter().map(|&piece| KEYED_INPUT_PIECES[piece]).collect();
            assert_fast_path_replays_embedded_regex(&EMBEDDED_RULES_FOR_TESTS, &input);
        }
    }

    static EMBEDDED_RULES_FOR_TESTS: std::sync::LazyLock<RuleSet> =
        std::sync::LazyLock::new(|| RuleSet::from_embedded().unwrap());

    /// `qualifier_reach` must agree with this reference walk on every position of every token.
    fn qualifier_reach_oracle(token: &[u8], reverse: bool) -> Vec<bool> {
        let mut reach = vec![false; token.len() + 1];
        let origin = if reverse { token.len() } else { 0 };
        reach[origin] = true;
        for step in 0..token.len() {
            let at = if reverse { token.len() - step } else { step };
            if !reach[at] {
                continue;
            }
            for qualifier in KEY_QUALIFIERS {
                let span = if reverse {
                    at.checked_sub(qualifier.len()).map(|start| (start, at))
                } else {
                    (at + qualifier.len() <= token.len()).then_some((at, at + qualifier.len()))
                };
                let Some((start, end)) = span else {
                    continue;
                };
                if token[start..end].eq_ignore_ascii_case(qualifier) {
                    reach[if reverse { start } else { end }] = true;
                }
            }
        }
        reach
    }

    fn assert_qualifier_reach_matches_oracle(token: &[u8]) {
        for reverse in [false, true] {
            let reach = qualifier_reach(token, reverse);
            let oracle = qualifier_reach_oracle(token, reverse);
            let observed: Vec<bool> = (0..=token.len()).map(|at| reach.get(at)).collect();
            assert_eq!(observed, oracle, "reverse={reverse} token={token:?}");
        }
    }

    // Overlapping qualifiers, so one position can be reached through several chains.
    const QUALIFIER_INPUT_PIECES: [&str; 16] = [
        "api", "APP", "lication", "auth", "o", "id", "s", "hash", "es", "key", "x", "Db", "name",
        "value", "1", "_",
    ];

    proptest::proptest! {
        #![proptest_config(proptest::prelude::ProptestConfig::with_cases(2_000))]
        #[test]
        fn qualifier_reach_matches_the_reference_walk(
            pieces in proptest::collection::vec(0..QUALIFIER_INPUT_PIECES.len(), 0..40)
        ) {
            let token: String = pieces.iter().map(|&piece| QUALIFIER_INPUT_PIECES[piece]).collect();
            assert_qualifier_reach_matches_oracle(token.as_bytes());
        }
    }

    #[test]
    fn qualifier_reach_matches_the_reference_walk_past_the_inline_capacity() {
        for token in [
            "api".repeat(Reach::INLINE_BITS),
            format!("{}key{}", "auth".repeat(40), "id".repeat(70)),
            "x".repeat(Reach::INLINE_BITS + 1),
            String::new(),
            "key".to_owned(),
        ] {
            assert_qualifier_reach_matches_oracle(token.as_bytes());
        }
    }

    // `evaluate` skips `hashicorp-tf-password` when the input holds no double quote; the rule's value group requires one.
    #[test]
    fn hashicorp_password_skip_requires_a_double_quote_in_every_match() {
        let rules = RuleSet::from_embedded().unwrap();
        let rule = embedded_rule(&rules, "hashicorp-tf-password");
        assert_eq!(
            rule.declaration.regex,
            r#"(?i)[\w.-]{0,50}?(?:administrator_login_password|password)(?:[ \t\w.-]{0,20})[\s'"]{0,3}(?:=|>|:{1,3}=|\|\||:|=>|\?=|,)[\x60'"\s=]{0,5}("[a-z0-9=_\-]{8,20}")(?:[\x60'"\s;]|\\[nr]|$)"#,
            "hashicorp-tf-password changed; recheck the double-quote skip in `evaluate`"
        );
        let quoted = r#"password = "kq7v2m9xw4zt""#;
        assert_eq!(rule.regex.captures_iter(quoted.as_bytes()).count(), 1);
        for unquoted in [
            "password = 'kq7v2m9xw4zt'",
            "password = `kq7v2m9xw4zt`",
            "password = kq7v2m9xw4zt",
        ] {
            assert!(!rule.regex.is_match(unquoted.as_bytes()), "{unquoted:?}");
        }
        let report = evaluate(
            &rules,
            ScanProfile::Comprehensive,
            ScanLimits::default(),
            [0u8; 32],
            quoted,
        )
        .unwrap();
        assert!(
            report
                .findings
                .iter()
                .any(|finding| finding.rule_id == "hashicorp-tf-password"),
            "{:?}",
            report.findings
        );
    }

    // Case-insensitive duplicate needles at one offset make scalar work stop at the lowest matching pattern index, not the number of reported matches.
    #[test]
    fn prepared_case_insensitive_any_replays_scalar_work() {
        let distinct = ["placeholder", "example", "changeme"];
        let distinct_haystacks = [
            b"ordinary text".as_slice(),
            b"EXAMPLE value".as_slice(),
            b"prefix ChangeMe".as_slice(),
        ];
        let case_duplicates = ["placeholder", "PLACEHOLDER", "example", "EXAMPLE"];
        let case_duplicate_haystacks = [
            b"ordinary text".as_slice(),
            b"placeholder value".as_slice(),
            b"PLACEHOLDER value".as_slice(),
            b"PlaceHolder value".as_slice(),
            b"an example and a PLACEHOLDER".as_slice(),
            b"an EXAMPLE only".as_slice(),
        ];
        for (needles, haystacks) in [
            (distinct.as_slice(), distinct_haystacks.as_slice()),
            (
                case_duplicates.as_slice(),
                case_duplicate_haystacks.as_slice(),
            ),
        ] {
            let needles: Vec<String> = needles.iter().map(|needle| (*needle).to_owned()).collect();
            assert_prepared_replays_scalar_work(&needles, haystacks);
        }
    }

    fn assert_prepared_replays_scalar_work(needles: &[String], haystacks: &[&[u8]]) {
        let matcher = AhoCorasick::builder()
            .ascii_case_insensitive(true)
            .build(needles)
            .unwrap();
        for haystack in haystacks {
            for max_work_bytes in 0..=haystack.len() * needles.len() + 1 {
                let limits = ScanLimits {
                    max_work_bytes,
                    ..ScanLimits::default()
                };
                let mut scalar_work = 0;
                let scalar = contains_any_charged_ignore_case_scalar(
                    haystack,
                    needles,
                    &mut scalar_work,
                    limits,
                );
                let mut prepared_work = 0;
                let prepared = contains_any_charged_ignore_case(
                    haystack,
                    needles,
                    Some(&matcher),
                    &mut prepared_work,
                    limits,
                );
                assert_eq!(scalar_work, prepared_work);
                assert!(prepared_work <= max_work_bytes || prepared.is_err());
                assert_eq!(scalar.is_ok(), prepared.is_ok());
                if let (Ok(scalar), Ok(prepared)) = (scalar, prepared) {
                    assert_eq!(scalar, prepared);
                }
            }
        }
    }

    fn only_candidate(rule: &Rule, input: &str) -> Result<Option<Finding>, Abort> {
        let captures = rule.regex.captures(input.as_bytes()).unwrap();
        let mut work = 0usize;
        evaluate_candidate(
            &EMBEDDED_RULES_FOR_TESTS,
            Build::Current,
            rule,
            &captures,
            input,
            &mut work,
            ScanLimits::default(),
        )
    }

    /// Each rule declares one group that only one alternation branch binds;
    /// the branch without it yields no finding and the branch with it does.
    #[test]
    fn a_declared_group_that_does_not_participate_skips_the_candidate() {
        for (declaration, skipped, reported) in [
            (
                r#"{"name":"t-value","regex":"(?:alpha=(?P<value>[A-Za-z0-9]{20})|beta)","anchors":["alpha"],"radius":16,"value_group":"value"}"#,
                "beta",
                "alpha=Ab3fGh1jKlMnOpQrStUv",
            ),
            (
                r#"{"name":"t-secret","regex":"(?:alpha=([A-Za-z0-9]{20})|beta=[A-Za-z0-9]{20})","anchors":["alpha"],"radius":16,"secret_group":1}"#,
                "beta=Ab3fGh1jKlMnOpQrStUv",
                "alpha=Ab3fGh1jKlMnOpQrStUv",
            ),
            (
                r#"{"name":"t-key","regex":"(?:(?P<key>[a-z_]*token)=[A-Za-z0-9]{20}|beta=[A-Za-z0-9]{20})","anchors":["token"],"radius":16,"key_group":"key"}"#,
                "beta=Ab3fGh1jKlMnOpQrStUv",
                "auth_token=Ab3fGh1jKlMnOpQrStUv",
            ),
        ] {
            let rule = alternation_rule(declaration);
            let name = rule.declaration.name.as_str();
            assert!(
                matches!(only_candidate(&rule, skipped), Ok(None)),
                "{name} reported {skipped:?}"
            );
            assert!(
                matches!(only_candidate(&rule, reported), Ok(Some(_))),
                "{name} skipped {reported:?}"
            );
        }
    }

    #[test]
    fn a_full_match_longer_than_the_match_bound_is_skipped() {
        let rule = alternation_rule(
            r#"{"name":"t-long","regex":"alpha=(?P<value>[A-Za-z0-9]{20,})","anchors":["alpha"],"radius":16,"value_group":"value"}"#,
        );
        let fits = format!("alpha={}", "Ab3fGh1jKl".repeat((MAX_MATCH_BYTES - 6) / 10));
        assert!(fits.len() <= MAX_MATCH_BYTES);
        assert!(matches!(only_candidate(&rule, &fits), Ok(Some(_))));

        let too_long = format!("alpha={}", "Ab3fGh1jKl".repeat(MAX_MATCH_BYTES / 10 + 1));
        assert!(too_long.len() > MAX_MATCH_BYTES);
        assert!(matches!(
            only_candidate(&rule, &too_long),
            Err(Abort::Match(_))
        ));
    }

    /// The key gate walks every byte of the key, so the key is charged to
    /// `max_work_bytes` before the gate runs, for a rejected key as well as
    /// an accepted one.
    #[test]
    fn the_key_gate_charges_the_key_to_the_work_budget() {
        let rule = alternation_rule(
            r#"{"name":"t-key-work","regex":"(?P<key>[a-z_]+)=(?P<value>[A-Za-z0-9]{20})","anchors":["="],"radius":16,"key_group":"key","value_group":"value"}"#,
        );
        let rules = RuleSet::from_embedded().unwrap();
        for key in ["a".repeat(500), format!("{}_token", "a".repeat(494))] {
            let input = format!("{key}=Ab3fGh1jKlMnOpQrStUv");
            let captures = rule.regex.captures(input.as_bytes()).unwrap();

            let mut work = 0usize;
            let outcome = evaluate_candidate(
                &rules,
                Build::Current,
                &rule,
                &captures,
                &input,
                &mut work,
                ScanLimits::default(),
            );
            assert!(outcome.is_ok(), "{key}: {outcome:?}");
            assert!(
                work >= key.len(),
                "{key}: charged {work} for a {} byte key",
                key.len()
            );

            let mut work = 0usize;
            let outcome = evaluate_candidate(
                &rules,
                Build::Current,
                &rule,
                &captures,
                &input,
                &mut work,
                ScanLimits {
                    max_work_bytes: key.len() - 1,
                    ..ScanLimits::default()
                },
            );
            assert!(matches!(outcome, Err(Abort::Work)), "{key}: {outcome:?}");
        }
    }

    const SLACK_DIGIT_PREFIXES: [&str; 8] = [
        "xoxb-",
        "xoxp-",
        "xoxo-",
        "xoxs-",
        "xoxe-",
        "XOXE-",
        "xoxe.xoxb-",
        "XOXE.XOXP-",
    ];

    const SLACK_BODY_PIECES: [&str; 10] =
        ["0", "1", "12", "9876543210", "-", "-", "a", "Z", "x", "AbC"];

    /// `validate_slack` must agree with this split-and-count reading for the prefixes whose shape fixes leading all-digit segments.
    fn slack_digit_shape_oracle(prefix: &str, body: &[u8]) -> Option<bool> {
        if prefix.len() + body.len() < 10 {
            return None;
        }
        let segments: Vec<&[u8]> = body.split(|byte| *byte == b'-').collect();
        let fixed = match prefix {
            "xoxb-" | "xoxe.xoxb-" | "XOXE.XOXP-" => 1,
            "xoxe-" | "XOXE-" if segments.len() == 2 => 1,
            _ => 3,
        };
        Some(
            segments.len() > fixed
                && segments[..fixed]
                    .iter()
                    .all(|segment| !segment.is_empty() && segment.iter().all(u8::is_ascii_digit)),
        )
    }

    fn assert_slack_digit_shape_matches_oracle(prefix: &str, body: &str) {
        let value = format!("{prefix}{body}");
        let observed = match validate_slack(value.as_bytes()) {
            OfflineVerdict::Valid => Some(true),
            OfflineVerdict::Invalid => Some(false),
            OfflineVerdict::Indeterminate => None,
        };
        assert_eq!(
            observed,
            slack_digit_shape_oracle(prefix, body.as_bytes()),
            "{value}"
        );
    }

    proptest::proptest! {
        #![proptest_config(proptest::prelude::ProptestConfig::with_cases(2_000))]
        #[test]
        fn slack_digit_shapes_match_the_segment_count_reading(
            prefix in 0..SLACK_DIGIT_PREFIXES.len(),
            pieces in proptest::collection::vec(0..SLACK_BODY_PIECES.len(), 0..16)
        ) {
            let body: String = pieces.iter().map(|&piece| SLACK_BODY_PIECES[piece]).collect();
            assert_slack_digit_shape_matches_oracle(SLACK_DIGIT_PREFIXES[prefix], &body);
        }
    }

    #[test]
    fn slack_digit_shapes_match_the_segment_count_reading_on_rule_shapes() {
        let refresh: String = "ABCDEF0123456789".repeat(10).chars().take(146).collect();
        for prefix in SLACK_DIGIT_PREFIXES {
            for body in [
                "1234567890-1234567890-1234567890-AbCdEfGhIjKlMn-OpQrStUvWxYz1234",
                "1234567890-1234567890-Ab-Cd-efgh",
                "1234567890-1234567890-1234567890-",
                "1-22-333-abcdef123456",
                "1-22-333",
                "1-22-333-",
                "1-",
                "1",
                "-1-2-3-4",
                "1--2-3-4",
                "12a-34-56-tail",
                &format!("1-{refresh}"),
                &format!("1-{refresh}-tail"),
                "",
            ] {
                assert_slack_digit_shape_matches_oracle(prefix, body);
            }
        }
    }
}
