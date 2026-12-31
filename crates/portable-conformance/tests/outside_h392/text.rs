//! Changes of a query's bytes, or of a record's, that the contract's rules of terms and of matching do not weigh: in a
//! query of ASCII letters and spaces alone each term is one whole run of its letters, and a record matches a term
//! without regard to ASCII letter case.

use portable_conformance::{Case, Step, WriteCallForm, WriteStep};
use portable_contract::MemoryContent;

/// The words of a query of ASCII letters and spaces alone that holds a letter and is short enough to grow, or none.
fn words(query: &str) -> Option<Vec<&str>> {
    let plain = query.chars().all(|c| c.is_ascii_alphabetic() || c == ' ');
    let words: Vec<&str> = query.split(' ').filter(|word| !word.is_empty()).collect();
    (plain && !words.is_empty() && query.len() <= 64).then_some(words)
}

/// The case with each such query rewritten, where that changes one.
fn requeried(case: &Case, rewrite: fn(&[&str]) -> String) -> Option<Case> {
    let mut case = case.clone();
    let mut changed = false;
    for step in &mut case.steps {
        if let Step::Find(find) = step
            && let Some(words) = words(&find.query)
        {
            let query = rewrite(&words);
            changed |= query != find.query;
            find.query = query;
        }
    }
    changed.then_some(case)
}

/// A space ahead of the query and behind it, and two between its words.
pub fn query_spaces(case: &Case) -> Option<Case> {
    requeried(case, |words| format!(" {} ", words.join("  ")))
}

/// The query's first word once more behind its last.
pub fn query_repeat(case: &Case) -> Option<Case> {
    requeried(case, |words| format!("{} {}", words.join(" "), words[0]))
}

/// The query's words in the opposite order.
pub fn query_words(case: &Case) -> Option<Case> {
    requeried(case, |words| {
        let mut words = words.to_vec();
        words.reverse();
        words.join(" ")
    })
}

fn raise(texts: [&mut String; 2]) -> bool {
    let mut changed = false;
    for text in texts {
        let raised = text.to_ascii_uppercase();
        changed |= raised != *text;
        *text = raised;
    }
    changed
}

/// The case with the ASCII letters of each record's summary and rationale in upper case: of each put, each correction
/// and each `write`. A case with a `capture`, with a rejected approach, whose summary has a form of its own, or with a
/// summary that opens as a statement of the user's does, is left as it stands.
pub fn text_case(case: &Case) -> Option<Case> {
    let formed = |category: &str, summary: &str| {
        category == "REJECTED_APPROACH" || summary.starts_with("User stated:")
    };
    let mut case = case.clone();
    let mut changed = false;
    for step in &mut case.steps {
        let (category, texts) = match step {
            Step::Capture(_) => return None,
            Step::Put(put) => (
                put.category.as_str(),
                [&mut put.summary, &mut put.rationale],
            ),
            Step::Correct(correct) => ("", [&mut correct.summary, &mut correct.rationale]),
            Step::Write(WriteStep::Call(write)) => match &mut write.form {
                WriteCallForm::Put(put) => {
                    let MemoryContent {
                        category,
                        summary,
                        rationale,
                    } = &mut put.content;
                    (category.as_str(), [summary, rationale])
                }
                WriteCallForm::Correct { content, .. } => {
                    let MemoryContent {
                        category,
                        summary,
                        rationale,
                    } = content;
                    (category.as_str(), [summary, rationale])
                }
                WriteCallForm::Retire { .. } => continue,
            },
            _ => continue,
        };
        if formed(category, texts[0]) {
            return None;
        }
        changed |= raise(texts);
    }
    changed.then_some(case)
}
