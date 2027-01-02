//! Short names for the reference memories of one native capture lease.

use super::*;

#[cfg(test)]
mod tests;

/// `existing` in the same `NativePlan` owns the corresponding canonical rows and fences.
/// No name is looked up against the project's later state or another lease's selection.
pub(super) enum ReferenceIds {
    Canonical,
    Ordinals(Vec<String>),
}

#[derive(Serialize)]
struct Offered<'a> {
    id: &'a str,
    category: &'a str,
    content: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    command: Option<&'a str>,
    can_replace: bool,
    user_statement: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    contested: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    current_work: bool,
}

/// The prompt of `messages` beside the rows of `existing`, each under its id of `ids` and without its place in the store.
fn render<'a>(
    messages: &[CaptureMessage],
    existing: &'a [ExistingCaptureMemory],
    ids: impl Iterator<Item = &'a str>,
) -> serde_json::Result<String> {
    let offered = ids.zip(existing).map(|(id, row)| {
        // A new canonical field must explicitly be offered or withheld here.
        let ExistingCaptureMemory {
            id: _,
            source_revision: _,
            created_commit_seq: _,
            category,
            content,
            command,
            can_replace,
            automatic,
            contested,
            current_work,
            lead: _,
            stated_in: _,
        } = row;
        Offered {
            id,
            category,
            content,
            command: command.as_deref(),
            can_replace: *can_replace,
            user_statement: *automatic,
            contested: *contested,
            current_work: *current_work,
        }
    });
    #[derive(Serialize)]
    struct Prompt<'a> {
        existing_memories: Vec<Offered<'a>>,
        messages: &'a [CaptureMessage],
    }
    serde_json::to_string(&Prompt {
        existing_memories: offered.collect(),
        messages,
    })
}

/// The canonical prompt for a contract host, which no answer may tell a position in the store.
pub(super) fn render_with_no_position(
    messages: &[CaptureMessage],
    existing: &[ExistingCaptureMemory],
) -> Result<String, &'static str> {
    render(
        messages,
        existing,
        existing.iter().map(|row| row.id.as_str()),
    )
    .map_err(|_| "capture input cannot be encoded")
}

/// Room for an encoded object id in the extracted source's plan, before optional
/// failure lines or pasted blocks. The store still checks the actual plan and its text.
fn serialized_id_limit(messages: &[CaptureMessage], canonical_bytes: usize) -> usize {
    // Each extracted quotation is a bounded slice of its source. Its encoded
    // size is at most the raw slice plus all escapes and both delimiters of the
    // source string. The plan repeats the quotation in its attributed content.
    let longest_quote = messages
        .iter()
        .map(|m| {
            serde_json::to_string(&m.text).map_or(usize::MAX, |json| {
                m.text.len().min(MAX_CAPTURE_MEMORY_BYTES) + (json.len() - m.text.len())
            })
        })
        .max()
        .unwrap_or(0);
    // The canonical prompt covers every serialized row that can be referenced.
    // Reserve another output budget for non-text framing: at most 64 records with
    // fixed keys, category, attribution and class labels, array separators, plus
    // the plan envelope, bounded model name and commit hash. Links are charged below.
    let available = memory_store::memory_capture::MAX_CAPTURE_PREPARED_BYTES
        .saturating_sub(canonical_bytes)
        .saturating_sub(longest_quote.saturating_mul(2 * MAX_CAPTURE_MEMORIES))
        .saturating_sub(MAX_CAPTURE_OUTPUT_BYTES);
    // One replacement per offered row across the batch, and at most one duplicate
    // and four contests per accepted memory. Never spend over an output budget on ids.
    let slots = MAX_EXISTING_CANDIDATES + MAX_CAPTURE_MEMORIES * (1 + MAX_CONTESTS_PER_MEMORY);
    available.min(MAX_CAPTURE_OUTPUT_BYTES) / slots
}

impl ReferenceIds {
    /// Offer only the canonically trimmed rows. Keep canonical bytes on a name
    /// collision or literal mention, if any encoded id exceeds its allowance, or
    /// if the alternate serialization saves no bytes.
    pub(super) fn offer(
        enabled: bool,
        messages: &[CaptureMessage],
        existing: &[ExistingCaptureMemory],
        canonical: String,
    ) -> (Self, String) {
        if !enabled || existing.is_empty() {
            return (Self::Canonical, canonical);
        }
        let id_limit = serialized_id_limit(messages, canonical.len());
        let names: Vec<_> = (1..=existing.len()).map(|i| format!("m{i}")).collect();
        let mentioned = |id: &str| {
            messages
                .iter()
                .any(|m| m.text.contains(id) || m.command.contains(id))
                || existing.iter().any(|r| {
                    r.content.contains(id)
                        || r.command.as_ref().is_some_and(|name| name.contains(id))
                })
        };
        if existing.iter().any(|row| {
            row.id.len() > id_limit
                || serde_json::to_string(&row.id).map_or(true, |json| json.len() > id_limit)
                || names.contains(&row.id)
                || mentioned(&row.id)
        }) || names.iter().any(|alias| mentioned(alias))
        {
            return (Self::Canonical, canonical);
        }
        match render(messages, existing, names.iter().map(String::as_str)) {
            Ok(compact) if compact.len() < canonical.len() => (Self::Ordinals(names), compact),
            _ => (Self::Canonical, canonical),
        }
    }

    /// Validate proposals under exactly the names the model saw. Use only the
    /// canonical ids thereafter, including for copies found by text or a frozen plan.
    pub(super) fn parse(
        &self,
        output: &str,
        messages: &[CaptureMessage],
        existing: &[ExistingCaptureMemory],
        states: &dyn Fn(usize, &CapturedMemory) -> bool,
        read: &dyn Fn(usize) -> Vec<CapturedMemory>,
        last_attempt: &dyn Fn(usize) -> bool,
    ) -> Result<Vec<Result<CapturedMessage, &'static str>>, &'static str> {
        let Self::Ordinals(names) = self else {
            return parse_capture_batch(output, messages, existing, states, read, last_attempt);
        };
        // Only the bounded validation copy uses the offered names. Freeze and
        // publication always see the immutable canonical snapshot of this lease.
        let offered: Vec<_> = existing
            .iter()
            .zip(names)
            .map(|(row, name)| ExistingCaptureMemory {
                id: name.clone(),
                ..row.clone()
            })
            .collect();
        Ok(
            parse_capture_batch(output, messages, &offered, states, read, last_attempt)?
                .into_iter()
                .map(|decision| {
                    let mut source = decision?;
                    let canonical = |target: &mut String| {
                        let i = names
                            .iter()
                            .position(|name| name == target)
                            .ok_or("capture link was not offered")?;
                        target.clone_from(&existing[i].id);
                        Ok::<_, &'static str>(())
                    };
                    for memory in &mut source.memories {
                        for target in memory
                            .replaces
                            .iter_mut()
                            .chain(&mut memory.also_replaces)
                            .chain(&mut memory.contests)
                            .chain(&mut memory.duplicate_of)
                            .chain(&mut memory.typed_before)
                        {
                            canonical(target)?;
                        }
                    }
                    for target in source.given_way.iter_mut().flat_map(|(p, f)| [p, f]) {
                        canonical(target)?;
                    }
                    for part in &mut source.repeated_parts {
                        canonical(&mut part.target)?;
                    }
                    for (_, target) in &mut source.unlinked {
                        canonical(target)?;
                    }
                    Ok(source)
                })
                .collect(),
        )
    }
}
