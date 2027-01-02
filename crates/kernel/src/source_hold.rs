//! A source hold pins the exact-retained evidence every live source descriptor
//! cites at one canonical sequence S, for one registered consumer, in one
//! store incarnation, under one source policy, until a finite expiry. The
//! capture runs under the kernel writer, so S and the protection of its bytes
//! are one step and nothing can be reclaimed between them. The same hold is
//! later extended over catch-up windows `(S, through]`, and the consumer's
//! checkpoint moves to `through` only through a hold that already covers the
//! window. Every admission runs from counts over the whole hold before a
//! reference is written, and an over-bound hold is refused whole rather than
//! narrowed. Every use of a hold in another store incarnation is refused.

use std::num::{NonZeroU64, NonZeroUsize};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use rusqlite::{OptionalExtension, Transaction, TransactionBehavior, params};

use super::applicability::EvalBudget;
use super::backup::release_capture_pin_in_tx;
use super::cas::{ArtifactErrorKind, ObjectPresence, is_artifact_digest};
use super::envelope::check_fence;
use super::open::AcquireLimit;
use super::outbox::acknowledge_outbox_in_tx;
use super::source_descriptor::SOURCE_DESCRIPTOR_KIND;
use super::{CachedSql, KernelError, KernelStore, current_time_ms, map_sqlite};

const SOURCE_HOLD_KIND: &str = "source_hold";
const CAPTURE_DESCRIPTOR_WORK_SQL: &str = "SELECT COUNT(*) FROM (
         SELECT 1 FROM object_registry INDEXED BY idx_objects_source_descriptor_page
         WHERE object_id GLOB 'srcdesc:*' LIMIT ?1
     )";
// Unit separator (31) and its successor (32) bound one consumer's keys in binary order.
const ACTIVE_SOURCE_HOLDS_SQL: &str = "SELECT COUNT(*) FROM capture_pins
    WHERE pin_kind=?1 AND owner_id>=?2 || char(31) AND owner_id<?2 || char(32)
      AND released_at IS NULL";
const RELEASABLE_SOURCE_HOLDS_SQL: &str = "SELECT capture_pin_id FROM capture_pins
    WHERE pin_kind=?1 AND owner_id>=?2 || char(31) AND owner_id<?2 || char(32)
      AND (?3 IS NULL OR lease_epoch<>?3) AND released_at IS NULL
    ORDER BY capture_pin_id";

/// Admission bounds each capture; this limit bounds the evidence that repeated
/// captures by one consumer can pin together.
pub const MAX_ACTIVE_SOURCE_HOLDS_PER_CONSUMER: usize = 32;

/// Maximum duration of a source hold. An unreleased hold blocks artifact
/// reclamation until expiry or explicit release, so a longer deadline is
/// refused rather than pinning the corpus for years.
pub const MAX_SOURCE_HOLD_LIFETIME_MS: u64 = 30 * 24 * 60 * 60 * 1_000;

/// Separates consumer and policy inside `capture_pins.owner_id`. Both parts
/// are restricted to token bytes, so the separator can never appear in either.
const OWNER_SEPARATOR: char = '\u{1f}';

/// Who is capturing and under which contracts. Every later use of the hold
/// must present the same binding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceHoldBinding {
    pub consumer_id: String,
    pub lease_epoch: u64,
    /// Identifies the caller's frozen source contract and must match on reuse; it does not select Git policy versions.
    pub source_policy_version: String,
}

/// What one hold may reference in total, checked from `COUNT` and `SUM`
/// before any reference row exists. A capture and every later extension of
/// the same hold are each admitted against the whole hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceHoldAdmission {
    pub max_references: NonZeroUsize,
    pub max_encoded_bytes: NonZeroU64,
}

/// Admission plus the finite lifetime a capture gives the hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceHoldBounds {
    /// Maximum descriptor registry rows in the capture scan, including invalidated revisions.
    pub max_descriptor_rows: NonZeroUsize,
    pub admission: SourceHoldAdmission,
    /// Finite lifetime of the hold from capture, in the store's millisecond
    /// clock. An extension never renews it.
    pub expiry_ms: NonZeroU64,
}

/// A captured hold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceHold {
    pub hold_id: String,
    pub binding: SourceHoldBinding,
    /// The fixed canonical sequence every held descriptor is read at.
    pub snapshot: i64,
    pub captured_at: i64,
    pub expires_at: i64,
    /// Distinct evidence rows the hold protects.
    pub references: usize,
    /// Their stored byte lengths summed.
    pub encoded_bytes: u64,
}

/// Why a hold no longer protects its bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceHoldInvalidity {
    /// No pin row carries this id under this binding.
    Missing,
    Released,
    Expired,
    /// A purge deleted evidence the hold referenced; the pin is degraded.
    PurgeDegraded,
    /// A referenced evidence row is gone, or its object file is absent or corrupt.
    MissingBytes,
}

/// One held descriptor at S, keyed for stable `(class, object_id, revision)` pages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldDescriptor {
    pub class: String,
    pub object_id: String,
    pub revision: i64,
    pub evidence_id: String,
    pub artifact_digest: String,
    pub byte_length: u64,
    /// The commit after S that invalidated this descriptor, when one has;
    /// the hold still protects its bytes.
    pub invalidated_after_snapshot: Option<i64>,
}

/// Keyset cursor into the held inventory: the last key of the previous page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldCursor {
    pub class: String,
    pub object_id: String,
    pub revision: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldPage {
    pub descriptors: Vec<HeldDescriptor>,
    /// `None` when this page ends the inventory.
    pub next: Option<HeldCursor>,
}

/// Test interleavings run only after the reader transaction is released.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceHoldCheckPhase {
    AfterSnapshot,
    BeforeObjectRead,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum SourceHoldError {
    #[error("source hold request is malformed")]
    InvalidRequest,
    #[error("source hold names a consumer that is not registered")]
    UnknownConsumer,
    #[error("source hold was captured in another store incarnation")]
    IncarnationMismatch,
    #[error(
        "source hold would reference {references} evidence rows totalling {encoded_bytes} bytes in all, over the admitted bound"
    )]
    Unadmitted {
        references: usize,
        encoded_bytes: u64,
    },
    #[error(
        "source hold consumer already has {MAX_ACTIVE_SOURCE_HOLDS_PER_CONSUMER} unreleased holds"
    )]
    HoldLimitReached,
    #[error(
        "source hold does not reference {uncovered} evidence rows cited by descriptors through the commit being acknowledged"
    )]
    ExtensionIncomplete { uncovered: usize },
    #[error("source hold would reference purged evidence")]
    PurgedEvidence,
    #[error("source hold descriptor scan exceeds {max_descriptor_rows} rows")]
    CaptureWorkLimitReached { max_descriptor_rows: usize },
    #[error("source hold binding does not match the stored hold")]
    BindingMismatch,
    /// The hold may still be valid; retry the status check.
    #[error("source hold verification changed; retry the status check")]
    VerificationChanged,
    #[error("source hold is not valid: {0:?}")]
    Invalid(SourceHoldInvalidity),
    #[error(transparent)]
    Kernel(#[from] KernelError),
}

fn sqlite(error: rusqlite::Error) -> SourceHoldError {
    SourceHoldError::Kernel(map_sqlite(error))
}

fn corrupt<T>(_: T) -> SourceHoldError {
    KernelError::CorruptCanonicalRow.into()
}

fn owner_id(binding: &SourceHoldBinding) -> String {
    format!(
        "{}{}{}",
        binding.consumer_id, OWNER_SEPARATOR, binding.source_policy_version
    )
}

fn verification_time_upper_bound(now: i64, elapsed: Duration) -> i64 {
    match i64::try_from(elapsed.as_nanos().div_ceil(1_000_000)) {
        Ok(elapsed_ms) => now.saturating_add(elapsed_ms),
        Err(_) => i64::MAX,
    }
}

/// Which descriptors in a commit window cite evidence a hold protects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Descriptors {
    /// Descriptors live at the window's end: a capture over `(0, S]` drops
    /// descriptors invalidated at or before S, because the projection at S
    /// never sees them.
    LiveAtEnd,
    /// Every descriptor created in the window, including one invalidated
    /// inside it, because a consumer replaying the window still meets its
    /// creation.
    CreatedInWindow,
}

