//! A pass that defers serves the notes of the stored m1 only where the session has recorded note
//! deliveries and each of them is of the route's own notes project, and it changes none of them.

use memory_store::MemoryStore;

use super::tests::{
    canonical_read, comp, item, m0_bytes, m1_bytes, pctx, req, served_bytes, store, switched,
    with_usage,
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
            .map(|unit| format!("{unit:?}"));
        let mut stored = rows("SELECT * FROM note_deliveries ORDER BY delivery_id");
        stored.extend(rows("SELECT * FROM notes ORDER BY id"));
        stored.extend(units);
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
            // The stored m0 is A's. With memory off the pass composes one, which holds the route's own document.
            let composed = m0_bytes(&deferred).contains("beta-only document");
            assert_eq!(composed, !memory && *root == s.b, "{profile:?}");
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
