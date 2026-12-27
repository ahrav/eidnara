//! A pass that defers serves the notes of the stored m1 only where the session has recorded note
//! deliveries and each of them is of the route's own notes project, and it changes none of them.

use memory_store::MemoryStore;

use super::tests::{
    canonical_read, comp, item, m1_bytes, pctx, req, served_bytes, store, switched, with_usage,
};
use super::*;

const SESSION: &str = "two-roots";
const PROFILES: [SerializerProfile; 4] = [
    SerializerProfile::OwnedLlmRunner,
    SerializerProfile::ClaudeCodeAnthropic,
    SerializerProfile::Pi,
    SerializerProfile::OpencodeAiSdk,
];
const NATIVE: [SerializerProfile; 2] = [SerializerProfile::Pi, SerializerProfile::OpencodeAiSdk];
const DEFER: u64 = 1_000;
const EXECUTE: u64 = 150_000;
/// The m1 of a first render that claims A's note alone.
const ALPHA_M1: &str = "<new-notes>\n- #1: alpha-only note text\n  Condition: always\n  Ready reason: Condition satisfied\n</new-notes>";

/// One session that two roots open. Each root has a document and a ready note of its own.
struct Roots {
    dir: tempfile::TempDir,
    store: MemoryStore,
    a: String,
    b: String,
    profile: SerializerProfile,
    folds: bool,
}

impl Roots {
    fn new(profile: SerializerProfile, folds: bool) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = |name: &str| {
            let root = dir.path().join(name);
            std::fs::create_dir(&root).unwrap();
            std::fs::write(
                root.join("ARCHITECTURE.md"),
                format!("{name}-only document"),
            )
            .unwrap();
            root.to_str().unwrap().to_string()
        };
        let (a, b) = (root("alpha"), root("beta"));
        Self::at(dir, a, b, profile, folds)
    }

    fn at(
        dir: tempfile::TempDir,
        a: String,
        b: String,
        profile: SerializerProfile,
        folds: bool,
    ) -> Self {
        let store = store(dir.path());
        for (root, content) in [(&a, "alpha-only note text"), (&b, "beta-only note text")] {
            ready_note(&store, root, content);
        }
        let folds_at = [comp(1, 1, 1, "u1", "S1"), comp(2, 2, 2, "u2", "S2")];
        if folds {
            store.replace_history_segments(SESSION, &folds_at).unwrap();
        }
        Self {
            dir,
            store,
            a,
            b,
            profile,
            folds,
        }
    }

    /// The session behind a restart, over the same store file.
    fn restarted(self) -> Self {
        drop(self.store);
        Self {
            store: store(self.dir.path()),
            ..self
        }
    }

    fn ctx<'a>(&self, root: &'a str) -> ProducerContext<'a> {
        let mut ctx = pctx(root, root, 1);
        ctx.fold_authority.eidnara_folds = self.folds;
        ctx.project_memory = canonical_read(if root == self.a { 5 } else { 9 }, &[]);
        ctx
    }

    fn request(&self, tokens: u64) -> TransformRequest {
        let window = ["u1", "u2", "u3"].into_iter().zip(1..);
        let window = window.map(|(mid, ordinal)| item(mid, ordinal, "live prompt"));
        let mut request = with_usage(req(SESSION, "cfg", window.collect()), tokens, 200_000);
        request.serializer_profile = self.profile.wire_id().to_string();
        request
    }

    fn pass(&self, root: &str, tokens: u64) -> TransformResponse {
        transform(&self.store, &self.request(tokens), &self.ctx(root)).unwrap()
    }

    /// A pass that defers, held to what no deferral changes.
    fn deferred(&self, request: &TransformRequest, ctx: &ProducerContext<'_>) -> TransformResponse {
        let before = self.stored();
        let response = transform(&self.store, request, ctx).unwrap();
        assert_eq!(response.action, "SOFT+", "{:?}", self.profile);
        assert_eq!(response.note_deliveries, None, "{:?}", self.profile);
        assert_eq!(self.stored(), before, "{:?}", self.profile);
        response
    }

    fn defer(&self, root: &str) -> TransformResponse {
        self.deferred(&self.request(DEFER), &self.ctx(root))
    }

    /// Each row of `note_deliveries` and of `notes`, and the stored m0 and m1.
    fn stored(&self) -> Vec<String> {
        let rows = |sql: &str| {
            self.store
                .with_fenced_conn_for_test(|tx| {
                    let mut statement = tx.prepare(sql)?;
                    let columns = statement.column_count();
                    statement
                        .query_map([], |row| {
                            (0..columns)
                                .map(|at| Ok(format!("{:?}", row.get_ref(at)?)))
                                .collect::<Result<String, _>>()
                        })?
                        .collect::<Result<Vec<_>, _>>()
                })
                .unwrap()
        };
        let units = self.store.load(SESSION).unwrap().core.frozen_units;
        let units = units
            .into_iter()
            .filter(|unit| matches!(unit.key.as_str(), "m0" | "m1"))
            .map(|unit| unit.frozen_payload);
        let mut stored = rows("SELECT * FROM note_deliveries ORDER BY delivery_id");
        stored.extend(rows("SELECT * FROM notes ORDER BY id"));
        stored.extend(units);
        stored
    }

    fn sql(&self, sql: &str) {
        let changed = self
            .store
            .with_fenced_conn_for_test(|tx| tx.execute(sql, []));
        assert!(changed.unwrap() > 0, "{sql}");
    }

    fn store_m1(&self, payload: &str) {
        let loaded = self.store.load(SESSION).unwrap();
        let mut core = loaded.core.clone();
        let m1 = core.frozen_units.iter_mut().find(|unit| unit.key == "m1");
        m1.unwrap().frozen_payload = payload.to_string();
        self.store
            .commit(SESSION, loaded.row_version, &core, &loaded.meta)
            .unwrap();
    }
}

