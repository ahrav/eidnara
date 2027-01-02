//! What a session is told of a rule that it stated itself and that changed since: its summary took the message and states
//! the rule still, and the block had taken the rule back as a line. The block is read here without the helper of the
//! other tests, which has a rule's text stand once ahead of the messages.

use super::*;
use crate::kernel_routes::commit::{accept_statement, admit_capture, decision_scope};
use crate::memory_capture::{Change, STATEMENT_DOMAIN_ID};
use kernel::EventKind::{ExplicitReject, MarkDisputed, MarkStale};
use std::time::Duration;

const OPEN: &str = "<CHANGED_SINCE_STATED note=\"Rules stated in this session that changed since; a summary above may still state them.\">";
const CLOSE: &str = "</CHANGED_SINCE_STATED>";

/// What the daemon put ahead of the session's own messages: the lines of the memory's block without those of the changed
/// rules, the lines of these, and what stands ahead of the block.
fn told(pass: &Value) -> (Vec<String>, Vec<String>, String) {
    let [lead, _] = OwnSession::parts(pass);
    let Some((ahead, block)) = lead.split_once("<project-memory>\n") else {
        return (Vec::new(), Vec::new(), lead);
    };
    let (block, _) = block.split_once("\n</project-memory>").unwrap();
    let mut lines: Vec<String> = block.lines().map(str::to_owned).collect();
    let mut changes = Vec::new();
    if let Some(open) = lines.iter().position(|line| line == OPEN) {
        let close = lines.iter().position(|line| line == CLOSE).unwrap();
        let element: Vec<String> = lines.drain(open..=close).collect();
        changes = element[1..element.len() - 1].to_vec();
    }
    assert!(!lines.concat().contains("CHANGED_SINCE_STATED"), "{lead}");
    (lines, changes, ahead.to_owned())
}

fn changes(pass: &Value) -> Vec<String> {
    told(pass).1
}

/// The two requests behind `pass` have what it had, and m0 is not composed anew for them.
async fn assert_stands(s: &OwnSession, pass: &Value) {
    for _ in 0..2 {
        let again = s.pass().await;
        assert_ne!(again["action"], "HARD", "{again}");
        assert_eq!(again["native_messages"], pass["native_messages"]);
    }
}

/// The line of the rule of turn `turn` as the block has it.
fn line(turn: usize) -> String {
    format!("{}: {}", OwnSession::id(turn), stored(turn))
}

fn stored(turn: usize) -> String {
    format!("User stated: {}", OwnSession::rule(turn))
}

/// The line that tells that the rule of turn `turn` was marked stale.
fn stale(turn: usize) -> String {
    format!("mem-own-{turn}: marked stale")
}

fn elsewhere() -> Value {
    json!({ "session": "another", "message": "m1" })
}

impl OwnSession {
    /// The line by which a summary states the rule of turn `turn` as one that stands.
    fn constraint(turn: usize) -> String {
        format!("Constraint (policy.turn-{turn}): {}", Self::rule(turn))
    }

    /// A session of four turns whose user states a rule in each of the first two, beside a rule of another session. A
    /// summary has the first one as a constraint and takes both messages, and the block has all three rules.
    async fn summarized() -> (Self, Value) {
        let mut s = Self::new().await;
        s.state(20, elsewhere());
        for turn in 1..=4 {
            s.say(turn, turn <= 2);
            s.pass().await;
        }
        (1..=2).for_each(|turn| s.approved(turn, &Self::said_in(turn), None));
        let summary = format!("{}\n{}", Self::summary(), Self::constraint(1));
        s.publish(1, (1, 4), "00000004", &summary);
        let folded = s.flushed().await;
        let (lines, changes, _) = told(&folded);
        assert!(
            [1, 2, 20].iter().all(|turn| lines.contains(&line(*turn))),
            "{lines:?}"
        );
        assert_eq!(changes, Vec::<String>::new());
        (s, folded)
    }

    /// Stores the rule `rule` as the memory `id`, which capture took from `source`.
    fn store(&self, id: &str, revision: i64, source: Value, rule: &str) {
        let scope = self.0.bound.kernel_project.scope_id();
        self.0.change(id, |envelope| {
            kernel_route_fixtures::ensure_domain(envelope, kernel_route_fixtures::MEMORY_DOMAIN)?;
            let mut spec = statement(&scope, id, revision);
            spec.payload.summary = format!("User stated: {rule}");
            spec.payload.rationale = source.to_string();
            envelope.insert_decision(spec)?;
            verify_on(envelope, id, ("assistant", "memory_capture", revision))
        });
    }

    /// Records `event` on the rule of turn `turn`.
    pub(super) fn mark(&self, turn: usize, event: kernel::EventKind) {
        self.mark_as(&Self::id(turn), event);
    }

    /// Records `event` on the memory `id`.
    fn mark_as(&self, id: &str, event: kernel::EventKind) {
        self.0.change(&format!("{event:?}-{id}"), |envelope| {
            let (stands, _) = envelope.subject_admission(id)?.unwrap();
            let of = (stands.source_class, stands.taint_class);
            let admission = kernel_route_fixtures::admission(id, event, None, of);
            envelope.record_admission(admission).map(drop)
        });
    }

    /// Stores the rule of turn `turn`, which capture took from `source`, in the place of the one of turn `corrected` where
    /// that is given. It is approved on a record of the user's words, as capture approves one: those alone does capture or a
    /// session review write again.
    pub(super) fn approved(&self, turn: usize, source: &Value, corrected: Option<usize>) {
        let (id, revision) = (Self::id(turn), 1_000 + turn as i64);
        self.approve((&id, revision), &stored(turn), source, corrected);
    }

    /// [`Self::approved`] for the memory `id` of the text `text`.
    fn approve(
        &self,
        (id, revision): (&str, i64),
        text: &str,
        source: &Value,
        corrected: Option<usize>,
    ) {
        let project = &self.0.bound.reader();
        self.0.change(&format!("approved-{id}"), |envelope| {
            for domain in [kernel_route_fixtures::MEMORY_DOMAIN, STATEMENT_DOMAIN_ID] {
                kernel_route_fixtures::ensure_domain(envelope, domain)?;
            }
            let is_hers = project.principal().is_some();
            let (mut ready, mut domains) = ([false; 2], HashSet::new());
            let (scope, of) = decision_scope(
                envelope,
                project,
                is_hers,
                &mut ready,
                &mut domains,
                &mut None,
            )?;
            let mut spec = statement(&scope, id, revision);
            spec.payload.summary = text.to_owned();
            spec.payload.rationale = source.to_string();
            match corrected {
                Some(turn) => {
                    let corrected = Self::id(turn);
                    envelope.supersede_attributed_decision(&corrected, spec, of)?;
                }
                None => drop(envelope.insert_attributed_decision(spec, of)?),
            }
            let record = format!("statement-{id}");
            envelope.insert_decision(kernel::DecisionSpec {
                source_kind: "user".to_owned(),
                ..kernel_route_fixtures::decision_spec_in_domain(
                    &record,
                    &scope,
                    STATEMENT_DOMAIN_ID,
                    "adr_accepted",
                    text,
                )
            })?;
            accept_statement(envelope, &record)?;
            admit_capture(envelope, id, Some(&record)).map(drop)
        });
    }

    fn correct(&self, turn: usize, by: usize, source: &Value) {
        self.approved(by, source, Some(turn));
    }

    async fn erase(&self, turn: usize) {
        let id = Self::id(turn);
        let erase = json!({ "op": "erase_decision", "object_id": id, "operator_id": "operator" });
        let root = &self.0.bound.project_root;
        let key = format!("erase-{id}");
        let request = kernel_route_fixtures::commit_request(root, "ses", &key, vec![erase], vec![]);
        let answer = call_dispatch_request(&self.0.handler, request).await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
    }

    /// Has a writer of the product rewrite the memory `id`, and returns the id of the row that it wrote in its place.
    fn rewrite(
        &self,
        id: &str,
        with: impl Fn(
            &mut kernel::Envelope<'_>,
            &kernel::DecisionRow,
        ) -> Result<Option<String>, kernel::KernelError>,
    ) -> String {
        let kernel = &self.0.kernel;
        let (ids, tip) = ([id.to_owned()], kernel.tip().unwrap());
        let row = kernel
            .decisions_for_objects_as_of(&ids, tip)
            .unwrap()
            .remove(0);
        let written = std::cell::RefCell::new(None);
        self.0.change(&format!("rewrite-{id}"), |envelope| {
            *written.borrow_mut() = with(envelope, &row)?;
            Ok(())
        });
        written.take().expect("the row is rewritten")
    }

    /// The memory of turn `later` contests the memory `id`.
    pub(super) fn contest(&self, id: &str, later: usize) -> String {
        let project = &self.0.bound.kernel_project;
        self.rewrite(id, |envelope, row| {
            let later = Self::id(later);
            crate::memory_capture::contest_reviewed_statement(envelope, project, row, &later, 1)
        })
    }

