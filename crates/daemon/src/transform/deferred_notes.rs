//! A pass that defers serves the notes of the stored m1 only where the session has recorded note
//! deliveries and each of them is of the route's own notes project, and the stored m0 only where the
//! store records the session on the route's own root and on no other. It stores nothing that it composed in their place.

use memory_store::{MemoryStore, canonical_root};

use super::tests::{
    canonical_read, comp, item, m0_bytes, m1_bytes, pctx, req, served_bytes, store, switched,
    system_item, with_usage,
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
            canonical_root(&root).to_str().unwrap().to_string()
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

    /// Each row of `note_deliveries` and of `notes`, the stored m0 and m1, and the stored record of m0's memory read.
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
        let loaded = self.store.load(SESSION).unwrap();
        let units = loaded.core.frozen_units;
        let units = units
            .into_iter()
            .filter(|unit| matches!(unit.key.as_str(), "m0" | "m1"))
            .map(|unit| format!("{unit:?}"));
        let mut stored = rows("SELECT * FROM note_deliveries ORDER BY delivery_id");
        stored.extend(rows("SELECT * FROM notes ORDER BY id"));
        stored.extend(units);
        stored.push(format!("{:?}", loaded.meta.project_memory));
        stored
    }

    /// The m1 of an answer. Where Eidnara edits no history, one that holds nothing is not sent, and neither is such an m0.
    fn m1<'a>(&self, answer: &'a TransformResponse) -> &'a str {
        if self.folds {
            return m1_bytes(answer);
        }
        let own = answer.messages().iter().take_while(|m| m.meta.synthetic);
        let mut texts = own.map(|m| wire::text_from_message(m).unwrap());
        let m1 = texts.find(|text| !text.ends_with("</session-history>"));
        assert_ne!(m1, Some(M1_PLACEHOLDER), "{:?}", self.profile);
        m1.unwrap_or(M1_PLACEHOLDER)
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

    /// A pass that defers over a window that is `by` messages longer than [`Self::request`]. A pass over the window of the
    /// pass before it commits nothing, so it records no root.
    fn defer_grown(&self, ctx: &ProducerContext<'_>, by: u64) -> TransformResponse {
        let mut request = self.request(DEFER);
        for ordinal in 4..4 + by {
            let message = item(&format!("u{ordinal}"), ordinal, "a later prompt");
            request.messages.push(message);
        }
        self.deferred(&request, ctx)
    }

    /// How many roots the store records for the session, without the marks of persons.
    fn root_rows(&self) -> i64 {
        let count = "SELECT COUNT(*) FROM transform_session_roots
                     WHERE session_id = ?1 AND instr(project_root, char(0)) = 0";
        self.store
            .with_fenced_conn_for_test(|tx| tx.query_row(count, [SESSION], |row| row.get(0)))
            .unwrap()
    }

    fn edit_document_of_a(&self) {
        let document = std::path::Path::new(&self.a).join("ARCHITECTURE.md");
        std::fs::write(document, "alpha-only document, edited").unwrap();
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
        assert_eq!((first.action.as_str(), s.m1(&first)), ("HARD", ALPHA_M1));
        let deferred = s.defer(&s.b);
        let holds = served_bytes(&deferred).contains("alpha-only note text");
        if holds {
            held.push(profile);
            continue;
        }
        assert_eq!(s.m1(&deferred), M1_PLACEHOLDER, "{profile:?}");
        assert_eq!(s.m1(&s.defer(&s.a)), ALPHA_M1, "{profile:?}");
        if !s.folds {
            // This path serves m1 to a subagent as well.
            let mut request = s.request(DEFER);
            request.is_subagent = true;
            let deferred = s.deferred(&request, &s.ctx(&s.b));
            assert_eq!(s.m1(&deferred), M1_PLACEHOLDER, "{profile:?}");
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
            s.m1(&rendered).contains("beta-only note text"),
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

/// A revert that a switched request brings holds the pass back, whatever the context pressure and whatever changed,
/// also for a route whose memory is off: that one is served an m0 of its own and, of m1, the notes that are of its own
/// notes project.
#[test]
fn a_deferral_forced_by_a_revert_serves_no_note_of_another_project_root() {
    for profile in PROFILES {
        let s = Roots::new(profile, true);
        s.pass(&s.a, DEFER);
        let mut request = switched(s.request(EXECUTE));
        request.messages.truncate(1);
        request.messages.push(item("u4", 2, "a new turn"));
        for (root, memory, served) in [
            (&s.a, true, ALPHA_M1),
            (&s.b, true, M1_PLACEHOLDER),
            (&s.b, false, M1_PLACEHOLDER),
            (&s.a, false, ALPHA_M1),
        ] {
            let mut ctx = s.ctx(root);
            ctx.memory_enabled = memory;
            ctx.project_memory = canonical_read(9, &[("mem", "PROJECT_RULES", "A new rule.")]);
            let deferred = s.deferred(&request, &ctx);
            assert!(deferred.reconcile_pending, "{profile:?}");
            assert_eq!(m1_bytes(&deferred), served, "{profile:?}: memory {memory}");
            // The stored m0 is A's, so each pass of B is served one that is composed for it.
            let of_b = m0_bytes(&deferred).contains("beta-only document");
            assert_eq!(of_b, *root == s.b, "{profile:?}");
        }
    }
}

/// The rule does not ask whether the route's memory is on: where it is off for both roots, the second is still served no
/// note of the first, and the first its own.
#[test]
fn a_deferred_pass_of_a_route_with_memory_off_serves_no_note_of_another_project_root() {
    for (profile, folds) in [
        (SerializerProfile::OwnedLlmRunner, true),
        (SerializerProfile::Pi, false),
    ] {
        let s = Roots::new(profile, folds);
        let off = |root| {
            let mut ctx = s.ctx(root);
            ctx.memory_enabled = false;
            ctx
        };
        let first = transform(&s.store, &s.request(DEFER), &off(&s.a)).unwrap();
        assert_eq!(
            (first.action.as_str(), s.m1(&first)),
            ("HARD", ALPHA_M1),
            "{profile:?}"
        );
        for (root, served) in [(&s.b, M1_PLACEHOLDER), (&s.a, ALPHA_M1)] {
            let deferred = s.deferred(&s.request(DEFER), &off(root));
            assert_eq!(s.m1(&deferred), served, "{profile:?}");
        }
    }
}

#[test]
fn a_deferred_pass_serves_stored_notes_where_each_delivery_names_its_project() {
    let s = Roots::new(SerializerProfile::OwnedLlmRunner, true);
    let rendered = s.pass(&s.a, DEFER);
    let serves = |case: &str, expected: &str| {
        assert_eq!(m1_bytes(&s.defer(&s.a)), expected, "{case}");
    };
    serves("one row of the project", ALPHA_M1);
    for disposition in ["nacked", "superseded"] {
        s.sql(&format!(
            "UPDATE note_deliveries SET disposition = '{disposition}'"
        ));
        serves(disposition, ALPHA_M1);
    }
    s.sql("UPDATE note_deliveries SET disposition = NULL");
    let claimed = &rendered.note_deliveries.unwrap()[0].transform_pass_id;
    let acknowledged = s.store.ack_note_delivery(&s.a, SESSION, claimed, 2);
    assert_eq!(acknowledged.unwrap(), 1);
    serves("an acknowledged note", ALPHA_M1);

    s.sql(&format!(
        "INSERT INTO note_deliveries
           (delivery_id, note_id, session_id, delivered_pass_fingerprint, project_path)
         SELECT 'beta', id, '{SESSION}', 'beta', project_path FROM notes WHERE id = 2"
    ));
    serves("a row of another project beside it", M1_PLACEHOLDER);
    for disposition in ["acked", "nacked", "superseded"] {
        s.sql(&format!(
            "UPDATE note_deliveries SET disposition = '{disposition}' WHERE delivery_id = 'beta'"
        ));
        serves("a settled row of another project", M1_PLACEHOLDER);
    }
    s.sql("UPDATE note_deliveries SET project_path = '' WHERE delivery_id = 'beta'");
    serves("a row of no project beside it", M1_PLACEHOLDER);
    s.sql("UPDATE note_deliveries SET session_id = 'another' WHERE delivery_id = 'beta'");
    serves("that row in another session", ALPHA_M1);
    s.sql("UPDATE note_deliveries SET project_path = ''");
    serves("a row of no project alone", M1_PLACEHOLDER);
    assert!(
        !s.store
            .note_deliveries_show_notes_of("", SESSION, Some(1))
            .unwrap()
    );
    s.sql("DELETE FROM note_deliveries WHERE delivery_id <> 'beta'");
    serves("no row", M1_PLACEHOLDER);
}

/// A claim commits ahead of the m1 that its render stores. Where the render stops in between, its row names a note that
/// m1 does not hold.
#[test]
fn a_claim_whose_render_stopped_shows_no_stored_note_to_be_of_its_project() {
    for (profile, folds) in [
        (SerializerProfile::OwnedLlmRunner, true),
        (SerializerProfile::Pi, false),
    ] {
        let s = Roots::new(profile, folds);
        s.pass(&s.a, DEFER);
        s.sql("DELETE FROM note_deliveries");
        let claimed = s
            .store
            .claim_note_delivery(&s.b, SESSION, "f", "stopped", 2);
        assert_eq!(claimed.unwrap().len(), 1);
        assert_eq!(s.m1(&s.defer(&s.b)), M1_PLACEHOLDER, "{profile:?}");
    }
}

/// WP-P07: the read of a deferred pass does the same work however many deliveries the store holds.
#[test]
fn the_delivery_read_does_not_grow_with_the_deliveries_of_the_store() {
    let s = Roots::new(SerializerProfile::OwnedLlmRunner, true);
    s.pass(&s.a, DEFER);
    let mut steps = Vec::new();
    for rows in [100, 10_000] {
        s.sql(&format!(
            "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < {rows})
             INSERT OR IGNORE INTO note_deliveries
               (delivery_id, note_id, session_id, delivered_pass_fingerprint, project_path)
             SELECT 'row-' || i, i, 'session-' || i, 'f', (SELECT project_path FROM notes WHERE id = 1 + i % 2)
               FROM n"
        ));
        s.store.start_statement_work_ledger();
        assert!(
            s.store
                .note_deliveries_show_notes_of(&s.a, SESSION, Some(1))
                .unwrap()
        );
        let work = s.store.take_statement_work();
        steps.push(work.iter().map(|statement| statement.vm_steps).sum::<u64>());
    }
    assert!(0 < steps[0] && steps[1] < 2 * steps[0], "{steps:?}");
}

/// The deliveries are read for a primary session whose stored m1 holds a note block, and for no other pass: with the
/// table gone, such a pass fails, and a subagent's pass and one over an m1 with no notes are served.
#[test]
fn a_failed_delivery_read_fails_the_pass() {
    for (profile, folds) in [
        (SerializerProfile::OwnedLlmRunner, true),
        (SerializerProfile::Pi, false),
    ] {
        let s = Roots::new(profile, folds);
        s.pass(&s.a, DEFER);
        rusqlite::Connection::open(s.dir.path().join("store.db"))
            .unwrap()
            .execute_batch("ALTER TABLE note_deliveries RENAME TO unreadable")
            .unwrap();
        let answer = transform(&s.store, &s.request(DEFER), &s.ctx(&s.b));
        assert!(
            matches!(answer, Err(TransformError::Store(_))),
            "{profile:?}"
        );
        let no_notes = since("<new-user-profile>\n- Speaks Danish.\n</new-user-profile>");
        s.store_m1(&no_notes);
        let served = transform(&s.store, &s.request(DEFER), &s.ctx(&s.b)).unwrap();
        assert_eq!(
            (served.action.as_str(), s.m1(&served)),
            ("SOFT+", no_notes.as_str()),
            "{profile:?}"
        );
        if folds {
            // The history that the session got as the user's own goes first, and m1 with it.
            s.store_m1(ALPHA_M1);
            let mut request = s.request(DEFER);
            request.is_subagent = true;
            let refused = transform(&s.store, &request, &s.ctx(&s.b));
            assert!(matches!(refused, Err(TransformError::BoundaryUnknown)));
            let served = transform(&s.store, &request, &s.ctx(&s.b)).unwrap();
            assert_eq!(served.action, "SOFT+", "{profile:?}");
            assert!(!served_bytes(&served).contains("alpha-only note text"));
        }
    }
}

#[test]
fn the_notes_project_of_a_route_decides_and_not_its_root() {
    for (profile, folds) in [
        (SerializerProfile::OwnedLlmRunner, true),
        (SerializerProfile::Pi, false),
    ] {
        let s = Roots::new(profile, folds);
        s.pass(&s.a, DEFER);
        // The two names are compared as they stand: a directory in the project, the directory above it, its path with a
        // slash behind it and its path in capitals are other projects.
        let within = format!("{}/within", s.a);
        let above = s.dir.path().to_str().unwrap().to_string();
        let slash = format!("{}/", s.a);
        let capitals = s.a.to_uppercase();
        assert_ne!(capitals, s.a);
        for (root, project, served) in [
            (&s.b, &s.a, ALPHA_M1),
            (&s.a, &s.b, M1_PLACEHOLDER),
            (&s.a, &within, M1_PLACEHOLDER),
            (&s.a, &above, M1_PLACEHOLDER),
            (&s.a, &slash, M1_PLACEHOLDER),
            (&s.a, &capitals, M1_PLACEHOLDER),
        ] {
            let mut ctx = s.ctx(root);
            ctx.note_project_path = project;
            let deferred = s.deferred(&s.request(DEFER), &ctx);
            assert_eq!(s.m1(&deferred), served, "{profile:?}: {project}");
        }
    }
}

#[test]
fn the_note_block_of_an_m1_is_its_last_block_and_begins_at_its_own_place() {
    let cut = |m1: &str| note_block(m1).map(|(end, _)| m1_ahead_of_notes(&m1[..end]));
    let notes = "<new-notes>\n- #1: Quotes\n</new-user-profile>\n<new-notes>\n- #9: <REDACTED:token>.\n</new-notes>";
    let summaries = |date: &str| {
        format!("<new-history_segments>\n## 1-2 · {date} · Base\n\nLaid.\n</new-history_segments>")
    };
    for ahead in [
        "<new-user-profile>\n- Speaks Danish.\n</new-user-profile>",
        "<new-user-profile>\n- Writes\n<new-notes>\n- #7: on a line.\n</new-notes>\n</new-user-profile>",
        "<new-user-profile>\n- Writes\n<session-history-since>\n<new-notes>\n- #7: an m1.\n</new-user-profile>",
        "<memory-updates>\nLater entries win.\n- key: value\n</memory-updates>",
        &summaries("2026-01-02"),
        &summaries("<new-notes>\n- #7: a date"),
        &summaries("\n</b>\n<new-notes>\n- #7: a date"),
    ] {
        assert_eq!(
            cut(&since(&format!("{ahead}\n{notes}"))),
            Some(since(ahead))
        );
        assert_eq!(cut(&since(ahead)), None, "no note stands in it");
    }
    // A date that holds the end of a block and the opening line reads as the start of the notes, as a note's text would.
    let dated = since(&format!(
        "{}\n{notes}",
        summaries("\n</new-user-profile>\n<new-notes>\n- #7: x")
    ));
    let left = "<new-history_segments>\n## 1-2 · \n</new-user-profile>";
    assert_eq!(cut(&dated), Some(since(left)));
    // A text that does not begin as an m1 begins keeps nothing, a mask in it or none.
    for alone in [
        notes,
        &since(notes),
        "<new-notes>\r\n- #1: x\r\n</new-notes>\r",
        "<new-notes>\r\n- #1: x <REDACTED:token>\r\n</new-notes>\r",
    ] {
        assert_eq!(cut(alone).as_deref(), Some(M1_PLACEHOLDER));
    }
    for placeholder in [M1_PLACEHOLDER, "<REDACTED:secret>"] {
        assert_eq!(cut(placeholder), None);
    }
}

/// The notes are the last block of m1, and what stands ahead of them can hold the words of their opening line. A mask in
/// it ends what the other route is served, and takes nothing from the route that the notes are of.
#[test]
fn a_deferred_answer_keeps_what_stands_ahead_of_the_note_block() {
    let notes = "<new-notes>\n- #1: Quotes\n</b>\n<new-notes>\n- #9: whole.\n</new-notes>";
    let profile =
        "<new-user-profile>\n- Writes <new-notes>\n- #7: at a line's end.\n</new-user-profile>";
    let masked = "<new-history_segments>\n## 1-2 · <REDACTED:token> · Base\n\nLaid.\n</new-history_segments>";
    let up_to_the_mask = "<new-history_segments>\n## 1-2 · ";
    for (ahead, left) in [(profile, profile), (masked, up_to_the_mask)] {
        let s = Roots::new(SerializerProfile::OwnedLlmRunner, true);
        s.pass(&s.a, DEFER);
        let stored = since(&format!("{ahead}\n{notes}"));
        s.store_m1(&stored);
        assert_eq!(m1_bytes(&s.defer(&s.a)), stored);
        assert_eq!(m1_bytes(&s.defer(&s.b)), since(left));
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
    let (summaries, end) = m1_bytes(&rendered).split_once(ALPHA_M1).unwrap();
    let summaries = format!("{}{end}", summaries.trim_end());
    assert_eq!(m1_bytes(&s.defer(&s.a)), m1_bytes(&rendered));
    assert!(summaries.contains("S2"));
    assert_eq!(m1_bytes(&s.defer(&s.b)), summaries);

    // An older build can have frozen a value in the summary that this one masks. The other route's answer ends at the
    // mask, the notes' own route is served the mask and its notes, and the stored m1 keeps both as they were.
    let unmasked = ["password=", "hunter-two"].concat();
    s.sql(&format!(
        "UPDATE cache_state SET core_state = replace(core_state, 'S2', '{unmasked}')"
    ));
    assert!(s.stored().concat().contains(&unmasked));
    let (kept, _) = summaries.split_once("S2").unwrap();
    let up_to_the_mask = format!("{kept}password=\n</session-history-since>");
    assert_eq!(m1_bytes(&s.defer(&s.b)), up_to_the_mask);
    let masked = m1_bytes(&rendered).replace("S2", "password=<REDACTED:password>");
    assert_eq!(m1_bytes(&s.defer(&s.a)), masked);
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
/// that stand whole ahead of the mask are served, and a block of them that it cut short is served open. The first note
/// has lost its id with the opening line, so no root is served the notes. The note has a mask of its own, and quotes a
/// whole m1 or the end of another block with a note block behind it.
#[test]
fn a_note_block_that_lost_its_opening_line_to_a_mask_is_left_out_from_the_mask_on() {
    let open = ["Sets password", " = \""].concat();
    let summaries = "<new-history_segments>\n## 1-2 · Base\n\nLaid.";
    let in_profile = format!("{summaries}\n</new-history_segments>\n<new-user-profile>\n- {open}");
    let in_summaries = format!("{summaries} {open}");
    for (ahead, end) in [
        (&in_profile, "value\n</new-user-profile>"),
        (&in_summaries, "value\n</new-history_segments>"),
    ] {
        for quoted in ["<session-history-since>", "</b>", "</new-user-profile>"] {
            let s = Roots::new(SerializerProfile::OwnedLlmRunner, true);
            s.pass(&s.a, DEFER);
            s.store_m1(&since(&format!(
                "{ahead}{end}\n<new-notes>\n- #1: Says \"alpha-only note text\" and <REDACTED:token> in\n\
                 {quoted}\n<new-notes>\n- #7: an m1.\n</new-notes>"
            )));
            let stored = s.stored().concat();
            assert!(!stored.contains("- #1") && stored.contains("alpha-only note text"));
            for root in [&s.a, &s.b] {
                assert_eq!(m1_bytes(&s.defer(root)), since(ahead), "{quoted}");
            }
        }
    }
}

/// The note block that a deferred answer leaves out goes into no report of the daemon either. A child holds the test, so
/// the parent reads what the passes report: the line that the child reports last, and no word of a note.
#[test]
fn a_deferred_pass_reports_no_note() {
    const CHILD: &str = "EIDNARA_DEFERRED_NOTES_REPORT_TEST_CHILD";
    const END: &str = "end of the child's reports";
    if std::env::var_os(CHILD).is_some() {
        // The bound of the child: its parent reads until the last report below or the end of the child.
        std::thread::spawn(|| {
            std::thread::sleep(std::time::Duration::from_secs(20));
            std::process::exit(1);
        });
        for (profile, folds) in [
            (SerializerProfile::OwnedLlmRunner, true),
            (SerializerProfile::Pi, false),
        ] {
            let s = Roots::new(profile, folds);
            s.pass(&s.a, DEFER);
            assert_eq!(s.m1(&s.defer(&s.b)), M1_PLACEHOLDER, "{profile:?}");
            assert_eq!(s.m1(&s.defer(&s.a)), ALPHA_M1, "{profile:?}");
        }
        // The process stays until the parent has read this line: an exit drops what is still queued.
        reportln!("{END}");
        std::io::stdin().read_line(&mut String::new()).unwrap();
        return;
    }
    // libtest names tests without the crate segment that `module_path!` includes.
    let (_, module) = module_path!().split_once("::").unwrap();
    let name = stringify!(a_deferred_pass_reports_no_note);
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", &format!("{module}::{name}"), "--nocapture"])
        .env(CHILD, "1")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut log = std::io::BufReader::new(child.stderr.take().unwrap());
    let mut logged = String::new();
    while !logged.ends_with(&format!("{END}\n")) {
        if std::io::BufRead::read_line(&mut log, &mut logged).unwrap() == 0 {
            break;
        }
    }
    // `wait_with_output` closes the child's standard input first.
    let child = child.wait_with_output().unwrap();
    let stdout = String::from_utf8_lossy(&child.stdout);
    assert!(
        child.status.success() && stdout.contains("1 passed"),
        "{stdout}\n{logged}"
    );
    assert!(logged.ends_with(&format!("{END}\n")), "{logged}");
    assert!(!logged.contains("note text"), "{logged}");
}

/// An older build can have frozen a value that this one masks. The answers hold the mask, and a pass that commits nothing
/// leaves the stored m1. The next pass that commits stores the mask, whatever its plan.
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
        assert!(
            s.m1(&own)
                .contains("password=<REDACTED:password> note text")
        );
        assert_eq!(s.m1(&s.defer(&s.b)), M1_PLACEHOLDER);
    }
}

/// The stored m0 holds the documents and the memories of the route that folded it last. At equal memory revisions a pass
/// of another route defers by itself; with a rule in each project, a revert or a failed lineage anchor holds it back.
#[test]
fn a_deferred_pass_serves_a_route_no_frozen_m0_of_another_project_root() {
    for cause in ["equal revisions", "a revert", "a failed anchor"] {
        let memory_rows = cause != "equal revisions";
        for profile in PROFILES {
            let documents = crate::project_docs::DocumentReads::default();
            let case = format!("{profile:?}, {cause}, memory rows: {memory_rows}");
            let s = Roots::new(profile, true);
            let ctx = |root| {
                let mut ctx = s.ctx(root);
                ctx.document_reads = Some(&documents);
                if memory_rows {
                    let (read_at, id, rule) = if *root == s.a {
                        (5, "mem_a", "alpha-only rule")
                    } else {
                        (9, "mem_b", "beta-only rule")
                    };
                    ctx.project_memory = canonical_read(read_at, &[(id, "PROJECT_RULES", rule)]);
                }
                ctx
            };
            let first = transform(&s.store, &s.request(DEFER), &ctx(&s.a)).unwrap();
            assert_eq!(first.action, "HARD", "{case}");
            assert!(m0_bytes(&first).contains("alpha-only document"), "{case}");
            let holds_rule = m0_bytes(&first).contains("alpha-only rule");
            assert_eq!(holds_rule, memory_rows, "{case}");
            let captured = || crate::project_docs::take_reads(Some(&documents));
            assert!(captured().is_some(), "{case}");
            let mut request = s.request(DEFER);
            if cause == "a revert" {
                request = switched(request);
                request.messages.truncate(1);
                request.messages.push(item("u4", 2, "a new turn"));
            } else if cause == "a failed anchor" {
                let loaded = s.store.load(SESSION).unwrap();
                let mut meta = loaded.meta.clone();
                meta.descent_completed = true;
                meta.lineage_descent_materialized = true;
                s.store
                    .commit(SESSION, loaded.row_version, &loaded.core, &meta)
                    .unwrap();
            }

            // The first pass commits, so the second one finds the root of B beside that of A. At equal revisions a third one
            // composes m1, which keeps the stored m0 as a deferral does.
            for by in 1..=3 {
                let case = format!("{case}, pass {by}");
                let composes = by == 3 && !memory_rows;
                let deferred = if composes {
                    transform(&s.store, &s.request(EXECUTE), &ctx(&s.b)).unwrap()
                } else if memory_rows {
                    s.deferred(&request, &ctx(&s.b))
                } else {
                    s.defer_grown(&ctx(&s.b), by)
                };
                let plan = if composes { "SOFT" } else { "SOFT+" };
                assert_eq!(deferred.action, plan, "{case}");
                assert!(s.stored().concat().contains("alpha-only document"));
                assert_eq!(s.root_rows(), 2, "{case}");
                let (m0, served) = (m0_bytes(&deferred), served_bytes(&deferred));
                assert!(
                    !served.contains("alpha-only"),
                    "{case}: route B is served route A's project: {m0}"
                );
                assert!(m0.contains("beta-only document"), "{case}");
                assert_eq!(m0.contains("beta-only rule"), memory_rows, "{case}");
                assert!(captured().is_none(), "{case}: the read is the answer's");
            }
        }
    }
}

/// The response names the read that the served m0 shows: the pass's own where the m0 is composed for the answer, and the
/// stored record where the stored m0 is served. A seeded session that has not folded holds no m0, so it is served none.
#[test]
fn a_deferred_answer_names_the_memory_read_of_the_m0_that_it_serves() {
    for profile in PROFILES {
        let s = Roots::new(profile, true);
        let stored = s.pass(&s.a, DEFER).project_memory;
        let mut later = s.ctx(&s.a);
        later.project_memory = canonical_read(7, &[]);
        assert_ne!(later.project_memory_composition(), stored);
        let own = s.deferred(&s.request(DEFER), &later);
        assert_eq!(own.project_memory, stored, "{profile:?}");

        let read = s.ctx(&s.b).project_memory_composition();
        assert_ne!(read, stored);
        assert_eq!(s.defer(&s.b).project_memory, read, "{profile:?}");

        let loaded = s.store.load(SESSION).unwrap();
        let (mut core, mut meta) = (loaded.core.clone(), loaded.meta.clone());
        core.frozen_units.clear();
        meta.bootstrap_seed_fold_pending = true;
        meta.project_memory = None;
        s.store
            .commit(SESSION, loaded.row_version, &core, &meta)
            .unwrap();
        let mut request = switched(s.request(DEFER));
        request.messages.truncate(1);
        let seeded = s.deferred(&request, &s.ctx(&s.b));
        assert!(!seeded.messages().iter().any(|sent| sent.meta.synthetic));
        assert_eq!(seeded.project_memory, None, "{profile:?}");
    }
}

/// The route that the stored m0 is of is served its bytes, also once a second root is recorded, and with them what the
/// session itself stated. Behind the second root the m0 is composed, so an edited document shows in it at once.
#[test]
fn the_route_that_an_m0_is_of_is_served_its_bytes_with_one_root_recorded_and_with_two() {
    let ask = |common: &CanonicalMemorySnapshot, _: &Stood, _: Option<&MayJoin<'_>>| {
        let own = vec![CanonicalMemory {
            object_id: "own".to_owned(),
            category: "PROJECT_RULES".to_owned(),
            mark: String::new(),
            content: "A rule of the session.".to_owned(),
        }];
        let own = CanonicalMemorySnapshot::new(common.known_as_of(), false, own);
        CanonicalMemoryRead::Available(common.with_own(own.showing_its_rows(), 4_000.0))
    };
    for profile in PROFILES {
        for with_rules in [false, true] {
            let case = format!("{profile:?}, with rules: {with_rules}");
            let s = Roots::new(profile, true);
            // The two reads have one revision, so the pass of B defers.
            let ctx = |root| {
                let mut ctx = s.ctx(root);
                if with_rules {
                    let rule = ("mem", "PROJECT_RULES", "A rule of both.");
                    ctx.project_memory = canonical_read(5, &[rule]);
                    ctx.own_statements = Some(&ask);
                }
                ctx
            };
            let first = transform(&s.store, &s.request(DEFER), &ctx(&s.a)).unwrap();
            assert_eq!((first.action.as_str(), s.root_rows()), ("HARD", 1));
            let m0 = m0_bytes(&first);
            for rule in ["A rule of both.", "A rule of the session."] {
                assert_eq!(m0.contains(rule), with_rules, "{case}");
            }
            let document = std::path::Path::new(&s.a).join("ARCHITECTURE.md");
            let stood = std::fs::read(&document).unwrap();
            s.edit_document_of_a();
            let own = s.defer_grown(&ctx(&s.a), 1);
            assert_eq!(m0_bytes(&own), m0, "{case}");
            std::fs::write(&document, stood).unwrap();

            s.defer_grown(&ctx(&s.b), 2);
            assert_eq!(s.root_rows(), 2, "{case}");
            let own = s.defer_grown(&ctx(&s.a), 3);
            assert_eq!(m0_bytes(&own), m0, "{case}");
            s.edit_document_of_a();
            let own = s.defer_grown(&ctx(&s.a), 4);
            let edited = m0.replace("alpha-only document", "alpha-only document, edited");
            assert_eq!(m0_bytes(&own), edited, "{case}");
        }
    }
}

/// Where the store records the route's own root alone, a pass that defers composes no m0, and one over an unchanged window
/// commits nothing, for a route that names a person as well.
#[test]
fn a_session_of_one_root_is_served_its_stored_m0_and_m1_behind_an_edited_document() {
    for profile in PROFILES {
        let s = Roots::new(profile, true);
        let mut ctx = s.ctx(&s.a);
        ctx.memory_reader = Some("hers".to_owned());
        let first = transform(&s.store, &s.request(DEFER), &ctx).unwrap();
        assert!(
            !s.deferred(&s.request(DEFER), &ctx).committed,
            "{profile:?}"
        );
        s.edit_document_of_a();
        for by in 1..=3 {
            let deferred = s.defer_grown(&ctx, by);
            assert!(deferred.committed, "{profile:?}");
            assert_eq!(m0_bytes(&deferred), m0_bytes(&first), "{profile:?}");
            assert_eq!(m1_bytes(&deferred), m1_bytes(&first), "{profile:?}");
        }
        assert_eq!(s.root_rows(), 1, "{profile:?}");
    }
}

/// With no root recorded, nothing shows whose the stored m0 is, and the row that a pass records then proves nothing of it
/// until a fold: whether that pass defers, composes m1, serves the window raw, or has nothing of its own to commit on a route
/// that names a person, also where its descent cannot be taken, and whether a mark is left.
#[test]
fn a_session_with_no_recorded_root_is_served_no_stored_m0_until_a_fold() {
    let left = ["nothing", "a mark"];
    let descents = ["a malformed edge", "a parent of a newer build"];
    let firsts = [
        "SOFT+",
        "SOFT",
        "PASSTHROUGH",
        "nothing to commit",
        descents[0],
        descents[1],
    ];
    for (profile, (first, left)) in (PROFILES.into_iter())
        .flat_map(|profile| firsts.map(|first| (profile, first)))
        .flat_map(|(profile, first)| left.map(|left| (profile, (first, left))))
    {
        let case = format!("{profile:?}, first {first}, left {left}");
        let s = Roots::new(profile, true);
        let ctx = |root| {
            let mut ctx = s.ctx(root);
            let is_named = first == "nothing to commit" || descents.contains(&first);
            ctx.memory_reader = is_named.then(|| "hers".to_owned());
            ctx.now_ms += i64::from(root == s.b);
            ctx
        };
        if first == descents[1] {
            // A session with a fold takes no descent.
            s.sql("DELETE FROM history_segments");
        }
        transform(&s.store, &s.request(DEFER), &ctx(&s.a)).unwrap();
        // The mark that is left stands on the root of the pass, so that it leaves the m0 in doubt by itself.
        let b = canonical_root(&s.b).display().to_string();
        let mark = format!(
            "UPDATE OR REPLACE transform_session_roots SET project_root = '{}' || char(0) || 'x'",
            b.replace('\'', "''")
        );
        s.sql(match left {
            "a mark" => &mark,
            _ => "DELETE FROM transform_session_roots",
        });
        let holds_b_alone = |answer: &TransformResponse, plan: &str| {
            assert_eq!(answer.action, plan, "{case}");
            assert!(!served_bytes(answer).contains("alpha-only"), "{case}");
            let m0 = m0_bytes(answer);
            assert!(m0.contains("beta-only document"), "{case}");
        };
        let mut request = s.request(if first == "SOFT" { EXECUTE } else { DEFER });
        if first == "PASSTHROUGH" {
            request = switched(request);
            request.messages.truncate(1);
            request.messages[0] = item("u9", 1, "behind a revert").into();
        } else if first == "SOFT+" {
            let grown = item("u4", 4, "a later prompt");
            request.messages.push(grown);
        } else if descents.contains(&first) {
            let (core, meta) = (CoreState::empty(), ModuleMeta::default());
            s.store.commit("prior", None, &core, &meta).unwrap();
            request = switched(request);
            request.messages[0] = item("s", 1, CONTINUATION_SUMMARY_PREFIX).into();
            request.compaction_observed = true;
            request.descent_edge_id = u64::from(first == descents[1]);
        }
        let answer = transform(&s.store, &request, &ctx(&s.b)).unwrap();
        let is_descent = descents.contains(&first);
        assert_eq!(answer.committed, !is_descent, "{case}");
        match first {
            _ if is_descent => {
                assert_eq!(answer.action, "PASSTHROUGH", "{case}");
                // As the handler does behind an answer that committed nothing.
                let marks = s.store.mark_transform_session_root(SESSION, &b, "x", 2);
                assert!(marks.unwrap(), "{case}");
            }
            "PASSTHROUGH" => assert_eq!(answer.action, first, "{case}"),
            "SOFT" => holds_b_alone(&answer, "SOFT"),
            _ => holds_b_alone(&answer, "SOFT+"),
        }
        assert_eq!(s.root_rows(), 1, "{case}");
        let stored = s.store.load(SESSION).unwrap();
        let committed_at = if is_descent { 1 } else { 2 };
        assert_eq!(
            stored.meta.last_committed_pass_at_ms, committed_at,
            "{case}"
        );
        let inventories =
            (stored.core.frozen_units.iter()).filter(|unit| unit.key == M0_INVENTORY_KEY);
        assert_eq!(inventories.count(), 1, "{case}");

        for by in 2..=3 {
            holds_b_alone(&s.defer_grown(&ctx(&s.b), by), "SOFT+");
        }
        let mut request = s.request(DEFER);
        request.render_config = "another".to_owned();
        let fold = transform(&s.store, &request, &ctx(&s.b)).unwrap();
        assert_eq!(fold.action, "HARD", "{case}");
        let document = std::path::Path::new(&s.b).join("ARCHITECTURE.md");
        std::fs::write(document, "beta-only document, edited").unwrap();
        let kept = s.deferred(&request, &ctx(&s.b));
        assert_eq!(m0_bytes(&kept), m0_bytes(&fold), "{case}");
    }
}

/// An m0 of a build that froze no inventory beside it can be of a root whose row is gone, while the row of a later route stands
/// alone. The first pass behind the update makes it anew for its own root, and the next one commits nothing. A pass that must
/// defer that composes an m0 for its answer, without the summaries and the profile of the stored m1. An inventory that cannot
/// be read is as none.
#[test]
fn an_m0_without_an_inventory_is_served_to_no_root_and_made_anew_once() {
    for (profile, left) in PROFILES
        .into_iter()
        .flat_map(|p| [(p, None), (p, Some("{}"))])
    {
        let case = format!("{profile:?}, left {left:?}");
        let s = Roots::new(profile, true);
        s.pass(&s.a, DEFER);
        s.defer_grown(&s.ctx(&s.b), 1);
        let pruned = format!(
            "DELETE FROM transform_session_roots WHERE project_root = '{}'",
            s.a.replace('\'', "''")
        );
        s.sql(&pruned);
        let loaded = s.store.load(SESSION).unwrap();
        let mut core = loaded.core.clone();
        core.frozen_units.retain_mut(|unit| match unit.key.as_str() {
            M0_INVENTORY_KEY => {
                unit.frozen_payload = left.unwrap_or_default().to_owned();
                left.is_some()
            }
            "m1" => {
                unit.frozen_payload = "<session-history-since>\n<new-user-profile>\n- Speaks Danish.\n</new-user-profile>\n</session-history-since>".to_owned();
                true
            }
            _ => true,
        });
        (s.store
            .commit(SESSION, loaded.row_version, &core, &loaded.meta))
        .unwrap();

        let mut request = switched(s.request(DEFER));
        request.messages.truncate(1);
        let deferred = s.deferred(&request, &s.ctx(&s.b));
        let holds_b_alone = |answer: &TransformResponse| {
            let bytes = served_bytes(answer);
            assert!(bytes.contains("beta-only document"), "{case}");
            for text in ["alpha-only", "Speaks Danish"] {
                assert!(!bytes.contains(text), "{case}: {text}");
            }
        };
        holds_b_alone(&deferred);

        let anew = s.pass(&s.b, DEFER);
        let reason = anew.materialize_reason.as_deref();
        assert_eq!(
            (&*anew.action, reason),
            ("HARD", Some("project_memory_epoch")),
            "{case}"
        );
        holds_b_alone(&anew);
        let document = std::path::Path::new(&s.b).join("ARCHITECTURE.md");
        std::fs::write(document, "beta-only document, edited").unwrap();
        let next = s.deferred(&s.request(DEFER), &s.ctx(&s.b));
        assert!(!next.committed, "{case}");
        assert_eq!(m0_bytes(&next), m0_bytes(&anew), "{case}");
    }
}

/// A fold of a route whose path was turned to B's root since its bind stores the memory of the pinned root beside B's row
/// alone. A pass of a route that is bound to B is served none of that memory.
#[test]
fn an_m0_that_was_folded_through_a_turned_path_proves_nothing_for_the_root_it_was_turned_to() {
    for profile in PROFILES {
        let case = format!("{profile:?}");
        let s = Roots::new(profile, true);
        let read = |rule| canonical_read(5, &[("mem", "PROJECT_RULES", rule)]);
        let mut turned = s.ctx(&s.b);
        turned.root_moved = true;
        turned.memory_project = "the-digest-of-alpha";
        turned.project_memory = read("alpha-only rule");
        let fold = transform(&s.store, &s.request(DEFER), &turned).unwrap();
        assert_eq!((&*fold.action, s.root_rows()), ("HARD", 1), "{case}");
        assert!(m0_bytes(&fold).contains("alpha-only rule"), "{case}");

        let mut ctx = s.ctx(&s.b);
        ctx.memory_project = "the-digest-of-beta";
        ctx.project_memory = read("beta-only rule");
        let mut request = switched(s.request(DEFER));
        request.messages.truncate(1);
        let deferred = s.deferred(&request, &ctx);
        let held = ["alpha-only rule", "beta-only rule"];
        let held = held.map(|rule| m0_bytes(&deferred).contains(rule));
        assert_eq!(held, [false, true], "{case}");
    }
}

/// A commit over the session as it was loaded conflicts where the session was deleted and made anew at another root by then,
/// also under the same version, and the pass begins anew. A reset ahead of an answer that commits nothing does the same.
#[test]
fn a_pass_over_a_session_that_was_made_anew_or_reset_meanwhile_begins_anew() {
    for remakes in [true, false] {
        let session = format!("begins-anew-{remakes}");
        let s = Roots::new(SerializerProfile::Pi, true);
        let (a, b) = (s.ctx(&s.a), s.ctx(&s.b));
        let mut request = s.request(DEFER);
        request.session_id = session.clone();
        let Roots { store, .. } = &s;
        let folds = [comp(1, 1, 1, "u1", "S1"), comp(2, 2, 2, "u2", "S2")];
        store.replace_history_segments(&session, &folds).unwrap();
        transform(store, &request, &a).unwrap();
        let store = Arc::new(s.store);
        let (beside, root, id) = (Arc::clone(&store), canonical_root(&s.b), session.clone());
        let hook = move || {
            let store = &beside;
            let loaded = store.load(&id).unwrap();
            if !remakes {
                (store.reset_session_for_recomp(&id, loaded.row_version)).unwrap();
                return;
            }
            store.delete_session(&id, "git:proj").unwrap();
            let (core, meta) = (CoreState::empty(), ModuleMeta::default());
            while store.load(&id).unwrap().row_version != loaded.row_version {
                let expected = store.load(&id).unwrap().row_version;
                let commit = TransformCommit {
                    expected,
                    core: &core,
                    meta: &meta,
                    consumed_drop_ids: &[],
                    first_applied_command_ids: &[],
                    history_segment_max_seq: None,
                    project_root: root.to_str(),
                    first_divergence: None,
                    pass: None,
                    overlays: TransformOverlayBatch::default(),
                };
                store.commit_transform(&id, commit).unwrap();
            }
        };
        let at = if remakes { "" } else { "fold_compose:" };
        install_transform_attempt_hook(&format!("{at}{session}"), hook);
        if remakes {
            let grown = item("u4", 4, "a later prompt");
            request.messages.push(grown);
        }
        // The window was cut at a boundary that is gone, so the plugin is asked for its whole array and sends that.
        let refused = transform(&store, &request, &b);
        assert!(matches!(refused, Err(TransformError::BoundaryUnknown)));
        let answer = transform(&store, &request, &b).unwrap();
        assert_eq!(answer.action, "HARD", "remakes {remakes}");
        let prompts = served_bytes(&answer).matches("live prompt").count();
        assert_eq!(prompts, 3, "remakes {remakes}");
        let stored = format!("{:?}", store.load(&session).unwrap().core);
        assert!(!stored.contains("alpha-only"), "remakes {remakes}");
    }
}

/// The commit stores the root that the run was given, and resolves it no second time: a link that took the place of that
/// directory meanwhile names another project.
#[cfg(unix)]
#[test]
fn a_root_that_gave_way_to_a_link_behind_the_composition_is_recorded_by_its_own_name() {
    const REPLACED: &str = "a-root-replaced-by-a-link";
    let s = Roots::new(SerializerProfile::Pi, true);
    let [a, b] = [&s.a, &s.b].map(canonical_root);
    let mut request = s.request(DEFER);
    request.session_id = REPLACED.to_owned();
    let (at, to) = (a.clone(), b.clone());
    install_transform_attempt_hook(REPLACED, move || {
        std::fs::rename(&at, at.with_extension("moved")).unwrap();
        std::os::unix::fs::symlink(&to, &at).unwrap();
    });
    let fold = transform(&s.store, &request, &s.ctx(a.to_str().unwrap())).unwrap();
    assert!(m0_bytes(&fold).contains("alpha-only document"));
    let stored = s.store.load_transform_snapshot(REPLACED, &[], &[]).unwrap();
    assert_eq!(stored.root_rows, [a.to_str().unwrap()]);
    let deferred = transform(&s.store, &request, &s.ctx(b.to_str().unwrap())).unwrap();
    assert_eq!(deferred.action, "SOFT+");
    assert!(m0_bytes(&deferred).contains("beta-only document"));
    assert!(!served_bytes(&deferred).contains("alpha-only"));
}

/// Where no summary stands, the answer takes up nothing that the session stated, as a fold does not, and asks for none.
#[test]
fn an_answer_without_a_summary_asks_for_no_statement_of_the_session() {
    let s = Roots::new(SerializerProfile::Pi, true);
    let ask = |common: &CanonicalMemorySnapshot, _: &Stood, joins: Option<&MayJoin<'_>>| {
        assert!(joins.is_none(), "the project's decisions are walked");
        CanonicalMemoryRead::Available(common.clone())
    };
    let mut request = s.request(DEFER);
    request.session_id = "no-summary".to_owned();
    for root in [&s.a, &s.b] {
        let mut ctx = s.ctx(root);
        ctx.own_statements = Some(&ask);
        let answer = transform(&s.store, &request, &ctx).unwrap();
        assert_eq!(answer.project_memory, ctx.project_memory_composition());
    }
}