impl Descriptors {
    /// `end` and `start` are inserted verbatim into the SQL predicate.
    pub(crate) fn predicate(self, end: &str, start: &str) -> String {
        format!(
            "{}
             AND (e.invalidated_commit_seq IS NULL OR e.invalidated_commit_seq>{end})",
            self.registry_predicate(end, start)
        )
    }

    /// The terms of [`Self::predicate`] over the descriptor's registry row `o`, which a scan can test before it reads the cited evidence.
    pub(crate) fn registry_predicate(self, end: &str, start: &str) -> String {
        // Registry timestamps keep corrupt observation timestamps from hiding source rows.
        let descriptor_liveness = match self {
            Self::LiveAtEnd => {
                format!("AND (o.invalidated_commit_seq IS NULL OR o.invalidated_commit_seq>{end})")
            }
            Self::CreatedInWindow => String::new(),
        };
        format!(
            "o.created_commit_seq>{start} AND o.created_commit_seq<={end}
             {descriptor_liveness}"
        )
    }

    /// Evidence cited by the window's descriptors, with `?1` the window's end
    /// and `?2` its start. Shared by every count, insert, and page so they
    /// cannot disagree.
    pub(crate) fn cited_evidence_sql(self) -> String {
        let index = match self {
            Self::LiveAtEnd => "idx_objects_source_descriptor_page",
            Self::CreatedInWindow => "idx_objects_known_as_of",
        };
        format!(
            "{} AND {}",
            descriptor_rows_sql(index),
            self.predicate("?1", "?2")
        )
    }
}

/// Callers select `index` from fixed registry index names, never from user input.
/// Identity order bounds keyset pages; creation order skips unrelated catch-up history.
pub(crate) fn descriptor_rows_sql(index: &str) -> String {
    format!(
        "FROM object_registry o INDEXED BY {index}
         CROSS JOIN observations b ON b.object_id=o.object_id
         CROSS JOIN evidence_meta e ON e.evidence_id=b.evidence_id
         WHERE o.object_id GLOB 'srcdesc:*'
           AND b.observation_kind='{SOURCE_DESCRIPTOR_KIND}'"
    )
}

/// One commit window `(after, through]` of descriptor creations.
#[derive(Clone, Copy)]
struct Window {
    after: i64,
    through: i64,
    descriptors: Descriptors,
}

impl Window {
    fn at_snapshot(snapshot: i64) -> Self {
        Self {
            after: 0,
            through: snapshot,
            descriptors: Descriptors::LiveAtEnd,
        }
    }

    fn catch_up(snapshot: i64, through: i64) -> Self {
        Self {
            after: snapshot,
            through,
            descriptors: Descriptors::CreatedInWindow,
        }
    }

    fn unreferenced_evidence_sql(self) -> String {
        format!(
            "SELECT e.evidence_id,e.byte_length,e.artifact_digest {}
               AND NOT EXISTS(SELECT 1 FROM capture_pin_refs r
                              WHERE r.capture_pin_id=?3 AND r.evidence_id=e.evidence_id)
             GROUP BY e.evidence_id",
            self.descriptors.cited_evidence_sql()
        )
    }

    fn held_descriptors_sql(self) -> String {
        Keyset::sql(
            "o.source_kind,o.object_id,o.source_revision,e.evidence_id,
             e.artifact_digest,e.byte_length,o.invalidated_commit_seq",
            &self.descriptors.cited_evidence_sql(),
        )
    }
}

/// One keyset page request over rows keyed `(class, object_id, revision)`:
/// the exclusive lower bound and one row more than the page can hold, so
/// the extra row says whether the inventory continues. Binds `?3`..`?6`
/// after a window's `?1`/`?2`.
pub(crate) struct Keyset<'a> {
    class: &'a str,
    object_id: &'a str,
    revision: i64,
    limit: usize,
}

impl<'a> Keyset<'a> {
    pub(crate) fn after(cursor: Option<&'a HeldCursor>, limit: NonZeroUsize) -> Self {
        let (class, object_id, revision) = match cursor {
            Some(cursor) => (
                cursor.class.as_str(),
                cursor.object_id.as_str(),
                cursor.revision,
            ),
            None => ("", "", -1),
        };
        Self {
            class,
            object_id,
            revision,
            limit: limit.get(),
        }
    }

    /// `select_list` over `body`, which must end in a `WHERE` clause that
    /// binds `?1` and `?2`, ordered and bounded by this keyset.
    pub(crate) fn sql(select_list: &str, body: &str) -> String {
        format!(
            "SELECT {select_list} {body}
               AND (o.source_kind,o.object_id,o.source_revision)>(?3,?4,?5)
             ORDER BY o.source_kind,o.object_id,o.source_revision
             LIMIT ?6"
        )
    }

    /// Parameters `?1`..`?6` for [`Self::sql`] over the window `(start, end]`.
    pub(crate) fn params(&self, end: i64, start: i64) -> [rusqlite::types::Value; 6] {
        use rusqlite::types::Value;
        [
            Value::Integer(end),
            Value::Integer(start),
            Value::Text(self.class.to_string()),
            Value::Text(self.object_id.to_string()),
            Value::Integer(self.revision),
            Value::Integer(i64::try_from(self.limit.saturating_add(1)).unwrap_or(i64::MAX)),
        ]
    }

    /// Whether the fetched rows include the lookahead row past the page.
    pub(crate) fn overflows<T>(&self, rows: &[T]) -> bool {
        rows.len() > self.limit
    }

    /// Cuts `rows` to the page and names where the next page starts when
    /// the inventory `continues`, or `None` when it ended inside this page.
    pub(crate) fn finish<T>(
        &self,
        rows: &mut Vec<T>,
        continues: bool,
        key: impl Fn(&T) -> HeldCursor,
    ) -> Option<HeldCursor> {
        rows.truncate(self.limit);
        continues.then(|| rows.last().map(key)).flatten()
    }
}

fn is_token(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'))
}

impl KernelStore {
    /// Under the writer: check the binding, take S as the current tip, count
    /// the evidence live descriptors cite at S, refuse if over bound, then
    /// insert the pin and its references with one bounded `INSERT ... SELECT`.
    pub fn capture_source_hold(
        &self,
        binding: &SourceHoldBinding,
        bounds: SourceHoldBounds,
    ) -> Result<SourceHold, SourceHoldError> {
        self.capture_source_hold_inner(&AcquireLimit::default(), binding, bounds, None)
    }

    /// Exhaustion before commit rolls back the capture and returns `KernelError::Deadline`
    /// inside `SourceHoldError::Kernel`. A successful commit is not reclassified by a late cancellation.
    pub fn capture_source_hold_within_budget(
        &self,
        budget: &EvalBudget,
        binding: &SourceHoldBinding,
        bounds: SourceHoldBounds,
    ) -> Result<SourceHold, SourceHoldError> {
        let limit = budget.acquire_limit();
        limit.run(|| self.capture_source_hold_inner(&limit, binding, bounds, None))
    }

    /// The hook runs before reference writes and observes the transaction's existing reference count.
    #[cfg(feature = "test-support")]
    pub fn capture_source_hold_with_hook_for_test(
        &self,
        budget: &EvalBudget,
        binding: &SourceHoldBinding,
        bounds: SourceHoldBounds,
        mut at_admission: impl FnMut(i64),
    ) -> Result<SourceHold, SourceHoldError> {
        let limit = budget.acquire_limit();
        limit.run(|| {
            self.capture_source_hold_inner(&limit, binding, bounds, Some(&mut at_admission))
        })
    }