    /// A session review finds the rule of turn `turn` changed with `effect` by the memory of turn `later`.
    fn review(&self, turn: usize, effect: &str, later: usize) -> String {
        let project = &self.0.bound.kernel_project;
        self.rewrite(&Self::id(turn), |envelope, row| {
            let change = Change {
                effect: effect.to_owned(),
                memory: Self::id(later),
                session: "another".to_owned(),
                message: "m2".to_owned(),
            };
            crate::memory_capture::retire_reviewed_statement(envelope, project, row, change, 1)
        })
    }

    /// The ids beside the stored block: those of the session's statements that have a line, and behind a blank one those
    /// that have none.
    fn kept(&self) -> Vec<String> {
        let inventory: Value = serde_json::from_str(&self.0.inventory_payload()).unwrap();
        serde_json::from_value(inventory["own"].clone()).unwrap()
    }
}

/// The rule of turn 1 changes outside the session, or its message is sent again by a step back. The next request holds the
/// summary's line with the old rule still, and one line that says what became of it by its id, and the two requests behind it are
/// the same. No line has a word of the rule or of a new one. The other lines of the block stand. Where the message
/// is sent again, the summary is gone and nothing is said.
#[tokio::test(flavor = "current_thread")]
async fn a_session_is_told_what_became_of_a_rule_that_it_stated() {
    let id = OwnSession::id(1);
    let cases = [
        ("corrected", format!("{id}: replaced by mem-own-9")),
        ("rejected", format!("taken out: {id}")),
        ("stale", format!("{id}: marked stale")),
        ("disputed", format!("{id}: disputed")),
        ("erased", format!("taken out: {id}")),
        ("sent again", String::new()),
    ];
    for (became, expected) in cases {
        let (mut s, before) = OwnSession::summarized().await;
        match became {
            "corrected" => s.correct(1, 9, &elsewhere()),
            "rejected" => s.mark(1, ExplicitReject),
            "stale" => s.mark(1, MarkStale),
            "disputed" => s.mark(1, MarkDisputed),
            "erased" => s.erase(1).await,
            _ => s.0.rows.truncate(2),
        }
        let is_sent_again = became == "sent again";
        let next = if is_sent_again {
            s.turn(8, false).await
        } else {
            s.pass().await
        };
        let (lines, changes, summary) = told(&next);
        assert_eq!(changes.join("\n"), expected, "{became}");
        assert_eq!(
            summary.contains(&OwnSession::constraint(1)),
            !is_sent_again,
            "{became}"
        );
        if !is_sent_again {
            let mut stood = told(&before).0;
            stood.retain(|stood| *stood != line(1));
            let mut rest = lines;
            let new = rest.iter().position(|told| *told == line(9));
            assert_eq!(new.is_some(), became == "corrected", "{became}: {rest:?}");
            new.map(|new| rest.remove(new));
            assert_eq!(rest, stood, "{became}");
        }
        assert_stands(&s, &next).await;
    }
}

/// A rule is marked while its message is still sent, so the block never had its line. The session is told nothing of it, then
/// and behind the summary that takes the message.
#[tokio::test(flavor = "current_thread")]
async fn a_rule_that_the_block_had_not_taken_back_is_not_told_of() {
    for event in [MarkStale, MarkDisputed] {
        let mut s = OwnSession::new().await;
        for turn in 1..=4 {
            s.turn(turn, turn <= 2).await;
        }
        s.mark(1, event);
        assert_eq!(changes(&s.pass().await), Vec::<String>::new());
        s.summarize(1, (1, 4));
        let (lines, changes, _) = told(&s.flushed().await);
        assert!(lines.contains(&line(2)), "{lines:?}");
        assert_eq!(changes, Vec::<String>::new(), "{event:?}");
        assert_eq!(s.kept(), ["mem-own-2"]);
    }
}

/// What stands in the block of the memory of `pass`, with its tags.
fn block_of(pass: &Value) -> String {
    let [lead, _] = OwnSession::parts(pass);
    let (_, block) = lead.split_once("<project-memory>").expect("the block");
    let (block, _) = block.split_once("</project-memory>").unwrap();
    format!("<project-memory>{block}</project-memory>")
}

/// Eight rules of the session change under a block that is at its budget. The eight lines are paid for inside the budget, as
/// the README and the wire document have it: the block with them and with its tags has no token more, and the notice of what
/// found no room is its last element still. What gives way is the session's own share: the lines and the rules of the
/// session take a quarter at most together, so the rules of other sessions keep the lines that they had beside a full share.
#[tokio::test(flavor = "current_thread")]
async fn the_lines_of_changed_rules_are_paid_for_inside_the_budget() {
    let mut s = OwnSession::new().await;
    for turn in 1..=4 {
        s.turn(turn, false).await;
    }
    for n in 201..=400 {
        s.state(n, elsewhere());
    }
    let own = 501..=560;
    own.clone().for_each(|n| s.state(n, OwnSession::said_in(1)));
    s.summarize(1, (1, 4));
    let full = s.flushed().await;
    let tokens = |text: &str| crate::token_cache::cached_estimate_tokens(text) as f64;
    let budget = s.0.bound.config.memory_budget_tokens;
    let of = |lines: &[String], ns: std::ops::RangeInclusive<usize>| {
        ns.filter(|n| lines.contains(&line(*n))).collect::<Vec<_>>()
    };
    let (lines, ..) = told(&full);
    let (mine, others) = (of(&lines, own.clone()), of(&lines, 201..=400));
    // More of them wait than have a line, also once eight are gone, so the share stays full.
    assert!(
        (21..44).contains(&mine.len()) && mine.contains(&560),
        "{mine:?}"
    );
    (553..=560).for_each(|n| s.mark(n, MarkStale));
    let next = s.pass().await;
    let (lines, changes, _) = told(&next);
    assert_eq!(changes, (553..=560).rev().map(stale).collect::<Vec<_>>());
    let block = block_of(&next);
    assert!(tokens(&block) <= budget, "{} of {budget}", tokens(&block));
    assert!(
        tokens(&block) > budget - 60.0,
        "{} of {budget}",
        tokens(&block)
    );
    let (_, behind) = block.split_once("</ALSO_IN_MEMORY>").expect("the notice");
    assert_eq!(
        behind.matches('<').count(),
        1,
        "the closing tag alone: {behind}"
    );
    let kept = of(&lines, 201..=400);
    assert!(
        others.iter().all(|n| kept.contains(n)),
        "{others:?}, {kept:?}"
    );
    let share: f64 = of(&lines, own).iter().map(|n| tokens(&line(*n))).sum();
    let told: f64 = changes.iter().map(|line| tokens(line)).sum();
    assert!(share + told <= budget / 4.0, "{share} and {told}");
    assert_stands(&s, &next).await;
}

/// Two rules of the session are marked stale, and another session has stated the first one's words in the oldest rule of the
/// block. At each budget the block with its tags is within it, and it has those words or tells that the rule was marked:
/// where the second line takes the room of the oldest rule, the first one is told of as well. Rejects a line that is charged
/// to nothing, and one that is decided by the block as it was ahead of the charge. A budget too small for a line keeps the ids.
#[tokio::test(flavor = "current_thread")]
async fn a_changed_rule_is_told_of_where_its_line_takes_the_room_of_its_own_words() {
    let s = OwnSession::new().await;
    s.store("mem-again", 1, elsewhere(), &OwnSession::rule(1));
    (201..=220).for_each(|n| s.state(n, elsewhere()));
    let ids = [2, 1].map(OwnSession::id);
    (1..=2).for_each(|turn| s.state(turn, OwnSession::said_in(turn)));
    s.mark(1, MarkStale);
    s.mark(2, MarkStale);
    let (kernel, project) = (&s.0.handler.kernel, &s.0.bound.kernel_project);
    let (mut seen, mut small) = (std::collections::BTreeSet::new(), 0);
    for budget in (150..=1_100).step_by(5) {
        let read = canonical_memory::read_project_memory(kernel, project, "ses", budget as f64);
        let canonical_memory::CanonicalMemoryRead::Available(common) = read else {
            panic!("the common read is withheld");
        };
        let block = |ids: &[String]| {
            let stood = canonical_memory::Stood {
                ids: ids.to_vec(),
                lines: Vec::new(),
                carried: None,
            };
            let of = (kernel, project, "ses", budget as f64);
            canonical_memory::with_own_statements(of.0, of.1, of.2, of.3, &common, &stood, None)
                .unwrap()
        };
        let [alone, both] = [&ids[1..], &ids[..]].map(block);
        let has_words = |read: &canonical_memory::CanonicalMemorySnapshot| {
            read.served_ids().contains(&"mem-again")
        };
        for read in [&alone, &both] {
            let of = |read| memory_render::render_delivered_memory_block(read);
            let text = of(read.rows());
            let tokens = crate::token_cache::cached_estimate_tokens(&text);
            assert!(tokens <= budget, "{tokens} of {budget}: {text}");
            assert!(!text.contains("T002"), "{text}");
        }
        assert_eq!(both.inventory().own, ["", "mem-own-2", "mem-own-1"]);
        let told = lines_of(&both);
        let expected: Vec<String> = match has_words(&both) {
            true => vec![stale(2)],
            false => vec![stale(2), stale(1)],
        };
        if budget < 500 && told.len() < expected.len() {
            // The share has no room for each line.
            assert_eq!(told, expected[..told.len()], "{budget}");
            small += 1;
            continue;
        }
        assert_eq!(told, expected, "{budget}");
        seen.insert((has_words(&alone), has_words(&both)));
    }
    assert!(small > 0);
    let all = [(false, false), (true, false), (true, true)];
    assert_eq!(seen.into_iter().collect::<Vec<_>>(), all);
}

