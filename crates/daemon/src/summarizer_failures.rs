//! The last run under each harness that gave the summarizer nothing, for the whole daemon, as `host.status` reports it to `eidnara doctor`.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use memory_store::summarizer_timeline::{MODEL_FAILURES_CAPACITY, ModelFailureCause};
use serde_json::{Value, json};

use crate::harness_sources::Harness;

// The host drops a report that names more models than it lets through.
const _: () = assert!(MODEL_FAILURES_CAPACITY == host_runtime::MAX_FAILED_MODELS);

/// What the last run under each harness came to. Only the user's own configuration file sets the model chain, so runs admitted at one time run the same one, and a summary settles the failure of an earlier run whatever chain that had. It lives in memory alone, so a restarted daemon knows of none until a run fails again.
#[derive(Clone, Default)]
pub(crate) struct SummarizerFailures(Arc<Mutex<Outcomes>>);

#[derive(Default)]
struct Outcomes {
    admitted: u64,
    /// By harness, the number and the failure of the run admitted last among those that ended; no failure where it gave a summary.
    last: BTreeMap<&'static str, (u64, Option<Value>)>,
    /// By session, the number of a model's run that has started and has not settled, for a recovery that takes it up: at most [`MAX_UNSETTLED`], without the oldest.
    unsettled: BTreeMap<String, u64>,
    /// By session, its last run where that gave way to a later request before it asked a model: at most [`MAX_GAVE_WAY`], without the oldest.
    gave_way: BTreeMap<String, GaveWay>,
}

struct GaveWay {
    /// The number of the run.
    last: u64,
    /// How many runs in a row, this one the last, gave way to a request that cut nothing.
    in_a_row: u32,
}

/// The runs in a row that give way to a request that cut nothing. The one behind them goes on, or a session whose requests come faster than its summarizer connects would never be folded, with no failure and no word of it.
const MAX_RUNS_THAT_GIVE_WAY: u32 = 3;

/// A session beyond these begins its count anew.
const MAX_GAVE_WAY: usize = 64;

/// A run beyond these that recovery takes up counts as one of a daemon before this one, which clears no failure.
const MAX_UNSETTLED: usize = 64;

/// A run's place in the order of admission. Runs end in any order, and an earlier one, which can have had a chain that the user has replaced since, says nothing against a later one.
pub(crate) struct AdmittedRun {
    failures: SummarizerFailures,
    harness: Option<Harness>,
    session: String,
    number: u64,
}

impl SummarizerFailures {
    fn lock(&self) -> MutexGuard<'_, Outcomes> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    #[cfg(test)]
    pub(crate) fn unsettled_for_test(&self) -> usize {
        self.lock().unsettled.len()
    }

    pub(crate) fn admit(&self, harness: &str, session: &str) -> AdmittedRun {
        let mut outcomes = self.lock();
        outcomes.admitted += 1;
        self.run(harness, session, outcomes.admitted)
    }

    /// The session's unsettled run at its own place in the order. A run whose number is not kept came before all that are, as far as is known, so it changes nothing that is reported.
    pub(crate) fn resume(&self, harness: &str, session: &str) -> AdmittedRun {
        let number = self.lock().unsettled.get(session).copied();
        self.run(harness, session, number.unwrap_or_default())
    }

    fn run(&self, harness: &str, session: &str, number: u64) -> AdmittedRun {
        AdmittedRun {
            failures: self.clone(),
            harness: Harness::parse(harness),
            session: session.to_owned(),
            number,
        }
    }

    /// Whether the last run of the session gave way to a later request before it asked a model.
    pub(crate) fn last_gave_way(&self, session: &str) -> bool {
        self.lock().gave_way.contains_key(session)
    }

    pub(crate) fn forget_gave_way(&self, session: &str) {
        self.lock().gave_way.remove(session);
    }

    /// The `summarizer_failures` block of the health report, `None` while no harness has a failure.
    pub(crate) fn to_json(&self) -> Option<Value> {
        let outcomes = self.lock();
        let failed: BTreeMap<_, _> = outcomes
            .last
            .iter()
            .filter_map(|(harness, (_, failed))| Some((harness, failed.as_ref()?)))
            .collect();
        (!failed.is_empty()).then(|| json!(failed))
    }
}

