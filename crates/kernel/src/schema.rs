//! Installation requires an empty, unstamped database and runs in one
//! immediate transaction. Component order fixes the component-name list; the
//! persisted digest orders schema objects by type and name.

use crate::sqlite_runtime::{DIRECT_FORMAT_EPOCH, compute_marker_digest};
use rusqlite::{Connection, TransactionBehavior, params};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

// A macro, not a `const`, because the `domains` DDL needs the value as a literal.
// One definition keeps the schema digest moving with any edit to it.
macro_rules! operator_redaction_placeholder {
    () => {
        "[redacted:operator]"
    };
}
pub(super) use operator_redaction_placeholder;

pub use crate::sqlite_runtime::KERNEL_APPLICATION_ID;
pub const KERNEL_FORMAT_EPOCH: i64 = DIRECT_FORMAT_EPOCH;
pub const KERNEL_SCHEMA_COMPONENT_NAMES: &[&str] = &component_names();

const COMPONENTS: &[(&str, &str)] = &[
    (
        "commit_log",
        r#"CREATE TABLE commit_log(commit_seq INTEGER PRIMARY KEY AUTOINCREMENT,transaction_id TEXT NOT NULL UNIQUE,writer_epoch INTEGER NOT NULL,producer TEXT NOT NULL,operation_key TEXT NOT NULL,request_digest TEXT NOT NULL,recorded_at INTEGER NOT NULL,actor TEXT NOT NULL,cause TEXT NOT NULL) STRICT; CREATE UNIQUE INDEX idx_commit_operation ON commit_log(producer,operation_key); CREATE TRIGGER commit_log_no_update BEFORE UPDATE ON commit_log BEGIN SELECT RAISE(ABORT,'commit_log is append-only'); END; CREATE TRIGGER commit_log_no_delete BEFORE DELETE ON commit_log BEGIN SELECT RAISE(ABORT,'commit_log is append-only'); END;"#,
    ),
    (
        "change_event",
        r#"CREATE TABLE change_event(commit_seq INTEGER NOT NULL REFERENCES commit_log(commit_seq) ON DELETE RESTRICT,ordinal INTEGER NOT NULL,object_id TEXT NOT NULL,change_kind TEXT NOT NULL,source_span_id TEXT,idempotency_key TEXT NOT NULL,payload BLOB,PRIMARY KEY(commit_seq,ordinal)) STRICT; CREATE INDEX idx_change_event_object_known_as_of ON change_event(object_id,commit_seq,ordinal); CREATE INDEX idx_change_event_operation ON change_event(idempotency_key,commit_seq,ordinal); CREATE TRIGGER change_event_identity_immutable BEFORE UPDATE OF commit_seq,ordinal,object_id,change_kind,idempotency_key ON change_event BEGIN SELECT RAISE(ABORT,'change_event identity is immutable'); END; CREATE TRIGGER change_event_no_delete BEFORE DELETE ON change_event BEGIN SELECT RAISE(ABORT,'change_event is append-only'); END;"#,
    ),
    (
        "outbox",
        r#"CREATE TABLE outbox(outbox_position INTEGER PRIMARY KEY AUTOINCREMENT,commit_seq INTEGER NOT NULL REFERENCES commit_log(commit_seq) ON DELETE RESTRICT,ordinal INTEGER NOT NULL,object_id TEXT NOT NULL,object_kind TEXT NOT NULL,source_kind TEXT NOT NULL,source_id TEXT NOT NULL,source_revision INTEGER NOT NULL,sensitivity_class TEXT NOT NULL,payload BLOB NOT NULL,created_at INTEGER NOT NULL,published_at INTEGER,UNIQUE(commit_seq,ordinal)) STRICT; CREATE INDEX idx_outbox_poll ON outbox(published_at,outbox_position); CREATE INDEX idx_outbox_prune ON outbox(published_at,created_at,outbox_position);"#,
    ),
    (
        "outbox_publication",
        r#"CREATE TABLE outbox_publication(id INTEGER PRIMARY KEY CHECK(id=0),published_through_position INTEGER NOT NULL CHECK(published_through_position>=0),published_at INTEGER NOT NULL CHECK(published_at>=0)) STRICT;"#,
    ),
    (
        "operation_receipts",
        r#"CREATE TABLE operation_receipts(receipt_id TEXT PRIMARY KEY,producer TEXT NOT NULL,operation_key TEXT NOT NULL,request_digest TEXT NOT NULL,commit_seq INTEGER REFERENCES commit_log(commit_seq) ON DELETE RESTRICT,result_payload BLOB NOT NULL,created_at INTEGER NOT NULL,UNIQUE(producer,operation_key)) STRICT; CREATE INDEX idx_receipts_commit_fk ON operation_receipts(commit_seq); CREATE TRIGGER operation_receipts_identity_immutable BEFORE UPDATE OF receipt_id,producer,operation_key,request_digest,commit_seq ON operation_receipts BEGIN SELECT RAISE(ABORT,'operation_receipts identity is immutable'); END; CREATE TRIGGER operation_receipts_no_delete BEFORE DELETE ON operation_receipts BEGIN SELECT RAISE(ABORT,'operation_receipts survive for the database incarnation'); END;"#,
    ),
    (
        "durable_text_redactions",
        r#"CREATE TABLE durable_text_redactions(owner_kind TEXT NOT NULL,owner_id TEXT NOT NULL,field_name TEXT NOT NULL,detection_ordinal INTEGER NOT NULL,detector_id TEXT NOT NULL,secret_type TEXT NOT NULL,source_utf8_offset INTEGER NOT NULL,source_utf8_length INTEGER NOT NULL,commit_seq INTEGER REFERENCES commit_log(commit_seq) ON DELETE RESTRICT,PRIMARY KEY(owner_kind,owner_id,field_name,detection_ordinal)) STRICT; CREATE INDEX idx_text_redactions_commit_fk ON durable_text_redactions(commit_seq);"#,
    ),
    (
        "alignment_projection_state",
        r#"CREATE TABLE alignment_projection_state(singleton INTEGER PRIMARY KEY CHECK(singleton=1),built_through_commit_seq INTEGER NOT NULL REFERENCES commit_log(commit_seq) ON DELETE RESTRICT) STRICT;"#,
    ),
    (
        "writer_fence",
        r#"CREATE TABLE writer_fence(id INTEGER PRIMARY KEY CHECK(id=0),writer_epoch INTEGER NOT NULL DEFAULT -1 CHECK(writer_epoch>=-1)) STRICT; CREATE TRIGGER writer_fence_no_delete BEFORE DELETE ON writer_fence BEGIN SELECT RAISE(ABORT,'writer_fence is a declared singleton'); END;"#,
    ),
    (
        "outbox_consumers",
        r#"CREATE TABLE outbox_consumers(consumer_id TEXT PRIMARY KEY,checkpoint_commit_seq INTEGER NOT NULL DEFAULT 0 CHECK(checkpoint_commit_seq>=0),updated_at INTEGER NOT NULL) STRICT; CREATE INDEX idx_consumers_checkpoint ON outbox_consumers(checkpoint_commit_seq,consumer_id); CREATE TRIGGER outbox_consumers_checkpoint_monotonic BEFORE UPDATE OF checkpoint_commit_seq ON outbox_consumers WHEN NEW.checkpoint_commit_seq<OLD.checkpoint_commit_seq BEGIN SELECT RAISE(ABORT,'checkpoint_commit_seq must not move backward'); END;"#,
    ),
    (
        "deletion_backfill_barriers",
        r#"CREATE TABLE deletion_backfill_barriers(barrier_id TEXT PRIMARY KEY,artifact_digest TEXT NOT NULL,artifact_reference TEXT NOT NULL,delete_commit_seq INTEGER NOT NULL REFERENCES commit_log(commit_seq) ON DELETE RESTRICT,created_at INTEGER NOT NULL,completed_at INTEGER) STRICT; CREATE UNIQUE INDEX idx_deletion_barriers_open ON deletion_backfill_barriers(artifact_digest) WHERE completed_at IS NULL; CREATE INDEX idx_deletion_barriers_commit ON deletion_backfill_barriers(delete_commit_seq,barrier_id); CREATE INDEX idx_deletion_barriers_incomplete ON deletion_backfill_barriers(completed_at,barrier_id); CREATE TRIGGER deletion_backfill_barriers_reference_matches_tombstone BEFORE INSERT ON deletion_backfill_barriers WHEN EXISTS(SELECT 1 FROM artifact_purge_tombstones t WHERE t.artifact_digest=NEW.artifact_digest AND t.artifact_reference IS NOT NEW.artifact_reference) BEGIN SELECT RAISE(ABORT,'a barrier for a tombstoned digest must use the tombstone reference'); END; CREATE TRIGGER deletion_backfill_barriers_identity_immutable BEFORE UPDATE ON deletion_backfill_barriers WHEN NEW.barrier_id IS NOT OLD.barrier_id OR NEW.artifact_digest IS NOT OLD.artifact_digest OR NEW.artifact_reference IS NOT OLD.artifact_reference BEGIN SELECT RAISE(ABORT,'deletion barrier identity is immutable'); END; CREATE TRIGGER deletion_backfill_barriers_close_once BEFORE UPDATE ON deletion_backfill_barriers WHEN OLD.completed_at IS NOT NULL AND NEW.completed_at IS NOT OLD.completed_at BEGIN SELECT RAISE(ABORT,'a completed deletion barrier cannot reopen'); END;"#,
    ),
    (
        "deletion_backfill_barrier_consumers",
        r#"CREATE TABLE deletion_backfill_barrier_consumers(barrier_id TEXT NOT NULL REFERENCES deletion_backfill_barriers(barrier_id) ON DELETE RESTRICT,consumer_id TEXT NOT NULL,required_checkpoint_commit_seq INTEGER NOT NULL CHECK(required_checkpoint_commit_seq>=0),acknowledged_at INTEGER,PRIMARY KEY(barrier_id,consumer_id)) STRICT; CREATE INDEX idx_deletion_barrier_consumers_checkpoint ON deletion_backfill_barrier_consumers(consumer_id,required_checkpoint_commit_seq,barrier_id); CREATE TRIGGER deletion_barrier_consumers_requirement_immutable BEFORE UPDATE ON deletion_backfill_barrier_consumers WHEN NEW.barrier_id IS NOT OLD.barrier_id OR NEW.consumer_id IS NOT OLD.consumer_id OR NEW.required_checkpoint_commit_seq IS NOT OLD.required_checkpoint_commit_seq BEGIN SELECT RAISE(ABORT,'barrier consumer requirements are immutable'); END;"#,
    ),
    (
        "consumer_abandonments",
        r#"CREATE TABLE consumer_abandonments(abandonment_id TEXT PRIMARY KEY,consumer_id TEXT NOT NULL,barrier_id TEXT REFERENCES deletion_backfill_barriers(barrier_id) ON DELETE RESTRICT,operator_id TEXT NOT NULL,last_checkpoint_commit_seq INTEGER NOT NULL CHECK(last_checkpoint_commit_seq>=0),reason TEXT NOT NULL,commit_seq INTEGER NOT NULL REFERENCES commit_log(commit_seq) ON DELETE RESTRICT,abandoned_at INTEGER NOT NULL) STRICT; CREATE INDEX idx_abandonments_consumer ON consumer_abandonments(consumer_id,abandoned_at); CREATE INDEX idx_abandonments_barrier_fk ON consumer_abandonments(barrier_id,consumer_id); CREATE INDEX idx_abandonments_commit_fk ON consumer_abandonments(commit_seq); CREATE TRIGGER consumer_abandonments_identity_immutable BEFORE UPDATE OF abandonment_id,consumer_id,barrier_id,operator_id,last_checkpoint_commit_seq,commit_seq,abandoned_at ON consumer_abandonments BEGIN SELECT RAISE(ABORT,'consumer_abandonments identity is immutable'); END; CREATE TRIGGER consumer_abandonments_no_delete BEFORE DELETE ON consumer_abandonments BEGIN SELECT RAISE(ABORT,'consumer_abandonments are retained audit facts'); END;"#,
    ),
    (
        "capture_pins",
        r#"CREATE TABLE capture_pins(capture_pin_id TEXT PRIMARY KEY,pin_kind TEXT NOT NULL,owner_id TEXT NOT NULL,commit_seq INTEGER NOT NULL REFERENCES commit_log(commit_seq) ON DELETE RESTRICT,lease_epoch INTEGER NOT NULL,writer_epoch INTEGER NOT NULL,created_at INTEGER NOT NULL,expires_at INTEGER,released_at INTEGER,purge_degraded_at INTEGER,purge_barrier_id TEXT REFERENCES deletion_backfill_barriers(barrier_id) ON DELETE RESTRICT,CHECK((purge_degraded_at IS NULL)=(purge_barrier_id IS NULL))) STRICT; CREATE INDEX idx_capture_pins_commit_fk ON capture_pins(commit_seq); CREATE INDEX idx_capture_pins_ttl ON capture_pins(released_at,expires_at,capture_pin_id); CREATE INDEX idx_capture_pins_owner_active ON capture_pins(pin_kind,owner_id) WHERE released_at IS NULL; CREATE INDEX idx_capture_pins_purge_degraded ON capture_pins(purge_degraded_at,purge_barrier_id,capture_pin_id); CREATE INDEX idx_capture_pins_purge_barrier_fk ON capture_pins(purge_barrier_id) WHERE purge_barrier_id IS NOT NULL; CREATE TRIGGER capture_pins_purge_binding_immutable BEFORE UPDATE ON capture_pins WHEN OLD.purge_degraded_at IS NOT NULL AND (NEW.purge_degraded_at IS NOT OLD.purge_degraded_at OR NEW.purge_barrier_id IS NOT OLD.purge_barrier_id) BEGIN SELECT RAISE(ABORT,'a degraded pin keeps its purge barrier binding'); END; CREATE TRIGGER capture_pins_release_before_delete BEFORE DELETE ON capture_pins WHEN OLD.released_at IS NULL BEGIN SELECT RAISE(ABORT,'an active capture pin must be released before deletion'); END;"#,
    ),
    (
        "capture_pin_refs",
        r#"CREATE TABLE capture_pin_refs(capture_pin_id TEXT NOT NULL REFERENCES capture_pins(capture_pin_id) ON DELETE CASCADE,evidence_id TEXT NOT NULL REFERENCES evidence_meta(evidence_id) ON DELETE RESTRICT,expires_at INTEGER,released_at INTEGER,PRIMARY KEY(capture_pin_id,evidence_id)) STRICT; CREATE INDEX idx_capture_pin_refs_evidence_fk ON capture_pin_refs(evidence_id,capture_pin_id); CREATE TRIGGER capture_pin_refs_release_before_delete BEFORE DELETE ON capture_pin_refs WHEN OLD.released_at IS NULL BEGIN SELECT RAISE(ABORT,'an active capture reference must be released before deletion'); END; CREATE TRIGGER capture_pin_refs_no_reparent BEFORE UPDATE OF capture_pin_id,evidence_id ON capture_pin_refs WHEN OLD.released_at IS NULL BEGIN SELECT RAISE(ABORT,'an active capture reference cannot be re-parented'); END;"#,
    ),
    (
        "artifact_ingestion_reservations",
        r#"CREATE TABLE artifact_ingestion_reservations(reservation_id TEXT PRIMARY KEY,artifact_digest TEXT NOT NULL,artifact_reference TEXT NOT NULL,state TEXT NOT NULL CHECK(state IN ('Live','Reclaiming')),writer_epoch INTEGER NOT NULL,created_at INTEGER NOT NULL,heartbeat_at INTEGER NOT NULL,lease_expires_at INTEGER NOT NULL,reclaim_started_at INTEGER,CHECK((state='Live' AND reclaim_started_at IS NULL) OR (state='Reclaiming' AND reclaim_started_at IS NOT NULL))) STRICT; CREATE INDEX idx_reservations_digest ON artifact_ingestion_reservations(artifact_digest,reservation_id); CREATE INDEX idx_reservations_reference ON artifact_ingestion_reservations(artifact_reference,reservation_id); CREATE INDEX idx_reservations_reclaim ON artifact_ingestion_reservations(state,lease_expires_at,reservation_id); CREATE TRIGGER artifact_ingestion_reservations_reject_purged BEFORE INSERT ON artifact_ingestion_reservations WHEN NEW.state='Live' AND EXISTS(SELECT 1 FROM artifact_purge_tombstones t WHERE t.artifact_digest=NEW.artifact_digest OR t.artifact_reference=NEW.artifact_reference) BEGIN SELECT RAISE(ABORT,'a purged artifact cannot be reserved for ingestion'); END; CREATE TRIGGER artifact_ingestion_reservations_reclaim_one_way BEFORE UPDATE ON artifact_ingestion_reservations WHEN OLD.state='Reclaiming' AND NEW.state='Live' BEGIN SELECT RAISE(ABORT,'a reclaimed reservation cannot return to Live'); END; CREATE TRIGGER artifact_ingestion_reservations_identity_immutable BEFORE UPDATE ON artifact_ingestion_reservations WHEN NEW.reservation_id IS NOT OLD.reservation_id OR NEW.artifact_digest IS NOT OLD.artifact_digest OR NEW.artifact_reference IS NOT OLD.artifact_reference BEGIN SELECT RAISE(ABORT,'reservation identity is immutable'); END;"#,
    ),
    (
        "artifact_purge_tombstones",
        r#"CREATE TABLE artifact_purge_tombstones(artifact_digest TEXT PRIMARY KEY,artifact_reference TEXT NOT NULL,operator_id TEXT NOT NULL,reason TEXT NOT NULL,purged_at INTEGER NOT NULL,commit_seq INTEGER NOT NULL REFERENCES commit_log(commit_seq) ON DELETE RESTRICT) STRICT; CREATE UNIQUE INDEX idx_purge_tombstones_reference ON artifact_purge_tombstones(artifact_reference); CREATE INDEX idx_purge_tombstones_commit_fk ON artifact_purge_tombstones(commit_seq); CREATE TRIGGER artifact_purge_tombstones_reject_live_reservations BEFORE INSERT ON artifact_purge_tombstones WHEN EXISTS(SELECT 1 FROM artifact_ingestion_reservations r WHERE r.state='Live' AND (r.artifact_digest=NEW.artifact_digest OR r.artifact_reference=NEW.artifact_reference)) BEGIN SELECT RAISE(ABORT,'a purge must reclaim live ingestion reservations first'); END; CREATE TRIGGER artifact_purge_tombstones_match_open_barrier BEFORE INSERT ON artifact_purge_tombstones WHEN EXISTS(SELECT 1 FROM deletion_backfill_barriers b WHERE b.artifact_digest=NEW.artifact_digest AND b.completed_at IS NULL AND b.artifact_reference IS NOT NEW.artifact_reference) BEGIN SELECT RAISE(ABORT,'a tombstone must match the open barrier reference for its digest'); END; CREATE TRIGGER artifact_purge_tombstones_no_update BEFORE UPDATE ON artifact_purge_tombstones BEGIN SELECT RAISE(ABORT,'artifact purge tombstones are immutable'); END; CREATE TRIGGER artifact_purge_tombstones_no_delete BEFORE DELETE ON artifact_purge_tombstones BEGIN SELECT RAISE(ABORT,'artifact purge tombstones are permanent'); END;"#,
    ),
    (
        "artifact_pending_unlinks",
        r#"CREATE TABLE artifact_pending_unlinks(artifact_digest TEXT PRIMARY KEY REFERENCES artifact_purge_tombstones(artifact_digest) ON DELETE RESTRICT,artifact_reference TEXT NOT NULL,created_at INTEGER NOT NULL,last_attempt_at INTEGER,attempt_count INTEGER NOT NULL DEFAULT 0 CHECK(attempt_count>=0)) STRICT; CREATE INDEX idx_pending_unlinks_created ON artifact_pending_unlinks(created_at,artifact_digest); CREATE TRIGGER artifact_pending_unlinks_reference_matches_tombstone BEFORE INSERT ON artifact_pending_unlinks WHEN NEW.artifact_reference IS NOT (SELECT artifact_reference FROM artifact_purge_tombstones WHERE artifact_digest=NEW.artifact_digest) BEGIN SELECT RAISE(ABORT,'pending unlink reference must match its purge tombstone'); END; CREATE TRIGGER artifact_pending_unlinks_identity_immutable BEFORE UPDATE ON artifact_pending_unlinks WHEN NEW.artifact_digest IS NOT OLD.artifact_digest OR NEW.artifact_reference IS NOT OLD.artifact_reference BEGIN SELECT RAISE(ABORT,'pending unlink identity is immutable'); END;"#,
    ),
    (
        "object_registry",
        r#"CREATE TABLE object_registry(object_id TEXT PRIMARY KEY,object_kind TEXT NOT NULL,domain_id TEXT NOT NULL REFERENCES domains(domain_id) DEFERRABLE INITIALLY DEFERRED,source_kind TEXT NOT NULL,source_id TEXT NOT NULL,source_revision INTEGER NOT NULL,created_commit_seq INTEGER NOT NULL REFERENCES commit_log(commit_seq) ON DELETE RESTRICT,invalidated_commit_seq INTEGER REFERENCES commit_log(commit_seq) ON DELETE RESTRICT,superseded_by TEXT REFERENCES object_registry(object_id) DEFERRABLE INITIALLY DEFERRED,sensitivity_class TEXT NOT NULL,CHECK(invalidated_commit_seq IS NULL OR invalidated_commit_seq>created_commit_seq)) STRICT; CREATE INDEX idx_objects_known_as_of ON object_registry(created_commit_seq,invalidated_commit_seq,object_id); CREATE INDEX idx_objects_domain_fk ON object_registry(domain_id,object_id); CREATE INDEX idx_objects_superseded_fk ON object_registry(superseded_by); CREATE INDEX idx_objects_source ON object_registry(source_kind,source_id,source_revision,object_kind); CREATE INDEX idx_objects_source_descriptor_page ON object_registry(source_kind,object_id,source_revision) WHERE object_id GLOB 'srcdesc:*'; CREATE TRIGGER object_registry_append_only_update BEFORE UPDATE ON object_registry WHEN NOT (((OLD.invalidated_commit_seq IS NULL AND NEW.invalidated_commit_seq IS NOT NULL) AND NEW.superseded_by IS OLD.superseded_by AND NEW.object_id IS OLD.object_id AND NEW.object_kind IS OLD.object_kind AND NEW.domain_id IS OLD.domain_id AND NEW.source_kind IS OLD.source_kind AND NEW.source_id IS OLD.source_id AND NEW.source_revision IS OLD.source_revision AND NEW.created_commit_seq IS OLD.created_commit_seq AND NEW.sensitivity_class IS OLD.sensitivity_class) OR ((OLD.superseded_by IS NULL AND NEW.superseded_by IS NOT NULL) AND NEW.invalidated_commit_seq IS OLD.invalidated_commit_seq AND NEW.object_id IS OLD.object_id AND NEW.object_kind IS OLD.object_kind AND NEW.domain_id IS OLD.domain_id AND NEW.source_kind IS OLD.source_kind AND NEW.source_id IS OLD.source_id AND NEW.source_revision IS OLD.source_revision AND NEW.created_commit_seq IS OLD.created_commit_seq AND NEW.sensitivity_class IS OLD.sensitivity_class)) BEGIN SELECT RAISE(ABORT,'object_registry is append-only'); END; CREATE TRIGGER object_registry_append_only_delete BEFORE DELETE ON object_registry BEGIN SELECT RAISE(ABORT,'object_registry is append-only'); END;"#,
    ),
    (
        "domains",
        concat!(
            r#"CREATE TABLE domains(domain_id TEXT PRIMARY KEY,object_id TEXT NOT NULL UNIQUE REFERENCES object_registry(object_id) DEFERRABLE INITIALLY DEFERRED,name TEXT NOT NULL,created_commit_seq INTEGER NOT NULL REFERENCES commit_log(commit_seq),invalidated_commit_seq INTEGER REFERENCES commit_log(commit_seq),superseded_by TEXT REFERENCES object_registry(object_id),sensitivity_class TEXT NOT NULL,CHECK(invalidated_commit_seq IS NULL OR invalidated_commit_seq>created_commit_seq)) STRICT; CREATE INDEX idx_domains_known_as_of ON domains(created_commit_seq,invalidated_commit_seq,domain_id); CREATE INDEX idx_domains_superseded_fk ON domains(superseded_by); CREATE UNIQUE INDEX idx_domains_active_name ON domains(name) WHERE invalidated_commit_seq IS NULL AND name<>'"#,
            operator_redaction_placeholder!(),
            r#"'; CREATE INDEX idx_domains_name ON domains(name,domain_id); CREATE TRIGGER domains_append_only_update BEFORE UPDATE ON domains WHEN NOT (((OLD.invalidated_commit_seq IS NULL AND NEW.invalidated_commit_seq IS NOT NULL) AND NEW.superseded_by IS OLD.superseded_by AND NEW.domain_id IS OLD.domain_id AND NEW.object_id IS OLD.object_id AND NEW.name IS OLD.name AND NEW.created_commit_seq IS OLD.created_commit_seq AND NEW.sensitivity_class IS OLD.sensitivity_class) OR ((OLD.superseded_by IS NULL AND NEW.superseded_by IS NOT NULL) AND NEW.invalidated_commit_seq IS OLD.invalidated_commit_seq AND NEW.domain_id IS OLD.domain_id AND NEW.object_id IS OLD.object_id AND NEW.name IS OLD.name AND NEW.created_commit_seq IS OLD.created_commit_seq AND NEW.sensitivity_class IS OLD.sensitivity_class) OR (NEW.name='"#,
            operator_redaction_placeholder!(),
            r#"' AND OLD.name<>'"#,
            operator_redaction_placeholder!(),
            r#"' AND NEW.domain_id IS OLD.domain_id AND NEW.object_id IS OLD.object_id AND NEW.created_commit_seq IS OLD.created_commit_seq AND NEW.invalidated_commit_seq IS OLD.invalidated_commit_seq AND NEW.superseded_by IS OLD.superseded_by AND NEW.sensitivity_class IS OLD.sensitivity_class)) BEGIN SELECT RAISE(ABORT,'domains is append-only'); END; CREATE TRIGGER domains_append_only_delete BEFORE DELETE ON domains BEGIN SELECT RAISE(ABORT,'domains is append-only'); END;"#
        ),
    ),
    (
        "entities",
        r#"CREATE TABLE entities(entity_id TEXT PRIMARY KEY,object_id TEXT NOT NULL UNIQUE REFERENCES object_registry(object_id),domain_id TEXT NOT NULL REFERENCES domains(domain_id),entity_kind TEXT NOT NULL,canonical_name TEXT NOT NULL,created_commit_seq INTEGER NOT NULL REFERENCES commit_log(commit_seq),invalidated_commit_seq INTEGER REFERENCES commit_log(commit_seq),superseded_by TEXT REFERENCES object_registry(object_id),sensitivity_class TEXT NOT NULL,CHECK(invalidated_commit_seq IS NULL OR invalidated_commit_seq>created_commit_seq)) STRICT; CREATE INDEX idx_entities_domain_fk ON entities(domain_id,entity_id); CREATE INDEX idx_entities_known_as_of ON entities(created_commit_seq,invalidated_commit_seq,entity_id); CREATE INDEX idx_entities_superseded_fk ON entities(superseded_by);"#,
    ),
    (
        "entity_aliases",
        r#"CREATE TABLE entity_aliases(entity_id TEXT NOT NULL REFERENCES entities(entity_id) ON DELETE RESTRICT,alias TEXT NOT NULL,alias_kind TEXT NOT NULL,created_commit_seq INTEGER NOT NULL REFERENCES commit_log(commit_seq),invalidated_commit_seq INTEGER REFERENCES commit_log(commit_seq),superseded_by TEXT REFERENCES object_registry(object_id),sensitivity_class TEXT NOT NULL,PRIMARY KEY(entity_id,alias,alias_kind,created_commit_seq),CHECK(invalidated_commit_seq IS NULL OR invalidated_commit_seq>created_commit_seq)) STRICT; CREATE INDEX idx_alias_lookup ON entity_aliases(alias,alias_kind,entity_id); CREATE INDEX idx_alias_known_as_of ON entity_aliases(created_commit_seq,invalidated_commit_seq,entity_id); CREATE UNIQUE INDEX idx_alias_active ON entity_aliases(entity_id,alias,alias_kind) WHERE invalidated_commit_seq IS NULL;"#,
    ),
    (
        "propositions",
        r#"CREATE TABLE propositions(proposition_id TEXT PRIMARY KEY,object_id TEXT NOT NULL UNIQUE REFERENCES object_registry(object_id),subject_id TEXT NOT NULL REFERENCES object_registry(object_id),predicate_schema_id TEXT NOT NULL REFERENCES predicate_schemas(predicate_schema_id),value BLOB NOT NULL,value_schema_id TEXT NOT NULL,normalized_hash TEXT NOT NULL,scope_id TEXT REFERENCES scopes(scope_id),anchor_id TEXT REFERENCES anchors(anchor_id),created_commit_seq INTEGER NOT NULL REFERENCES commit_log(commit_seq),invalidated_commit_seq INTEGER REFERENCES commit_log(commit_seq),superseded_by TEXT REFERENCES object_registry(object_id),sensitivity_class TEXT NOT NULL,CHECK(invalidated_commit_seq IS NULL OR invalidated_commit_seq>created_commit_seq)) STRICT; CREATE INDEX idx_prop_known_as_of ON propositions(created_commit_seq,invalidated_commit_seq,proposition_id); CREATE INDEX idx_prop_subject_fk ON propositions(subject_id,predicate_schema_id); CREATE INDEX idx_prop_predicate_fk ON propositions(predicate_schema_id); CREATE INDEX idx_prop_scope_fk ON propositions(scope_id); CREATE INDEX idx_prop_anchor_fk ON propositions(anchor_id);"#,
    ),
    (
        "predicate_schemas",
        r#"CREATE TABLE predicate_schemas(predicate_schema_id TEXT PRIMARY KEY,object_id TEXT NOT NULL UNIQUE REFERENCES object_registry(object_id),domain_id TEXT NOT NULL REFERENCES domains(domain_id),predicate_name TEXT NOT NULL,value_schema BLOB NOT NULL,freshness_class TEXT NOT NULL,created_commit_seq INTEGER NOT NULL REFERENCES commit_log(commit_seq),invalidated_commit_seq INTEGER REFERENCES commit_log(commit_seq),superseded_by TEXT REFERENCES object_registry(object_id),sensitivity_class TEXT NOT NULL,CHECK(invalidated_commit_seq IS NULL OR invalidated_commit_seq>created_commit_seq)) STRICT; CREATE INDEX idx_predicate_known_as_of ON predicate_schemas(created_commit_seq,invalidated_commit_seq,predicate_schema_id); CREATE INDEX idx_predicate_domain_fk ON predicate_schemas(domain_id,predicate_name); CREATE UNIQUE INDEX idx_predicate_active_name ON predicate_schemas(domain_id,predicate_name) WHERE invalidated_commit_seq IS NULL;"#,
    ),
    (
        "scopes",
        r#"CREATE TABLE scopes(scope_id TEXT PRIMARY KEY,object_id TEXT NOT NULL UNIQUE REFERENCES object_registry(object_id),domain_id TEXT NOT NULL REFERENCES domains(domain_id),created_commit_seq INTEGER NOT NULL REFERENCES commit_log(commit_seq),invalidated_commit_seq INTEGER REFERENCES commit_log(commit_seq),superseded_by TEXT REFERENCES object_registry(object_id),sensitivity_class TEXT NOT NULL,CHECK(invalidated_commit_seq IS NULL OR invalidated_commit_seq>created_commit_seq)) STRICT; CREATE INDEX idx_scopes_domain_fk ON scopes(domain_id); CREATE INDEX idx_scopes_known_as_of ON scopes(created_commit_seq,invalidated_commit_seq,scope_id);"#,
    ),
    (
        "scope_term",
        r#"CREATE TABLE scope_term(scope_id TEXT NOT NULL REFERENCES scopes(scope_id) ON DELETE RESTRICT,ordinal INTEGER NOT NULL,dimension TEXT NOT NULL,operator TEXT NOT NULL,exact_value TEXT,set_values BLOB,range_start TEXT,range_end TEXT,version_range TEXT,git_oid TEXT,git_start_oid TEXT,git_end_oid TEXT,payload BLOB,PRIMARY KEY(scope_id,ordinal)) STRICT;"#,
    ),
    (
        "anchors",
        r#"CREATE TABLE anchors(anchor_id TEXT PRIMARY KEY,object_id TEXT NOT NULL UNIQUE REFERENCES object_registry(object_id),anchor_kind TEXT NOT NULL,exact_value TEXT,reachable_from_oid TEXT,reachable_between_start_oid TEXT,reachable_between_end_oid TEXT,deployment_revision TEXT,config_revision TEXT,platform_version_range TEXT,wall_clock_start INTEGER,wall_clock_end INTEGER,payload BLOB,created_commit_seq INTEGER NOT NULL REFERENCES commit_log(commit_seq),invalidated_commit_seq INTEGER REFERENCES commit_log(commit_seq),superseded_by TEXT REFERENCES object_registry(object_id),sensitivity_class TEXT NOT NULL,CHECK(invalidated_commit_seq IS NULL OR invalidated_commit_seq>created_commit_seq)) STRICT; CREATE INDEX idx_anchors_known_as_of ON anchors(created_commit_seq,invalidated_commit_seq,anchor_id);"#,
    ),
    // `retention_class` names how long a row's bytes are owned. `canonical` rows carry no `retain_until` and never age out. `curator_capture` (a MemoryReviewer run's own capture) and `harness_capture` (message text and tool results the daemon captured from a harness transform window, 30 days from observation) carry a finite `retain_until`; each has a Kernel maintenance sweep that retires its expired, unpinned rows, owners first and evidence second, and keeps evidence another live row cites.
    (
        "evidence_meta",
        r#"CREATE TABLE evidence_meta(evidence_id TEXT PRIMARY KEY,object_id TEXT NOT NULL UNIQUE REFERENCES object_registry(object_id),artifact_reference TEXT NOT NULL,artifact_digest TEXT NOT NULL,byte_length INTEGER NOT NULL,media_type TEXT NOT NULL,retention_class TEXT NOT NULL,retain_until INTEGER,detector_kind TEXT,detector_version TEXT,detector_metadata BLOB,detector_id TEXT,secret_type TEXT,utf8_offset INTEGER,utf8_length INTEGER,provider_egress_class TEXT NOT NULL,redaction_metadata BLOB NOT NULL,created_commit_seq INTEGER NOT NULL REFERENCES commit_log(commit_seq),invalidated_commit_seq INTEGER REFERENCES commit_log(commit_seq),superseded_by TEXT REFERENCES object_registry(object_id),sensitivity_class TEXT NOT NULL,CHECK(invalidated_commit_seq IS NULL OR invalidated_commit_seq>created_commit_seq)) STRICT; CREATE INDEX idx_evidence_artifact_digest ON evidence_meta(artifact_digest,evidence_id); CREATE INDEX idx_evidence_artifact_reference ON evidence_meta(artifact_reference,evidence_id); CREATE INDEX idx_evidence_retention ON evidence_meta(retain_until,evidence_id); CREATE INDEX idx_evidence_live_retention ON evidence_meta(retention_class,retain_until,evidence_id) WHERE invalidated_commit_seq IS NULL; CREATE INDEX idx_evidence_known_as_of ON evidence_meta(created_commit_seq,invalidated_commit_seq,evidence_id);"#,
    ),
    (
        "asserted_edges",
        r#"CREATE TABLE asserted_edges(edge_id TEXT PRIMARY KEY,object_id TEXT NOT NULL UNIQUE REFERENCES object_registry(object_id),relation_id TEXT NOT NULL REFERENCES relation_registry(relation_id),source_object_id TEXT NOT NULL REFERENCES object_registry(object_id),target_object_id TEXT NOT NULL REFERENCES object_registry(object_id),scope_id TEXT REFERENCES scopes(scope_id),anchor_id TEXT REFERENCES anchors(anchor_id),evidence_id TEXT REFERENCES evidence_meta(evidence_id) ON DELETE RESTRICT,edge_payload BLOB,created_commit_seq INTEGER NOT NULL REFERENCES commit_log(commit_seq),invalidated_commit_seq INTEGER REFERENCES commit_log(commit_seq),superseded_by TEXT REFERENCES object_registry(object_id),sensitivity_class TEXT NOT NULL,CHECK(invalidated_commit_seq IS NULL OR invalidated_commit_seq>created_commit_seq)) STRICT; CREATE INDEX idx_edges_relation_fk ON asserted_edges(relation_id); CREATE INDEX idx_edges_source_fk ON asserted_edges(source_object_id); CREATE INDEX idx_edges_target_fk ON asserted_edges(target_object_id); CREATE INDEX idx_edges_evidence_fk ON asserted_edges(evidence_id); CREATE INDEX idx_edges_live_evidence_scope ON asserted_edges(evidence_id,scope_id) WHERE evidence_id IS NOT NULL AND scope_id IS NOT NULL AND invalidated_commit_seq IS NULL; CREATE INDEX idx_edges_scope_fk ON asserted_edges(scope_id); CREATE INDEX idx_edges_anchor_fk ON asserted_edges(anchor_id); CREATE INDEX idx_edges_superseded_fk ON asserted_edges(superseded_by); CREATE INDEX idx_edges_known_as_of ON asserted_edges(created_commit_seq,invalidated_commit_seq,edge_id);"#,
    ),
    (
        "relation_registry",
        r#"CREATE TABLE relation_registry(relation_id TEXT PRIMARY KEY,object_id TEXT NOT NULL UNIQUE REFERENCES object_registry(object_id),relation_name TEXT NOT NULL,source_kind TEXT NOT NULL,target_kind TEXT NOT NULL,symmetry TEXT NOT NULL,cardinality TEXT NOT NULL,created_commit_seq INTEGER NOT NULL REFERENCES commit_log(commit_seq),invalidated_commit_seq INTEGER REFERENCES commit_log(commit_seq),superseded_by TEXT REFERENCES object_registry(object_id),sensitivity_class TEXT NOT NULL,CHECK(invalidated_commit_seq IS NULL OR invalidated_commit_seq>created_commit_seq)) STRICT; CREATE INDEX idx_rel_known_as_of ON relation_registry(created_commit_seq,invalidated_commit_seq,relation_id); CREATE UNIQUE INDEX idx_rel_active_name ON relation_registry(relation_name) WHERE invalidated_commit_seq IS NULL; CREATE INDEX idx_rel_name ON relation_registry(relation_name,relation_id);"#,
    ),
    (
        "extraction_runs",
        r#"CREATE TABLE extraction_runs(extraction_run_id TEXT PRIMARY KEY,extractor TEXT NOT NULL,source_kind TEXT,source_id TEXT,source_revision INTEGER,sensitivity_class TEXT NOT NULL,provenance_witness BLOB NOT NULL,redaction_metadata BLOB NOT NULL,detector_id TEXT,secret_type TEXT,utf8_offset INTEGER,utf8_length INTEGER,started_at INTEGER NOT NULL,heartbeat_at INTEGER NOT NULL,lease_expires_at INTEGER NOT NULL,terminal_state TEXT CHECK(terminal_state IS NULL OR terminal_state IN ('completed','failed','canceled','abandoned')),terminal_at INTEGER,CHECK(lease_expires_at>heartbeat_at),CHECK((terminal_state IS NULL)=(terminal_at IS NULL)),CHECK(heartbeat_at>=started_at),CHECK(terminal_at IS NULL OR terminal_at>=heartbeat_at)) STRICT; CREATE INDEX idx_runs_active_lease ON extraction_runs(lease_expires_at,extraction_run_id) WHERE terminal_state IS NULL; CREATE INDEX idx_runs_ttl ON extraction_runs(terminal_at,lease_expires_at,extraction_run_id); CREATE INDEX idx_runs_heartbeat ON extraction_runs(terminal_at,heartbeat_at,extraction_run_id);"#,
    ),
    (
        "candidates",
        r#"CREATE TABLE candidates(candidate_id TEXT PRIMARY KEY,extraction_run_id TEXT NOT NULL REFERENCES extraction_runs(extraction_run_id) ON DELETE CASCADE,candidate_kind TEXT NOT NULL,payload BLOB NOT NULL,sensitivity_class TEXT NOT NULL,provenance_witness BLOB NOT NULL,redaction_metadata BLOB NOT NULL,detector_id TEXT,secret_type TEXT,utf8_offset INTEGER,utf8_length INTEGER,created_at INTEGER NOT NULL,heartbeat_at INTEGER NOT NULL,lease_expires_at INTEGER NOT NULL,terminal_state TEXT CHECK(terminal_state IS NULL OR terminal_state IN ('completed','failed','canceled','abandoned')),terminal_at INTEGER,CHECK(lease_expires_at>heartbeat_at),CHECK((terminal_state IS NULL)=(terminal_at IS NULL)),CHECK(heartbeat_at>=created_at),CHECK(terminal_at IS NULL OR terminal_at>=heartbeat_at)) STRICT; CREATE INDEX idx_candidates_run_fk ON candidates(extraction_run_id,candidate_id); CREATE INDEX idx_candidates_ttl ON candidates(terminal_at,lease_expires_at,candidate_id);"#,
    ),
    (
        "candidate_scores",
        r#"CREATE TABLE candidate_scores(candidate_id TEXT NOT NULL REFERENCES candidates(candidate_id) ON DELETE CASCADE,scorer TEXT NOT NULL,score REAL NOT NULL,score_payload BLOB,scored_at INTEGER NOT NULL,PRIMARY KEY(candidate_id,scorer)) STRICT;"#,
    ),
    // A dispute row (`mark_disputed` or `contradict` filed through `kernel.commit`) also records its reporter's derived source and taint classes and an `event_payload` JSON holding the repository reference it cites; every other writer leaves the three columns NULL, the two classes are set together, only those two events carry them, and a payload is a JSON object on a row that carries them. Each class vocabulary is an OR chain of equalities, so its CHECK costs a few string comparisons per dispute insert.
    (
        "admission_decisions",
        r#"CREATE TABLE admission_decisions(admission_decision_id TEXT PRIMARY KEY,candidate_id TEXT REFERENCES candidates(candidate_id) ON DELETE SET NULL,candidate_ref TEXT,candidate_kind TEXT,candidate_payload_digest TEXT CHECK(candidate_payload_digest IS NULL OR length(candidate_payload_digest)=64),subject_object_id TEXT REFERENCES object_registry(object_id),source_kind TEXT NOT NULL,source_id TEXT NOT NULL,source_revision INTEGER NOT NULL,source_class TEXT NOT NULL,taint_class TEXT NOT NULL,event_kind TEXT NOT NULL,maturity TEXT NOT NULL,effective_maturity TEXT NOT NULL,disposition TEXT NOT NULL,visibility TEXT NOT NULL,outcome TEXT NOT NULL,sensitivity_class TEXT NOT NULL,policy_revision INTEGER NOT NULL,reason TEXT NOT NULL,evidence_id TEXT REFERENCES evidence_meta(evidence_id) ON DELETE RESTRICT,approval_object_id TEXT REFERENCES object_registry(object_id) ON DELETE RESTRICT,trigger_object_id TEXT REFERENCES object_registry(object_id) ON DELETE RESTRICT,elevated_support INTEGER NOT NULL DEFAULT 0 CHECK(elevated_support IN (0,1)),commit_seq INTEGER REFERENCES commit_log(commit_seq) ON DELETE RESTRICT,decided_at INTEGER NOT NULL,use_outcome_id TEXT REFERENCES use_outcomes(use_outcome_id) ON DELETE RESTRICT,reporter_source_class TEXT CHECK(reporter_source_class IS NULL OR reporter_source_class='explicit_user' OR reporter_source_class='trusted_local_code' OR reporter_source_class='trusted_tool_result' OR reporter_source_class='untrusted_repo_text' OR reporter_source_class='untrusted_web' OR reporter_source_class='model_inference'),reporter_taint_class TEXT CHECK(reporter_taint_class IS NULL OR reporter_taint_class='user_explicit' OR reporter_taint_class='user_inferred' OR reporter_taint_class='current_code' OR reporter_taint_class='current_test' OR reporter_taint_class='current_config' OR reporter_taint_class='repo_untrusted_text' OR reporter_taint_class='tool_untrusted_output' OR reporter_taint_class='assistant_inference' OR reporter_taint_class='memory_classifier_inference' OR reporter_taint_class='personal' OR reporter_taint_class='unclassifiable'),event_payload TEXT CHECK(event_payload IS NULL OR (json_valid(event_payload) AND json_type(event_payload)='object')),CHECK((reporter_source_class IS NULL)=(reporter_taint_class IS NULL)),CHECK(reporter_source_class IS NULL OR event_kind IN ('mark_disputed','contradict')),CHECK(event_payload IS NULL OR reporter_source_class IS NOT NULL)) STRICT; CREATE INDEX idx_admission_trigger_fk ON admission_decisions(trigger_object_id); CREATE INDEX idx_admission_candidate_latest ON admission_decisions(candidate_id,commit_seq DESC,admission_decision_id DESC); CREATE INDEX idx_admission_candidate_ref ON admission_decisions(candidate_ref,subject_object_id,commit_seq) WHERE candidate_ref IS NOT NULL; CREATE INDEX idx_admission_subject_latest ON admission_decisions(subject_object_id,commit_seq DESC,admission_decision_id DESC); CREATE INDEX idx_admission_evidence_fk ON admission_decisions(evidence_id); CREATE INDEX idx_admission_approval_fk ON admission_decisions(approval_object_id); CREATE INDEX idx_admission_commit_fk ON admission_decisions(commit_seq,admission_decision_id); CREATE INDEX idx_admission_source ON admission_decisions(source_kind,source_id,source_revision,decided_at); CREATE INDEX idx_admission_source_latest ON admission_decisions(source_kind,source_id,source_revision,commit_seq,admission_decision_id) WHERE subject_object_id IS NULL; CREATE INDEX idx_admission_use_outcome_fk ON admission_decisions(use_outcome_id) WHERE use_outcome_id IS NOT NULL; CREATE TRIGGER admission_decisions_use_outcome_immutable BEFORE UPDATE OF use_outcome_id,subject_object_id,commit_seq ON admission_decisions WHEN NEW.use_outcome_id IS NOT OLD.use_outcome_id OR (OLD.use_outcome_id IS NOT NULL AND (NEW.subject_object_id IS NOT OLD.subject_object_id OR NEW.commit_seq IS NOT OLD.commit_seq)) BEGIN SELECT RAISE(ABORT,'an admission citation of a use outcome is written with its row'); END; CREATE TRIGGER admission_decisions_citation_no_delete BEFORE DELETE ON admission_decisions WHEN OLD.use_outcome_id IS NOT NULL BEGIN SELECT RAISE(ABORT,'an admission citation of a use outcome is written with its row'); END;"#,
    ),
    (
        "decisions",
        r#"CREATE TABLE decisions(decision_id TEXT PRIMARY KEY,object_id TEXT NOT NULL UNIQUE REFERENCES object_registry(object_id),proposition_id TEXT REFERENCES propositions(proposition_id),scope_id TEXT REFERENCES scopes(scope_id),anchor_id TEXT REFERENCES anchors(anchor_id),evidence_id TEXT REFERENCES evidence_meta(evidence_id) ON DELETE RESTRICT,decision_kind TEXT NOT NULL,decision_payload BLOB NOT NULL,created_commit_seq INTEGER NOT NULL REFERENCES commit_log(commit_seq),invalidated_commit_seq INTEGER REFERENCES commit_log(commit_seq),superseded_by TEXT REFERENCES object_registry(object_id),sensitivity_class TEXT NOT NULL,CHECK(invalidated_commit_seq IS NULL OR invalidated_commit_seq>created_commit_seq)) STRICT; CREATE INDEX idx_decisions_known_as_of ON decisions(created_commit_seq,invalidated_commit_seq,decision_id); CREATE INDEX idx_decisions_evidence_fk ON decisions(evidence_id); CREATE INDEX idx_decisions_live_evidence_scope ON decisions(evidence_id,scope_id) WHERE evidence_id IS NOT NULL AND scope_id IS NOT NULL AND invalidated_commit_seq IS NULL; CREATE INDEX idx_decisions_proposition_fk ON decisions(proposition_id); CREATE INDEX idx_decisions_scope_fk ON decisions(scope_id); CREATE INDEX idx_decisions_scope_live ON decisions(scope_id) WHERE invalidated_commit_seq IS NULL; CREATE INDEX idx_decisions_scope_ended ON decisions(scope_id,invalidated_commit_seq) WHERE invalidated_commit_seq IS NOT NULL; CREATE INDEX idx_decisions_anchor_fk ON decisions(anchor_id); CREATE INDEX idx_decisions_superseded_fk ON decisions(superseded_by);"#,
    ),
    (
        "decision_events",
        r#"CREATE TABLE decision_events(decision_id TEXT NOT NULL REFERENCES decisions(decision_id) ON DELETE RESTRICT,event_ordinal INTEGER NOT NULL,commit_seq INTEGER NOT NULL REFERENCES commit_log(commit_seq),event_kind TEXT NOT NULL,event_payload BLOB NOT NULL,evidence_id TEXT REFERENCES evidence_meta(evidence_id) ON DELETE RESTRICT,recorded_at INTEGER NOT NULL,PRIMARY KEY(decision_id,event_ordinal)) STRICT; CREATE INDEX idx_decision_events_commit ON decision_events(commit_seq,decision_id,event_ordinal); CREATE INDEX idx_decision_events_evidence_fk ON decision_events(evidence_id); CREATE TRIGGER decision_events_identity_immutable BEFORE UPDATE OF decision_id,event_ordinal,commit_seq,event_kind,evidence_id ON decision_events BEGIN SELECT RAISE(ABORT,'decision_events identity is immutable'); END; CREATE TRIGGER decision_events_no_delete BEFORE DELETE ON decision_events BEGIN SELECT RAISE(ABORT,'decision_events are append-only'); END;"#,
    ),
    (
        "observations",
        r#"CREATE TABLE observations(observation_id TEXT PRIMARY KEY,object_id TEXT NOT NULL UNIQUE REFERENCES object_registry(object_id),proposition_id TEXT REFERENCES propositions(proposition_id),scope_id TEXT REFERENCES scopes(scope_id),anchor_id TEXT REFERENCES anchors(anchor_id),evidence_id TEXT REFERENCES evidence_meta(evidence_id) ON DELETE RESTRICT,observation_kind TEXT NOT NULL,observation_payload BLOB NOT NULL,observed_at INTEGER NOT NULL,created_commit_seq INTEGER NOT NULL REFERENCES commit_log(commit_seq),invalidated_commit_seq INTEGER REFERENCES commit_log(commit_seq),superseded_by TEXT REFERENCES object_registry(object_id),sensitivity_class TEXT NOT NULL,CHECK(invalidated_commit_seq IS NULL OR invalidated_commit_seq>created_commit_seq)) STRICT; CREATE INDEX idx_observations_known_as_of ON observations(created_commit_seq,invalidated_commit_seq,observation_id); CREATE INDEX idx_observations_evidence_fk ON observations(evidence_id); CREATE INDEX idx_observations_live_evidence_scope ON observations(evidence_id,scope_id) WHERE evidence_id IS NOT NULL AND scope_id IS NOT NULL AND invalidated_commit_seq IS NULL; CREATE INDEX idx_observations_proposition_fk ON observations(proposition_id); CREATE INDEX idx_observations_scope_fk ON observations(scope_id); CREATE INDEX idx_observations_anchor_fk ON observations(anchor_id); CREATE INDEX idx_observations_superseded_fk ON observations(superseded_by);"#,
    ),
    (
        "observation_dependencies",
        r#"CREATE TABLE observation_dependencies(observation_id TEXT NOT NULL REFERENCES observations(observation_id) ON DELETE RESTRICT,dependency_object_id TEXT NOT NULL REFERENCES object_registry(object_id),dependency_kind TEXT NOT NULL,dependency_payload BLOB,PRIMARY KEY(observation_id,dependency_object_id,dependency_kind)) STRICT; CREATE INDEX idx_observation_dependency_fk ON observation_dependencies(dependency_object_id,observation_id);"#,
    ),
    (
        "alignment_projection",
        r#"CREATE TABLE alignment_projection(decision_id TEXT NOT NULL REFERENCES decisions(decision_id) ON DELETE RESTRICT,observation_id TEXT NOT NULL REFERENCES observations(observation_id) ON DELETE RESTRICT,alignment_kind TEXT NOT NULL,alignment_payload BLOB,built_through_commit_seq INTEGER NOT NULL REFERENCES commit_log(commit_seq),PRIMARY KEY(decision_id,observation_id)) STRICT; CREATE INDEX idx_alignment_observation_fk ON alignment_projection(observation_id,decision_id); CREATE INDEX idx_alignment_built ON alignment_projection(built_through_commit_seq,decision_id);"#,
    ),
    // A use-outcome session names one (project digest, harness, session) once, so every record and decision row of the session carries the same compact `session_seq`; a record's foreign key names its `session_seq` together with its identity columns, and the second UNIQUE is that key's parent. The row is classified like the records that cite it, never changes, and is never deleted.
    (
        "use_outcome_sessions",
        r#"CREATE TABLE use_outcome_sessions(session_seq INTEGER PRIMARY KEY,project_digest TEXT NOT NULL CHECK(length(project_digest)=64 AND project_digest NOT GLOB '*[^0-9a-f]*'),harness TEXT NOT NULL CHECK(length(harness)>0),session_id TEXT NOT NULL CHECK(length(session_id)>0),sensitivity_class TEXT NOT NULL CHECK(sensitivity_class='sensitive'),provider_egress_class TEXT NOT NULL CHECK(provider_egress_class='local_only'),UNIQUE(project_digest,harness,session_id),UNIQUE(session_seq,project_digest,harness,session_id)) STRICT; CREATE TRIGGER use_outcome_sessions_no_update BEFORE UPDATE ON use_outcome_sessions BEGIN SELECT RAISE(ABORT,'use_outcome_sessions are immutable'); END; CREATE TRIGGER use_outcome_sessions_no_delete BEFORE DELETE ON use_outcome_sessions BEGIN SELECT RAISE(ABORT,'use_outcome_sessions are retained history'); END;"#,
    ),
    // A use outcome records which decision objects one session was served at one composition, as ids, commit sequences, and timestamps. The writer derives `use_outcome_id` by hashing the identity tuple with SHA-256. Identity, served, and classification columns are fixed at insert; `deleted_at` is set once, `last_transform_at` is monotonic, retirement sets `invalidated_commit_seq` once, and every row is retained, so an admission row citing a record keeps resolving it. A record is served at a commit before the one that records it. An admission row names the record it cites when it is written; the citation, the row's subject, and its commit sequence are fixed and the citing row is retained, which also refuses the delete REPLACE runs. `decision_count` is the size of the served set and bounds the record's `use_outcome_decisions` rows, which are accepted only while the record's commit is the newest commit and name registry objects of kind `decision` that were created by, and unretired at, the record's `served_commit_seq`. A record carries its session's `session_seq`, and each decision row copies its record's `session_seq` and `served_commit_seq`, so the decision-object index answers a session's latest serve of an object with one seek.
    (
        "use_outcomes",
        r#"CREATE TABLE use_outcomes(use_outcome_id TEXT PRIMARY KEY CHECK(length(use_outcome_id)=64 AND use_outcome_id NOT GLOB '*[^0-9a-f]*'),project_digest TEXT NOT NULL CHECK(length(project_digest)=64 AND project_digest NOT GLOB '*[^0-9a-f]*'),harness TEXT NOT NULL CHECK(length(harness)>0),session_id TEXT NOT NULL CHECK(length(session_id)>0),served_set_digest TEXT NOT NULL CHECK(length(served_set_digest)=64 AND served_set_digest NOT GLOB '*[^0-9a-f]*'),decision_count INTEGER NOT NULL CHECK(decision_count>=0),composition_revision INTEGER NOT NULL,served_commit_seq INTEGER NOT NULL REFERENCES commit_log(commit_seq) ON DELETE RESTRICT,session_role TEXT NOT NULL CHECK(session_role IN ('primary','subagent')),recorded_at INTEGER NOT NULL,created_commit_seq INTEGER NOT NULL REFERENCES commit_log(commit_seq) ON DELETE RESTRICT,invalidated_commit_seq INTEGER REFERENCES commit_log(commit_seq) ON DELETE RESTRICT,deleted_at INTEGER,last_transform_at INTEGER,retention_class TEXT NOT NULL CHECK(retention_class='use_outcome_capture'),retain_until INTEGER NOT NULL,sensitivity_class TEXT NOT NULL CHECK(sensitivity_class='sensitive'),provider_egress_class TEXT NOT NULL CHECK(provider_egress_class='local_only'),session_seq INTEGER NOT NULL,UNIQUE(project_digest,harness,session_id,served_set_digest),FOREIGN KEY(session_seq,project_digest,harness,session_id) REFERENCES use_outcome_sessions(session_seq,project_digest,harness,session_id) ON DELETE RESTRICT,CHECK(served_commit_seq<created_commit_seq),CHECK(recorded_at>=0 AND retain_until>recorded_at),CHECK(invalidated_commit_seq IS NULL OR invalidated_commit_seq>created_commit_seq)) STRICT; CREATE INDEX idx_use_outcomes_live_retention ON use_outcomes(retain_until,use_outcome_id) WHERE invalidated_commit_seq IS NULL; CREATE TRIGGER use_outcomes_identity_immutable BEFORE UPDATE OF use_outcome_id,project_digest,harness,session_id,served_set_digest,decision_count,composition_revision,served_commit_seq,session_role,recorded_at,created_commit_seq,retention_class,retain_until,sensitivity_class,provider_egress_class,session_seq ON use_outcomes BEGIN SELECT RAISE(ABORT,'use_outcomes identity is immutable'); END; CREATE TRIGGER use_outcomes_deleted_at_set_once BEFORE UPDATE OF deleted_at ON use_outcomes WHEN OLD.deleted_at IS NOT NULL AND NEW.deleted_at IS NOT OLD.deleted_at BEGIN SELECT RAISE(ABORT,'use_outcomes deleted_at is set once'); END; CREATE TRIGGER use_outcomes_last_transform_at_monotonic BEFORE UPDATE OF last_transform_at ON use_outcomes WHEN OLD.last_transform_at IS NOT NULL AND (NEW.last_transform_at IS NULL OR NEW.last_transform_at<OLD.last_transform_at) BEGIN SELECT RAISE(ABORT,'use_outcomes last_transform_at must not move backward'); END; CREATE TRIGGER use_outcomes_retire_once BEFORE UPDATE OF invalidated_commit_seq ON use_outcomes WHEN OLD.invalidated_commit_seq IS NOT NULL BEGIN SELECT RAISE(ABORT,'a retired use outcome stays retired'); END; CREATE TRIGGER use_outcomes_no_delete BEFORE DELETE ON use_outcomes BEGIN SELECT RAISE(ABORT,'use_outcomes are retained history'); END;"#,
    ),
    (
        "use_outcome_decisions",
        r#"CREATE TABLE use_outcome_decisions(use_outcome_id TEXT NOT NULL REFERENCES use_outcomes(use_outcome_id) ON DELETE RESTRICT,object_id TEXT NOT NULL REFERENCES object_registry(object_id) ON DELETE RESTRICT,session_seq INTEGER NOT NULL,served_commit_seq INTEGER NOT NULL,PRIMARY KEY(use_outcome_id,object_id)) WITHOUT ROWID, STRICT; CREATE INDEX idx_use_outcome_decisions_object_fk ON use_outcome_decisions(object_id,session_seq,served_commit_seq,use_outcome_id); CREATE TRIGGER use_outcome_decisions_written_with_record BEFORE INSERT ON use_outcome_decisions WHEN (SELECT created_commit_seq,session_seq,served_commit_seq FROM use_outcomes WHERE use_outcome_id=NEW.use_outcome_id) IS NOT ((SELECT MAX(commit_seq) FROM commit_log),NEW.session_seq,NEW.served_commit_seq) OR (SELECT COUNT(*) FROM use_outcome_decisions WHERE use_outcome_id=NEW.use_outcome_id)>=(SELECT decision_count FROM use_outcomes WHERE use_outcome_id=NEW.use_outcome_id) BEGIN SELECT RAISE(ABORT,'use_outcome_decisions are written with their record'); END; CREATE TRIGGER use_outcome_decisions_name_decisions BEFORE INSERT ON use_outcome_decisions WHEN EXISTS(SELECT 1 FROM object_registry o JOIN use_outcomes u ON u.use_outcome_id=NEW.use_outcome_id WHERE o.object_id=NEW.object_id AND (o.object_kind IS NOT 'decision' OR o.created_commit_seq>u.served_commit_seq OR o.invalidated_commit_seq<=u.served_commit_seq)) BEGIN SELECT RAISE(ABORT,'use_outcome_decisions name decision objects live at the served commit'); END; CREATE TRIGGER use_outcome_decisions_no_update BEFORE UPDATE ON use_outcome_decisions BEGIN SELECT RAISE(ABORT,'use_outcome_decisions are immutable'); END; CREATE TRIGGER use_outcome_decisions_no_delete BEFORE DELETE ON use_outcome_decisions BEGIN SELECT RAISE(ABORT,'use_outcome_decisions are retained history'); END;"#,
    ),
    (
        "kernel_format_marker",
        r#"CREATE TABLE kernel_format_marker(singleton INTEGER PRIMARY KEY CHECK(singleton=1),format_epoch INTEGER NOT NULL,database_incarnation_id TEXT NOT NULL CHECK(length(database_incarnation_id)=32),schema_digest TEXT NOT NULL CHECK(length(schema_digest)=64),created_at INTEGER NOT NULL,marker_digest TEXT NOT NULL CHECK(length(marker_digest)=64)) STRICT; CREATE TRIGGER kernel_format_marker_no_update BEFORE UPDATE ON kernel_format_marker BEGIN SELECT RAISE(ABORT, 'kernel_format_marker is immutable'); END; CREATE TRIGGER kernel_format_marker_no_delete BEFORE DELETE ON kernel_format_marker BEGIN SELECT RAISE(ABORT, 'kernel_format_marker is immutable'); END; CREATE TRIGGER kernel_format_marker_no_replace BEFORE INSERT ON kernel_format_marker WHEN EXISTS(SELECT 1 FROM kernel_format_marker) BEGIN SELECT RAISE(ABORT, 'kernel_format_marker is immutable'); END;"#,
    ),
];