/// Each budget of a range, for a session with live rules of two lengths and two stale ones, the first of which another session
/// states again behind a rule that is longer than a line. A fold that may take each of the live ones, the pass behind it that
/// reads those with a line alone, and one whose look at the chains has no time come to one block: else the session's first
/// message would be written anew with each request. No block has a stale rule's words beside the line that tells of its mark,
/// it has one of the two while there is room, and with its tags it is within the budget. Rejects a fit of what an earlier fit
/// left, a charge that goes by what the block holds, and words that are looked for in the block of an earlier fit.
#[tokio::test(flavor = "current_thread")]
async fn a_fold_and_the_passes_behind_it_come_to_one_block_at_each_budget() {
    let s = OwnSession::new().await;
    s.store("mem-again", 1, elsewhere(), &OwnSession::rule(1));
    let long = "Keep the words of a page as its author wrote them, ";
    s.store("mem-long", 2, elsewhere(), &long.repeat(3));
    (201..=212).for_each(|n| s.state(n, elsewhere()));
    (1..=2).for_each(|turn| s.state(turn, OwnSession::said_in(turn)));
    (5..=9).for_each(|turn| s.state(turn, OwnSession::said_in(1)));
    for turn in [10, 12, 14] {
        let rule = format!("{} {}", OwnSession::rule(turn), long.repeat(turn / 6));
        s.state_words(turn, OwnSession::said_in(1), &rule);
    }
    (1..=2).for_each(|turn| s.mark(turn, MarkStale));
    let (kernel, project) = (&s.0.handler.kernel, &s.0.bound.kernel_project);
    let (mut seen, mut lineless) = (std::collections::BTreeSet::new(), 0);
    for budget in (500..=1_400).step_by(3) {
        let read = canonical_memory::read_project_memory(kernel, project, "ses", f64::from(budget));
        let canonical_memory::CanonicalMemoryRead::Available(common) = read else {
            panic!("the common read is withheld");
        };
        let ask = |ids: &[String],
                   lines: Vec<String>,
                   joins: Option<&canonical_memory::MayJoin<'_>>| {
            let (ids, of) = (ids.to_vec(), (kernel, project, "ses", f64::from(budget)));
            let stood = canonical_memory::Stood {
                ids,
                lines,
                carried: None,
            };
            canonical_memory::with_own_statements(of.0, of.1, of.2, of.3, &common, &stood, joins)
                .unwrap()
        };
        let all = |_: bool, _: &str| true;
        let folded = ask(&[2, 1].map(OwnSession::id), Vec::new(), Some(&all));
        let own = &folded.inventory().own;
        let lines = || lines_of(&folded).into_iter().map(str::to_owned).collect();
        let next = ask(own, lines(), None);
        s.time_looks(Some(Duration::ZERO));
        let failing = ask(own, lines(), None);
        s.time_looks(None);
        for read in [&next, &failing] {
            assert_eq!(read.rows(), folded.rows(), "{budget}");
            assert_eq!(read.inventory().own, *own, "{budget}");
        }
        let text = memory_render::render_delivered_memory_block(folded.rows());
        let tokens = crate::token_cache::cached_estimate_tokens(&text);
        assert!(tokens <= budget as usize, "{tokens} of {budget}: {text}");
        let has_words = folded.served_ids().contains(&"mem-again");
        let told = lines_of(&folded);
        assert_eq!(told.len(), 2 - usize::from(has_words), "{budget}: {text}");
        assert!(told.contains(&stale(2).as_str()));
        lineless += usize::from(own.iter().position(String::is_empty) < Some(8));
        seen.insert((has_words, folded.served_ids().contains(&"mem-long")));
    }
    assert!(lineless > 50, "{lineless}");
    assert!(seen.len() > 2, "{seen:?}");
}

/// The lines on changed rules take tokens from the session's own rules, newest first. Where a long rule loses its place
/// to them and a shorter one behind it has room, the shorter one comes in, and no room is kept for a notice that the block
/// does not have. Rejects a second fit of what the first one left.
#[tokio::test(flavor = "current_thread")]
async fn a_shorter_rule_takes_the_room_that_a_longer_one_loses_to_a_line() {
    let s = OwnSession::new().await;
    (1..=8).for_each(|turn| s.state(turn, OwnSession::said_in(turn)));
    let of_tokens = |tokens: usize| {
        let texts = (1..).map(|times| "Keep each page in its own file. ".repeat(times));
        let is_within = |text: &String| crate::token_cache::cached_estimate_tokens(text) <= tokens;
        texts.take_while(is_within).last().unwrap()
    };
    s.state_words(20, OwnSession::said_in(1), &of_tokens(400));
    s.state_words(30, OwnSession::said_in(1), &of_tokens(890));
    (201..=400).for_each(|n| s.state(n, elsewhere()));
    (1..=8).for_each(|turn| s.mark(turn, MarkStale));
    let canonical_memory::CanonicalMemoryRead::Available(common) = s.common() else {
        panic!("the common read is withheld");
    };
    let (kernel, project) = (&s.0.handler.kernel, &s.0.bound.kernel_project);
    let own = |changed: bool| {
        let stood = (1..=8).map(OwnSession::id).filter(|_| changed);
        let stood = canonical_memory::Stood {
            ids: stood.collect(),
            lines: Vec::new(),
            carried: None,
        };
        let all = |_: bool, message: &str| message == "00000001";
        let of = (kernel, project, "ses", 4_000.0);
        canonical_memory::with_own_statements(of.0, of.1, of.2, of.3, &common, &stood, Some(&all))
            .unwrap()
    };
    let [alone, told] = [false, true].map(own);
    let has = |read: &canonical_memory::CanonicalMemorySnapshot| {
        [20, 30].map(|turn| read.served_ids().contains(&OwnSession::id(turn).as_str()))
    };
    assert_eq!(has(&alone), [false, true]);
    assert_eq!(lines_of(&told).len(), 8);
    assert_eq!(has(&told), [true, false]);
}

/// Eight rules with ids as capture makes them are disputed in a session at the smallest budget. Where the block has nothing
/// else, all eight are told of, which is more than the quarter of the budget holds. Beside rules of another session that
/// fill the block the lines have that quarter alone, and each id stays.
#[tokio::test(flavor = "current_thread")]
async fn lines_on_changed_rules_take_what_the_block_leaves_unspent() {
    let id = |n: usize| format!("mem_{}{n}", "b2254ee7833f850ac4f03be84adc84f");
    let s = OwnSession::with_budget(500.0).await;
    (1..=8).for_each(|n| {
        s.store(
            &id(n),
            n as i64,
            OwnSession::said_in(1),
            &format!("Rule {n}."),
        )
    });
    (1..=8).for_each(|n| s.mark_as(&id(n), MarkDisputed));
    let ids: Vec<String> = (1..=8).map(id).collect();
    let look = || {
        let (kernel, project) = (&s.0.handler.kernel, &s.0.bound.kernel_project);
        let read = canonical_memory::read_project_memory(kernel, project, "ses", 500.0);
        let canonical_memory::CanonicalMemoryRead::Available(common) = read else {
            panic!("the common read is withheld");
        };
        let (ids, lines) = (ids.clone(), Vec::new());
        let stood = canonical_memory::Stood {
            ids,
            lines,
            carried: None,
        };
        let of = (kernel, project, "ses", 500.0);
        let read =
            canonical_memory::with_own_statements(of.0, of.1, of.2, of.3, &common, &stood, None);
        let read = read.unwrap();
        let text = memory_render::render_delivered_memory_block(read.rows());
        assert!(
            crate::token_cache::cached_estimate_tokens(&text) <= 500,
            "{text}"
        );
        read
    };
    let expected: Vec<String> = ids.iter().map(|id| format!("{id}: disputed")).collect();
    assert_eq!(lines_of(&look()), expected);
    (201..=240).for_each(|n| s.state(n, elsewhere()));
    let told = look();
    let lines = lines_of(&told).len();
    assert!((1..8).contains(&lines), "{lines}");
    assert_eq!(told.inventory().own[1..], ids);
}

