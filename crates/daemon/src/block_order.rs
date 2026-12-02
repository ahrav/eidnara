//! The order the lasting rows of a project take in the `<project-memory>`
//! block when the budget admits only some of them.
//!
//! A model judges each lasting row as `standing`, a statement that holds
//! for any task of the project, or `episode`, a statement that belongs to
//! the piece of work under way when it was made. The judgement is a record
//! of the `block-order` domain beside the memory, and the block admits the
//! rows judged `episode` after every other lasting row. A row the budget
//! leaves out stays in the store and on search, and a row with no record
//! keeps its place in the serving order.
//!
//! A `memory.capture.next` call that finds the capture queue drained starts
//! model judging for rows that hold no record ([`judging`], [`unjudged`],
//! [`prompt`]).

mod judging;
pub(crate) use judging::{Judging, RETAINED_BYTES_BOUND, Run, Starter};

use std::collections::{BTreeMap, HashMap, HashSet};
use std::time::Instant;

use kernel::{KernelError, KernelStore, SourceClass, Surface, SurfaceVisibility, TaintClass};
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::canonical_memory::{CanonicalMemory, read_other_sessions};
use crate::kernel_routes::read::{MAX_READ_ROW_BYTES, MAX_READ_ROWS, RowSelection};
use crate::kernel_routes::{self, ProjectBinding};
use crate::memory_render::is_positive_memory_category;

/// The domain of the marks. The daemon alone writes and changes its rows:
/// `kernel.commit` refuses an operation that names the domain, one of its
/// rows, or a reserved id ([`is_reserved_id`]), and artifact ingest refuses
/// an artifact whose object id is reserved, or that names the domain or
/// [`SOURCE_KIND`]. The search projection publishes none of these rows.
pub(crate) const DOMAIN_ID: &str = "block-order";
/// The prefixes of a mark's object id and decision id.
const ID_PREFIXES: [&str; 2] = ["bom_", "bod_"];
/// The prefix of the ids the domain's own row takes when another row holds
/// `domain:block-order` ([`kernel_routes::commit::ensure_writer_domain`]).
const DOMAIN_ROW_PREFIX: &str = "bor_";
const SOURCE_ID: &str = "block_order";
/// The source kind of a mark. `kernel.commit` derives a caller's classes
/// from a closed list of source kinds that holds no such value, and
/// artifact ingest refuses it, so a row that carries it was written here.
pub(crate) const SOURCE_KIND: &str = "block_order_judge";
const DECISION_KIND: &str = "standing_mark";

/// Rows one judging call asks about. With [`MAX_STATEMENT_CHARS`] it bounds
/// a prompt at 24,000 characters of statements, about 6,000 tokens, and a
/// call that fails or times out leaves at most 40 rows unjudged until the
/// daemon restarts.
pub(crate) const MAX_ROWS_PER_CALL: usize = 40;
/// Characters of one statement a judging prompt shows. Capture stores a
/// statement of up to 2,048 bytes; whether it sets a rule or remarks on one
/// piece of work shows in its first sentences, and 600 characters hold
/// several.
const MAX_STATEMENT_CHARS: usize = 600;
/// The characters that end a line. A prompt shows one statement per line,
/// so each run of them inside a statement becomes one space and a statement
/// forms no numbered line of its own.
const LINE_BREAKS: [char; 7] = [
    '\n', '\r', '\u{0B}', '\u{0C}', '\u{85}', '\u{2028}', '\u{2029}',
];

/// The instructions of a judging call. The prompt beside them is
/// [`prompt`], and the reply is read by [`parse`].
pub(crate) const SYSTEM_PROMPT: &str = "You sort statements that a user made to a coding agent while they worked on one software project. Each later session of the project starts with a short block of project memory. The block has room for some of the statements; the others stay reachable by search.

For each numbered statement decide which kind it is.

standing: the statement holds for later work in this project whatever the task is. It sets how work is to be done, states a convention, a constraint or a preference about process, tooling or style, or says where the project keeps its rules or reference material.

episode: the statement belongs to the piece of work that was under way when the user said it. It comments on the code at hand, settles a detail of one change, answers a question of the agent, or asks for a step. It matters again only when that same work is taken up.

Judge each statement by what it says. When a statement reads both ways, answer episode.

Reply with one line per statement and nothing else: the statement's number, a space, and `standing` or `episode`.
";

/// What a model judged one lasting row to be.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Mark {
    /// The statement holds for any task of the project.
    Standing,
    /// The statement belongs to the work under way when it was made.
    Episode,
}