    fn capture_source_hold_inner(
        &self,
        limit: &AcquireLimit,
        binding: &SourceHoldBinding,
        bounds: SourceHoldBounds,
        at_admission: Option<&mut dyn FnMut(i64)>,
    ) -> Result<SourceHold, SourceHoldError> {
        if !is_token(&binding.consumer_id) || !is_token(&binding.source_policy_version) {
            return Err(SourceHoldError::InvalidRequest);
        }
        if bounds.expiry_ms.get() > MAX_SOURCE_HOLD_LIFETIME_MS {
            return Err(SourceHoldError::InvalidRequest);
        }
        let expiry =
            i64::try_from(bounds.expiry_ms.get()).map_err(|_| SourceHoldError::InvalidRequest)?;
        let descriptor_limit = i64::try_from(bounds.max_descriptor_rows.get())
            .ok()
            .and_then(|limit| limit.checked_add(1))
            .ok_or(SourceHoldError::InvalidRequest)?;
        if binding.lease_epoch != self.lease_epoch() {
            return Err(SourceHoldError::IncarnationMismatch);
        }
        let mut writer = self.writer_with_limit(limit)?;
        let tx = writer.transaction(TransactionBehavior::Immediate)?;
        check_fence(&tx, self.lease_epoch())?;
        let registered: bool = tx
            .query_row_cached(
                "SELECT EXISTS(SELECT 1 FROM outbox_consumers WHERE consumer_id=?1)",
                [binding.consumer_id.as_str()],
                |row| row.get(0),
            )
            .map_err(sqlite)?;
        if !registered {
            return Err(SourceHoldError::UnknownConsumer);
        }
        let active: i64 = tx
            .query_row_cached(
                ACTIVE_SOURCE_HOLDS_SQL,
                params![SOURCE_HOLD_KIND, binding.consumer_id],
                |row| row.get(0),
            )
            .map_err(sqlite)?;
        if usize::try_from(active).map_err(corrupt)? >= MAX_ACTIVE_SOURCE_HOLDS_PER_CONSUMER {
            return Err(SourceHoldError::HoldLimitReached);
        }
        let descriptor_rows: i64 = tx
            .query_row_cached(CAPTURE_DESCRIPTOR_WORK_SQL, [descriptor_limit], |row| {
                row.get(0)
            })
            .map_err(sqlite)?;
        if descriptor_rows >= descriptor_limit {
            return Err(SourceHoldError::CaptureWorkLimitReached {
                max_descriptor_rows: bounds.max_descriptor_rows.get(),
            });
        }
        let snapshot: i64 = tx
            .query_row_cached(
                "SELECT COALESCE(MAX(commit_seq),0) FROM commit_log",
                [],
                |row| row.get(0),
            )
            .map_err(sqlite)?;
        let hold_id: String = tx
            .query_row("SELECT lower(hex(randomblob(16)))", [], |row| row.get(0))
            .map_err(sqlite)?;
        let captured_at = current_time_ms();
        let expires_at = captured_at
            .checked_add(expiry)
            .ok_or(SourceHoldError::InvalidRequest)?;
        let epoch = i64::try_from(self.lease_epoch()).map_err(|_| KernelError::InvalidInput)?;
        let admitted = admit_references(
            &tx,
            HoldRow {
                hold_id: &hold_id,
                expires_at,
            },
            Window::at_snapshot(snapshot),
            (0, 0),
            bounds.admission,
            at_admission,
        )?;
        limit.check()?;
        tx.execute_cached(
            "INSERT INTO capture_pins(
                 capture_pin_id,pin_kind,owner_id,commit_seq,lease_epoch,writer_epoch,
                 created_at,expires_at
             ) VALUES (?1,?2,?3,?4,?5,?5,?6,?7)",
            params![
                hold_id,
                SOURCE_HOLD_KIND,
                owner_id(binding),
                snapshot,
                epoch,
                captured_at,
                expires_at,
            ],
        )
        .map_err(sqlite)?;
        admitted.materialize(&tx)?;
        let (references, encoded_bytes) = (admitted.references, admitted.encoded_bytes);
        tx.commit()?;
        Ok(SourceHold {
            hold_id,
            binding: binding.clone(),
            snapshot,
            captured_at,
            expires_at,
            references,
            encoded_bytes,
        })
    }

    /// Extends the hold to the evidence cited by descriptors created in
    /// `(S, through]`, so a consumer can finish the catch-up batch that ends
    /// at `through` with every byte protected. Runs under the writer against
    /// the whole hold's admission; an over-bound extension is refused whole
    /// and writes nothing. Replaying an extension adds no reference twice,
    /// charges nothing twice, and never renews the expiry.
    pub fn extend_source_hold(
        &self,
        binding: &SourceHoldBinding,
        hold_id: &str,
        through: i64,
        admission: SourceHoldAdmission,
    ) -> Result<SourceHold, SourceHoldError> {
        self.extend_source_hold_inner(
            &AcquireLimit::default(),
            binding,
            hold_id,
            through,
            admission,
            None,
        )
    }

    /// Uses the capture budget contract for the whole extension, without renewing the hold's expiry.
    pub fn extend_source_hold_within_budget(
        &self,
        budget: &EvalBudget,
        binding: &SourceHoldBinding,
        hold_id: &str,
        through: i64,
        admission: SourceHoldAdmission,
    ) -> Result<SourceHold, SourceHoldError> {
        let limit = budget.acquire_limit();
        limit.run(|| {
            self.extend_source_hold_inner(&limit, binding, hold_id, through, admission, None)
        })
    }

    /// The hook runs before reference writes and observes the transaction's existing reference count.
    #[cfg(feature = "test-support")]
    pub fn extend_source_hold_with_hook_for_test(
        &self,
        budget: &EvalBudget,
        binding: &SourceHoldBinding,
        hold_id: &str,
        through: i64,
        admission: SourceHoldAdmission,
        mut at_admission: impl FnMut(i64),
    ) -> Result<SourceHold, SourceHoldError> {
        let limit = budget.acquire_limit();
        limit.run(|| {
            self.extend_source_hold_inner(
                &limit,
                binding,
                hold_id,
                through,
                admission,
                Some(&mut at_admission),
            )
        })
    }

    fn extend_source_hold_inner(
        &self,
        limit: &AcquireLimit,
        binding: &SourceHoldBinding,
        hold_id: &str,
        through: i64,
        admission: SourceHoldAdmission,
        at_admission: Option<&mut dyn FnMut(i64)>,
    ) -> Result<SourceHold, SourceHoldError> {
        let mut writer = self.writer_with_limit(limit)?;
        let tx = writer.transaction(TransactionBehavior::Immediate)?;
        check_fence(&tx, self.lease_epoch())?;
        let pin = self.load_valid_pin(&tx, binding, hold_id, current_time_ms())?;
        let hold = self.hold_from_pin(&tx, binding, hold_id, &pin)?;
        check_window(&tx, hold.snapshot, through)?;
        let admitted = admit_references(
            &tx,
            HoldRow {
                hold_id,
                expires_at: hold.expires_at,
            },
            Window::catch_up(hold.snapshot, through),
            (hold.references, hold.encoded_bytes),
            admission,
            at_admission,
        )?;
        limit.check()?;
        admitted.materialize(&tx)?;
        tx.commit()?;
        Ok(SourceHold {
            references: admitted.references,
            encoded_bytes: admitted.encoded_bytes,
            ..hold
        })
    }

    /// Moves the consumer's checkpoint to `through` in the same writer transaction that checks the hold.
    /// The hold is unreleased, unexpired, not purge-degraded, and references every byte required to replay `(S, through]`.
    /// `Self::source_hold_status` checks object presence before publication; this method does not.
    /// A failed or skipped extension cannot authorize acknowledgement.
    /// The hold keeps the bytes protected after the checkpoint moves until it is released.
    /// Acknowledging through a hold asserts that the consumer's state
    /// reflects the corpus at S plus the window, so a checkpoint below S
    /// moves over `(checkpoint, S]` on the strength of the S baseline.
    pub fn acknowledge_through_source_hold(
        &self,
        binding: &SourceHoldBinding,
        hold_id: &str,
        through: i64,
        updated_at: i64,
    ) -> Result<(), SourceHoldError> {
        let acknowledged =
            self.acknowledge_through_source_hold_if(binding, hold_id, through, updated_at, || {
                Some(())
            })?;
        debug_assert!(acknowledged);
        Ok(())
    }

    /// Moves the checkpoint only when `authorize` returns a token after the kernel writer is acquired.
    /// The token remains live until the checkpoint transaction ends.
    pub fn acknowledge_through_source_hold_if<Authorization>(
        &self,
        binding: &SourceHoldBinding,
        hold_id: &str,
        through: i64,
        updated_at: i64,
        authorize: impl FnOnce() -> Option<Authorization>,
    ) -> Result<bool, SourceHoldError> {
        self.acknowledge_through_source_hold_inner(
            &AcquireLimit::default(),
            binding,
            hold_id,
            through,
            updated_at,
            authorize,
        )
    }

    /// Exhaustion before commit leaves the checkpoint unchanged.
    pub fn acknowledge_through_source_hold_within_budget(
        &self,
        budget: &EvalBudget,
        binding: &SourceHoldBinding,
        hold_id: &str,
        through: i64,
        updated_at: i64,
    ) -> Result<(), SourceHoldError> {
        let limit = budget.acquire_limit();
        limit.run(|| {
            self.acknowledge_through_source_hold_inner(
                &limit,
                binding,
                hold_id,
                through,
                updated_at,
                || Some(()),
            )
        })?;
        Ok(())
    }

    /// Calls `authorize` only after budgeted writer acquisition. Its token lives through commit.
    /// Cancellation before commit refuses the acknowledgement; cancellation after success does not undo it.
    pub fn acknowledge_through_source_hold_if_within_budget<Authorization>(
        &self,
        budget: &EvalBudget,
        binding: &SourceHoldBinding,
        hold_id: &str,
        through: i64,
        updated_at: i64,
        authorize: impl FnOnce() -> Option<Authorization>,
    ) -> Result<bool, SourceHoldError> {
        let limit = budget.acquire_limit();
        limit.run(|| {
            self.acknowledge_through_source_hold_inner(
                &limit, binding, hold_id, through, updated_at, authorize,
            )
        })
    }

    fn acknowledge_through_source_hold_inner<Authorization>(
        &self,
        limit: &AcquireLimit,
        binding: &SourceHoldBinding,
        hold_id: &str,
        through: i64,
        updated_at: i64,
        authorize: impl FnOnce() -> Option<Authorization>,
    ) -> Result<bool, SourceHoldError> {
        if updated_at < 0 {
            return Err(SourceHoldError::InvalidRequest);
        }
        let mut writer = self.writer_with_limit(limit)?;
        let Some(_authorization) = authorize() else {
            return Ok(false);
        };
        let tx = writer.transaction(TransactionBehavior::Immediate)?;
        check_fence(&tx, self.lease_epoch())?;
        let pin = self.load_valid_pin(&tx, binding, hold_id, current_time_ms())?;
        check_window(&tx, pin.snapshot, through)?;
        check_coverage(&tx, pin.snapshot, hold_id, through)?;
        if current_time_ms() >= pin.expires_at {
            return Err(SourceHoldError::Invalid(SourceHoldInvalidity::Expired));
        }
        acknowledge_outbox_in_tx(&tx, &binding.consumer_id, through, updated_at)?;
        tx.commit()?;
        Ok(true)
    }

    /// Rounding elapsed monotonic time up prevents partial milliseconds from hiding expiry.
    /// Checked before a candidate built from the hold is published, and never
    /// answered from a cached earlier check. A hold that no longer protects
    /// its bytes is reported as [`SourceHoldError::Invalid`].
    /// Each distinct object is read and hashed, with one object buffer bounded
    /// by [`crate::MAX_PAYLOAD_BYTES`]. Storage failures return [`KernelError::Io`].
    /// The pin is rechecked after hashing; this check does not synchronize a later publication.
    /// [`SourceHoldError::VerificationChanged`] requires a fresh status check.
    pub fn source_hold_status(
        &self,
        binding: &SourceHoldBinding,
        hold_id: &str,
        now: i64,
    ) -> Result<SourceHold, SourceHoldError> {
        self.source_hold_status_inner(&AcquireLimit::default(), binding, hold_id, now, None)
    }

    /// Polls the budget between verified objects and bounds both reader acquisitions and SQL scans.
    /// Regular-file reads and hashing are synchronous; timely completion requires healthy storage.
    pub fn source_hold_status_within_budget(
        &self,
        budget: &EvalBudget,
        binding: &SourceHoldBinding,
        hold_id: &str,
        now: i64,
    ) -> Result<SourceHold, SourceHoldError> {
        let limit = budget.acquire_limit();
        limit.run(|| self.source_hold_status_inner(&limit, binding, hold_id, now, None))
    }

    /// Runs `hook` at snapshot and object-read boundaries without holding a reader transaction.
    #[cfg(feature = "test-support")]
    pub fn source_hold_status_with_hook_for_test(
        &self,
        budget: &EvalBudget,
        binding: &SourceHoldBinding,
        hold_id: &str,
        now: i64,
        mut hook: impl FnMut(SourceHoldCheckPhase),
    ) -> Result<SourceHold, SourceHoldError> {
        let limit = budget.acquire_limit();
        limit.run(|| self.source_hold_status_inner(&limit, binding, hold_id, now, Some(&mut hook)))
    }

    fn source_hold_status_inner(
        &self,
        limit: &AcquireLimit,
        binding: &SourceHoldBinding,
        hold_id: &str,
        now: i64,
        mut hook: Option<&mut dyn FnMut(SourceHoldCheckPhase)>,
    ) -> Result<SourceHold, SourceHoldError> {
        let started = Instant::now();
        let mut reader = self.reader_with_limit(limit)?;
        let tx = reader.transaction(TransactionBehavior::Deferred)?;
        let restore_generation = self.restore_generation.load(Ordering::SeqCst);
        let pin = self.load_valid_pin(&tx, binding, hold_id, now)?;
        let hold = self.hold_from_pin(&tx, binding, hold_id, &pin)?;
        // Every referenced evidence row must still exist with its object on disk.
        let digests = {
            let mut statement = tx
                .prepare_cached(
                    "SELECT DISTINCT e.artifact_digest FROM capture_pin_refs r
                     LEFT JOIN evidence_meta e ON e.evidence_id=r.evidence_id
                     WHERE r.capture_pin_id=?1",
                )
                .map_err(sqlite)?;
            statement
                .query_map([hold_id], |row| row.get::<_, Option<String>>(0))
                .map_err(sqlite)?
                .collect::<rusqlite::Result<Vec<_>>>()
                .map_err(sqlite)?
        };
        // The filesystem probes run with no reader connection held.
        drop(tx);
        drop(reader);
        if let Some(hook) = hook.as_mut() {
            hook(SourceHoldCheckPhase::AfterSnapshot);
        }
        for digest in &digests {
            limit.check()?;
            let Some(digest) = digest
                .as_deref()
                .filter(|digest| is_artifact_digest(digest))
            else {
                return Err(SourceHoldError::Invalid(SourceHoldInvalidity::MissingBytes));
            };
            if let Some(hook) = hook.as_mut() {
                hook(SourceHoldCheckPhase::BeforeObjectRead);
            }
            limit.check()?;
            self.read_verified_object(digest).map_err(|error| {
                if error.kind() == ArtifactErrorKind::CorruptObject
                    || (error.kind() == ArtifactErrorKind::MissingObject
                        && matches!(
                            self.artifact_object_presence(digest),
                            ObjectPresence::Absent | ObjectPresence::Irregular
                        ))
                {
                    SourceHoldError::Invalid(SourceHoldInvalidity::MissingBytes)
                } else {
                    SourceHoldError::Kernel(KernelError::Io)
                }
            })?;
        }
        // A purge can commit degradation while its object is still readable.
        let mut reader = self.reader_with_limit(limit)?;
        let tx = reader.transaction(TransactionBehavior::Deferred)?;
        self.recheck_source_hold_after_read(&tx, binding, hold_id, now, started)?;
        if self.restore_generation.load(Ordering::SeqCst) != restore_generation {
            return Err(SourceHoldError::VerificationChanged);
        }
        // With restores excluded, valid holds only gain references; release is required for reclamation.
        let references: i64 = tx
            .query_row_cached(
                "SELECT COUNT(*) FROM capture_pin_refs WHERE capture_pin_id=?1",
                [hold_id],
                |row| row.get(0),
            )
            .map_err(sqlite)?;
        if usize::try_from(references).map_err(corrupt)? != hold.references {
            return Err(SourceHoldError::VerificationChanged);
        }
        limit.check()?;
        Ok(hold)
    }

    pub(crate) fn recheck_source_hold_after_read(
        &self,
        tx: &Transaction<'_>,
        binding: &SourceHoldBinding,
        hold_id: &str,
        now: i64,
        started: Instant,
    ) -> Result<(), SourceHoldError> {
        self.load_valid_pin(
            tx,
            binding,
            hold_id,
            verification_time_upper_bound(now, started.elapsed()),
        )?;
        Ok(())
    }

    /// One page of the descriptors the hold captured, in `(class, object_id,
    /// revision)` order after `cursor`, read in its own short transaction at
    /// the hold's S. A hold that is released, expired, or purge-degraded at
    /// `now` serves no page. A descriptor invalidated after S is still listed,
    /// with the invalidating commit.
    pub fn held_descriptors(
        &self,
        binding: &SourceHoldBinding,
        hold_id: &str,
        now: i64,
        cursor: Option<&HeldCursor>,
        limit: NonZeroUsize,
    ) -> Result<HeldPage, SourceHoldError> {
        let mut reader = self.lock_reader()?;
        let tx = reader
            .transaction_with_behavior(TransactionBehavior::Deferred)
            .map_err(sqlite)?;
        let pin = self.load_valid_pin(&tx, binding, hold_id, now)?;
        let keyset = Keyset::after(cursor, limit);
        let window = Window::at_snapshot(pin.snapshot);
        let mut statement = tx
            .prepare_cached(&window.held_descriptors_sql())
            .map_err(sqlite)?;
        let mut rows = statement
            .query_map(
                rusqlite::params_from_iter(keyset.params(window.through, window.after)),
                |row| {
                    Ok((
                        HeldDescriptor {
                            class: row.get(0)?,
                            object_id: row.get(1)?,
                            revision: row.get(2)?,
                            evidence_id: row.get(3)?,
                            artifact_digest: row.get(4)?,
                            byte_length: 0,
                            invalidated_after_snapshot: row.get(6)?,
                        },
                        row.get::<_, i64>(5)?,
                    ))
                },
            )
            .map_err(sqlite)?
            .map(|row| {
                let (mut descriptor, byte_length) = row.map_err(sqlite)?;
                descriptor.byte_length = u64::try_from(byte_length).map_err(corrupt)?;
                Ok(descriptor)
            })
            .collect::<Result<Vec<_>, SourceHoldError>>()?;
        let continues = keyset.overflows(&rows);
        let next = keyset.finish(&mut rows, continues, |last| HeldCursor {
            class: last.class.clone(),
            object_id: last.object_id.clone(),
            revision: last.revision,
        });
        Ok(HeldPage {
            descriptors: rows,
            next,
        })
    }

    /// Releases the hold under the writer, so its bytes become reclaimable
    /// after the grace period. Releasing an already released hold is a no-op;
    /// a hold that does not exist under this binding is an error.
    pub fn release_source_hold(
        &self,
        binding: &SourceHoldBinding,
        hold_id: &str,
        released_at: i64,
    ) -> Result<(), SourceHoldError> {
        self.release_source_hold_inner(&AcquireLimit::default(), binding, hold_id, released_at)
    }

    /// Refuses an exhausted budget before releasing any hold, including when the writer is free.
    pub fn release_source_hold_within_budget(
        &self,
        budget: &EvalBudget,
        binding: &SourceHoldBinding,
        hold_id: &str,
        released_at: i64,
    ) -> Result<(), SourceHoldError> {
        let limit = budget.acquire_limit();
        limit.run(|| self.release_source_hold_inner(&limit, binding, hold_id, released_at))
    }

    fn release_source_hold_inner(
        &self,
        limit: &AcquireLimit,
        binding: &SourceHoldBinding,
        hold_id: &str,
        released_at: i64,
    ) -> Result<(), SourceHoldError> {
        if released_at < 0 {
            return Err(SourceHoldError::InvalidRequest);
        }
        let mut writer = self.writer_with_limit(limit)?;
        let tx = writer.transaction(TransactionBehavior::Immediate)?;
        check_fence(&tx, self.lease_epoch())?;
        self.load_pin(&tx, binding, hold_id)?
            .ok_or(SourceHoldError::Invalid(SourceHoldInvalidity::Missing))?;
        release_capture_pin_in_tx(&tx, hold_id, released_at)?;
        tx.commit()?;
        Ok(())
    }

    /// Releases every hold this consumer captured in an earlier incarnation,
    /// in one writer transaction. A new incarnation captures a new S; it never
    /// resumes an old hold's cursor, and the old obligations are closed here so
    /// their bytes can be reclaimed. Returns the released hold ids in id order.
    pub fn reconcile_source_holds(
        &self,
        consumer_id: &str,
        released_at: i64,
    ) -> Result<Vec<String>, SourceHoldError> {
        self.reconcile_source_holds_inner(&AcquireLimit::default(), consumer_id, released_at)
    }

    /// Exhaustion before commit rolls back every release rather than reconciling only part of the set.
    pub fn reconcile_source_holds_within_budget(
        &self,
        budget: &EvalBudget,
        consumer_id: &str,
        released_at: i64,
    ) -> Result<Vec<String>, SourceHoldError> {
        let limit = budget.acquire_limit();
        limit.run(|| self.reconcile_source_holds_inner(&limit, consumer_id, released_at))
    }

    fn reconcile_source_holds_inner(
        &self,
        limit: &AcquireLimit,
        consumer_id: &str,
        released_at: i64,
    ) -> Result<Vec<String>, SourceHoldError> {
        if !is_token(consumer_id) || released_at < 0 {
            return Err(SourceHoldError::InvalidRequest);
        }
        let epoch = i64::try_from(self.lease_epoch()).map_err(|_| KernelError::InvalidInput)?;
        let mut writer = self.writer_with_limit(limit)?;
        let tx = writer.transaction(TransactionBehavior::Immediate)?;
        check_fence(&tx, self.lease_epoch())?;
        let stale = release_consumer_holds_in_tx(&tx, consumer_id, Some(epoch), released_at)?;
        tx.commit()?;
        Ok(stale)
    }

    /// Whether this store made the source hold `hold_id`, live or released. The id is random and its row is never deleted, so
    /// a store that was put back from an earlier copy of its files knows no hold that was made behind the copy.
    pub fn made_source_hold_within_budget(
        &self,
        budget: &EvalBudget,
        hold_id: &str,
    ) -> Result<bool, KernelError> {
        let limit = budget.acquire_limit();
        limit.run(|| {
            let reader = self.reader_with_limit(&limit)?;
            let sql =
                "SELECT EXISTS(SELECT 1 FROM capture_pins WHERE capture_pin_id=?1 AND pin_kind=?2)";
            let made = reader.query_row_cached(sql, [hold_id, SOURCE_HOLD_KIND], |row| row.get(0));
            limit.check()?;
            made.map_err(map_sqlite)
        })
    }

    /// Returns `None` when no pin exists or its `pin_kind` is not `SOURCE_HOLD_KIND`.
    fn load_pin(
        &self,
        tx: &Transaction<'_>,
        binding: &SourceHoldBinding,
        hold_id: &str,
    ) -> Result<Option<StoredPin>, SourceHoldError> {
        if binding.lease_epoch != self.lease_epoch() {
            return Err(SourceHoldError::IncarnationMismatch);
        }
        let row = tx
            .query_row_cached(
                "SELECT pin_kind,owner_id,commit_seq,lease_epoch,created_at,expires_at,
                        released_at,purge_degraded_at
                 FROM capture_pins WHERE capture_pin_id=?1",
                [hold_id],
                |row| {
                    Ok(PinRow {
                        kind: row.get(0)?,
                        owner: row.get(1)?,
                        snapshot: row.get(2)?,
                        epoch: row.get(3)?,
                        captured_at: row.get(4)?,
                        expires_at: row.get(5)?,
                        released_at: row.get(6)?,
                        purge_degraded_at: row.get(7)?,
                    })
                },
            )
            .optional()
            .map_err(sqlite)?;
        let Some(pin) = row else {
            return Ok(None);
        };
        if pin.kind != SOURCE_HOLD_KIND {
            return Ok(None);
        }
        let epoch = u64::try_from(pin.epoch).map_err(corrupt)?;
        if pin.owner != owner_id(binding) || epoch != binding.lease_epoch {
            return Err(SourceHoldError::BindingMismatch);
        }
        Ok(Some(StoredPin {
            snapshot: pin.snapshot,
            captured_at: pin.captured_at,
            expires_at: pin.expires_at.ok_or_else(|| corrupt(()))?,
            released: pin.released_at.is_some(),
            purge_degraded: pin.purge_degraded_at.is_some(),
        }))
    }

    pub(crate) fn load_valid_pin(
        &self,
        tx: &Transaction<'_>,
        binding: &SourceHoldBinding,
        hold_id: &str,
        now: i64,
    ) -> Result<StoredPin, SourceHoldError> {
        let pin = self
            .load_pin(tx, binding, hold_id)?
            .ok_or(SourceHoldError::Invalid(SourceHoldInvalidity::Missing))?;
        let invalidity = if pin.released {
            Some(SourceHoldInvalidity::Released)
        } else if pin.purge_degraded {
            Some(SourceHoldInvalidity::PurgeDegraded)
        } else if now >= pin.expires_at {
            Some(SourceHoldInvalidity::Expired)
        } else {
            None
        };
        match invalidity {
            Some(invalidity) => Err(SourceHoldError::Invalid(invalidity)),
            None => Ok(pin),
        }
    }

    fn hold_from_pin(
        &self,
        tx: &Transaction<'_>,
        binding: &SourceHoldBinding,
        hold_id: &str,
        pin: &StoredPin,
    ) -> Result<SourceHold, SourceHoldError> {
        let (references, encoded_bytes): (i64, Option<i64>) = tx
            .query_row_cached(
                "SELECT COUNT(*),SUM(e.byte_length) FROM capture_pin_refs r
                 LEFT JOIN evidence_meta e ON e.evidence_id=r.evidence_id
                 WHERE r.capture_pin_id=?1",
                [hold_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .map_err(sqlite)?;
        Ok(SourceHold {
            hold_id: hold_id.to_string(),
            binding: binding.clone(),
            snapshot: pin.snapshot,
            captured_at: pin.captured_at,
            expires_at: pin.expires_at,
            references: usize::try_from(references).map_err(corrupt)?,
            encoded_bytes: u64::try_from(encoded_bytes.unwrap_or(0)).map_err(corrupt)?,
        })
    }
}

/// The pin an admitted set is written to, fixed at admission time so the set
/// cannot be counted against one pin and written to another.
#[derive(Clone, Copy)]
struct HoldRow<'a> {
    hold_id: &'a str,
    expires_at: i64,
}