const fn component_names() -> [&'static str; COMPONENTS.len()] {
    let mut names = [""; COMPONENTS.len()];
    let mut index = 0;
    while index < COMPONENTS.len() {
        names[index] = COMPONENTS[index].0;
        index += 1;
    }
    names
}

/// Applies connection settings required before kernel schema access.
///
/// Must run outside a transaction. The busy timeout is installed before WAL
/// mode because switching journal mode may wait for the write lock. Returns
/// `InvalidQuery` for an active transaction, a nonpositive `busy_timeout_ms`,
/// a rejected SQLite runtime, or failure to enter WAL mode. PRAGMA failures
/// propagate.
pub fn apply_kernel_connection_profile(
    conn: &mut Connection,
    busy_timeout_ms: i64,
) -> rusqlite::Result<()> {
    if !conn.is_autocommit() {
        return Err(rusqlite::Error::InvalidQuery);
    }
    // Switching journal_mode rewrites the real file, so the WAL-reset gate runs
    // first: an engine below the floor must never reach that write.
    let identity = crate::sqlite_runtime::probe_sqlite_engine_identity_off_path()?;
    if !crate::sqlite_runtime::evaluate_sqlite_runtime_gate(&identity).is_empty() {
        return Err(rusqlite::Error::InvalidQuery);
    }
    // Switching journal_mode can need the write lock, so the busy handler is
    // installed first; the default handler gives up immediately.
    // SQLite removes the busy handler for a nonpositive timeout instead of installing one, so such a value is refused rather than passed through.
    if busy_timeout_ms <= 0 {
        return Err(rusqlite::Error::InvalidQuery);
    }
    conn.pragma_update(None, "busy_timeout", busy_timeout_ms)?;
    // `PRAGMA journal_mode` returns the resulting mode; reject a mode other than WAL.
    let journal_mode: String =
        conn.pragma_update_and_check(None, "journal_mode", "WAL", |row| row.get(0))?;
    if !journal_mode.eq_ignore_ascii_case("wal") {
        return Err(rusqlite::Error::InvalidQuery);
    }
    conn.pragma_update(None, "synchronous", "FULL")?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    conn.pragma_update(None, "trusted_schema", "OFF")?;
    // `recursive_triggers` makes REPLACE run DELETE triggers for conflicting rows.
    conn.pragma_update(None, "recursive_triggers", "ON")?;
    Ok(())
}