/// While the route's memory is on and injected, the answer keeps the stored m1, and the m0 beside it holds the summaries up to the
/// stored fold and no later one. With memory off for both roots, or with no m1 stored, m0 holds each summary and m1 none.
/// Memory that is off is in no answer, also where the pass has a read. An m1 that the pass composes holds no memory, so it
/// stays with memory off too, and m0 takes up the system message that the summary of it covers.
#[test]
fn a_deferred_answer_of_another_root_holds_each_summary_once() {
    // Whether memory is on, whether an m1 is stored, and whether the pass of B composes m1 itself.
    let cases = [
        (true, true, false),
        (false, true, false),
        (true, false, false),
        (true, true, true),
        (false, true, true),
    ];
    for (profile, (memory, has_m1, composes), is_enabled) in PROFILES
        .into_iter()
        .flat_map(|profile| cases.map(|case| (profile, case, case.0)))
        .chain(PROFILES.map(|profile| (profile, cases[1], true)))
    {
        let case = format!(
            "{profile:?}, memory {memory}, m1 {has_m1}, composes {composes}, enabled {is_enabled}"
        );
        let s = Roots::new(profile, true);
        let covers_system = profile != SerializerProfile::ClaudeCodeAnthropic;
        let pass = |root, tokens| {
            let mut ctx = s.ctx(root);
            // The switch of memory itself, or that of its injection alone.
            ctx.memory_enabled = is_enabled;
            ctx.memory_auto_inject = memory;
            ctx.project_memory = canonical_read(5, &[("mem", "PROJECT_RULES", "A rule of both.")]);
            let mut request = s.request(tokens);
            // Under the profile of Claude Code a system message that is covered calls for a fold.
            if covers_system {
                request.messages[1] = system_item("u2", 2, "Paint it blue.").into();
            }
            transform(&s.store, &request, &ctx).unwrap()
        };
        let summaries = ["Laid the base.", "Built the walls."];
        let first = comp(1, 1, 1, "u1", summaries[0]);
        s.store.replace_history_segments(SESSION, &[first]).unwrap();
        pass(&s.a, DEFER);
        let later = comp(2, 2, 2, "u2", summaries[1]);
        s.store.append_history_segments(SESSION, &[later]).unwrap();
        let rendered = pass(if composes { &s.b } else { &s.a }, EXECUTE);
        assert_eq!(rendered.action, "SOFT", "{case}");
        assert!(m1_bytes(&rendered).contains(summaries[1]), "{case}");
        if !has_m1 {
            // A store that lost its m1 rebuilds both units, so a failed anchor holds the pass back.
            let loaded = s.store.load(SESSION).unwrap();
            let (mut core, mut meta) = (loaded.core.clone(), loaded.meta.clone());
            core.frozen_units.retain(|unit| unit.key != "m1");
            meta.descent_completed = true;
            meta.lineage_descent_materialized = true;
            s.store
                .commit(SESSION, loaded.row_version, &core, &meta)
                .unwrap();
        }

        let answer = if composes {
            rendered
        } else {
            let deferred = pass(&s.b, DEFER);
            assert_eq!(deferred.action, "SOFT+", "{case}");
            deferred
        };
        assert!(m0_bytes(&answer).contains("beta-only document"), "{case}");
        let served = served_bytes(&answer);
        assert_eq!(served.contains("A rule of both."), memory, "{case}");
        assert_eq!(answer.project_memory.is_some(), memory, "{case}");
        if has_m1 {
            let in_m1 = summaries.map(|summary| m1_bytes(&answer).contains(summary));
            assert_eq!(in_m1, [false, memory || composes], "{case}");
        }
        let told = served.matches("Paint it blue.").count();
        assert_eq!(told, usize::from(covers_system), "{case}");
        for summary in summaries {
            assert_eq!(served.matches(summary).count(), 1, "{case}: {summary}");
        }
    }
}