/// A smart note of `project` that a pass which renders will claim.
pub(crate) fn ready_note(store: &MemoryStore, project: &str, content: &str) {
    let note = store
        .insert_project_note(memory_store::NoteWriteInput {
            project_path: project,
            route_project_root: None,
            session_id: Some("writer"),
            content,
            surface_condition: Some("always"),
            anchor_block_id: None,
            anchor_ordinal: None,
            compiled_provider: None,
            compiled_config: None,
            compiled_at: None,
            compile_status: None,
            now_ms: 1,
        })
        .unwrap();
    store
        .with_fenced_conn_for_test(|conn| {
            conn.execute("UPDATE notes SET status = 'ready' WHERE id = ?1", [note.id])
        })
        .unwrap();
}

fn since(blocks: &str) -> String {
    format!("<session-history-since>\n{blocks}\n</session-history-since>")
}

/// Runs both roots over each profile and fails with the profiles whose second route was served the first one's note.
fn two_roots(profiles: &[SerializerProfile], roots: impl Fn(SerializerProfile) -> Roots) {
    let mut held = Vec::new();
    for &profile in profiles {
        let s = roots(profile);
        let first = s.pass(&s.a, DEFER);
        assert_eq!(
            (first.action.as_str(), m1_bytes(&first)),
            ("HARD", ALPHA_M1)
        );
        let deferred = s.defer(&s.b);
        let holds = served_bytes(&deferred).contains("alpha-only note text");
        if holds {
            held.push(profile);
            continue;
        }
        assert_eq!(m1_bytes(&deferred), M1_PLACEHOLDER, "{profile:?}");
        assert_eq!(m1_bytes(&s.defer(&s.a)), ALPHA_M1, "{profile:?}");
        if !s.folds {
            // This path serves m1 to a subagent as well.
            let mut request = s.request(DEFER);
            request.is_subagent = true;
            let deferred = s.deferred(&request, &s.ctx(&s.b));
            assert_eq!(m1_bytes(&deferred), M1_PLACEHOLDER, "{profile:?}");
        }

        let before = s.stored();
        let rendered = s.pass(&s.b, EXECUTE);
        assert_ne!(
            s.stored(),
            before,
            "a pass that renders claims: {profile:?}"
        );
        assert_eq!(rendered.action, "SOFT", "{profile:?}");
        assert!(
            m1_bytes(&rendered).contains("beta-only note text"),
            "{profile:?}"
        );
        assert!(!served_bytes(&rendered).contains("alpha-only note text"));
        // Both projects have delivered to the session, so no row tells whose notes m1 holds.
        for root in [&s.a, &s.b] {
            let deferred = served_bytes(&s.defer(root));
            assert!(
                !deferred.contains("only note text"),
                "{profile:?}: {deferred}"
            );
        }
    }
    assert!(
        held.is_empty(),
        "B's deferred answer holds A's note under {held:?}"
    );
}

#[test]
fn a_deferred_pass_serves_no_note_of_another_project_root() {
    two_roots(&PROFILES, |profile| Roots::new(profile, true));
}

/// Without Eidnara's fold authority another root of the kernel project alone can defer: two spellings of one directory
/// are one kernel project and two notes projects.
#[test]
fn a_native_deferred_pass_serves_no_note_of_another_spelling_of_its_directory() {
    two_roots(&NATIVE, |profile| {
        let dir = tempfile::tempdir().unwrap();
        let (real, link) = (dir.path().join("real"), dir.path().join("link"));
        std::fs::create_dir(&real).unwrap();
        std::os::unix::fs::symlink(&real, &link).unwrap();
        let [real, link] = [real, link].map(|root| root.to_str().unwrap().to_string());
        Roots::at(dir, real, link, profile, false)
    });
}