/// The id of a changed rule is a long text, and the share has no room for its line. The shorter line behind it has room and
/// is told. Both ids stay.
#[tokio::test(flavor = "current_thread")]
async fn a_line_that_finds_no_room_is_passed_over() {
    let s = OwnSession::new().await;
    let digits = (1..=40).map(|n| (n * n * 7_919 + 1_013).to_string());
    let long = digits.collect::<Vec<_>>().join(" ");
    s.store(&long, 2, OwnSession::said_in(1), "Keep it so.");
    s.state(1, OwnSession::said_in(1));
    s.mark_as(&long, MarkStale);
    s.mark(1, MarkStale);
    (201..=240).for_each(|n| s.state(n, elsewhere()));
    let (kernel, project) = (&s.0.handler.kernel, &s.0.bound.kernel_project);
    let read = canonical_memory::read_project_memory(kernel, project, "ses", 500.0);
    let canonical_memory::CanonicalMemoryRead::Available(common) = read else {
        panic!("the common read is withheld");
    };
    let ids = vec![long, OwnSession::id(1)];
    let lines = Vec::new();
    let stood = canonical_memory::Stood {
        ids: ids.clone(),
        lines,
        carried: None,
    };
    let read =
        canonical_memory::with_own_statements(kernel, project, "ses", 500.0, &common, &stood, None);
    let read = read.unwrap();
    assert_eq!(lines_of(&read), [stale(1)]);
    assert_eq!(read.inventory().own[1..], ids);
}

/// The files that a block names keep the lines that they had in their eighth of the budget where a line on a changed rule is
/// paid for beside them, at each budget of a range in which one more of their lines fits some of the time. Rejects an eighth
/// of what that line leaves.
#[tokio::test(flavor = "current_thread")]
async fn the_files_keep_their_share_beside_a_line_on_a_changed_rule() {
    let s = OwnSession::new().await;
    (201..=330).for_each(|n| s.state(n, elsewhere()));
    for n in 1..=12 {
        s.0.use_file("writer", &format!("docs/page-{n}.md"), 1_000 + n);
    }
    s.state(1, OwnSession::said_in(1));
    s.mark(1, MarkStale);
    let (kernel, project) = (&s.0.handler.kernel, &s.0.bound.kernel_project);
    let mut counts = std::collections::BTreeSet::new();
    for budget in (2_400..=3_600).step_by(20).map(f64::from) {
        let read = canonical_memory::read_project_memory(kernel, project, "ses", budget);
        let canonical_memory::CanonicalMemoryRead::Available(common) = read else {
            panic!("the common read is withheld");
        };
        let stood = canonical_memory::Stood {
            ids: vec![OwnSession::id(1)],
            lines: Vec::new(),
            carried: None,
        };
        let told = canonical_memory::with_own_statements(
            kernel, project, "ses", budget, &common, &stood, None,
        );
        let told = told.unwrap();
        assert_eq!(lines_of(&told), [stale(1)]);
        let files = |read: &canonical_memory::CanonicalMemorySnapshot| {
            let rows = read.rows().iter();
            let files = rows.filter(|row| row.category == memory_render::NAMED_FILES_SECTION);
            files.map(|row| row.content.clone()).collect::<Vec<_>>()
        };
        // Each of the two leaves rules out, so both are fitted beside the notice.
        assert_eq!(files(&told), files(&common), "{budget}");
        counts.insert(files(&told).len());
    }
    assert!(counts.len() > 2, "{counts:?}");
}

/// The smallest budget that the setting takes has room for the line of a corrected rule with ids as capture makes them.
#[tokio::test(flavor = "current_thread")]
async fn the_smallest_budget_has_room_for_the_line_of_a_corrected_rule() {
    let mut s = OwnSession::with_budget(500.0).await;
    let [old, new] = [
        "b2254ee7833f850ac4f03be84adc84f0",
        "94e448905674d1f7e628e15c4ee79b19",
    ]
    .map(|id| format!("mem_{id}"));
    for turn in 1..=4 {
        s.turn(turn, false).await;
    }
    (201..=230).for_each(|n| s.state(n, elsewhere()));
    s.approve((&old, 1_001), &stored(1), &OwnSession::said_in(1), None);
    s.summarize(1, (1, 4));
    assert!(block_of(&s.flushed().await).contains("T001"));
    let scope = s.0.bound.kernel_project.scope_id();
    s.0.change("correct", |envelope| {
        let mut spec = statement(&scope, &new, 1_002);
        spec.payload.summary = stored(9);
        spec.payload.rationale = elsewhere().to_string();
        envelope.supersede_decision(&old, spec)?;
        verify_on(envelope, &new, ("assistant", "memory_capture", 1_002))
    });
    let next = s.pass().await;
    assert_eq!(changes(&next), [format!("{old}: replaced by {new}")]);
    let block = block_of(&next);
    assert!(block.contains(&format!("{new}: {}", stored(9))), "{block}");
    assert!(
        crate::token_cache::cached_estimate_tokens(&block) <= 500,
        "{block}"
    );
}

/// The README's way to take a value out of the block: the user marks the rule that holds it stale and states the rule without
/// the value. The session in which she stated the first rule had its line, and its block is told that the rule was marked
/// stale, by its id. No line of that block has the value any more, and so it is where the rule was marked as disputed.
#[tokio::test(flavor = "current_thread")]
async fn a_value_that_went_with_its_rule_stands_in_no_line_of_the_block() {
    for (event, word) in [(MarkStale, "marked stale"), (MarkDisputed, "disputed")] {
        let (s, before) = OwnSession::summarized().await;
        assert!(block_of(&before).contains("T001"), "{before}");
        s.mark(1, event);
        let without = "Every file that turn 1 begins carries the tag of its turn.";
        s.state_words(9, elsewhere(), without);
        let next = s.pass().await;
        let block = block_of(&next);
        assert!(block.contains(without), "{block}");
        assert!(!block.contains("T001"), "{event:?}: {block}");
        assert_eq!(changes(&next), [format!("mem-own-1: {word}")]);
    }
}

/// A later statement contests a rule, and capture writes the rule again under a new id: it did not change, and it has its
/// line. A correction that the user typed in the session is one, also where it was itself contested and written again.
#[tokio::test(flavor = "current_thread")]
async fn a_rule_under_a_new_id_is_told_apart_from_a_correction() {
    let (s, _) = OwnSession::summarized().await;
    let again = s.contest(&OwnSession::id(2), 20);
    let (lines, changes, _) = told(&s.pass().await);
    assert_eq!(changes, Vec::<String>::new());
    let has = |lines: &[String], id: &str, turn: usize| {
        let is_of_it = |line: &&String| line.starts_with(id) && line.ends_with(&stored(turn));
        lines.iter().any(|line| is_of_it(&line))
    };
    assert!(has(&lines, &again, 2), "{lines:?}");
    assert_eq!(s.kept(), [again, OwnSession::id(1)]);

    // Where the block has no line for the new row, that is told of.
    let (s, _) = OwnSession::summarized().await;
    let again = s.contest(&OwnSession::id(2), 20);
    s.mark_as(&again, MarkStale);
    let replaced = format!("mem-own-2: replaced by {again}");
    assert_eq!(self::changes(&s.pass().await), [replaced]);

    let (mut s, _) = OwnSession::summarized().await;

    // The correction stands in the session's own messages first, and the block does not serve it.
    s.turn(5, false).await;
    s.correct(1, 5, &OwnSession::said_in(5));
    let replaced = format!("{}: replaced by mem-own-5", OwnSession::id(1));
    let next = s.pass().await;
    assert_eq!(self::changes(&next), [replaced.as_str()]);
    assert!(!block_of(&next).contains("T005"), "{next}");
    s.turn(6, false).await;
    s.summarize(2, (5, 10));
    let (lines, changes, _) = told(&s.flushed().await);
    assert_eq!(changes, [replaced]);
    assert!(lines.contains(&line(5)), "{lines:?}");
    assert_ne!(s.pass().await["action"], "HARD");

    let again = s.contest(&OwnSession::id(5), 20);
    let (lines, changes, _) = told(&s.pass().await);
    assert_eq!(
        changes,
        [format!("{}: replaced by {again}", OwnSession::id(1))]
    );
    assert!(has(&lines, &again, 5), "{lines:?}");
    assert_ne!(s.pass().await["action"], "HARD");
}