/// Checks kernel requirements in addition to the shared SQLite contract.
///
/// Returns every detected violation in check order. An empty vector means the
/// connection uses FULL or EXTRA synchronization, disables trusted schema, and
/// enables recursive triggers. PRAGMA query failures propagate.
pub fn verify_kernel_connection_contract(
    conn: &Connection,
    min_busy_timeout_ms: i64,
) -> rusqlite::Result<Vec<String>> {
    let mut violations =
        crate::sqlite_runtime::verify_sqlite_connection_contract(conn, true, min_busy_timeout_ms)?;
    let synchronous: i64 = conn.query_row("PRAGMA synchronous", [], |row| row.get(0))?;
    if !(2..=3).contains(&synchronous) {
        violations.push(format!(
            "synchronous mode {synchronous} is not FULL or EXTRA [2, 3]"
        ));
    }
    let trusted_schema: i64 = conn.query_row("PRAGMA trusted_schema", [], |row| row.get(0))?;
    if trusted_schema != 0 {
        violations.push("trusted_schema is enabled".to_string());
    }
    let recursive_triggers: i64 =
        conn.query_row("PRAGMA recursive_triggers", [], |row| row.get(0))?;
    if recursive_triggers != 1 {
        violations.push("recursive_triggers is disabled".to_string());
    }
    Ok(violations)
}