impl Mark {
    /// The word a reply and a record name the mark by.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Self::Standing => "standing",
            Self::Episode => "episode",
        }
    }

    fn from_word(word: &str) -> Option<Self> {
        match word {
            "standing" => Some(Self::Standing),
            "episode" => Some(Self::Episode),
            _ => None,
        }
    }
}

/// Whether `id` is an id this module derives: a mark's object id or
/// decision id, or an object id of the domain's row. `kernel.commit` and
/// artifact ingest refuse a caller's row under one, which would keep this
/// module's own write of that id from committing.
pub(crate) fn is_reserved_id(id: &str) -> bool {
    id.strip_prefix(kernel_routes::commit::DOMAIN_OBJECT_PREFIX) == Some(DOMAIN_ID)
        || id.starts_with(DOMAIN_ROW_PREFIX)
        || ID_PREFIXES.iter().any(|prefix| id.starts_with(prefix))
}

/// Whether `id` has the form of a memory's object id: `mem_` and 32
/// lowercase hexadecimal digits.
fn is_memory_id(id: &str) -> bool {
    id.strip_prefix("mem_").is_some_and(|hex| {
        hex.len() == 32
            && hex
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    })
}

/// SHA-256 over `parts`, each framed by its length.
fn digest(parts: &[&str]) -> String {
    let mut hasher = Sha256::new();
    for part in parts {
        hasher.update((part.len() as u64).to_le_bytes());
        hasher.update(part.as_bytes());
    }
    format!("{:x}", hasher.finalize())
}

/// The object id of the mark of `memory` in `project`.
pub(crate) fn mark_id(project: &ProjectBinding, memory: &str) -> String {
    let identity = digest(&[project.digest(), memory]);
    format!("{}{}", ID_PREFIXES[0], &identity[..32])
}

/// Writes the marks of one model reply in one commit: for each memory a
/// decision of kind `standing_mark` whose summary is the memory's object id
/// and whose rationale names the mark and `model`. A mark's id derives from
/// the project and the memory, and a memory that holds a record keeps it, so
/// a second judgement of a row leaves its first record as it is. The
/// commit's key derives from the whole reply, so a repeat of one reply
/// replays its commit. The wait for the Kernel's writer ends at `deadline`.
pub(crate) fn record(
    kernel: &KernelStore,
    project: &ProjectBinding,
    marks: &[(String, Mark)],
    model: &str,
    deadline: Instant,
) -> Result<(), KernelError> {
    if marks.is_empty() {
        return Ok(());
    }
    let mut parts = vec![project.digest(), model];
    for (memory, mark) in marks {
        parts.extend([memory.as_str(), mark.word()]);
    }
    let identity = digest(&parts);
    let intent = kernel::CommitIntent {
        producer: SOURCE_ID.into(),
        operation_key: project
            .operation_key(SOURCE_ID, &identity[..32])
            .ok_or(KernelError::InvalidInput)?,
        request_digest: identity,
        actor: "agent:block_order".into(),
        cause: "a model's judgement of which memories hold for any task".into(),
    };
    kernel.commit_before(deadline, intent, |envelope| {
        let mut domains = HashSet::new();
        let mut ready = false;
        let mut refusal = None;
        kernel_routes::commit::ensure_writer_domain(envelope, DOMAIN_ID, DOMAIN_ROW_PREFIX)?;
        kernel_routes::commit::ensure_scope(
            envelope,
            project,
            &mut ready,
            &mut domains,
            &mut refusal,
        )?;
        let mut written = 0_usize;
        for (memory, mark) in marks {
            let identity = digest(&[project.digest(), memory]);
            let object_id = format!("{}{}", ID_PREFIXES[0], &identity[..32]);
            if envelope.object_state(&object_id)?.is_some() {
                continue;
            }
            envelope.insert_decision(kernel::DecisionSpec {
                decision_id: format!("{}{}", ID_PREFIXES[1], &identity[..32]),
                object_id: object_id.clone(),
                domain_id: DOMAIN_ID.into(),
                proposition_id: None,
                scope_id: Some(project.scope_id()),
                anchor_id: None,
                evidence_id: None,
                decision_kind: DECISION_KIND.into(),
                payload: kernel::DecisionPayload {
                    summary: memory.clone(),
                    rationale: json!({"source": SOURCE_ID, "mark": mark.word(), "model": model})
                        .to_string(),
                },
                source_kind: SOURCE_KIND.into(),
                source_id: SOURCE_ID.into(),
                source_revision: 1,
                sensitivity: kernel::Sensitivity::Normal,
            })?;
            kernel_routes::commit::admit(
                envelope,
                &object_id,
                (SourceClass::ModelInference, TaintClass::AssistantInference),
            )?;
            written += 1;
        }
        Ok(written.to_string())
    })?;
    Ok(())
}