/// A rule nearly fills the quarter of the session's own, and a later statement contests it: with its mark it has no room under
/// the new id. The session is told that the new row replaced the one that it had. In the last case a newer and longer rule
/// takes the room of the new row, and loses it to the charge of the old id: then the new row has its line, nothing is told,
/// and the old id stays. In each case, as where the new row has room, the fold, the passes behind it and a later fold come to
/// one block. Rejects a new row that counts as one that stands before it is known to have room, an id that goes without a
/// word, and a kept id that is charged by what the block holds.
#[tokio::test(flavor = "current_thread")]
async fn a_rule_that_was_written_again_and_finds_no_room_is_told_of() {
    let of_tokens = |tokens: usize| {
        let texts = (1..).map(|times| "Keep each page in its own file. ".repeat(times));
        let is_within = |text: &String| crate::token_cache::cached_estimate_tokens(text) <= tokens;
        texts.take_while(is_within).last().unwrap()
    };
    for (tokens, newer, has_room) in [
        (600, None, true),
        (890, None, false),
        (600, Some(880), true),
    ] {
        let s = OwnSession::new().await;
        let rule = format!("User stated: {}", of_tokens(tokens));
        s.approve(("mem-own-1", 1_001), &rule, &OwnSession::said_in(1), None);
        (201..=400).for_each(|n| s.state(n, elsewhere()));
        let ask = |ids: &[String], is_fold: bool| {
            let canonical_memory::CanonicalMemoryRead::Available(common) = s.common() else {
                panic!("the common read is withheld");
            };
            let (ids, lines) = (ids.to_vec(), Vec::new());
            let stood = canonical_memory::Stood {
                ids,
                lines,
                carried: None,
            };
            let all = |_: bool, _: &str| true;
            let joins: &canonical_memory::MayJoin<'_> = &all;
            let of = (&s.0.handler.kernel, &s.0.bound.kernel_project, 4_000.0);
            let joins = is_fold.then_some(joins);
            canonical_memory::with_own_statements(of.0, of.1, "ses", of.2, &common, &stood, joins)
                .unwrap()
        };
        let first = ask(&[], true);
        assert!(first.served_ids().contains(&"mem-own-1"), "{tokens}");
        let again = s.contest("mem-own-1", 201);
        if let Some(tokens) = newer {
            s.state_words(500, OwnSession::said_in(1), &of_tokens(tokens));
        }
        let folded = ask(&first.inventory().own, true);
        assert_eq!(
            folded.served_ids().contains(&again.as_str()),
            has_room,
            "{tokens}"
        );
        let kept = || [again.clone(), String::new(), "mem-own-1".to_owned()].to_vec();
        let (line, own) = match has_room {
            true if newer.is_some() => (vec![], kept()),
            true => (vec![], vec![again.clone()]),
            false => (
                vec![format!("mem-own-1: replaced by {again}")],
                vec![String::new(), "mem-own-1".to_owned()],
            ),
        };
        assert_eq!(lines_of(&folded), line, "{tokens}");
        assert_eq!(folded.inventory().own, own, "{tokens}");
        for is_fold in [false, false, true, false] {
            let next = ask(&folded.inventory().own, is_fold);
            assert_eq!(next.rows(), folded.rows(), "{tokens}, {is_fold}");
            assert_eq!(next.inventory().own, own, "{tokens}, {is_fold}");
        }
    }
}

/// A session review that finds a rule changed writes a copy of it, which no block holds, and the copy names the later
/// sentence. The line names that sentence's memory, whatever caution it carries since.
#[tokio::test(flavor = "current_thread")]
async fn a_reviews_finding_names_the_later_sentence_and_not_the_copy() {
    let id = OwnSession::id(1);
    let replaced = format!("{id}: replaced by mem-own-9");
    let gone = format!("taken out: {id}");
    for (effect, then, expected) in [
        ("replaced", None, &replaced),
        ("replaced", Some(MarkStale), &replaced),
        ("replaced", Some(ExplicitReject), &replaced),
        ("moot", None, &gone),
    ] {
        let (s, _) = OwnSession::summarized().await;
        s.state(9, elsewhere());
        s.review(1, effect, 9);
        then.into_iter().for_each(|event| s.mark(9, event));
        assert_eq!(
            changes(&s.pass().await),
            [expected.as_str()],
            "{effect} {then:?}"
        );
    }
    let (s, _) = OwnSession::summarized().await;
    s.state(9, elsewhere());
    s.review(1, "replaced", 9);
    assert_eq!(changes(&s.pass().await), [replaced.as_str()]);
    s.erase(9).await;
    assert_eq!(changes(&s.pass().await), [gone.as_str()]);

    // The later sentence is one of this session's own, and the block has its line.
    let (s, _) = OwnSession::summarized().await;
    s.review(1, "replaced", 2);
    assert_eq!(
        changes(&s.pass().await),
        ["mem-own-1: replaced by mem-own-2"]
    );

    // The later sentence was written again itself: it is no retired one, and its row is not served under that id. Once
    // the row in its place is erased, nothing replaces the rule.
    let (s, _) = OwnSession::summarized().await;
    s.approved(9, &elsewhere(), None);
    s.review(1, "replaced", 9);
    let again = s.contest(&OwnSession::id(9), 20);
    s.contest(&again, 2);
    let named = ["mem-own-1: replaced by mem-own-9"];
    assert_eq!(changes(&s.pass().await), named);
    let (later, _) = OwnSession::summarized().await;
    later.approved(9, &elsewhere(), None);
    later.review(1, "replaced", 9);
    later.review(9, "replaced", 20);
    assert_eq!(changes(&later.pass().await), named);
    s.erase(9).await;
    assert_eq!(changes(&s.pass().await), [gone.as_str()]);
}

/// The later sentence that a review recorded is written again more often than the walk follows, which says no more than that
/// it was; a later review finds it moot; or it is kept for another reader.
#[tokio::test(flavor = "current_thread")]
async fn a_later_sentence_is_named_until_it_is_moot_or_out_of_reach() {
    let named = ["mem-own-1: replaced by mem-own-9"];
    let gone = "taken out: mem-own-1".to_owned();
    let (s, _) = OwnSession::summarized().await;
    s.approved(9, &elsewhere(), None);
    s.review(1, "replaced", 9);
    assert_eq!(changes(&s.pass().await), named);
    let mut again = OwnSession::id(9);
    for times in 0..18 {
        again = s.contest(&again, [20, 2][times % 2]);
    }
    assert_eq!(changes(&s.pass().await), named);

    // A later review finds the later sentence moot, and leaves a copy of that one.
    let (s, _) = OwnSession::summarized().await;
    s.approved(9, &elsewhere(), None);
    s.review(1, "replaced", 9);
    s.review(9, "moot", 20);
    assert_eq!(changes(&s.pass().await), [gone.as_str()]);

    // The later sentence is kept for one person, and this session names none.
    let (mut s, _) = OwnSession::summarized().await;
    s.0.bound.principal = Some("alice".to_owned());
    s.approved(9, &elsewhere(), None);
    s.0.bound.principal = None;
    s.review(1, "replaced", 9);
    assert_eq!(changes(&s.pass().await), [gone]);
}

/// What happens to the later sentence that a review recorded, behind the review: another rule takes its place, or it is
/// contested while its message is still sent.
#[tokio::test(flavor = "current_thread")]
async fn a_later_sentence_that_changes_itself_is_named_by_its_recorded_id() {
    let named = ["mem-own-1: replaced by mem-own-9"];
    // Another rule takes the later sentence's place: the recorded id stands alone. Once that rule is retired, and not
    // erased, nothing replaces the first one.
    let (s, _) = OwnSession::summarized().await;
    s.approved(9, &elsewhere(), None);
    s.review(1, "replaced", 9);
    s.correct(9, 10, &elsewhere());
    assert_eq!(changes(&s.pass().await), named);
    s.0.change("retire", |envelope| {
        envelope.retire_decision(&OwnSession::id(10)).map(drop)
    });
    assert_eq!(changes(&s.pass().await), ["taken out: mem-own-1"]);

    // The later sentence was typed in this session and is still sent, so the block has neither it nor its contest.
    let (mut s, _) = OwnSession::summarized().await;
    s.turn(5, false).await;
    s.approved(5, &OwnSession::said_in(5), None);
    s.review(1, "replaced", 5);
    let named = ["mem-own-1: replaced by mem-own-5"];
    assert_eq!(changes(&s.pass().await), named);
    s.contest(&OwnSession::id(5), 20);
    let next = s.pass().await;
    assert_eq!(changes(&next), named);
    assert!(!block_of(&next).contains("T005"), "{next}");
}

/// A new rule has its own line in the block, and the line of the old one names it. Once the new rule is rejected or marked,
/// the block has no word of either, and the line names it still. Once it is erased the old rule is one that was taken out.
#[tokio::test(flavor = "current_thread")]
async fn a_new_rule_is_named_until_it_is_erased() {
    let replaced = format!("{}: replaced by mem-own-9", OwnSession::id(1));
    for event in [ExplicitReject, MarkStale, MarkDisputed] {
        let (s, _) = OwnSession::summarized().await;
        s.correct(1, 9, &elsewhere());
        let next = s.pass().await;
        assert_eq!(changes(&next), [replaced.as_str()]);
        assert_eq!(block_of(&next).matches("T009").count(), 1, "{next}");
        s.mark(9, event);
        let next = s.pass().await;
        assert_eq!(changes(&next), [replaced.as_str()], "{event:?}");
        assert!(
            !OwnSession::parts(&next)[0].contains("T009"),
            "{event:?}: {next}"
        );
        s.erase(9).await;
        let next = s.pass().await;
        assert_eq!(
            changes(&next),
            [format!("taken out: {}", OwnSession::id(1))]
        );
    }
}