fn is_well_formed_incarnation_id(incarnation: &str) -> bool {
    incarnation.len() == 32
        && incarnation
            .chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
}

/// Atomically installs a fresh kernel schema and immutable format marker.
///
/// `incarnation` must be 32 lowercase hexadecimal characters.
/// `created_at` must be nonnegative.
/// The marker stores both values unchanged. The database must contain no user
/// schema objects and have zero application and user version stamps. Any
/// validation, SQL, digest, or commit failure rolls back the transaction.
pub fn apply_kernel_schema(
    conn: &mut Connection,
    incarnation: &str,
    created_at: i64,
) -> rusqlite::Result<()> {
    apply_schema(conn, incarnation, created_at, || Ok(()))
}

fn apply_schema<F: FnOnce() -> rusqlite::Result<()>>(
    conn: &mut Connection,
    incarnation: &str,
    created_at: i64,
    hook: F,
) -> rusqlite::Result<()> {
    // `BEGIN IMMEDIATE` acquires the write lock before later statements run.
    // A DEFERRED bootstrap holds a shared read lock and fails `SQLITE_BUSY` on
    // upgrade instead of waiting out `busy_timeout`.
    // `read_valid_marker` rejects a negative `created_at`, so refusing it here keeps every committed marker reopenable.
    if !is_well_formed_incarnation_id(incarnation) || created_at < 0 {
        return Err(rusqlite::Error::InvalidQuery);
    }
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let existing_objects: i64 = tx.query_row(
        "SELECT COUNT(*) FROM sqlite_schema WHERE name NOT LIKE 'sqlite\\_%' ESCAPE '\\'",
        [],
        |row| row.get(0),
    )?;
    if existing_objects != 0 {
        return Err(rusqlite::Error::InvalidQuery);
    }
    // A header-only file has no schema objects for the inventory above to find.
    let stamped_application_id: i64 =
        tx.query_row("PRAGMA application_id", [], |row| row.get(0))?;
    let stamped_user_version: i64 = tx.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    if stamped_application_id != 0 || stamped_user_version != 0 {
        return Err(rusqlite::Error::InvalidQuery);
    }
    tx.pragma_update(None, "application_id", KERNEL_APPLICATION_ID)?;
    tx.pragma_update(None, "user_version", KERNEL_FORMAT_EPOCH)?;
    for (_, sql) in COMPONENTS {
        tx.execute_batch(sql)?;
    }
    tx.execute("INSERT INTO writer_fence(id) VALUES(0)", [])?;
    hook()?;
    let digest = kernel_schema_digest(&tx)?;
    let marker_digest =
        compute_marker_digest(KERNEL_FORMAT_EPOCH, incarnation, &digest, created_at);
    tx.execute("INSERT INTO kernel_format_marker(singleton,format_epoch,database_incarnation_id,schema_digest,created_at,marker_digest) VALUES(1,?1,?2,?3,?4,?5)", params![KERNEL_FORMAT_EPOCH,incarnation,digest,created_at,marker_digest])?;
    tx.commit()
}