/// With the roots unreadable nothing shows whose the stored m0 is, so a pass that defers fails and serves none.
#[test]
fn a_failed_read_of_the_roots_fails_the_deferred_pass() {
    for profile in PROFILES {
        let s = Roots::new(profile, true);
        s.pass(&s.a, DEFER);
        rusqlite::Connection::open(s.dir.path().join("store.db"))
            .unwrap()
            .execute_batch("ALTER TABLE transform_session_roots RENAME TO unreadable")
            .unwrap();
        let answer = transform(&s.store, &s.request(DEFER), &s.ctx(&s.b));
        assert!(
            matches!(answer, Err(TransformError::Store(_))),
            "{profile:?}"
        );
    }
}

/// The roots are those that the store held with the m0 of the pass. Here the session is deleted behind the load and made anew
/// at B, which leaves B's row alone. Rejects a read of the roots behind that load.
#[test]
fn a_session_made_anew_at_another_root_behind_the_load_proves_no_loaded_m0() {
    const REMADE: &str = "made-anew-behind-the-load";
    let s = Roots::new(SerializerProfile::Pi, true);
    let mut request = s.request(DEFER);
    request.session_id = REMADE.to_owned();
    let first = transform(&s.store, &request, &s.ctx(&s.a)).unwrap();
    assert!(m0_bytes(&first).contains("alpha-only document"));
    let (path, b) = (s.dir.path().join("store.db"), canonical_root(&s.b));
    install_transform_attempt_hook(&format!("fold_compose:{REMADE}"), move || {
        let remade = "UPDATE transform_session_roots SET project_root = ?1 WHERE session_id = ?2";
        let store = rusqlite::Connection::open(&path).unwrap();
        let rows = store.execute(remade, rusqlite::params![b.to_str(), REMADE]);
        assert_eq!(rows.unwrap(), 1);
    });
    let deferred = transform(&s.store, &request, &s.ctx(&s.b)).unwrap();
    assert_eq!(deferred.action, "SOFT+");
    assert!(m0_bytes(&deferred).contains("beta-only document"));
    assert!(!served_bytes(&deferred).contains("alpha-only"));
}