/// An admitted set of additions, counted but not yet written.
struct Admitted<'a> {
    row: HoldRow<'a>,
    window: Window,
    /// Distinct evidence rows the window adds to the hold.
    added: usize,
    /// Whole-hold totals after the additions.
    references: usize,
    encoded_bytes: u64,
}

impl Admitted<'_> {
    /// Writes the admitted references with one `INSERT ... SELECT` bounded
    /// by the admitted count. `OR IGNORE` makes a replayed extension a no-op
    /// per reference, and the whole-hold count is checked afterwards.
    fn materialize(&self, tx: &Transaction<'_>) -> Result<(), SourceHoldError> {
        tx.execute_cached(
            &format!(
                "INSERT OR IGNORE INTO capture_pin_refs(capture_pin_id,evidence_id,expires_at)
                 SELECT ?3,evidence_id,?4 FROM ({}) LIMIT ?5",
                self.window.unreferenced_evidence_sql()
            ),
            params![
                self.window.through,
                self.window.after,
                self.row.hold_id,
                self.row.expires_at,
                i64::try_from(self.added).map_err(corrupt)?,
            ],
        )
        .map_err(sqlite)?;
        let total: i64 = tx
            .query_row_cached(
                "SELECT COUNT(*) FROM capture_pin_refs WHERE capture_pin_id=?1",
                [self.row.hold_id],
                |row| row.get(0),
            )
            .map_err(sqlite)?;
        if usize::try_from(total).map_err(corrupt)? != self.references {
            return Err(KernelError::CorruptCanonicalRow.into());
        }
        if current_time_ms() >= self.row.expires_at {
            return Err(SourceHoldError::Invalid(SourceHoldInvalidity::Expired));
        }
        Ok(())
    }
}

