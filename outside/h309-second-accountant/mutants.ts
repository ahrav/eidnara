// Planted defects for the scorer and the report: each is one changed place, a wrong implementation that a person
// could write from a quick reading of docs/evaluator.md. The seat read the scorer's source to plant them only after
// accountant.ts stood on the remote (commit 56e23451b); accountant.ts was not changed afterwards.
//
//   bun mutants.ts list            the names, one a line
//   bun mutants.ts apply <name>    changes the one place in the checkout (fails where it does not stand exactly once)
//   bun mutants.ts what <name>     the sentence that says what is wrong
import { readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

const REPO = resolve(import.meta.dir, "../..");
const COMPARE = "crates/eval-core/src/compare.rs";
const REPORT = "crates/eval-core/src/compare_report.rs";
const STALE = "crates/eval-core/src/stale.rs";

interface Mutant {
    name: string;
    file: string;
    from: string;
    to: string;
    what: string;
}

export const MUTANTS: Mutant[] = [
    { name: "M01", file: COMPARE, from: "let current = row.censored.is_none() && carries(answer, live);", to: "let current = carries(answer, live);", what: "a task that a budget stopped is correct where its row holds the current value" },
    { name: "M02", file: COMPARE, from: "        if !replaced.is_empty() {\n            let is_stale", to: "        if true {\n            let is_stale", what: "stale answers are counted over all tasks, not over those with a replaced value" },
    { name: "M03", file: COMPARE, from: "let is_stale = |value: &String| grade(answer, value, live) == Grade::Stale;", to: "let is_stale = |value: &String| carries(answer, value);", what: "an answer that names the current value beside a replaced one is stale" },
    { name: "M04", file: COMPARE, from: "scores.duplicate_actions += row.tool_calls.len() - keys.len();", to: "scores.duplicate_actions += usize::from(row.tool_calls.len() > keys.len());", what: "a task with repeated calls counts one duplicate action however many it made" },
    { name: "M05", file: COMPARE, from: "scores.unseen_inputs += usize::from(matches!(input, StageText::Unseen(_)));", to: "scores.unseen_inputs += usize::from(!current && matches!(input, StageText::Unseen(_)));", what: "an unseen input is counted only where the task was not correct" },
    { name: "M06", file: COMPARE, from: "for (stage, text) in stages.into_iter().skip(entry.ordinal()) {", to: "for (stage, text) in stages.into_iter().skip(0) {", what: "the stages ahead of the label's entry are observed too" },
    { name: "M07", file: COMPARE, from: "if !old.is_empty() && entered != StageVerdict::Clean {", to: "if entered != StageVerdict::Clean {", what: "a miss of a task with no replaced value is counted under replaced_entered where its final action was unseen" },
    { name: "M08", file: COMPARE, from: "for figure in [call.tokens_in, call.cache_read, call.cache_write] {", to: "for figure in [call.tokens_in, call.cache_read] {", what: "tokens written to the cache are left out of tokens_in" },
    { name: "M09", file: COMPARE, from: "lower_bound |= total.is_none();", to: "lower_bound |= figure.is_some() && total.is_none();", what: "a token figure that never arrived makes no lower bound" },
    { name: "M10", file: COMPARE, from: "model_calls: calls_of(rows, CallOwner::Harness).count(),", to: "model_calls: rows.iter().map(|row| row.model_calls.len()).sum(),", what: "the product's model calls are counted among the harness's calls" },
    { name: "M11", file: COMPARE, from: "Upkeep::Index { product_calls, .. } => product_calls.saturating_add(sum),", to: "Upkeep::Index { product_calls, .. } => product_calls.max(sum),", what: "product_calls is the greatest count of a row, not the sum of the rows" },
    { name: "M12", file: COMPARE, from: "upkeep_tokens: (index_upkeep != Upkeep::None).then(|| upkeep_tokens_cost(rows)),", to: "upkeep_tokens: Some(upkeep_tokens_cost(rows)),", what: "an upkeep of none has an upkeep_tokens figure" },
    { name: "M13", file: COMPARE, from: "(denominator > 0).then_some((Some((numerator - unseen, denominator)), most))", to: "(denominator > 0).then_some((Some((numerator, denominator)), most))", what: "a bound on missed evidence takes the share as counted, without the range that unseen inputs leave" },
    { name: "M14", file: COMPARE, from: "lower = median.bound == PercentileBound::Lower;", to: "lower = false;", what: "a median that is a lower bound alone is judged as a point" },
    { name: "M15", file: COMPARE, from: "BoundDirection::AtMost if most.is_some_and(Ordering::is_le) => Some(true),", to: "BoundDirection::AtMost if most.is_some_and(Ordering::is_lt) => Some(true),", what: "a figure equal to an at_most bound does not keep it" },
    { name: "M16", file: COMPARE, from: "let covered = |cell: &&AskedCell| cell.age == bound.age && cell.means.contains(&bound.means);", to: "let covered = |cell: &&AskedCell| cell.means.contains(&bound.means);", what: "a bound covers the cells of both ages" },
    { name: "M17", file: STALE, from: "let in_word = |c: char| c.is_ascii_alphanumeric() || c == '_';", to: "let in_word = |c: char| c.is_ascii_alphanumeric();", what: "an underscore is no part of a word" },
    { name: "M18", file: STALE, from: "let before = text[..*at].chars().next_back();", to: "let before: Option<char> = None;", what: "a value is carried behind a word character" },
    { name: "M19", file: COMPARE, from: "StageVerdict::Clean | StageVerdict::Indeterminate => &mut self.indeterminate,", to: "StageVerdict::Clean | StageVerdict::Indeterminate => &mut self.final_action,", what: "a miss that no stage can be named for is counted at the final action" },
    { name: "M20", file: REPORT, from: "let figures = calls.map(|at| [at.tokens_in, at.cache_read, at.cache_write, at.tokens_out]);", to: "let figures = calls.map(|at| [at.tokens_in, at.tokens_in, at.tokens_out, at.tokens_out]);", what: "the report's calls_missing_a_figure overlooks a cache figure that never arrived" },
];

if (import.meta.main) {
    const [verb, name] = process.argv.slice(2);
    if (verb === "list") {
        console.log(MUTANTS.map((mutant) => mutant.name).join("\n"));
    } else {
        const mutant = MUTANTS.find((of) => of.name === name);
        if (!mutant) throw new Error(`no mutant ${name}`);
        if (verb === "what") {
            console.log(mutant.what);
        } else if (verb === "apply") {
            const path = join(REPO, mutant.file);
            const text = readFileSync(path, "utf8");
            if (text.split(mutant.from).length !== 2) throw new Error(`${mutant.name}: its place does not stand exactly once in ${mutant.file}`);
            writeFileSync(path, text.replace(mutant.from, () => mutant.to));
            console.log(`${mutant.name} applied to ${mutant.file}: ${mutant.what}`);
        } else {
            throw new Error("list | apply <name> | what <name>");
        }
    }
}