/// Removes the entry with the lowest number where `runs` has more than `most`.
fn keep_newest<T>(runs: &mut BTreeMap<String, T>, most: usize, number: impl Fn(&T) -> u64) {
    if runs.len() > most
        && let Some(oldest) = runs
            .iter()
            .min_by_key(|&(_, run)| number(run))
            .map(|(session, _)| session.clone())
    {
        runs.remove(&oldest);
    }
}

impl AdmittedRun {
    /// Whether the run goes on where a later request has come before it asked a model, since [`MAX_RUNS_THAT_GIVE_WAY`] of its session gave way in a row.
    pub(crate) fn goes_on(&self) -> bool {
        let outcomes = self.failures.lock();
        let gave_way = outcomes.gave_way.get(&self.session);
        gave_way.is_some_and(|runs| runs.in_a_row >= MAX_RUNS_THAT_GIVE_WAY)
    }

    /// Records that the run gave way to a later request. One that cut the session does not count: no run may go on over what it took away.
    pub(crate) fn gave_way(&self, is_cut: bool) {
        let mut outcomes = self.failures.lock();
        let runs = &mut outcomes.gave_way;
        let before = runs.get(&self.session).map_or(0, |runs| runs.in_a_row);
        let run = GaveWay {
            last: self.number,
            in_a_row: before + u32::from(!is_cut),
        };
        runs.insert(self.session.clone(), run);
        keep_newest(runs, MAX_GAVE_WAY, |run| run.last);
    }

    /// Records that the session's row holds the run now, so it gives way no more and a model is asked.
    pub(crate) fn began(&self) {
        self.failures.forget_gave_way(&self.session);
    }

    /// Keeps the run's number, since the session's row now names a run of a model that recovery can take up.
    pub(crate) fn started(&self) {
        let mut outcomes = self.failures.lock();
        let unsettled = &mut outcomes.unsettled;
        unsettled.insert(self.session.clone(), self.number);
        keep_newest(unsettled, MAX_UNSETTLED, |number| *number);
    }

    /// Records that the run of the chain with this digest ended without a summary, with the place in the chain and the cause of each model that failed, in the chain's order. A user may pass the report on, so it holds no name.
    pub(crate) fn failed(
        &self,
        model_chain_digest: &str,
        models: impl Iterator<Item = (u64, ModelFailureCause)>,
    ) {
        let models: Vec<Value> = models
            .map(|(position, cause)| json!({"position": position, "cause": cause}))
            .collect();
        self.settle(Some(
            json!({"model_chain_digest": model_chain_digest, "models": models}),
        ));
    }

    /// Records that the run gave a session its summary.
    pub(crate) fn answered(&self) {
        self.settle(None);
    }