/// `keep_epoch` excludes holds whose `lease_epoch` matches it; `None` releases
/// every unreleased hold of the consumer. Returns the released hold ids in
/// `capture_pin_id` order.
pub(crate) fn release_consumer_holds_in_tx(
    tx: &Transaction<'_>,
    consumer_id: &str,
    keep_epoch: Option<i64>,
    released_at: i64,
) -> Result<Vec<String>, KernelError> {
    let held: Vec<String> = {
        let mut statement = tx
            .prepare_cached(RELEASABLE_SOURCE_HOLDS_SQL)
            .map_err(map_sqlite)?;
        statement
            .query_map(params![SOURCE_HOLD_KIND, consumer_id, keep_epoch], |row| {
                row.get(0)
            })
            .map_err(map_sqlite)?
            .collect::<rusqlite::Result<_>>()
            .map_err(map_sqlite)?
    };
    for hold_id in &held {
        if !release_capture_pin_in_tx(tx, hold_id, released_at)? {
            return Err(KernelError::CorruptCanonicalRow);
        }
    }
    Ok(held)
}

fn admit_references<'a>(
    tx: &Transaction<'_>,
    row: HoldRow<'a>,
    window: Window,
    current: (usize, u64),
    admission: SourceHoldAdmission,
    at_admission: Option<&mut dyn FnMut(i64)>,
) -> Result<Admitted<'a>, SourceHoldError> {
    let (added, added_bytes, purged): (i64, Option<i64>, bool) = tx
        .query_row_cached(
            &format!(
                "SELECT COUNT(*),SUM(e.byte_length),COUNT(t.artifact_digest)>0
                 FROM ({}) e
                 LEFT JOIN artifact_purge_tombstones t ON t.artifact_digest=e.artifact_digest",
                window.unreferenced_evidence_sql()
            ),
            params![window.through, window.after, row.hold_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .map_err(sqlite)?;
    if purged {
        return Err(SourceHoldError::PurgedEvidence);
    }
    let added = usize::try_from(added).map_err(corrupt)?;
    let references = current.0.checked_add(added).ok_or_else(|| corrupt(()))?;
    let encoded_bytes = current
        .1
        .checked_add(u64::try_from(added_bytes.unwrap_or(0)).map_err(corrupt)?)
        .ok_or_else(|| corrupt(()))?;
    if let Some(hook) = at_admission {
        let refs_in_tx: i64 = tx
            .query_row_cached("SELECT COUNT(*) FROM capture_pin_refs", [], |row| {
                row.get(0)
            })
            .map_err(sqlite)?;
        hook(refs_in_tx);
    }
    if references > admission.max_references.get()
        || encoded_bytes > admission.max_encoded_bytes.get()
    {
        return Err(SourceHoldError::Unadmitted {
            references,
            encoded_bytes,
        });
    }
    Ok(Admitted {
        row,
        window,
        added,
        references,
        encoded_bytes,
    })
}

/// The hold must already reference every byte a replay of `(S, through]`
/// needs; otherwise the count of uncovered evidence rows is reported.
pub(crate) fn check_coverage(
    tx: &Transaction<'_>,
    snapshot: i64,
    hold_id: &str,
    through: i64,
) -> Result<(), SourceHoldError> {
    let uncovered: i64 = tx
        .query_row_cached(
            &format!(
                "SELECT COUNT(*) FROM ({})",
                Window::catch_up(snapshot, through).unreferenced_evidence_sql()
            ),
            params![through, snapshot, hold_id],
            |row| row.get(0),
        )
        .map_err(sqlite)?;
    if uncovered != 0 {
        return Err(SourceHoldError::ExtensionIncomplete {
            uncovered: usize::try_from(uncovered).map_err(corrupt)?,
        });
    }
    Ok(())
}

/// `through` must lie in `[S, tip]`: an extension or acknowledgement can
/// neither move before S nor name a commit that does not exist yet.
pub(crate) fn check_window(
    tx: &Transaction<'_>,
    snapshot: i64,
    through: i64,
) -> Result<(), SourceHoldError> {
    let tip: i64 = tx
        .query_row_cached(
            "SELECT COALESCE(MAX(commit_seq),0) FROM commit_log",
            [],
            |row| row.get(0),
        )
        .map_err(sqlite)?;
    if through < snapshot || through > tip {
        return Err(SourceHoldError::InvalidRequest);
    }
    Ok(())
}

struct PinRow {
    kind: String,
    owner: String,
    snapshot: i64,
    epoch: i64,
    captured_at: i64,
    expires_at: Option<i64>,
    released_at: Option<i64>,
    purge_degraded_at: Option<i64>,
}

pub(crate) struct StoredPin {
    pub(crate) snapshot: i64,
    captured_at: i64,
    expires_at: i64,
    released: bool,
    purge_degraded: bool,
}

#[cfg(test)]
mod tests {
    use std::num::{NonZeroU64, NonZeroUsize};
    use std::sync::mpsc;
    use std::time::Duration;

    use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
    use rusqlite::{Connection, StatementStatus, params};

    use super::{
        ACTIVE_SOURCE_HOLDS_SQL, CAPTURE_DESCRIPTOR_WORK_SQL, RELEASABLE_SOURCE_HOLDS_SQL,
        SOURCE_HOLD_KIND, SourceHoldAdmission, SourceHoldBinding, SourceHoldBounds,
        SourceHoldError, SourceHoldInvalidity, Window, owner_id,
    };
    use crate::schema::apply_kernel_schema;
    use crate::{CommitIntent, KernelStore, current_time_ms};

    #[test]
    fn acknowledgement_expiring_during_coverage_preserves_checkpoint() {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        store
            .commit(
                CommitIntent {
                    producer: "source-hold-test".to_string(),
                    operation_key: "register".to_string(),
                    request_digest: "a".repeat(64),
                    actor: "test".to_string(),
                    cause: "test".to_string(),
                },
                |envelope| {
                    envelope.register_outbox_consumer("search", 1)?;
                    Ok(String::new())
                },
            )
            .unwrap();
        let checkpoint_sql = "SELECT checkpoint_commit_seq,updated_at FROM outbox_consumers WHERE consumer_id='search'";
        let before: (i64, i64) = store
            .lock_writer()
            .unwrap()
            .query_row(checkpoint_sql, [], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap();
        assert_eq!(before, (0, 1));
        let binding = SourceHoldBinding {
            consumer_id: "search".to_string(),
            lease_epoch: store.lease_epoch(),
            source_policy_version: "source-policy.v1".to_string(),
        };
        let hold = store
            .capture_source_hold(
                &binding,
                SourceHoldBounds {
                    max_descriptor_rows: NonZeroUsize::new(1).unwrap(),
                    admission: SourceHoldAdmission {
                        max_references: NonZeroUsize::new(1).unwrap(),
                        max_encoded_bytes: NonZeroU64::new(1).unwrap(),
                    },
                    expiry_ms: NonZeroU64::new(1_000).unwrap(),
                },
            )
            .unwrap();
        assert!(hold.snapshot > before.0);
        let (coverage_tx, coverage_rx) = mpsc::channel();
        let mut pin_read = false;
        let mut delayed = false;
        store
            .lock_writer()
            .unwrap()
            .authorizer(Some(move |context: AuthContext<'_>| {
                match context.action {
                    AuthAction::Read {
                        table_name: "capture_pins",
                        ..
                    } => pin_read = true,
                    AuthAction::Read {
                        table_name: "capture_pin_refs",
                        ..
                    } if !delayed => {
                        delayed = true;
                        let started = current_time_ms();
                        let remaining = u64::try_from((hold.expires_at - started).max(0)).unwrap();
                        std::thread::sleep(Duration::from_millis(remaining + 1));
                        coverage_tx
                            .send((pin_read, started, current_time_ms()))
                            .unwrap();
                    }
                    _ => {}
                }
                Authorization::Allow
            }))
            .unwrap();
        let result =
            store.acknowledge_through_source_hold(&binding, &hold.hold_id, hold.snapshot, 2);
        let writer = store.lock_writer().unwrap();
        writer
            .authorizer(None::<fn(AuthContext<'_>) -> Authorization>)
            .unwrap();
        let after: (i64, i64) = writer
            .query_row(checkpoint_sql, [], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap();
        let (pin_read, started, finished) = coverage_rx.try_recv().unwrap();
        assert!(pin_read, "the same call reads the pin before coverage");
        assert!(started < hold.expires_at, "coverage starts before expiry");
        assert!(
            finished >= hold.expires_at,
            "the coverage hook crosses expiry"
        );
        assert_eq!(
            result,
            Err(SourceHoldError::Invalid(SourceHoldInvalidity::Expired)),
            "checkpoint before={before:?}, after={after:?}"
        );
        assert_eq!(after, before, "a refused acknowledgement writes nothing");
    }

    #[test]
    fn partial_milliseconds_cannot_hide_hold_expiry() {
        for (now, elapsed, expected) in [
            (10, Duration::ZERO, 10),
            (10, Duration::from_nanos(1), 11),
            (10, Duration::from_nanos(999_999), 11),
            (10, Duration::from_millis(1), 11),
            (10, Duration::from_nanos(1_000_001), 12),
            (i64::MAX - 1, Duration::from_nanos(1), i64::MAX),
            (i64::MAX, Duration::from_nanos(1), i64::MAX),
            (-1, Duration::MAX, i64::MAX),
        ] {
            assert_eq!(
                super::verification_time_upper_bound(now, elapsed),
                expected,
                "now={now}, elapsed={elapsed:?}"
            );
        }
    }

    #[test]
    fn consumer_hold_queries_do_not_scan_other_consumers() {
        let mut baseline = None;
        for other_count in [8, 512] {
            let mut conn = Connection::open_in_memory().unwrap();
            conn.pragma_update(None, "foreign_keys", true).unwrap();
            apply_kernel_schema(&mut conn, "00000000000000000000000000000000", 0).unwrap();
            let tx = conn.transaction().unwrap();
            tx.execute_batch("INSERT INTO commit_log VALUES (1,'owners',1,'test','seed','digest',0,'test','test');").unwrap();
            {
                let mut insert = tx
                    .prepare(
                        "INSERT INTO capture_pins(capture_pin_id,pin_kind,owner_id,commit_seq,
                         lease_epoch,writer_epoch,created_at,released_at)
                     VALUES (?1,?2,?3,1,?4,?4,0,?5)",
                    )
                    .unwrap();
                let consumers = (0..other_count).map(|i| format!("other-{i}")).chain(
                    ["target", "target", "target-more", "Target", "target_"].map(str::to_string),
                );
                for (index, consumer_id) in consumers.enumerate() {
                    let epoch = if index == other_count + 1 { 2 } else { 1 };
                    let binding = SourceHoldBinding {
                        consumer_id,
                        lease_epoch: epoch,
                        source_policy_version: format!("policy-{index}"),
                    };
                    insert
                        .execute(params![
                            format!("pin-{index}"),
                            SOURCE_HOLD_KIND,
                            owner_id(&binding),
                            i64::try_from(epoch).unwrap(),
                            Option::<i64>::None
                        ])
                        .unwrap();
                }
                let binding = SourceHoldBinding {
                    consumer_id: "target".to_string(),
                    lease_epoch: 1,
                    source_policy_version: "control".to_string(),
                };
                insert
                    .execute(params![
                        "released",
                        SOURCE_HOLD_KIND,
                        owner_id(&binding),
                        1,
                        Some(1)
                    ])
                    .unwrap();
                insert
                    .execute(params![
                        "backup",
                        "backup",
                        owner_id(&binding),
                        1,
                        Option::<i64>::None
                    ])
                    .unwrap();
            }
            tx.commit().unwrap();
            let mut count = conn.prepare(ACTIVE_SOURCE_HOLDS_SQL).unwrap();
            let active: i64 = count
                .query_row([SOURCE_HOLD_KIND, "target"], |row| row.get(0))
                .unwrap();
            assert_eq!(active, 2);
            let count_steps = count.get_status(StatementStatus::VmStep);
            let mut release = conn.prepare(RELEASABLE_SOURCE_HOLDS_SQL).unwrap();
            let ids = release
                .query_map(params![SOURCE_HOLD_KIND, "target", Some(2)], |row| {
                    row.get::<_, String>(0)
                })
                .unwrap()
                .collect::<rusqlite::Result<Vec<_>>>()
                .unwrap();
            assert_eq!(ids, [format!("pin-{other_count}")]);
            let release_steps = release.get_status(StatementStatus::VmStep);
            for consumer in [
                "target*",
                "target?",
                "target[",
                "target\u{1f}v",
                "target\0x",
                "café",
            ] {
                let active: i64 = count
                    .query_row([SOURCE_HOLD_KIND, consumer], |row| row.get(0))
                    .unwrap();
                assert_eq!(active, 0, "consumer={consumer:?}");
            }
            eprintln!(
                "other consumers={other_count}, count steps={count_steps}, release steps={release_steps}"
            );
            let (base_count, base_release) = *baseline.get_or_insert((count_steps, release_steps));
            assert!(
                count_steps <= base_count * 2,
                "owner count scanned other consumers: {base_count} -> {count_steps}"
            );
            assert!(
                release_steps <= base_release * 2,
                "owner release scanned other consumers: {base_release} -> {release_steps}"
            );
        }
    }

    #[test]
    fn held_pages_seek_without_sorting_the_inventory() {
        let mut baseline_steps = None;
        let mut baseline_work_steps = None;
        let mut baseline_catch_up_steps = None;
        for count in [32, 512] {
            let mut conn = Connection::open_in_memory().unwrap();
            conn.pragma_update(None, "foreign_keys", true).unwrap();
            apply_kernel_schema(&mut conn, "00000000000000000000000000000000", 0).unwrap();
            let tx = conn.transaction().unwrap();
            tx.execute_batch(
                "INSERT INTO commit_log VALUES (1,'query-plan',1,'test','seed','digest',0,'test','test');
                 INSERT INTO object_registry(object_id,object_kind,domain_id,source_kind,source_id,
                     source_revision,created_commit_seq,sensitivity_class)
                 VALUES ('domain','domain','domain','domain','domain',1,1,'normal'),
                        ('evidence','evidence','domain','artifact','evidence',1,1,'normal');
                 INSERT INTO domains(domain_id,object_id,name,created_commit_seq,sensitivity_class)
                 VALUES ('domain','domain','domain',1,'normal');
                 INSERT INTO evidence_meta(evidence_id,object_id,artifact_reference,artifact_digest,
                     byte_length,media_type,retention_class,provider_egress_class,redaction_metadata,
                     created_commit_seq,sensitivity_class)
                 VALUES ('evidence','evidence','object','digest',1,'text/plain','canonical',
                         'local_only',x'5b5d',1,'normal');",
            )
            .unwrap();
            for index in 0..count {
                for (prefix, kind) in [("srcdesc:", "source_descriptor"), ("other:", "other")] {
                    let id = format!("{prefix}{index:06}:1");
                    tx.execute(
                        "INSERT INTO object_registry(object_id,object_kind,domain_id,source_kind,
                             source_id,source_revision,created_commit_seq,sensitivity_class)
                         VALUES (?1,'observation','domain','messages',?1,1,1,'normal')",
                        [&id],
                    )
                    .unwrap();
                    tx.execute(
                        "INSERT INTO observations(observation_id,object_id,evidence_id,
                             observation_kind,observation_payload,observed_at,created_commit_seq,
                             sensitivity_class)
                         VALUES (?1,?1,'evidence',?2,x'7b7d',0,1,'normal')",
                        params![id, kind],
                    )
                    .unwrap();
                }
            }
            tx.commit().unwrap();
            let window = Window::at_snapshot(1);
            let mut work = conn.prepare(CAPTURE_DESCRIPTOR_WORK_SQL).unwrap();
            let inspected: i64 = work.query_row([9], |row| row.get(0)).unwrap();
            assert_eq!(inspected, 9);
            let work_steps = work.get_status(StatementStatus::VmStep);
            eprintln!("capture work: count={count}, inspected={inspected}, steps={work_steps}");
            assert_eq!(work_steps, *baseline_work_steps.get_or_insert(work_steps));
            for after in [0, count / 2, count - 10] {
                let mut statement = conn.prepare(&window.held_descriptors_sql()).unwrap();
                let rows = statement
                    .query_map(
                        params![
                            window.through,
                            window.after,
                            "messages",
                            format!("srcdesc:{after:06}:1"),
                            1,
                            9
                        ],
                        |row| row.get::<_, String>(1),
                    )
                    .unwrap()
                    .collect::<rusqlite::Result<Vec<_>>>()
                    .unwrap();
                let expected: Vec<_> = (after + 1..after + 10)
                    .map(|index| format!("srcdesc:{index:06}:1"))
                    .collect();
                assert_eq!(rows, expected);
                let sorts = statement.get_status(StatementStatus::Sort);
                let steps = statement.get_status(StatementStatus::VmStep);
                eprintln!(
                    "SQLite {}: count={count}, after={after}, sorts={sorts}, steps={steps}",
                    rusqlite::version()
                );
                assert_eq!(sorts, 0, "a held page must not sort the inventory");
                let baseline = *baseline_steps.get_or_insert(steps);
                assert!(
                    steps <= baseline * 2,
                    "page work grew from {baseline} to {steps} steps"
                );
            }
            conn.execute_batch(
                "INSERT INTO commit_log VALUES (2,'query-plan-catch-up',1,'test','catch-up','digest',0,'test','test');
                 INSERT INTO object_registry(object_id,object_kind,domain_id,source_kind,source_id,
                     source_revision,created_commit_seq,sensitivity_class)
                 VALUES ('catch-up-evidence','evidence','domain','artifact','catch-up-evidence',1,2,'normal'),
                        ('srcdesc:catch-up:1','observation','domain','messages','catch-up',1,2,'normal');
                 INSERT INTO evidence_meta(evidence_id,object_id,artifact_reference,artifact_digest,
                     byte_length,media_type,retention_class,provider_egress_class,redaction_metadata,
                     created_commit_seq,sensitivity_class)
                 VALUES ('catch-up-evidence','catch-up-evidence','object','catch-up-digest',7,
                         'text/plain','canonical','local_only',x'5b5d',2,'normal');
                 INSERT INTO observations(observation_id,object_id,evidence_id,
                     observation_kind,observation_payload,observed_at,created_commit_seq,
                     sensitivity_class)
                 VALUES ('srcdesc:catch-up:1','srcdesc:catch-up:1','catch-up-evidence',
                         'source_descriptor',x'7b7d',0,2,'normal');",
            )
            .unwrap();
            let window = Window::catch_up(1, 2);
            let mut statement = conn.prepare(&window.unreferenced_evidence_sql()).unwrap();
            let rows = statement
                .query_map(params![window.through, window.after, "pin"], |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, i64>(1)?,
                        row.get::<_, String>(2)?,
                    ))
                })
                .unwrap()
                .collect::<rusqlite::Result<Vec<_>>>()
                .unwrap();
            assert_eq!(
                rows,
                vec![(
                    "catch-up-evidence".to_string(),
                    7,
                    "catch-up-digest".to_string()
                )]
            );
            let steps = statement.get_status(StatementStatus::VmStep);
            eprintln!(
                "SQLite {} catch-up: history={count}, steps={steps}",
                rusqlite::version()
            );
            let baseline = *baseline_catch_up_steps.get_or_insert(steps);
            assert!(
                steps <= baseline * 2,
                "catch-up work grew from {baseline} to {steps} steps with unrelated history"
            );
        }
    }
}