/// A rule that is kept for one person. When it is marked stale, her session is told so, and
/// the same session under no name is told nothing: for its reader there is no such record. A route of another person's name is
/// refused ahead of its pass.
#[tokio::test(flavor = "current_thread")]
async fn a_session_under_no_name_is_told_nothing_of_a_persons_rule() {
    let mut s = OwnSession::new().await;
    let bind = |s: &mut OwnSession, name: Option<&str>| {
        s.0.bound.principal = name.map(str::to_owned);
        s.0.handler.bind_route(test_route(7), s.0.bound.clone());
    };
    bind(&mut s, Some("alice"));
    for turn in 1..=4 {
        s.say(turn, turn == 1);
        s.pass().await;
    }
    s.approved(1, &OwnSession::said_in(1), None);
    s.summarize(1, (1, 4));
    let hers = format!("mem-own-1: (for this user alone) {}", stored(1));
    let folded = s.flushed().await;
    assert!(told(&folded).0.contains(&hers), "{folded}");
    s.mark(1, MarkStale);
    let stale = [stale(1)];
    assert_eq!(changes(&s.pass().await), stale);
    bind(&mut s, None);
    for _ in 0..2 {
        let other = s.pass().await;
        let [lead, _] = OwnSession::parts(&other);
        assert!(
            !lead.contains("mem-own-1") && !lead.contains("CHANGED_SINCE"),
            "{lead}"
        );
    }
    assert_eq!(s.kept(), ["", "mem-own-1"]);
    bind(&mut s, Some("alice"));
    assert_eq!(changes(&s.pass().await), stale);
}

/// Nine rules change, one ahead of each request. What a pass finds stands ahead of what was told, so the ninth pushes the
/// first one out, and its id leaves the ids beside the block. The rules that stand keep their lines throughout.
#[tokio::test(flavor = "current_thread")]
async fn a_ninth_change_pushes_the_first_one_out() {
    let mut s = OwnSession::new().await;
    for turn in 1..=4 {
        s.turn(turn, false).await;
    }
    (1..=10).for_each(|n| s.state(n, OwnSession::said_in(1)));
    s.summarize(1, (1, 4));
    s.flushed().await;
    // Not in the order in which the rules were stated.
    let order = [4, 9, 2, 7, 1, 8, 3, 6, 5];
    for changed in 1..=order.len() {
        s.mark(order[changed - 1], ExplicitReject);
        let next = s.pass().await;
        let newest = order[..changed].iter().rev().take(8);
        let ids: Vec<String> = newest.map(|n| OwnSession::id(*n)).collect();
        let lines: Vec<String> = ids.iter().map(|id| format!("taken out: {id}")).collect();
        assert_eq!(changes(&next), lines);
        assert!(told(&next).0.contains(&line(10)));
        let kept = s.kept();
        assert_eq!(kept.len(), 10 - changed + 1 + ids.len());
        assert_eq!(kept[10 - changed], "");
        assert_eq!(kept[10 - changed + 1..], ids);
    }
    assert!(!s.kept().contains(&OwnSession::id(4)));
}

/// An agent revises the copy that a session review left of a rule. Nobody approved its words, so the block has none of them.
#[tokio::test(flavor = "current_thread")]
async fn a_new_rule_that_nobody_approved_is_named_alone() {
    let (s, _) = OwnSession::summarized().await;
    s.approved(9, &elsewhere(), None);
    let copy = s.review(1, "moot", 9);
    let scope = s.0.bound.kernel_project.scope_id();
    s.0.change("revise", |envelope| {
        let mut spec = statement(&scope, "mem-revised", 3_000);
        spec.payload.summary = "Skip the tags.".to_owned();
        envelope.supersede_decision(&copy, spec)?;
        admit_capture(envelope, "mem-revised", None).map(drop)
    });
    let next = s.pass().await;
    assert_eq!(changes(&next), ["mem-own-1: replaced by mem-revised"]);
    assert!(!OwnSession::parts(&next)[0].contains("Skip the tags."));

    // A rule that loses its approval itself was taken out.
    let (s, _) = OwnSession::summarized().await;
    s.0.change("disown", |envelope| {
        envelope.retire_decision("statement-mem-own-1").map(drop)
    });
    assert_eq!(changes(&s.pass().await), ["taken out: mem-own-1"]);
}

/// The block has 64 lines of the session's own rules at most, also where their share has room for more.
#[tokio::test(flavor = "current_thread")]
async fn sixty_four_own_rules_have_a_line_at_most() {
    let s = OwnSession::new().await;
    let id = |n: usize| format!("m{n}");
    (1..=66).for_each(|n| s.store(&id(n), n as i64, OwnSession::said_in(1), &format!("{n}.")));
    let ids: Vec<String> = (1..=66).rev().map(id).collect();
    let read = look(&s, &ids, &[]);
    assert_eq!(read.served_ids().len(), 64);
    let own = [&ids[..64], &[String::new()], &ids[64..]].concat();
    assert_eq!(read.inventory().own, own);
    // The passes behind it ask for the last two as well, and they get no line for that.
    let again = look(&s, &own, &[]);
    assert_eq!(again.revision(), read.revision());
    assert_eq!(again.inventory().own, own);
    assert_eq!(lines_of(&read), Vec::<&str>::new());
}

/// Two passes find several changed rules each, and a rule that is told of changes once more ahead of the second. The new
/// ones stand ahead in the order of their ids beside m0, whichever changed first, and the told one keeps its place.
#[tokio::test(flavor = "current_thread")]
async fn changed_rules_are_told_in_the_order_of_their_ids() {
    let mut s = OwnSession::new().await;
    for turn in 1..=4 {
        s.turn(turn, false).await;
    }
    (1..=6).for_each(|n| s.state(n, OwnSession::said_in(1)));
    s.summarize(1, (1, 4));
    s.flushed().await;
    assert_eq!(s.kept(), [6, 5, 4, 3, 2, 1].map(OwnSession::id));
    [2, 5].into_iter().for_each(|n| s.mark(n, MarkStale));
    assert_eq!(changes(&s.pass().await), [5, 2].map(stale));
    [1, 4].into_iter().for_each(|n| s.mark(n, MarkStale));
    s.mark(2, MarkDisputed);
    let next = s.pass().await;
    let disputed = "mem-own-2: disputed".to_owned();
    assert_eq!(changes(&next), [stale(4), stale(1), stale(5), disputed]);
    let ids = [
        "mem-own-6",
        "mem-own-3",
        "",
        "mem-own-4",
        "mem-own-1",
        "mem-own-5",
        "mem-own-2",
    ];
    assert_eq!(s.kept(), ids);
    assert_stands(&s, &next).await;
}

/// A stale rule that the user stated again is told of by no line while her reader is served its text. Where that is
/// restricted since, nothing tells that the two are one, and the line stands.
#[tokio::test(flavor = "current_thread")]
async fn a_stale_rule_whose_text_is_restricted_is_told_of_beside_its_words() {
    let s = OwnSession::new().await;
    ingest_evidence(&s.0.kernel, "ev", CITED, kernel::Sensitivity::Normal);
    let scope = s.0.bound.kernel_project.scope_id();
    s.0.change("citing", |envelope| {
        let mut spec = statement(&scope, "mem-own-1", 1);
        spec.payload.summary = stored(1);
        spec.payload.rationale = OwnSession::said_in(1).to_string();
        spec.evidence_id = Some("ev".to_owned());
        envelope.insert_decision(spec)?;
        verify_on(envelope, "mem-own-1", ("assistant", "memory_capture", 1))
    });
    s.mark(1, MarkStale);
    let ids = [OwnSession::id(1)];
    // A rule that goes on behind the same words is another one.
    let longer = format!("{} Not in here.", OwnSession::rule(1));
    s.store("mem-longer", 3, elsewhere(), &longer);
    let read = look(&s, &ids, &[]);
    assert!(read.served_ids().contains(&"mem-longer"));
    assert_eq!(lines_of(&read), [stale(1)]);
    // The user stated it again since.
    s.store("mem-again", 2, elsewhere(), &OwnSession::rule(1));
    assert_eq!(lines_of(&look(&s, &ids, &[])), [""; 0]);
    ingest_evidence(&s.0.kernel, "ev-2", CITED, kernel::Sensitivity::Sensitive);
    let read = look(&s, &ids, &[]);
    assert!(read.served_ids().contains(&"mem-again"));
    assert_eq!(lines_of(&read), [stale(1)]);
}

/// The session's only rule changes, and later m1 grows until a pass composes m0 anew for that alone. The block has no
/// statement of the session's own then, and the line and the id go on.
#[tokio::test(flavor = "current_thread")]
async fn the_line_goes_through_a_composition_for_length() {
    let mut s = OwnSession::new().await;
    for turn in 1..=4 {
        s.turn(turn, turn == 1).await;
    }
    let done = "The helpers of these steps were renamed and their tests pass. ";
    s.publish(1, (1, 4), "00000004", &done.repeat(80));
    s.flushed().await;
    s.mark(1, ExplicitReject);
    assert_eq!(changes(&s.pass().await), ["taken out: mem-own-1"]);
    for turn in 5..=8 {
        s.turn(turn, false).await;
    }
    s.publish(2, (5, 12), "0000000c", &done.repeat(40));
    let refolded = s.flushed().await;
    assert_eq!(
        refolded["materialize_reason"], "pressure_refold",
        "{refolded}"
    );
    assert_eq!(changes(&refolded), ["taken out: mem-own-1"]);
    assert_eq!(s.kept(), ["", "mem-own-1"]);
    assert_stands(&s, &refolded).await;
}