    fn settle(&self, failed: Option<Value>) {
        let mut outcomes = self.failures.lock();
        if outcomes.unsettled.get(&self.session) == Some(&self.number) {
            outcomes.unsettled.remove(&self.session);
        }
        // A client can bind under another name. The report has these two alone, and the host drops it whole for a third.
        let Some(harness) = self.harness else {
            return;
        };
        let last = outcomes.last.entry(harness.as_str()).or_default();
        if self.number > last.0 {
            *last = (self.number, failed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ends `run` with the failure of the first model of the chain with this digest.
    fn fail(run: &AdmittedRun, chain: &str, cause: ModelFailureCause) {
        run.failed(chain, [(1, cause)].into_iter());
    }

    fn entry(chain: &str, cause: &str) -> Value {
        json!({"model_chain_digest": chain, "models": [{"position": 1, "cause": cause}]})
    }

    #[test]
    fn a_harness_has_its_last_failure_until_one_of_its_sessions_gets_a_summary() {
        let failures = SummarizerFailures::default();
        assert_eq!(failures.to_json(), None);
        let (old, new) = ("the old chain", "the new chain");
        let run = |harness: &str, chain: &str, cause: ModelFailureCause| {
            fail(&failures.admit(harness, "ses"), chain, cause);
        };
        run("pi", old, ModelFailureCause::CredentialRefused);
        run("opencode", old, ModelFailureCause::CredentialRefused);
        run("opencode", old, ModelFailureCause::Unavailable);
        let pi = entry(old, "credential_refused");
        assert_eq!(
            failures.to_json(),
            Some(json!({"opencode": entry(old, "unavailable"), "pi": pi}))
        );
        run("opencode", new, ModelFailureCause::Refused);
        let both = Some(json!({"opencode": entry(new, "refused"), "pi": pi}));
        assert_eq!(failures.to_json(), both, "the user has replaced the chain");
        run("another", new, ModelFailureCause::Refused);
        failures.admit("another", "ses").answered();
        assert_eq!(failures.to_json(), both, "the report has two harnesses");
        failures.admit("opencode", "ses").answered();
        assert_eq!(
            failures.to_json(),
            Some(json!({"pi": pi})),
            "each harness has its own credentials"
        );
        failures.admit("pi", "ses").answered();
        assert_eq!(failures.to_json(), None);
    }

    #[test]
    fn the_sessions_whose_last_run_gave_way_are_bounded_and_the_oldest_begins_anew() {
        let failures = SummarizerFailures::default();
        for session in 0..=MAX_GAVE_WAY {
            let session = session.to_string();
            for _ in 0..MAX_RUNS_THAT_GIVE_WAY {
                failures.admit("pi", &session).gave_way(false);
            }
        }
        assert_eq!(failures.lock().gave_way.len(), MAX_GAVE_WAY);
        for (session, is_kept) in [("0", false), ("1", true)] {
            assert_eq!(failures.last_gave_way(session), is_kept);
            assert_eq!(failures.admit("pi", session).goes_on(), is_kept);
        }
        failures.forget_gave_way("1");
        assert!(!failures.last_gave_way("1") && failures.last_gave_way("2"));
    }

    #[test]
    fn a_run_that_ends_late_says_nothing_against_a_run_admitted_after_it() {
        let failures = SummarizerFailures::default();
        let (old, new) = ("the old chain", "the new chain");
        let (first, second) = (failures.admit("pi", "a"), failures.admit("pi", "b"));
        fail(&second, new, ModelFailureCause::Refused);
        first.answered();
        let refused = Some(json!({"pi": entry(new, "refused")}));
        assert_eq!(failures.to_json(), refused, "the old chain gave a summary");

        let (third, fourth) = (failures.admit("pi", "a"), failures.admit("pi", "b"));
        fourth.answered();
        assert_eq!(failures.to_json(), None);
        fail(&third, old, ModelFailureCause::Unavailable);
        assert_eq!(failures.to_json(), None, "the new chain gave one since");
    }

    #[test]
    fn a_run_that_recovery_takes_up_keeps_its_place() {
        let failures = SummarizerFailures::default();
        let refused = Some(json!({"pi": entry("chain", "refused")}));
        fail(
            &failures.admit("pi", "a"),
            "chain",
            ModelFailureCause::Refused,
        );
        failures.admit("pi", "b").started();
        failures.resume("pi", "b").answered();
        assert_eq!(
            failures.to_json(),
            None,
            "it was admitted behind the failure"
        );

        failures.admit("pi", "b").started();
        fail(
            &failures.admit("pi", "a"),
            "chain",
            ModelFailureCause::Refused,
        );
        failures.resume("pi", "b").answered();
        assert_eq!(failures.to_json(), refused, "and here ahead of it");
        failures.resume("pi", "of the daemon before").answered();
        assert_eq!(failures.to_json(), refused, "that one is older than all");
        assert_eq!(failures.unsettled_for_test(), 0, "each has settled");

        drop(failures.admit("pi", "never started"));
        assert_eq!(failures.unsettled_for_test(), 0);
        for session in 0..=MAX_UNSETTLED {
            failures.admit("pi", &session.to_string()).started();
        }
        assert_eq!(failures.unsettled_for_test(), MAX_UNSETTLED);
        failures.resume("pi", "0").answered();
        assert_eq!(failures.to_json(), refused, "the oldest is not kept");
        failures.resume("pi", "1").answered();
        assert_eq!(failures.to_json(), None);
    }
}
