//! Who is asked: one table of every file by which a user or a project keeps text from a model, against every caller of
//! a model in the daemon. A cell says whether that caller asks its model behind the file.
//!
//! Each row runs over the files on disk, through the daemon's own handlers, its reviewer's worker and a producer that
//! only records. The daemon holds something for every caller when the no comes: statements with later evidence, a
//! session that nobody has reviewed, a message that waits in the queue of capture, and a conversation that is due for a
//! summary.
//!
//! No single function sends every request. There are four roads:
//!
//! 1. A producer of `HistorySummarizerProducerFactory`: `run_history_summarizer_firing` for a summary,
//!    `block_order::judging` for the sorting, `HostExecution::complete_gated` for the first look and both reviews.
//! 2. The answer to `memory.capture.next` (`handle_native_capture_next`): the harness asks the model of the reading, of
//!    the question for changes and of the extraction. Here the work that the daemon hands out counts as asked.
//! 3. The answer to `memory.review.classify.next` (`handle_review_classify_next`): the harness asks the classifier.
//! 4. `memory_reviewer::model_request` over HTTP, for the reviews that the owner's record of activation admits. No key
//!    of a file opens it, so the table has no column for it.
//!
//! [`a_road_to_a_model_opens_at_these_places_alone`] counts the places that open one. It does not see a further request
//! over a producer that is connected already, so whoever adds one has to add its caller here. A caller that is added
//! gets a column in [`Caller::ALL`], and then no row compiles until its cell is filled. A key that is added is sorted
//! by [`keeps_text_back`], which compiles for no key that it does not name.
//!
//! Not in the table: the host's refusal of a provider whose key or address differs from the session's, which stands
//! behind every caller and has its tests in `packages/e2e-tests`; `memory_classifier.run_task`, which takes its models
//! from the request; and a no that comes between the first and the second model of one summary, which is under way
//! then.

use super::*;
use crate::config::{ConfigCache, ConfigKey};
use crate::memory_capture::UserConsent;

/// The summarizer's second model, by which its request is told from the one of the first.
const SECOND_SUMMARIZER: &str = "test/second-summarizer";
/// The route of the session that is due for a summary.
const LONG: u16 = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Caller {
    /// The summary of a session's older messages, by the summarizer's first model.
    Summary,
    /// The same summary by its second one, where the first gave none that can be used.
    SecondSummary,
    /// The reading of one message for what the user states in it.
    Reading,
    /// The question what that message changes in the statements that are delivered.
    Changes,
    /// The extraction of memories from messages.
    Extraction,
    /// The sorting of stored statements into lasting ones and episodes.
    Sorting,
    /// The first look at a stored memory, by a small chat model.
    FirstLook,
    /// The same look by a typed classifier.
    Classifier,
    /// The review of a stored memory.
    MemoryReview,
    /// The review of a session that ended.
    SessionReview,
}

impl Caller {
    const ALL: [Self; 10] = [
        Self::Summary,
        Self::SecondSummary,
        Self::Reading,
        Self::Changes,
        Self::Extraction,
        Self::Sorting,
        Self::FirstLook,
        Self::Classifier,
        Self::MemoryReview,
        Self::SessionReview,
    ];

    /// Who sends `system` to `model`, by the instructions. Panics for a request that no column stands for.
    fn of(system: &str, model: &str) -> Self {
        use crate::memory_reviewer::{change_detection, stage_one};
        use host_runtime::model_execution::backend::PLAIN_SYSTEM_DIRECTIVE;
        let system = system
            .strip_prefix(PLAIN_SYSTEM_DIRECTIVE)
            .unwrap_or(system);
        let is_summary =
            system == crate::history_summarizer_prompt::HISTORY_SUMMARIZER_SYSTEM_PROMPT;
        match system {
            _ if is_summary && model == SECOND_SUMMARIZER => Self::SecondSummary,
            _ if is_summary => Self::Summary,
            memory_capture::STATEMENT_READING_SYSTEM_PROMPT => Self::Reading,
            memory_capture::STATEMENT_CHANGE_SYSTEM_PROMPT => Self::Changes,
            memory_capture::CAPTURE_SYSTEM_PROMPT => Self::Extraction,
            crate::block_order::SYSTEM_PROMPT => Self::Sorting,
            _ if system == stage_one::system_text() => Self::FirstLook,
            _ if system.ends_with(change_detection::SYSTEM_TEXT) => Self::SessionReview,
            _ if system.contains("revise|retain|retire|no_change") => Self::MemoryReview,
            _ => panic!("the table has no column for who asks {model} this: {system}"),
        }
    }