/// What a pass reads of the session's own statements, where the block that stands has `ids` beside it and the lines `changes`.
fn look(
    s: &OwnSession,
    ids: &[String],
    changes: &[String],
) -> canonical_memory::CanonicalMemorySnapshot {
    let canonical_memory::CanonicalMemoryRead::Available(common) = s.common() else {
        panic!("the common read is withheld");
    };
    let (kernel, project) = (&s.0.handler.kernel, &s.0.bound.kernel_project);
    let stood = &canonical_memory::Stood {
        ids: ids.to_vec(),
        lines: changes.to_vec(),
        carried: None,
    };
    canonical_memory::with_own_statements(kernel, project, "ses", 4_000.0, &common, stood, None)
        .unwrap()
}

/// The content of the lines of the changed rules in `read`. They deliver no object.
fn lines_of(read: &canonical_memory::CanonicalMemorySnapshot) -> Vec<&str> {
    let is_change =
        |row: &&canonical_memory::CanonicalMemory| row.category == "CHANGED_SINCE_STATED";
    let changed: Vec<_> = read.rows().iter().filter(is_change).collect();
    let served = read.served_ids();
    assert!(
        changed
            .iter()
            .all(|row| !served.contains(&row.object_id.as_str()))
    );
    changed.iter().map(|row| row.content.as_str()).collect()
}

/// Where each rule of the session stands, the pass asks for no chain. With one that changed it does.
#[tokio::test(flavor = "current_thread")]
async fn a_session_with_no_changed_rule_looks_no_chain_up() {
    let s = OwnSession::new().await;
    let ids = [1, 2].map(OwnSession::id);
    (1..=2).for_each(|turn| s.state(turn, OwnSession::said_in(turn)));
    let looked = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let seen = Arc::clone(&looked);
    canonical_memory::cut_read_for_test("changes", move || seen.store(true, Ordering::SeqCst));
    assert_eq!(lines_of(&look(&s, &ids, &[])), Vec::<&str>::new());
    assert!(!looked.load(Ordering::SeqCst));
    s.mark(1, ExplicitReject);
    assert_eq!(lines_of(&look(&s, &ids, &[])), ["taken out: mem-own-1"]);
    assert!(looked.load(Ordering::SeqCst));
}

/// The look at the chains has no time. That proves nothing: the lines that stood go on, no new
/// one comes, no id goes, and the rule that stands is served. A line in which a build ahead of this one quoted a rule goes on
/// without the quote. The next look that answers tells of each.
#[tokio::test(flavor = "current_thread")]
async fn a_look_at_the_chains_that_fails_leaves_the_lines_that_stood() {
    let s = OwnSession::new().await;
    (1..=7).for_each(|turn| s.state(turn, OwnSession::said_in(turn)));
    [1, 2, 3, 5, 6, 7]
        .into_iter()
        .for_each(|turn| s.mark(turn, MarkStale));
    let ids = [4, 5, 6, 7, 3, 2, 1].map(OwnSession::id);
    let bare = [
        "mem-own-5: marked stale",
        "mem-own-6: disputed",
        "mem-own-7: replaced by mem-own-9",
    ];
    let quoting = [": ", ": ", "; the new rule: "];
    let quoting =
        (bare.iter().zip(quoting)).map(|(line, by)| format!("{line}{by}\"{}\"", stored(5)));
    let stood = ["mem-own-2: disputed", "taken out: mem-own-1"].map(str::to_owned);
    let before = [&quoting.collect::<Vec<_>>()[..], &stood].concat();
    s.erase(2).await;
    let ids = [&ids[..1], &[String::new()], &ids[1..]].concat();
    s.time_looks(Some(Duration::ZERO));
    let read = look(&s, &ids, &before);
    s.time_looks(None);
    assert_eq!(
        lines_of(&read),
        [&bare[..], &[&stood[0], &stood[1]]].concat()
    );
    assert_eq!(read.inventory().own, ids);
    assert!(read.served_ids().contains(&"mem-own-4"));
    let found = look(&s, &ids, &before);
    let [five, six, seven, three, one] = [5, 6, 7, 3, 1].map(stale);
    assert_eq!(
        lines_of(&found),
        [&five, &six, &seven, &three, "taken out: mem-own-2", &one]
    );
}

/// The chains are read in time and the texts are not. The mark of each rule is known by then, and its line says it, whatever
/// the one that stood said, and where none stood. A rule that was found taken out is told as that.
#[tokio::test(flavor = "current_thread")]
async fn a_mark_is_told_of_where_the_texts_are_not_read() {
    let s = OwnSession::new().await;
    (1..=3).for_each(|turn| s.state(turn, OwnSession::said_in(turn)));
    s.mark(1, MarkStale);
    s.mark(2, ExplicitReject);
    s.mark(3, MarkStale);
    let stood = [1, 2].map(|n| format!("mem-own-{n}: disputed"));
    let project = s.0.bound.kernel_project.clone();
    canonical_memory::cut_read_for_test("texts", move || {
        canonical_memory::set_look_time_for_test(&project, Some(Duration::ZERO));
    });
    let read = look(&s, &[1, 2, 3].map(OwnSession::id), &stood);
    let [one, three] = [1, 3].map(stale);
    assert_eq!(lines_of(&read), [&one, "taken out: mem-own-2", &three]);
}

/// What the line of a new rule says by what its row records: work in progress took the rule's place as any memory does, and a
/// review's record counts with one of its two effects, also where it names no later sentence.
#[tokio::test(flavor = "current_thread")]
async fn a_new_rule_is_told_by_what_its_row_records() {
    let change = |effect: &str| json!({ "effect": effect, "session": "another", "message": "m2" });
    let replaced = "mem-own-1: replaced by mem-own-9";
    for (field, value, expected) in [
        ("lead", json!("On staging:"), replaced),
        ("lifetime", json!("current_work"), replaced),
        ("changed_by", change("moot"), "taken out: mem-own-1"),
        ("changed_by", change("replaced"), "taken out: mem-own-1"),
        ("changed_by", change("settled"), replaced),
    ] {
        let s = OwnSession::new().await;
        s.approved(1, &OwnSession::said_in(1), None);
        let mut source = elsewhere();
        source[field] = value;
        s.correct(1, 9, &source);
        assert_eq!(
            lines_of(&look(&s, &[OwnSession::id(1)], &[])),
            [expected],
            "{field}"
        );
    }
}

/// What took the rule's place is a memory for search alone, which the store serves with no caution. It is named.
#[tokio::test(flavor = "current_thread")]
async fn a_memory_for_search_alone_is_named_in_the_rules_place() {
    let s = OwnSession::new().await;
    s.state(1, OwnSession::said_in(1));
    let scope = s.0.bound.kernel_project.scope_id();
    s.0.change("reject", |envelope| {
        let mut spec = statement(&scope, "mem-own-9", 1_009);
        spec.decision_kind = "REJECTED_APPROACH".to_owned();
        spec.payload.summary = stored(9);
        envelope.supersede_decision("mem-own-1", spec)?;
        verify_on(
            envelope,
            "mem-own-9",
            ("assistant", "memory_capture", 1_009),
        )
    });
    assert_eq!(
        lines_of(&look(&s, &[OwnSession::id(1)], &[])),
        ["mem-own-1: replaced by mem-own-9"]
    );
}

/// A rule is folded into another one of the session that is older and stands. It was replaced, and not written again.
#[tokio::test(flavor = "current_thread")]
async fn a_rule_that_was_folded_into_an_older_one_is_told_of() {
    let s = OwnSession::new().await;
    [3, 1]
        .into_iter()
        .for_each(|turn| s.state(turn, OwnSession::said_in(turn)));
    let scope = s.0.bound.kernel_project.scope_id();
    s.0.change("fold", |envelope| {
        let mut spec = statement(&scope, "mem-own-3", 1_003);
        spec.payload.summary = stored(3);
        spec.payload.rationale = OwnSession::said_in(3).to_string();
        envelope.supersede_decision("mem-own-1", spec).map(drop)
    });
    let read = look(&s, &[3, 1].map(OwnSession::id), &[]);
    assert_eq!(lines_of(&read), ["mem-own-1: replaced by mem-own-3"]);
    assert_eq!(read.inventory().own, ["mem-own-3", "", "mem-own-1"]);
}