/// The marks of the project's memories at `tip`, by the memory's object id:
/// the newest records of the domain under the read's row and byte bounds
/// that this module wrote. A record whose rationale names no mark, or whose
/// summary is no memory's object id, is skipped.
pub(crate) fn marks(
    store: &KernelStore,
    project: &ProjectBinding,
    tip: i64,
) -> Result<HashMap<String, Mark>, KernelError> {
    #[derive(Deserialize)]
    struct Judged {
        source: String,
        mark: Mark,
    }
    let read = kernel_routes::read::read_visible_within(
        store,
        project,
        Surface::ExplicitSearch,
        Some(tip),
        RowSelection::DomainDecisions(DOMAIN_ID),
        (MAX_READ_ROWS, MAX_READ_ROW_BYTES),
    )?;
    let mut marks = HashMap::new();
    for row in &read.rows {
        if row.visibility == SurfaceVisibility::Hidden
            || row.object.sensitivity != kernel::Sensitivity::Normal
            || row.object.source_id != SOURCE_ID
            || row.object.source_kind != SOURCE_KIND
        {
            continue;
        }
        let Some(decision) = read.decisions.get(&row.object.object_id) else {
            continue;
        };
        if decision.decision_kind != DECISION_KIND || !is_memory_id(&decision.payload.summary) {
            continue;
        }
        let Ok(judged) = serde_json::from_str::<Judged>(&decision.payload.rationale) else {
            continue;
        };
        if judged.source == SOURCE_ID {
            marks.insert(decision.payload.summary.clone(), judged.mark);
        }
    }
    Ok(marks)
}

/// The lasting rows in the order the budget admits them: the rows `marks`
/// holds no `Episode` mark for, in the supplied order, and then the rows
/// marked `Episode`, in the supplied order.
pub(crate) fn order(
    lasting: Vec<CanonicalMemory>,
    marks: &HashMap<String, Mark>,
) -> Vec<CanonicalMemory> {
    let (episode, mut ordered): (Vec<_>, Vec<_>) = lasting
        .into_iter()
        .partition(|row| marks.get(&row.object_id) == Some(&Mark::Episode));
    ordered.extend(episode);
    ordered
}

/// The lasting rows of the project a judging call asks about: the visible
/// memory-domain rows of a positive category, in serving order, that are no
/// work in progress, hold no mark at the tip the rows are read at, and that
/// `asked` does not hold, at most [`MAX_ROWS_PER_CALL`]. The rows come from
/// the bounded read a capture extraction makes of the stored memories, and
/// each holds the summary as stored.
pub(crate) fn unjudged(
    store: &KernelStore,
    project: &ProjectBinding,
    asked: impl Fn(&str) -> bool,
) -> Result<Vec<CanonicalMemory>, KernelError> {
    let response = read_other_sessions(
        store,
        project,
        &[None],
        store.tip()?,
        (MAX_READ_ROWS, MAX_READ_ROW_BYTES),
    )?;
    let marks = marks(store, project, response.known_as_of)?;
    let rows = response
        .rows
        .iter()
        .filter(|row| row.visibility == SurfaceVisibility::Visible)
        .filter_map(|row| {
            let decision = response.decisions.get(&row.object.object_id)?;
            let lasting = is_positive_memory_category(&decision.decision_kind)
                && !crate::memory_capture::is_current_work(&row.object, decision)
                && is_memory_id(&decision.object_id)
                && !marks.contains_key(&decision.object_id)
                && !asked(&decision.object_id);
            lasting.then(|| CanonicalMemory {
                object_id: decision.object_id.clone(),
                category: decision.decision_kind.clone(),
                content: decision.payload.summary.clone(),
            })
        })
        .take(MAX_ROWS_PER_CALL)
        .collect();
    Ok(rows)
}