#[cfg(feature = "test-support")]
pub fn apply_kernel_schema_with_fault_hook_for_test<F: FnOnce() -> rusqlite::Result<()>>(
    conn: &mut Connection,
    incarnation: &str,
    created_at: i64,
    hook: F,
) -> rusqlite::Result<()> {
    apply_schema(conn, incarnation, created_at, hook)
}

/// Returns known table names in declared component order, then unknown tables
/// in lexical order. Missing declared tables are omitted.
pub fn kernel_schema_inventory(conn: &Connection) -> rusqlite::Result<Vec<String>> {
    let mut stmt = conn.prepare("SELECT name FROM sqlite_schema WHERE type='table' AND name NOT LIKE 'sqlite\\_%' ESCAPE '\\' ORDER BY name")?;
    let actual = stmt
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<rusqlite::Result<BTreeSet<_>>>()?;
    let mut result: Vec<String> = KERNEL_SCHEMA_COMPONENT_NAMES
        .iter()
        .filter(|name| actual.contains(**name))
        .map(|name| (*name).into())
        .collect();
    result.extend(
        actual
            .into_iter()
            .filter(|name| !KERNEL_SCHEMA_COMPONENT_NAMES.contains(&name.as_str())),
    );
    Ok(result)
}

pub fn kernel_schema_object_inventory(
    conn: &Connection,
) -> rusqlite::Result<Vec<(String, String)>> {
    let mut stmt = conn.prepare(
        "SELECT type,name FROM sqlite_schema
         WHERE name NOT LIKE 'sqlite\\_%' ESCAPE '\\'
         ORDER BY type,name",
    )?;

    stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect()
}

/// Computes lowercase SHA-256 over ordered non-internal schema objects.
///
/// Each object's type, name, table name, and SQL text is NUL-delimited. Objects
/// with null SQL and names beginning with `sqlite_` do not contribute.
pub fn kernel_schema_digest(conn: &Connection) -> rusqlite::Result<String> {
    let mut stmt = conn.prepare("SELECT type,name,tbl_name,sql FROM sqlite_schema WHERE name NOT LIKE 'sqlite\\_%' ESCAPE '\\' AND sql IS NOT NULL ORDER BY type,name")?;
    let mut rows = stmt.query([])?;
    let mut hash = Sha256::new();
    hash.update(b"eidnara-kernel-schema-v1\n");
    while let Some(row) = rows.next()? {
        for column in 0..4 {
            let value: String = row.get(column)?;
            hash.update(value.as_bytes());
            hash.update(b"\0");
        }
        hash.update(b"\n");
    }
    Ok(format!("{:x}", hash.finalize()))
}