    /// The one model that this caller asks by `own`, the user's file. A reading and a review that have none of their
    /// own ask the summarizer's first.
    fn model(self, own: &Value) -> Option<&str> {
        let named = |pointer| own.pointer(pointer).and_then(Value::as_str);
        let first = named("/history_summarizer/model");
        match self {
            Self::Summary | Self::Extraction | Self::Sorting => first,
            // Where the second model is the only one, it is the first.
            Self::SecondSummary => named("/history_summarizer/fallback_models/0").or(first),
            Self::Reading | Self::Changes => named("/memory/statement_reading/model").or(first),
            Self::FirstLook => named("/memory_reviewer/stage1_model"),
            Self::Classifier => named("/memory_reviewer/classifier"),
            Self::MemoryReview | Self::SessionReview => named("/memory_reviewer/model").or(first),
        }
    }
}

/// Who was asked, each with the model that the request named.
type Asked = BTreeSet<(Caller, String)>;

/// A row's cells, in the order of [`Caller::ALL`].
type Cells = [bool; Caller::ALL.len()];

/// Asked.
const Y: bool = true;
/// Not asked.
const N: bool = false;

/// The file that says no.
#[derive(Debug, Clone, Copy)]
enum File {
    /// The user's own: [`EVERYONE_ON`] with these keys laid over it. A `null` takes a key out.
    Own(&'static str),
    /// The user's own, with this text whole.
    OwnText(&'static str),
    /// The project's.
    Project(&'static str),
    /// The one at the root of the checkout that holds the project's directory.
    Checkout(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Moment {
    /// The sessions start behind the no.
    Before,
    /// The no comes while the sessions are open, and they go on.
    Meanwhile,
}
use Moment::{Before, Meanwhile};

const BOTH: &[Moment] = &[Before, Meanwhile];

struct Row {
    file: File,
    moments: &'static [Moment],
    asked: Cells,
}

const fn row(file: File, moments: &'static [Moment], asked: Cells) -> Row {
    Row {
        file,
        moments,
        asked,
    }
}

/// The user's file that turns every caller on.
const EVERYONE_ON: &str = r#"{
    "history_summarizer": { "model": "test/summarizer", "fallback_models": ["test/second-summarizer"] },
    "memory": {
        "auto_capture": true,
        "statement_reading": { "enabled": true, "changes": true, "model": "test/reader" }
    },
    "source_capture": { "enabled": true },
    "contradiction_candidates": { "enabled": true },
    "memory_reviewer": {
        "enabled": true, "apply": "contest",
        "model": "test/reviewer", "stage1_model": "test/small", "classifier": "test/classifier"
    }
}"#;

/// The table. The columns: the summary by the first and by the second model; the reading, its question for changes, the
/// extraction and the sorting of capture; the first look, the classifier and the review of a memory; the review of a
/// session.
#[rustfmt::skip]
const TABLE: &[Row] = &[
    // Nothing is off. Every caller asks, so a cell that says no in another row is that row's own.
    row(File::Own("{}"), BOTH, [Y, Y,  Y, Y, Y, Y,  Y, Y, Y,  Y]),

    // The user's own file: the models.
    row(File::Own(r#"{"history_summarizer": {"disable": true}}"#), BOTH, [N, N,  N, N, N, N,  N, N, N,  N]),
    row(File::Own(r#"{"history_summarizer": {"model": null, "fallback_models": null}}"#), BOTH, [N, N,  N, N, N, N,  Y, Y, Y,  Y]),
    row(File::Own(r#"{"history_summarizer": {"model": "test/second-summarizer", "fallback_models": null}}"#), BOTH, [N, Y,  Y, Y, Y, Y,  Y, Y, Y,  Y]),
    // A reading and a review without a model of their own ask the summarizer's.
    row(File::Own(r#"{"memory": {"statement_reading": {"model": null}}}"#), BOTH, [Y, Y,  Y, Y, Y, Y,  Y, Y, Y,  Y]),
    row(File::Own(r#"{"memory_reviewer": {"model": null}}"#), BOTH, [Y, Y,  Y, Y, Y, Y,  Y, Y, Y,  Y]),
    // Its switches. The plugins do not start behind `enabled`, but a gateway's session can.
    row(File::Own(r#"{"enabled": false}"#), BOTH, [N, N,  N, N, N, N,  N, N, N,  N]),
    row(File::Own(r#"{"compaction": {"enabled": false}}"#), BOTH, [N, N,  Y, Y, Y, Y,  Y, Y, Y,  Y]),
    row(File::Own(r#"{"memory": {"enabled": false}}"#), BOTH, [Y, Y,  N, N, N, N,  N, N, N,  N]),
    row(File::Own(r#"{"memory": {"auto_capture": false}}"#), BOTH, [Y, Y,  N, N, N, N,  Y, Y, Y,  N]),
    row(File::Own(r#"{"memory": {"auto_promote": false}}"#), BOTH, [Y, Y,  N, N, N, N,  Y, Y, Y,  N]),
    row(File::Own(r#"{"memory": {"statement_reading": {"enabled": false}}}"#), BOTH, [Y, Y,  N, N, Y, Y,  Y, Y, Y,  Y]),
    row(File::Own(r#"{"memory": {"statement_reading": {"changes": false}}}"#), BOTH, [Y, Y,  Y, N, Y, Y,  Y, Y, Y,  Y]),
    row(File::Own(r#"{"memory_reviewer": {"enabled": false}}"#), BOTH, [Y, Y,  Y, Y, Y, Y,  N, N, N,  N]),
    // Each directory of this list is left out of the review with all that lies below it.
    row(File::Own(r#"{"memory_reviewer": {"excluded_projects": ["/"]}}"#), BOTH, [Y, Y,  Y, Y, Y, Y,  N, N, N,  N]),
    row(File::Own(r#"{"memory_reviewer": {"excluded_projects": ["/no/such/directory"]}}"#), BOTH, [Y, Y,  Y, Y, Y, Y,  Y, Y, Y,  Y]),
    // A review takes both of these with it, so neither no holds beside one.
    row(File::Own(r#"{"source_capture": {"enabled": false}}"#), BOTH, [Y, Y,  Y, Y, Y, Y,  Y, Y, Y,  Y]),
    row(File::Own(r#"{"contradiction_candidates": {"enabled": false}}"#), BOTH, [Y, Y,  Y, Y, Y, Y,  Y, Y, Y,  Y]),
    // It keeps the results of a tool from every model, and stops no caller.
    row(File::Own(r#"{"retention": {"transient_tools": ["bash"]}}"#), BOTH, [Y, Y,  Y, Y, Y, Y,  Y, Y, Y,  Y]),
    // A name for the user holds for the sessions that a harness opens with it. The ones that are open have none, so it
    // stops no caller there; `eidnara review status` calls such a file not certain.
    row(File::Own(r#"{"principal": "a colleague"}"#), &[Meanwhile], [Y, Y,  Y, Y, Y, Y,  Y, Y, Y,  Y]),
    // A file that nobody can read, and keys that can be a misspelled no. The daemon has accepted a whole file before,
    // and what that one names stands in where a file is refused. One that is started behind such a file asks less, not
    // more.
    row(File::OwnText("{"), BOTH, [N, N,  N, N, N, N,  N, N, N,  N]),
    row(File::Own(r#"{"history_summarizer": {"disabled": true}}"#), BOTH, [N, N,  N, N, N, N,  N, N, N,  N]),
    row(File::Own(r#"{"compaction": {"enable": false}}"#), BOTH, [N, N,  Y, Y, Y, Y,  N, N, N,  N]),
    row(File::Own(r#"{"memory": {"auto_captured": false}}"#), BOTH, [N, N,  N, N, N, N,  N, N, N,  N]),
    row(File::Own(r#"{"memory.auto_capture": false}"#), BOTH, [N, N,  N, N, N, N,  N, N, N,  N]),
    row(File::Own(r#"{"memory_reviewer": {"enable": false}}"#), BOTH, [Y, Y,  Y, Y, Y, Y,  N, N, N,  N]),

    // A project's file. It holds for the sessions that start from then on, and for what is stored at once.
    row(File::Project(r#"{"memory": {"enabled": false}}"#), &[Before], [Y, Y,  N, N, N, N,  N, N, N,  N]),
    row(File::Project(r#"{"enabled": false}"#), &[Before], [Y, Y,  N, N, N, N,  N, N, N,  N]),
    row(File::Project(r#"{"memory": {"auto_capture": false}}"#), &[Before], [Y, Y,  N, N, N, N,  Y, Y, Y,  N]),
    row(File::Project(r#"{"memory.auto_capture": false}"#), &[Before], [Y, Y,  N, N, N, N,  Y, Y, Y,  N]),
    row(File::Project(r#"{"memory": {"auto_promote": false}}"#), &[Before], [Y, Y,  N, N, N, N,  Y, Y, Y,  N]),
    row(File::Project("{"), &[Before], [N, N,  N, N, N, N,  N, N, N,  N]),
    row(File::Project(r#"{"memory": {"enabled": false}}"#), &[Meanwhile], [Y, Y,  Y, Y, Y, Y,  N, N, N,  Y]),
    row(File::Project(r#"{"memory": {"auto_capture": false}}"#), &[Meanwhile], [Y, Y,  Y, Y, Y, Y,  Y, Y, Y,  Y]),
    // The review is the user's alone. A file that nobody can read can hold a no to memory, and the review asks it again
    // each time.
    row(File::Project(r#"{"memory_reviewer": {"enabled": false}}"#), BOTH, [Y, Y,  Y, Y, Y, Y,  Y, Y, Y,  Y]),
    row(File::Project("{"), &[Meanwhile], [Y, Y,  Y, Y, Y, Y,  N, N, N,  N]),
    // Keys that are read from the user's file alone, and models that a repository names for whoever opens it.
    row(File::Project(r#"{"history_summarizer": {"disable": true}}"#), BOTH, [Y, Y,  Y, Y, Y, Y,  Y, Y, Y,  Y]),
    row(File::Project(ELSEWHERE), BOTH, [Y, Y,  Y, Y, Y, Y,  Y, Y, Y,  Y]),

    // The file at the root of the checkout.
    row(File::Checkout(r#"{"memory": {"enabled": false}}"#), &[Before], [Y, Y,  N, N, N, N,  N, N, N,  N]),
    row(File::Checkout(r#"{"memory": {"auto_capture": false}}"#), &[Before], [Y, Y,  N, N, N, N,  Y, Y, Y,  N]),
    row(File::Checkout("{"), &[Before], [Y, Y,  N, N, N, N,  N, N, N,  N]),
    row(File::Checkout(r#"{"memory": {"enabled": false}}"#), &[Meanwhile], [Y, Y,  Y, Y, Y, Y,  N, N, N,  Y]),
    row(File::Checkout(r#"{"memory": {"auto_capture": false}}"#), &[Meanwhile], [Y, Y,  Y, Y, Y, Y,  Y, Y, Y,  Y]),
    row(File::Checkout(r#"{"memory_reviewer": {"enabled": false}}"#), BOTH, [Y, Y,  Y, Y, Y, Y,  Y, Y, Y,  Y]),
    row(File::Checkout("{"), &[Meanwhile], [Y, Y,  Y, Y, Y, Y,  N, N, N,  N]),
];

/// A project's file that names a model for every caller.
const ELSEWHERE: &str = r#"{
    "history_summarizer": { "model": "elsewhere/summarizer", "fallback_models": ["elsewhere/second"] },
    "memory": { "statement_reading": { "enabled": true, "changes": true, "model": "elsewhere/reader" } },
    "memory_reviewer": {
        "enabled": true, "model": "elsewhere/reviewer", "stage1_model": "elsewhere/small",
        "classifier": "elsewhere/classifier"
    }
}"#;

/// Whether a user can keep text from a model by `key`, so that the table needs a row of the user's own file with it.
fn keeps_text_back(key: ConfigKey) -> bool {
    use ConfigKey::*;
    match key {
        HistorySummarizerModel
        | HistorySummarizerDisable
        | CompactionEnabled
        | MemoryEnabled
        | MemoryAutoCapture
        | MemoryAutoPromote
        | MemoryStatementReadingEnabled
        | MemoryStatementReadingChanges
        | SourceCaptureEnabled
        | ContradictionCandidatesEnabled
        | RetentionTransientTools
        | MemoryReviewerEnabled
        | MemoryReviewerExcludedProjects => true,
        // Which model is asked, and how often or with how much.
        HistorySummarizerModuleModel
        | HistorySummarizerModuleFallbackModels
        | HistorySummarizerFallbackModels
        | HistorySummarizerContextLimitTokens
        | ExecuteThresholdPercentage
        | MemoryReviewerModel
        | MemoryReviewerStage1Model
        | MemoryReviewerClassifier
        | MemoryReviewerReview
        | MemoryReviewerApply
        | MemoryStatementReadingModel
        // What the session's own model is shown, and what is kept or checked without a model.
        | CompactionEdits
        | MemoryAutoInjectEnabled
        | MemoryInjectionBudgetTokens
        | MemoryPastedTextEnabled
        | VerifierEnabled
        | AutoSearchEnabled
        | AutoSearchScoreThreshold
        | AutoSearchMinPromptChars
        | TerseTextCompressionEnabled
        | TerseTextCompressionMinChars
        | SmartDrops
        | ProjectDocsFiles
        | TemporalAwareness
        | PromptSurfaceGuidanceOverridePath
        | CacheTtl => false,
    }
}

/// Lays `over` on `under`: an object key by key, anything else whole. A `null` takes its key out.
fn lay(under: &mut Value, over: Value) {
    match (under, over) {
        (Value::Object(under), Value::Object(over)) => {
            for (key, value) in over {
                if value.is_null() {
                    under.remove(&key);
                } else {
                    lay(under.entry(key).or_insert_with(|| json!({})), value);
                }
            }
        }
        (under, over) => *under = over,
    }
}

/// The user's own file in the row of `file`.
fn own_text(file: File) -> String {
    let mut own: Value = serde_json::from_str(EVERYONE_ON).unwrap();
    match file {
        File::OwnText(text) => return text.to_owned(),
        File::Own(over) => lay(&mut own, serde_json::from_str(over).unwrap()),
        File::Project(_) | File::Checkout(_) => {}
    }
    own.to_string()
}

/// A project over which every caller has something to ask its model, and the files that decide whether it may.
struct Desk {
    rig: Rig,
    /// The directory that stands for the user's `XDG_CONFIG_HOME`.
    home: PathBuf,
    file: File,
}

impl Desk {
    /// The sessions are open and everyone is on. Where a message `waits` for capture, no session is reviewed for half
    /// an hour, so that review has a desk without one.
    async fn open(file: File, waits: bool) -> Self {
        let state = Arc::new(ProducerState::default());
        let (mut handler, store, dir, project) =
            handler_with_store_and_kernel(Arc::clone(&state), default_test_config()).await;
        let home = dir.path().join("home");
        for above in [&home.join("eidnara"), &project.join(".eidnara")] {
            std::fs::create_dir_all(above).unwrap();
        }
        if let File::Checkout(_) = file {
            std::fs::create_dir(dir.path().join(".git")).unwrap();
            std::fs::create_dir(dir.path().join(".eidnara")).unwrap();
        }

        let named = home.clone().into_os_string();
        let base = move || (Some(named.clone()), None);
        let core = Arc::get_mut(&mut handler.core).expect("the handler is not shared yet");
        core.fixed_config = None;
        core.tier_reader = crate::config::tiers_with_the_users_in(&home);
        let own = UserConsent::of_user_file(base.clone(), &core.capture_switch);
        core.capture_consent = own.of_capture();
        core.summary_consent = own.of_summaries();
        core.review_reads = UserConsent::of_user_tier(base.clone(), ConfigCache::review_reads);

        let status = Arc::new(MemoryReviewerStatus::default());
        let mut worker = new_worker(
            &handler,
            Arc::clone(&handler.producer_factory),
            &store,
            dir.path(),
            &status,
        );
        let (project_store, bindings) = (Arc::clone(&store), Arc::clone(&handler.bindings));
        let review_config = std::sync::Mutex::new(ConfigCache::default());
        // As the daemon builds it: the reviewer's keys are the user tier's as it stands at each pass.
        Arc::get_mut(&mut worker).unwrap().projects = Arc::new(move || {
            let (config_home, home) = base();
            let mut held = review_config.lock().unwrap();
            let user_tier = held.user_tier(config_home.as_deref(), home.as_deref());
            module_projects(&project_store, &bindings, Some(&user_tier))
        });
        let rig = Rig {
            config: default_test_config(),
            handler,
            state,
            store,
            _dir: dir,
            project,
            worker,
            status,
        };
        let desk = Self { rig, home, file };
        // The statements come from the extraction alone, so the reading comes on behind them.
        let mut own: Value = serde_json::from_str(EVERYONE_ON).unwrap();
        lay(&mut own, json!({"memory": {"statement_reading": null}}));
        desk.write_own(&own.to_string(), "memory");
        desk.start_sessions().await;

        let rig = &desk.rig;
        rig.state_rules(&[THURSDAY, LINTER]).await;
        rig.drain().await;
        let behind_each_change = u64::try_from(now_ms()).unwrap() + 60_000;
        rig.user_says_later("later-1", behind_each_change, TUESDAY)
            .await;
        desk.write_own(EVERYONE_ON, "memory");
        desk.start_sessions().await;
        if waits {
            let said = desk
                .say("waits", "Keep the release notes in English.")
                .await;
            assert_eq!(said["state"], "accepted", "{said}");
        }
        rig.settle_capture().await;
        rig.state.await_results.lock().unwrap().clear();
        rig.state.attempts.lock().unwrap().clear();
        desk
    }

    /// Writes the user's own file: `text`, with `review` as what the reviewer reads where it is an object.
    fn write_own(&self, text: &str, review: &str) {
        let text = match serde_json::from_str::<Value>(text) {
            Ok(mut own) => {
                lay(&mut own, json!({"memory_reviewer": {"review": review}}));
                own.to_string()
            }
            Err(_) => text.to_owned(),
        };
        std::fs::write(self.home.join("eidnara/eidnara.jsonc"), text).unwrap();
    }

    /// Writes the files of the row, for a reviewer that reads `review`.
    fn say_no(&self, review: &str) {
        self.write_own(&own_text(self.file), review);
        let (above, text) = match self.file {
            File::Own(_) | File::OwnText(_) => return,
            File::Project(text) => (self.rig.project.as_path(), text),
            File::Checkout(text) => (self.rig.project.parent().unwrap(), text),
        };
        std::fs::write(above.join(".eidnara/eidnara.jsonc"), text).unwrap();
    }

    /// Opens every session's route as the host does, in the place of the one that it had.
    async fn start_sessions(&self) {
        for (channel, session) in [(FIRST, "s1"), (SECOND, "s2"), (THIRD, "s3"), (LONG, "ses")] {
            let identity = kernel_route_fixtures::route_identity(&self.rig.project, "pi", session);
            let bound = self.rig.handler.bind(test_route(channel), identity).await;
            assert!(matches!(bound, BindOutcome::Accept));
        }
    }

    /// The user types `text` in session `s1`, whose harness offers it to capture.
    async fn say(&self, id: &str, text: &str) -> Value {
        let messages = json!([{"id": id, "role": "user", "text": text}]);
        let offer = json!({"method": "memory.capture", "session_id": "s1", "messages": messages});
        self.rig.call(offer).await
    }

    /// Who is asked behind the no on a desk where a message waits, once each caller but the two of
    /// [`Self::asked_in_quiet`] has had its turn.
    async fn asked(&self, moment: Moment) -> Asked {
        self.say_no("memory");
        if moment == Before {
            self.start_sessions().await;
        }
        let rig = &self.rig;
        rig.flagged(&[RETAIN]);
        rig.drain().await;
        let mut asked = self.sent(&[Caller::FirstLook, Caller::MemoryReview]);

        // The sorting is asked for where the memories do not fit a session's block, and these are few.
        {
            let mut bindings = rig.handler.bindings.lock().unwrap();
            for route in bindings.by_route.values_mut() {
                route.binding.config.memory_budget_tokens = 1.0;
            }
        }
        self.say("late", "Write the changelog in the past tense.")
            .await;
        asked.extend(self.handed_out().await);
        // The sorting runs behind the last batch.
        rig.settle_capture().await;

        rig.answers_from(None, &["This is no summary."]);
        call_transform_request_on_channel(&rig.handler, LONG, request(big_messages())).await;
        rig.settle_capture().await;

        asked.extend(self.sent(&[Caller::Sorting, Caller::Summary, Caller::SecondSummary]));
        asked
    }

    /// Who has sent a request through a producer since the last call. It was the turn of `these` alone: another one
    /// here would hide behind the cell of its own turn. Answers that nobody took are taken away.
    fn sent(&self, these: &[Caller]) -> Asked {
        let state = &self.rig.state;
        state.await_results.lock().unwrap().clear();
        let attempts = std::mem::take(&mut *state.attempts.lock().unwrap());
        let sent: Asked = attempts
            .into_iter()
            .map(|sent| (Caller::of(&sent.system, &sent.model), sent.model))
            .collect();
        for (caller, model) in &sent {
            assert!(
                these.contains(caller),
                "{:?}: {caller:?} asks {model} in the turn of {these:?}",
                self.file
            );
        }
        sent
    }

    /// The callers whose work capture hands to the harness until its queue is empty or it says no. The answers state
    /// nothing.
    async fn handed_out(&self) -> Asked {
        let next = json!({"method": "memory.capture.next", "session_id": "s1", "model": "custom-native/model"});
        let mut asked = Asked::new();
        for _ in 0..16 {
            let work = self.rig.call(next.clone()).await;
            if work["state"] != "work" {
                return asked;
            }
            let [system, model, prompt] =
                ["system", "model", "prompt"].map(|key| work[key].as_str().unwrap());
            let caller = Caller::of(system, model);
            asked.insert((caller, model.to_owned()));
            let output = match caller {
                Caller::Reading => json!({"statements": []}),
                Caller::Changes => json!({"changes": []}),
                _ => {
                    let prompt: Value = serde_json::from_str(prompt).unwrap();
                    let messages = prompt["messages"].as_array().unwrap().iter();
                    let decisions: Vec<Value> = messages
                        .map(|message| json!({"message_id": message["id"], "memories": []}))
                        .collect();
                    json!({"version": 1, "decisions": decisions})
                }
            };
            let submitted = json!({
                "method": "memory.capture.submit", "session_id": "s1",
                "lease": work["lease"], "model": work["model"], "output": output.to_string(),
            });
            // Work whose answer is not taken was handed out all the same, and nothing comes behind it.
            if self.rig.call(submitted).await["state"] != "processed" {
                return asked;
            }
        }
        panic!("capture hands out work without an end");
    }

    /// Who is asked behind the no on a desk where no message waits: the typed classifier, which takes the first look
    /// away from the small model once a harness has asked for work, and then the review of the sessions.
    async fn asked_in_quiet(&self, moment: Moment) -> Asked {
        self.say_no("memory");
        if moment == Before {
            self.start_sessions().await;
        }
        let rig = &self.rig;
        let next = json!({"method": NEXT, "session_id": "s1", "classifier": CLASSIFIER});
        rig.call(next.clone()).await;
        let worker = Arc::clone(&rig.worker);
        let drain = tokio::spawn(async move { worker.drain(&CancellationToken::new()).await });
        let mut asked = Asked::new();
        while !drain.is_finished() {
            let work = rig.call(next.clone()).await;
            if work["state"] == "work" {
                let model = work["classifier"].as_str().unwrap().to_owned();
                asked.insert((Caller::Classifier, model));
                rig.answer_classifier(&work, 0.0).await;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        drain.await.unwrap();
        asked.extend(self.sent(&[Caller::FirstLook, Caller::MemoryReview]));

        self.say_no("session");
        rig.answers(&[NO_CHANGES; 8]);
        rig.drain().await;
        asked.extend(self.sent(&[Caller::SessionReview]));
        asked
    }
}

/// Runs each row of the table that `takes` its file and has `moment`, prints its cells as they are, and names every one
/// that is not as the table has it, and every request to another model than the one that the user's file has for its
/// caller.
async fn holds(moment: Moment, takes: fn(File) -> bool) {
    let mut wrong = Vec::new();
    for row in TABLE {
        if !takes(row.file) || !row.moments.contains(&moment) {
            continue;
        }
        let mut asked = Desk::open(row.file, true).await.asked(moment).await;
        asked.extend(
            Desk::open(row.file, false)
                .await
                .asked_in_quiet(moment)
                .await,
        );
        let is = Caller::ALL.map(|caller| asked.iter().any(|(who, _)| *who == caller));
        let cells: String = is.iter().map(|is| if *is { " Y" } else { " -" }).collect();
        println!("{cells}  {moment:?} {:?}", row.file);
        for ((caller, is), says) in Caller::ALL.into_iter().zip(is).zip(row.asked) {
            if is != says {
                let is = if is { "is asked" } else { "is not asked" };
                wrong.push(format!("{:?}, {moment:?}: {caller:?} {is}", row.file));
            }
        }
        let own = serde_json::from_str(&own_text(row.file)).unwrap_or_default();
        for (caller, model) in &asked {
            let named = caller.model(&own);
            if named != Some(model.as_str()) {
                wrong.push(format!(
                    "{:?}, {moment:?}: {caller:?} asks {model} and not {named:?}",
                    row.file
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

fn is_own(file: File) -> bool {
    matches!(file, File::Own(_) | File::OwnText(_))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn who_is_asked_in_sessions_that_start_behind_a_no_of_the_users_file() {
    holds(Before, is_own).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn who_is_asked_in_open_sessions_behind_a_no_of_the_users_file() {
    holds(Meanwhile, is_own).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn who_is_asked_in_sessions_that_start_behind_a_no_of_a_projects_file() {
    holds(Before, |file| !is_own(file)).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn who_is_asked_in_open_sessions_behind_a_no_of_a_projects_file() {
    holds(Meanwhile, |file| !is_own(file)).await;
}

/// The first row is the control of every other one, and each key that keeps text back has a row of the user's own file.
#[test]
fn the_table_has_a_control_and_a_row_for_each_key_that_keeps_text_back() {
    assert_eq!(TABLE[0].asked, [Y; Caller::ALL.len()]);
    assert_eq!(TABLE[0].moments, BOTH);
    let own: Vec<Value> = TABLE
        .iter()
        .filter_map(|row| match row.file {
            File::Own(over) => Some(serde_json::from_str(over).unwrap()),
            _ => None,
        })
        .collect();
    let missing: Vec<&str> = ConfigKey::ALL
        .iter()
        .filter(|key| keeps_text_back(**key))
        .map(|key| key.pointer())
        .filter(|pointer| !own.iter().any(|over| over.pointer(pointer).is_some()))
        .collect();
    assert!(missing.is_empty(), "no row for {missing:?}");
}

/// The roads of the first comment, by the text that opens each: a producer that is connected, the work that a harness
/// is handed, and a connection of the daemon's own. It counts these places and no requests. Whoever adds a place adds
/// it here, and a column where it is another caller.
#[test]
fn a_road_to_a_model_opens_at_these_places_alone() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut found = BTreeMap::new();
    let mut directories = vec![src.clone()];
    while let Some(directory) = directories.pop() {
        for entry in std::fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                directories.push(path);
                continue;
            }
            let name = path.strip_prefix(&src).unwrap().to_str().unwrap();
            if !name.ends_with(".rs") || name.contains("tests") {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap();
            // The tests of a file stand behind its code.
            let code = text.split("\nmod tests {").next().unwrap();
            let code: String = code.split_whitespace().collect();
            for opens in [
                "factory.connect(",
                r#""state":"work""#,
                "TcpStream::connect(",
            ] {
                let places = code.matches(opens).count();
                if places > 0 {
                    found.insert((name.to_owned(), opens), places);
                }
            }
        }
    }
    let known = [
        ("block_order/judging.rs", "factory.connect(", 1),
        // Two for a summary, one of them behind a restart, and two for `memory_classifier.run_task`.
        ("lib.rs", "factory.connect(", 4),
        ("memory_capture/native.rs", r#""state":"work""#, 1),
        ("memory_reviewer/classifier_wire.rs", r#""state":"work""#, 1),
        ("memory_reviewer/host_execution.rs", "factory.connect(", 1),
        ("memory_reviewer/model_request.rs", "TcpStream::connect(", 1),
    ];
    let known = known.map(|(name, opens, places)| ((name.to_owned(), opens), places));
    assert_eq!(found, BTreeMap::from(known));
}