/// The memory of a route is that of the root that its bind pinned. Where its path names A's root by now, the sole row of
/// the session is that path's, and the answer holds the route's own rule and none of A's.
#[test]
fn a_route_whose_path_was_turned_to_the_root_of_the_m0_is_served_its_own_memory() {
    for profile in PROFILES {
        let s = Roots::new(profile, true);
        let read = |rule| canonical_read(5, &[("mem", "PROJECT_RULES", rule)]);
        let mut ctx = s.ctx(&s.a);
        ctx.project_memory = read("alpha-only rule");
        let first = transform(&s.store, &s.request(DEFER), &ctx).unwrap();
        assert!(m0_bytes(&first).contains("alpha-only rule"), "{profile:?}");
        ctx.project_memory = read("beta-only rule");
        ctx.root_moved = true;
        let mut request = switched(s.request(DEFER));
        request.messages.truncate(1);
        let deferred = s.deferred(&request, &ctx);
        let held = ["alpha-only rule", "beta-only rule"];
        let held = held.map(|rule| m0_bytes(&deferred).contains(rule));
        assert_eq!(held, [false, true], "{profile:?}");
    }
}

/// The block of the answer is that of a fold: it takes up what the session stated in a message that the history covers, and
/// leaves it out where the message is served live, or where m0 has no room for it. The response names the read with it.
#[test]
fn a_deferred_answer_of_another_root_takes_up_what_the_session_stated_under_its_history() {
    for (profile, is_long) in PROFILES.into_iter().flat_map(|p| [(p, false), (p, true)]) {
        let case = format!("{profile:?}, long: {is_long}");
        let s = Roots::new(profile, true);
        let long = ".".repeat(if is_long { 64 * 1024 } else { 1 });
        let ask = |common: &CanonicalMemorySnapshot, stood: &Stood, joins: Option<&MayJoin<'_>>| {
            let said = [("covered", "u1"), ("live", "u3")].into_iter();
            let said = said.filter(|(id, message)| {
                let stands = stood.ids.iter().any(|own| own == id);
                joins.map_or(stands, |joins| joins(stands, message))
            });
            let own = said.map(|(id, _)| CanonicalMemory {
                object_id: id.to_owned(),
                category: "PROJECT_RULES".to_owned(),
                mark: String::new(),
                content: format!("Said where it is {id}{long}"),
            });
            let own = CanonicalMemorySnapshot::new(common.known_as_of(), false, own.collect());
            CanonicalMemoryRead::Available(common.with_own(own.showing_its_rows(), 1e9))
        };
        // Three lines of the greatest length leave no room for a fourth.
        let common = ["one", "two", "three"].map(|id| (id, "PROJECT_RULES", long.as_str()));
        let common = canonical_read(5, &common);
        let mut ctx = s.ctx(&s.a);
        ctx.project_memory = common.clone();
        transform(&s.store, &s.request(DEFER), &ctx).unwrap();
        let mut ctx = s.ctx(&s.b);
        ctx.project_memory = common;
        ctx.memory_project = "the-digest-of-beta";
        ctx.own_statements = Some(&ask);
        let deferred = s.deferred(&s.request(DEFER), &ctx);
        let m0 = m0_bytes(&deferred);
        assert_eq!(m0.contains("Said where it is covered."), !is_long, "{case}");
        assert!(!m0.contains("Said where it is live"), "{case}");
        let rows = |read: Option<ProjectMemoryComposition>| read.unwrap().revision();
        let is_common = rows(deferred.project_memory) == rows(ctx.project_memory_composition());
        assert_eq!(is_common, is_long, "{case}");
    }
}