/// The prompt of a judging call: one line `<n>. <statement>` for each of the
/// first [`MAX_ROWS_PER_CALL`] rows, numbered from 1. A statement is the
/// row's text with each run of [`LINE_BREAKS`] folded to one space, cut to
/// [`MAX_STATEMENT_CHARS`] characters. The text is the row's summary as the
/// Kernel stored it, which the Kernel redacted at the write.
pub(crate) fn prompt(rows: &[CanonicalMemory]) -> String {
    let mut prompt = String::new();
    for (index, row) in rows.iter().take(MAX_ROWS_PER_CALL).enumerate() {
        let folded = row
            .content
            .split(LINE_BREAKS)
            .filter(|piece| !piece.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        let statement: String = folded.chars().take(MAX_STATEMENT_CHARS).collect();
        prompt.push_str(&format!("{}. {statement}\n", index + 1));
    }
    prompt
}

/// The marks a reply to a prompt of `count` statements names, by the
/// statement's number, ascending. A line names a mark when it holds a
/// number, an optional `.`, `:` or `)`, and `standing` or `episode`, with
/// white space around them and between the number and the word. A number
/// outside `1..=count` names no statement, a number the reply gives both
/// words names no mark, and every other line is passed over.
pub(crate) fn parse(output: &str, count: usize) -> Vec<(usize, Mark)> {
    let mut named: BTreeMap<usize, Option<Mark>> = BTreeMap::new();
    for line in output.lines() {
        let line = line.trim();
        let digits = line.bytes().take_while(u8::is_ascii_digit).count();
        let Ok(number) = line[..digits].parse::<usize>() else {
            continue;
        };
        let after = &line[digits..];
        let rest = after.strip_prefix(['.', ':', ')']).unwrap_or(after);
        let word = rest.trim_start();
        let separated = rest.len() < after.len() || word.len() < rest.len();
        let Some(mark) = Mark::from_word(word).filter(|_| separated) else {
            continue;
        };
        if (1..=count).contains(&number) {
            named
                .entry(number)
                .and_modify(|held| *held = held.filter(|held| *held == mark))
                .or_insert(Some(mark));
        }
    }
    named
        .into_iter()
        .filter_map(|(number, mark)| Some((number, mark?)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: &str, content: &str) -> CanonicalMemory {
        CanonicalMemory {
            object_id: id.to_owned(),
            category: "PROJECT_RULES".to_owned(),
            content: content.to_owned(),
        }
    }

    /// The instructions define both marks and end by naming the reply's
    /// line form, the form [`parse`] reads.
    #[test]
    fn the_system_prompt_names_both_marks_and_the_reply_form() {
        assert!(
            SYSTEM_PROMPT.starts_with("You sort statements that a user made to a coding agent")
        );
        assert!(
            SYSTEM_PROMPT
                .ends_with("the statement's number, a space, and `standing` or `episode`.\n")
        );
        assert_eq!(SYSTEM_PROMPT.lines().count(), 11);
        for mark in [Mark::Standing, Mark::Episode] {
            assert!(SYSTEM_PROMPT.contains(&format!("\n{}: the statement", mark.word())));
            assert_eq!(Mark::from_word(mark.word()), Some(mark));
        }
    }

    /// A reply line is a number, an optional `.`, `:` or `)`, and one of the
    /// two words, with white space around them.
    #[test]
    fn parse_reads_each_accepted_line_form() {
        let reply =
            "1 standing\n2. episode\n  3: standing  \n4) episode\r\n5 \t episode\n6.standing\n";
        assert_eq!(
            parse(reply, 6),
            [
                (1, Mark::Standing),
                (2, Mark::Episode),
                (3, Mark::Standing),
                (4, Mark::Episode),
                (5, Mark::Episode),
                (6, Mark::Standing),
            ]
        );
        assert_eq!(
            parse("2 episode\n1 standing\n2 episode\n", 2),
            [(1, Mark::Standing), (2, Mark::Episode)],
            "a number named twice with one word names it once, and the marks are in number order"
        );
    }

    /// A number the prompt did not hold names no statement.
    #[test]
    fn parse_drops_a_number_outside_the_prompt() {
        assert_eq!(
            parse("0 standing\n1 episode\n3 standing\n4 episode\n", 3),
            [(1, Mark::Episode), (3, Mark::Standing)]
        );
        assert!(parse("1 standing\n", 0).is_empty());
        assert!(
            parse("99999999999999999999999999999999 standing\n", 3).is_empty(),
            "a number past the machine word names no statement"
        );
    }

    /// A number the reply gives both words names no mark, whatever the
    /// order and however often a word is repeated.
    #[test]
    fn parse_drops_a_number_given_both_words() {
        assert_eq!(
            parse(
                "1 standing\n2 episode\n1 episode\n1 standing\n3 standing\n",
                3
            ),
            [(2, Mark::Episode), (3, Mark::Standing)]
        );
    }

    /// Prose around the lines, a word of another spelling, a number joined
    /// to its word, and text after the word name no mark.
    #[test]
    fn parse_passes_over_every_other_line() {
        let reply = "Here are my answers:\n\n1 standing\n2 Standing\n3 episodes\n4standing\n\
                     5 episode because it settles one change\n- 6 standing\nstanding 7\n8 `episode`\n\
                     9 . episode\n10\n";
        assert_eq!(parse(reply, 10), [(1, Mark::Standing)]);
        assert!(parse("", 4).is_empty());
    }

    /// Each row takes one numbered line, numbered from 1, in the supplied
    /// order, and a statement's line breaks fold to single spaces.
    #[test]
    fn prompt_numbers_the_rows_and_folds_their_line_breaks() {
        let rows = [
            row(
                "mem_a",
                "User stated: run the migration check before every schema change",
            ),
            row(
                "mem_b",
                "User stated: the retry loop is fine\r\n\r\nas it is.\nLeave it.",
            ),
            row("mem_c", "\nUser stated: name test files after the module\n"),
        ];
        assert_eq!(
            prompt(&rows),
            "1. User stated: run the migration check before every schema change\n\
             2. User stated: the retry loop is fine as it is. Leave it.\n\
             3. User stated: name test files after the module\n"
        );
        assert_eq!(prompt(&[]), "");
    }

    /// A statement is cut to 600 characters, counted in characters, so a
    /// cut inside a run of multi-byte characters keeps whole characters.
    #[test]
    fn prompt_cuts_a_statement_to_600_characters_at_a_character_boundary() {
        let long = "é".repeat(599) + "ßz and the rest of a long statement";
        let rendered = prompt(&[row("mem_a", &long), row("mem_b", &"x".repeat(600))]);
        let lines: Vec<&str> = rendered.lines().collect();
        let first = lines[0].strip_prefix("1. ").unwrap();
        assert_eq!(first.chars().count(), 600);
        assert_eq!(first, "é".repeat(599) + "ß");
        assert_eq!(
            lines[1].strip_prefix("2. ").unwrap(),
            "x".repeat(600),
            "a statement of 600 characters is shown whole"
        );
    }

    /// A prompt holds the first 40 rows.
    #[test]
    fn prompt_holds_at_most_forty_rows() {
        let rows: Vec<CanonicalMemory> = (0..45)
            .map(|index| row(&format!("mem_{index}"), &format!("statement {index}")))
            .collect();
        let rendered = prompt(&rows);
        let lines: Vec<&str> = rendered.lines().collect();
        assert_eq!(lines.len(), MAX_ROWS_PER_CALL);
        assert_eq!(lines[0], "1. statement 0");
        assert_eq!(lines[39], "40. statement 39");
    }

    /// The rows marked `episode` follow every other row, and each group
    /// keeps the supplied order: an unmarked row and a `standing` row take
    /// the same place.
    #[test]
    fn order_is_a_stable_partition_with_the_episode_rows_last() {
        let rows: Vec<CanonicalMemory> = ["e1", "s1", "u1", "e2", "u2", "s2"]
            .iter()
            .map(|id| row(id, id))
            .collect();
        let marks: HashMap<String, Mark> = [
            ("e1", Mark::Episode),
            ("e2", Mark::Episode),
            ("s1", Mark::Standing),
            ("s2", Mark::Standing),
            ("absent", Mark::Episode),
        ]
        .into_iter()
        .map(|(id, mark)| (id.to_owned(), mark))
        .collect();
        let ids = |rows: Vec<CanonicalMemory>| -> Vec<String> {
            rows.into_iter().map(|row| row.object_id).collect()
        };
        assert_eq!(
            ids(order(rows.clone(), &marks)),
            ["s1", "u1", "u2", "s2", "e1", "e2"]
        );
        assert_eq!(
            ids(order(rows.clone(), &HashMap::new())),
            ["e1", "s1", "u1", "e2", "u2", "s2"],
            "with no mark the order is the supplied one"
        );
        assert!(order(Vec::new(), &marks).is_empty());
    }

    /// The ids this module derives are reserved, and a memory's id is the
    /// form capture gives it.
    #[test]
    fn reserved_ids_and_memory_ids_are_told_by_their_form() {
        let project = ProjectBinding::new(std::path::Path::new("/workspace/project"));
        let memory = format!("mem_{}", "0a".repeat(16));
        let mark = mark_id(&project, &memory);
        assert!(mark.starts_with("bom_") && mark.len() == 36, "{mark}");
        assert_ne!(mark, mark_id(&project, &format!("mem_{}", "0b".repeat(16))));
        for id in [mark.as_str(), "bod_1", "domain:block-order"] {
            assert!(is_reserved_id(id), "{id}");
        }
        for id in [memory.as_str(), "domain:memory", "block-order"] {
            assert!(!is_reserved_id(id), "{id}");
        }
        assert!(is_memory_id(&memory));
        for id in ["mem_5", "mem_0A0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a", &mark, ""] {
            assert!(!is_memory_id(id), "{id}");
        }
    }
}