/// A revert that a switched request brings holds the pass back, whatever the context pressure and whatever changed.
#[test]
fn a_deferral_forced_by_a_revert_serves_no_note_of_another_project_root() {
    for profile in PROFILES {
        let s = Roots::new(profile, true);
        s.pass(&s.a, DEFER);
        let mut request = switched(s.request(EXECUTE));
        request.messages.truncate(1);
        request.messages.push(item("u4", 2, "a new turn"));
        let mut ctx = s.ctx(&s.b);
        ctx.project_memory = canonical_read(9, &[("mem_beta", "PROJECT_RULES", "Beta rule.")]);
        let deferred = s.deferred(&request, &ctx);
        assert!(deferred.reconcile_pending, "{profile:?}");
        assert_eq!(m1_bytes(&deferred), M1_PLACEHOLDER, "{profile:?}");
    }
}

#[test]
fn a_deferred_pass_serves_stored_notes_where_each_delivery_names_its_project() {
    let session = Roots::new(SerializerProfile::OwnedLlmRunner, true);
    let (a, b) = (session.a.as_str(), session.b.as_str());
    let beta_row = format!(
        "INSERT INTO note_deliveries
           (delivery_id, note_id, session_id, delivered_pass_fingerprint, project_path)
         VALUES ('beta', 2, '{SESSION}', 'beta', '{b}')"
    );
    session.pass(a, DEFER);
    let rows = |sql: &str| session.sql(sql);
    let mut served = Vec::new();
    let mut serves = |case: &'static str| {
        let answer = session.defer(a);
        assert!(
            [ALPHA_M1, M1_PLACEHOLDER].contains(&m1_bytes(&answer)),
            "{case}"
        );
        served.push((case, m1_bytes(&answer) == ALPHA_M1));
    };
    serves("one row of the project");
    for disposition in ["acked", "nacked", "superseded"] {
        rows(&format!(
            "UPDATE note_deliveries SET disposition = '{disposition}'"
        ));
        serves(disposition);
    }
    rows(&beta_row);
    serves("a row of another project beside it");
    rows("UPDATE note_deliveries SET session_id = 'another' WHERE delivery_id = 'beta'");
    serves("a row of another project in another session");
    rows("UPDATE note_deliveries SET project_path = ''");
    serves("a row of no project");
    rows("DELETE FROM note_deliveries WHERE delivery_id <> 'beta'");
    serves("no row");
    let expected = [
        ("one row of the project", true),
        ("acked", true),
        ("nacked", true),
        ("superseded", true),
        ("a row of another project beside it", false),
        ("a row of another project in another session", true),
        ("a row of no project", false),
        ("no row", false),
    ];
    assert_eq!(served, expected);
}

#[test]
fn two_roots_of_one_notes_project_are_served_its_notes() {
    let s = Roots::new(SerializerProfile::OwnedLlmRunner, true);
    s.pass(&s.a, DEFER);
    let mut ctx = s.ctx(&s.b);
    ctx.note_project_path = &s.a;
    assert_eq!(m1_bytes(&s.deferred(&s.request(DEFER), &ctx)), ALPHA_M1);
    // The route's root and its notes project can differ, and the notes project alone decides.
    let mut ctx = s.ctx(&s.a);
    ctx.note_project_path = &s.b;
    assert_eq!(
        m1_bytes(&s.deferred(&s.request(DEFER), &ctx)),
        M1_PLACEHOLDER
    );
}

#[test]
fn a_deferred_answer_keeps_what_stands_ahead_of_the_note_block() {
    let notes = "<new-notes>\n- #1: Quotes\n</b>\n<new-notes>\n- #9: whole.\n</new-notes>";
    for ahead in [
        "<new-user-profile>\n- Speaks Danish.\n</new-user-profile>",
        "<new-user-profile>\n- Writes <new-notes>\n- #7: at a line's end.\n</new-user-profile>",
        "<new-user-profile>\n- Writes\n<new-notes>\n- #7: on a line.\n</new-notes>\n</new-user-profile>",
        "<new-history_segments>\n## 1-2 · <new-notes>\n- #7: a date · Base\n\nLaid.\n</new-history_segments>",
        "<memory-updates>\nLater entries win.\n- key: value\n</memory-updates>",
    ] {
        let s = Roots::new(SerializerProfile::OwnedLlmRunner, true);
        s.pass(&s.a, DEFER);
        let stored = since(&format!("{ahead}\n{notes}"));
        s.store_m1(&stored);
        assert_eq!(m1_bytes(&s.defer(&s.a)), stored);
        assert_eq!(m1_bytes(&s.defer(&s.b)), since(ahead));
        // With no note in it, m1 is the same for each root.
        s.store_m1(&since(ahead));
        assert_eq!(m1_bytes(&s.defer(&s.b)), since(ahead));
        s.store_m1(&since(notes));
        assert_eq!(m1_bytes(&s.defer(&s.b)), M1_PLACEHOLDER);
    }
}