/// A read that is withheld belongs to the answer whose m0 is composed without it: the stored verdict stays that of the
/// stored m0.
#[test]
fn a_withheld_read_of_another_root_leaves_the_stored_verdict() {
    use crate::kernel_routes::{KernelOutcome, UnavailableReason};
    for profile in PROFILES {
        let s = Roots::new(profile, true);
        let withheld = |root, reason| {
            let mut ctx = s.ctx(root);
            let outcome = KernelOutcome::unavailable(reason);
            ctx.project_memory = Some(CanonicalMemoryRead::Withheld(outcome));
            ctx
        };
        let starting = withheld(&s.a, UnavailableReason::StoreStarting);
        transform(&s.store, &s.request(DEFER), &starting).unwrap();
        let busy = withheld(&s.b, UnavailableReason::StoreBusy);
        let deferred = s.deferred(&s.request(DEFER), &busy);
        assert_eq!(deferred.project_memory, busy.project_memory_composition());
        assert_ne!(
            deferred.project_memory,
            starting.project_memory_composition()
        );
    }
}

/// A pass of another principal at another root serves no memory and names none, as at one root, and so does each later pass of
/// either route until a pass rebuilds m0. What it stores is the m0 without the first one's block.
#[test]
fn a_deferred_answer_of_another_reader_at_another_root_holds_no_memory_until_a_fold() {
    for profile in PROFILES {
        let s = Roots::new(profile, true);
        let read_by = |root, reader: &str, rule| {
            let mut ctx = s.ctx(root);
            ctx.memory_reader = Some(reader.to_owned());
            ctx.project_memory = canonical_read(5, &[(reader, "PROJECT_RULES", rule)]);
            ctx
        };
        let hers = read_by(&s.a, "principal:hers", "alpha-only rule");
        let first = transform(&s.store, &s.request(DEFER), &hers).unwrap();
        assert!(m0_bytes(&first).contains("alpha-only rule"), "{profile:?}");
        let mut request = switched(s.request(DEFER));
        request.messages.truncate(1);
        let his = read_by(&s.b, "principal:his", "beta-only rule");
        let deferred = transform(&s.store, &request, &his).unwrap();
        assert_eq!((&*deferred.action, deferred.committed), ("SOFT+", true));
        assert!(m0_bytes(&deferred).contains("beta-only document"));
        assert!(!served_bytes(&deferred).contains("alpha-only"));
        let holds_none = |answer: &TransformResponse| {
            assert!(!served_bytes(answer).contains("only rule"), "{profile:?}");
            assert_eq!(answer.project_memory, None, "{profile:?}");
        };
        holds_none(&deferred);
        let stored = s.stored().concat();
        assert!(stored.contains("alpha-only document") && !stored.contains("only rule"));
        let record = s.store.load(SESSION).unwrap().meta.project_memory;
        assert_eq!(record, None, "{profile:?}: it went with the block");
        for (ctx, document) in [(&hers, "alpha-only document"), (&his, "beta-only document")] {
            let later = transform(&s.store, &request, ctx).unwrap();
            assert!(m0_bytes(&later).contains(document), "{profile:?}");
            holds_none(&later);
        }
        let fold = transform(&s.store, &s.request(EXECUTE), &his).unwrap();
        assert_eq!(fold.project_memory, his.project_memory_composition());
        assert!(m0_bytes(&fold).contains("beta-only rule"), "{profile:?}");
    }
}