/// The user states a rule again, in another session and in the words of the one that was marked. The block has them as a rule
/// that stands, whatever its line has beside them, so no line tells of the mark. The old id stays, and the line comes back
/// once the new rule goes.
#[tokio::test(flavor = "current_thread")]
async fn a_stale_rule_that_was_stated_again_is_not_told_as_stale() {
    for (event, word, beside) in [
        (MarkStale, "marked stale", ""),
        (MarkDisputed, "disputed", ""),
        (MarkStale, "marked stale", "minute"),
        (MarkStale, "marked stale", "person"),
        (MarkStale, "marked stale", "days"),
        (MarkDisputed, "disputed", "contest"),
    ] {
        let mut s = OwnSession::new().await;
        if beside == "person" {
            s.0.bound.principal = Some("alice".to_owned());
            s.0.handler.bind_route(test_route(7), s.0.bound.clone());
        }
        if beside == "minute" {
            let project = &s.0.bound.kernel_project;
            std::fs::write(project.root().join("a.rs"), "fn a() {}\n").unwrap();
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
            named_files::record(&s.0.kernel, project, "s1", "a.rs", 1, deadline).unwrap();
        }
        for turn in 1..=4 {
            s.say(turn, turn == 1);
            s.pass().await;
        }
        s.approved(1, &OwnSession::said_in(1), None);
        s.summarize(1, (1, 4));
        s.flushed().await;
        s.mark(1, event);
        let marked = [format!("mem-own-1: {word}")];
        assert_eq!(changes(&s.pass().await), marked, "{beside}");
        let mut source = elsewhere();
        if beside == "days" {
            source["replaces_observation"] = json!({ "recorded_seq": 1 });
        }
        s.approve(("mem-again", 2_000), &stored(1), &source, None);
        let mut again = "mem-again".to_owned();
        if beside == "contest" {
            s.state(20, elsewhere());
            again = s.contest(&again, 20);
        }
        let next = s.pass().await;
        let (lines, changes, _) = told(&next);
        let line = lines.iter().find(|line| line.starts_with(&again));
        let line = line.unwrap_or_else(|| panic!("{beside}: {lines:?}"));
        let (ahead, behind) = line.split_once(&stored(1)).unwrap();
        let shows = match beside {
            "minute" => ahead.starts_with("mem-again [20") && ahead.ends_with("Z]: "),
            "person" => ahead == "mem-again: (for this user alone) ",
            "days" => ahead.contains("; it replaces a value recorded "),
            "contest" => ahead.contains("; contested "),
            _ => ahead == "mem-again: ",
        };
        assert!(shows && behind.is_empty(), "{line}");
        assert_eq!(changes, Vec::<String>::new(), "{line}");
        assert_eq!(s.kept(), ["", "mem-own-1"]);
        assert_stands(&s, &next).await;
        s.mark_as(&again, MarkStale);
        assert_eq!(self::changes(&s.pass().await), marked, "{beside}");
    }
}

/// A pass that takes a second summary in asks twice what became of a changed rule: at its head, and for the statements that
/// can join. The pass behind it asks once.
#[tokio::test(flavor = "current_thread")]
async fn a_pass_with_a_new_summary_looks_twice_and_the_next_one_once() {
    let mut s = OwnSession::new().await;
    for turn in 1..=6 {
        s.turn(turn, turn == 1).await;
    }
    s.summarize(1, (1, 4));
    s.flushed().await;
    s.mark(1, MarkStale);
    assert_eq!(changes(&s.pass().await), [stale(1)]);
    let digest = s.0.bound.kernel_project.digest().to_owned();
    let looks = || {
        let mut looks = canonical_memory::LOOKS_AT_CHANGES.lock().unwrap();
        let before = looks.len();
        looks.retain(|of| *of != digest);
        before - looks.len()
    };
    looks();
    s.summarize(2, (5, 8));
    assert_eq!(changes(&s.flushed().await), [stale(1)]);
    assert_eq!(looks(), 2);
    assert_eq!(changes(&s.pass().await), [stale(1)]);
    assert_eq!(looks(), 1);
}

/// A look names 64 of a session's rules, the newest. An older one that had a line is no changed rule for that: it gets no
/// line, and it is asked for again.
#[tokio::test(flavor = "current_thread")]
async fn a_rule_behind_the_newest_sixty_four_is_no_changed_one() {
    let mut s = OwnSession::new().await;
    for turn in 1..=6 {
        s.turn(turn, turn == 1).await;
    }
    s.summarize(1, (1, 4));
    assert!(told(&s.flushed().await).0.contains(&line(1)));
    (101..=170).for_each(|n| s.state(n, OwnSession::said_in(3)));
    s.summarize(2, (5, 8));
    let folded = s.flushed().await;
    let (lines, changes, _) = told(&folded);
    assert!(
        lines.contains(&line(170)) && !lines.contains(&line(1)),
        "{lines:?}"
    );
    assert_eq!(changes, Vec::<String>::new());
    assert!(s.kept().contains(&OwnSession::id(1)));
    assert_stands(&s, &folded).await;

    // Another composition behind it asks for the old rule again. Once the newer ones are gone it has its line back.
    s.state(20, elsewhere());
    let next = s.pass().await;
    assert_eq!(next["action"], "HARD", "{next}");
    assert_eq!(self::changes(&next), Vec::<String>::new());
    assert!(s.kept().contains(&OwnSession::id(1)));
    (111..=170).for_each(|n| s.mark(n, ExplicitReject));
    assert!(told(&s.pass().await).0.contains(&line(1)));

    s.mark(1, ExplicitReject);
    let next = s.pass().await;
    assert_eq!(self::changes(&next)[0], "taken out: mem-own-1");
    assert_stands(&s, &next).await;
}

/// The newest 64 rules pass their share of the block and leave room in it for a short one alone. An older rule that is that
/// short and had a line has none behind them, and the passes behind the fold, which ask for it and for no newer one that
/// found no room, give it none either.
#[tokio::test(flavor = "current_thread")]
async fn an_old_rule_waits_for_a_fold_also_where_there_is_room_for_it() {
    let mut s = OwnSession::new().await;
    for turn in 1..=6 {
        s.turn(turn, false).await;
    }
    s.store("mem-s", 1, OwnSession::said_in(1), "Use tabs.");
    let short = "mem-s: User stated: Use tabs.".to_owned();
    s.summarize(1, (1, 4));
    assert!(told(&s.flushed().await).0.contains(&short));
    (101..=170).for_each(|n| s.state(n, OwnSession::said_in(3)));
    // Behind this one and the newest that fit, the short one's room is left, and no other's.
    let long = "Use more more more more tabs.";
    s.store("mem-l", 2_000, OwnSession::said_in(3), long);
    s.summarize(2, (5, 8));
    let folded = s.flushed().await;
    let (lines, changes, _) = told(&folded);
    assert!(
        lines.contains(&line(170)) && !lines.contains(&short),
        "{lines:?}"
    );
    assert_eq!(changes, Vec::<String>::new());
    assert!(s.kept().contains(&"mem-s".to_owned()));
    assert_stands(&s, &folded).await;
}

/// A read of the session's rules ends at its byte cap, ahead of the oldest. What it left out is asked for again: the oldest
/// one keeps its line, and the one that changed is told of.
#[tokio::test(flavor = "current_thread")]
async fn a_rule_behind_the_byte_cap_of_the_read_is_no_changed_one() {
    let s = OwnSession::new().await;
    let mut said = OwnSession::said_in(1);
    said["pad"] = json!("x".repeat(500_000));
    (1..=20).for_each(|turn| s.state(turn, said.clone()));
    s.mark(2, MarkStale);
    let ids: Vec<String> = (1..=20).rev().map(OwnSession::id).collect();
    let read = look(&s, &ids, &[]);
    assert!(read.served_ids().contains(&"mem-own-1"));
    assert_eq!(lines_of(&read), [stale(2)]);
    let own = &read.inventory().own;
    assert_eq!(
        (own.len(), &own[19..]),
        (21, &["".to_owned(), OwnSession::id(2)][..])
    );
}

/// The session's own rules alone pass their share of the block in a second fold, which takes the line of an older rule for
/// newer ones. No notice tells of those without a line, and no line says that one of them changed.
#[tokio::test(flavor = "current_thread")]
async fn own_rules_that_find_no_room_in_their_share_raise_no_notice() {
    let mut s = OwnSession::new().await;
    for turn in 1..=6 {
        s.turn(turn, turn == 1).await;
    }
    s.summarize(1, (1, 4));
    let (lines, ..) = told(&s.flushed().await);
    assert!(lines.contains(&line(1)), "{lines:?}");
    (101..=150).for_each(|n| s.state(n, OwnSession::said_in(3)));
    s.summarize(2, (5, 8));
    let folded = s.flushed().await;
    let (lines, changes, _) = told(&folded);
    assert!(lines.contains(&line(150)), "{lines:?}");
    assert!(
        ![1, 101].iter().any(|n| lines.contains(&line(*n))),
        "{lines:?}"
    );
    assert!(!lines.concat().contains("ALSO_IN_MEMORY"), "{lines:?}");
    assert_eq!(changes, Vec::<String>::new());
    assert!(!s.kept().contains(&OwnSession::id(1)));
    assert_stands(&s, &folded).await;
}