/// The same of an m1 that a pass composed: a new summary, and the note that the session has yet to acknowledge.
#[test]
fn a_deferred_answer_keeps_the_summaries_that_a_pass_rendered_beside_the_notes() {
    let s = Roots::new(SerializerProfile::OwnedLlmRunner, true);
    s.store
        .replace_history_segments(SESSION, &[comp(1, 1, 1, "u1", "S1")])
        .unwrap();
    s.pass(&s.a, DEFER);
    s.store
        .append_history_segments(SESSION, &[comp(2, 2, 2, "u2", "S2")])
        .unwrap();
    let rendered = s.pass(&s.a, EXECUTE);
    assert_eq!(rendered.action, "SOFT");
    let summaries = m1_bytes(&rendered).replace(&format!("\n{ALPHA_M1}"), "");
    assert_eq!(m1_bytes(&s.defer(&s.a)), m1_bytes(&rendered));
    assert!(summaries.contains("S2") && !summaries.contains("note"));
    assert_eq!(m1_bytes(&s.defer(&s.b)), summaries);
}

/// A session of one root, whose rows all name its project, is served the bytes that its first pass was served.
#[test]
fn a_session_of_one_root_is_served_its_m0_and_m1_byte_for_byte_across_a_restart() {
    for (profile, folds) in PROFILES
        .map(|profile| (profile, true))
        .into_iter()
        .chain(NATIVE.map(|profile| (profile, false)))
    {
        let s = Roots::new(profile, folds);
        let first = served_bytes(&s.pass(&s.a, DEFER));
        assert!(first.contains("alpha-only note text"), "{profile:?}");
        assert_eq!(served_bytes(&s.defer(&s.a)), first, "{profile:?}");
        let s = s.restarted();
        assert_eq!(served_bytes(&s.defer(&s.a)), first, "{profile:?}");
    }
}

/// The commit masks a named value whose quote is still open up to the next quote, over the tags between them. Summaries
/// that stand whole ahead of the mask are served, and a block of them that it cut short is served open. The note has a
/// mask of its own and quotes an m1.
#[test]
fn a_note_block_that_lost_its_opening_line_to_a_mask_is_left_out_from_the_mask_on() {
    let open = ["Sets password", " = \""].concat();
    let notes = "<new-notes>\n- #1: Says \"alpha-only note text\" and <REDACTED:token> in\n\
                 <session-history-since>\n<new-notes>\n- #7: an m1.\n</new-notes>";
    let summaries = "<new-history_segments>\n## 1-2 · Base\n\nLaid.";
    for (ahead, end) in [
        (
            format!("{summaries}\n</new-history_segments>\n<new-user-profile>\n- {open}"),
            "value\n</new-user-profile>",
        ),
        (
            format!("{summaries} {open}"),
            "value\n</new-history_segments>",
        ),
    ] {
        let s = Roots::new(SerializerProfile::OwnedLlmRunner, true);
        s.pass(&s.a, DEFER);
        s.store_m1(&since(&format!("{ahead}{end}\n{notes}")));
        let own = s.defer(&s.a);
        let own = m1_bytes(&own);
        assert!(!own.contains("- #1"), "{own}");
        assert!(own.contains("alpha-only note text"), "{own}");
        assert_eq!(m1_bytes(&s.defer(&s.b)), since(&ahead));
    }
}

/// An older build can have frozen a value that this one masks. The answers hold the mask, and the stored m1 stays.
#[test]
fn a_deferred_pass_leaves_an_unmasked_stored_note_as_it_is() {
    for (profile, folds) in [
        (SerializerProfile::OwnedLlmRunner, true),
        (SerializerProfile::Pi, false),
    ] {
        let s = Roots::new(profile, folds);
        s.pass(&s.a, DEFER);
        let unmasked = ["password=", "hunter-two"].concat();
        s.sql(&format!(
            "UPDATE cache_state SET core_state = replace(core_state, 'alpha-only', '{unmasked}')"
        ));
        assert!(s.stored().concat().contains(&unmasked));
        let own = s.defer(&s.a);
        assert!(m1_bytes(&own).contains("password=<REDACTED:password> note text"));
        assert_eq!(m1_bytes(&s.defer(&s.b)), M1_PLACEHOLDER);
    }
}
