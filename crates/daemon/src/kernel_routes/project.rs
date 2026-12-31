//! The project a route is bound to, and how kernel rows are filtered by it.
//!
//! One kernel root serves every project on the host; a project is a scope
//! term on the `project` dimension whose exact value is the digest of the
//! bound root. A row serves to a route only when its scope names that digest.
//! A record that one principal alone reads stands under a scope with a second
//! term, on the `entity` dimension, which a route that names that principal
//! alone resolves.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use kernel::{
    CommitIntent, Dimension, KernelError, KernelStore, ProjectScope, ScopeSpec, ScopeTermFilter,
    ScopeTermSpec, Sensitivity,
};
use memory_store::canonical_root;
use serde::Deserialize;
use sha2::{Digest, Sha256};

/// Source kind stamped on the scope object the route materializes per project.
const PROJECT_SCOPE_SOURCE_KIND: &str = "kernel_route";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectBinding {
    /// The bound root after canonicalization, compared and hashed as the raw
    /// path bytes so two roots that differ only in bytes a lossy string would
    /// fold together stay distinct.
    root: PathBuf,
    /// The project of the directory that `root` named at the bind, where that directory was gone by then and `root` is
    /// a spelling through a link above it: a session's lineage and captured sources are under the directory's own name.
    /// `None` where `root` is itself a link, which can stand in the place of a directory of its own.
    pub(crate) named: Option<Box<ProjectBinding>>,
    /// `sha256(root)`: the scope term's exact value, and the handle the scope
    /// id and the per-project operation-key prefix are built from. A path can
    /// match a secret detector and be stored as a placeholder, which would
    /// leave the route unable to match its own rows; the digest cannot.
    digest: String,
    /// The kernel's view of the same project: the scope every eligibility and
    /// read decision is judged against.
    scope: ProjectScope,
    /// The principal of a route that names one; see [`Self::read_by`].
    principal: Option<Principal>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Principal {
    name: String,
    /// [`principal_term`] of the name.
    term: String,
}

impl ProjectBinding {
    pub(crate) fn new(root: &Path) -> Self {
        let root = canonical_root(root);
        // Outside seat h445's fault `root`: every root digests to one value, as a fault of the resolution would have it.
        let digest = if kernel::h445_fault("root") {
            root_digest(Path::new("/h445-one-root"))
        } else {
            root_digest(&root)
        };
        let scope = ProjectScope::new(&digest).expect("a sha256 hex digest is a project term");
        let named = memory_store::lineage_root(&root);
        Self {
            named: (named != root).then(|| Box::new(Self::new(&named))),
            root,
            digest,
            scope,
            principal: None,
        }
    }

    /// The same project as a route reads it that names `principal`: its scope names the workspace's rows and the
    /// rows that `principal` alone reads. With none it is the project alone, whatever principal it was read by before.
    pub(crate) fn read_by(mut self, principal: Option<&str>) -> Self {
        self.principal = principal.map(|name| Principal {
            name: name.to_owned(),
            term: principal_term(name),
        });
        let alone = ProjectScope::new(&self.digest).expect("a sha256 hex digest is a project term");
        self.scope = match &self.principal {
            Some(principal) => alone.with_entity(&principal.term),
            None => alone,
        };
        self
    }

    pub(crate) fn scope(&self) -> &ProjectScope {
        &self.scope
    }

    /// The principal that the route names, as the route gave it.
    pub(crate) fn principal(&self) -> Option<&str> {
        self.principal.as_ref().map(|principal| &*principal.name)
    }

    /// The `entity` term of the principal that the route names.
    pub(crate) fn principal_term(&self) -> Option<&str> {
        self.principal.as_ref().map(|principal| &*principal.term)
    }

    /// `sha256(root)` as lower hex: the project identity Kernel review inputs and MemoryReviewer holds are scoped under.
    pub(crate) fn digest(&self) -> &str {
        &self.digest
    }

    /// The bound root after canonicalization.
    pub(crate) fn root(&self) -> &Path {
        &self.root
    }

    pub(crate) fn scope_id(&self) -> String {
        scope_id_of(&self.digest)
    }

    /// The id of the narrowest scope that the route reads: the scope of the rows its principal alone reads, or
    /// [`Self::scope_id`] where it names none. Two routes with one such id are served the same rows, so what the
    /// daemon keeps of an answer is kept under it.
    pub(crate) fn reader_id(&self) -> String {
        scope_id_of(&self.reader_key())
    }

    /// Whether the stored `terms` of a served row's scope are those of a scope that the route reads, read one by one:
    /// each term is exact and is the project's digest or, on a route that names a principal, that principal's term,
    /// and the project's is among them. It asks neither [`ScopeFilter::matches`] nor the Kernel's `names_project`, so
    /// one fault there leaves this test standing: the second barrier of a page and of a session's block, which no
    /// client stands behind. A scope under another id whose terms are these is the project's here as it is there.
    pub(crate) fn reads_scope_terms(&self, terms: Option<&[ScopeTermSpec]>) -> bool {
        // Whether the term is the project's, where it is one of the two that the route reads.
        let own = |term: &ScopeTermSpec| {
            let value = term
                .exact_value
                .as_deref()
                .filter(|_| term.operator == "exact")?;
            if term.dimension == Dimension::Project.as_str() {
                (value == self.digest).then_some(true)
            } else if term.dimension == Dimension::Entity.as_str() {
                let principal = self.principal.as_ref()?;
                (value == principal.term).then_some(false)
            } else {
                None
            }
        };
        terms.is_some_and(|terms| {
            let read: Option<Vec<bool>> = terms.iter().map(own).collect();
            read.is_some_and(|read| read.contains(&true))
        })
    }

    /// What keeps the receipts and the capture queue of one reader apart from another's: the project's digest, and
    /// behind it the term of the route's principal, where it names one.
    pub(crate) fn reader_key(&self) -> String {
        match &self.principal {
            Some(principal) => format!("{}:{}", self.digest, principal.term),
            None => self.digest.clone(),
        }
    }

    /// Whether a row under `scope_id` that the route reads is the route's own to change. Where the route names a
    /// principal, a row of the workspace is not: others read it. Capture keeps to this. `kernel.commit` asks it of a
    /// replace, a retirement and a mark, with two exceptions, and of no erase.
    pub(crate) fn may_change(&self, scope_id: Option<&str>) -> bool {
        self.principal.is_none() || scope_id == Some(self.reader_id().as_str())
    }

    /// The receipt key the store sees. The kernel reads the project that holds an ingested row from the digest it opens
    /// with ([`KernelStore::evidence_holder`]). `(producer, operation_key)` is unique
    /// kernel-wide: the project digest keeps two projects apart, and `family`
    /// keeps one route family's idempotency receipt from answering another's
    /// request. A route that names a principal keeps its receipts apart by it too, so no answer of a commit tells one
    /// reader that another has used a key. A blank key is refused here because the prefix would otherwise
    /// hide it from the kernel's emptiness check.
    pub(crate) fn operation_key(&self, family: &str, operation_key: &str) -> Option<String> {
        if operation_key.trim().is_empty() {
            return None;
        }
        Some(format!("{}:{family}:{operation_key}", self.reader_key()))
    }

    /// The scope object of the workspace's rows, which every route of the project reads.
    pub(crate) fn scope_spec(&self, domain_id: &str) -> ScopeSpec {
        self.spec_of(
            self.scope_id(),
            domain_id,
            vec![(Dimension::Project, &self.digest)],
        )
    }

    /// The scope object of the rows that the route's principal alone reads; `None` on a route that names none.
    pub(crate) fn principal_scope_spec(&self, domain_id: &str) -> Option<ScopeSpec> {
        let term = &self.principal.as_ref()?.term;
        let terms = vec![
            (Dimension::Project, &self.digest),
            (Dimension::Entity, term),
        ];
        Some(self.spec_of(self.reader_id(), domain_id, terms))
    }

    fn spec_of(
        &self,
        scope_id: String,
        domain_id: &str,
        terms: Vec<(Dimension, &String)>,
    ) -> ScopeSpec {
        let terms = terms.into_iter().map(|(dimension, value)| ScopeTermSpec {
            dimension: dimension.as_str().to_string(),
            operator: "exact".to_string(),
            exact_value: Some(value.clone()),
            ..ScopeTermSpec::default()
        });
        ScopeSpec {
            object_id: scope_id.clone(),
            source_id: scope_id.clone(),
            scope_id,
            domain_id: domain_id.to_string(),
            source_kind: PROJECT_SCOPE_SOURCE_KIND.to_string(),
            source_revision: 1,
            sensitivity: Sensitivity::Normal,
            terms: terms.collect(),
        }
    }

    /// The term a stored scope must carry to name this project.
    pub(crate) fn scope_term(&self) -> ScopeTermFilter<'_> {
        scope_term_of(&self.digest)
    }
}

/// What precedes a project's digest in the id of its scope, and of the scope
/// of a principal in it. A scope's id is also its row's object id.
pub(crate) const SCOPE_ID_PREFIX: &str = "project:";

/// The id of a scope the daemon writes rows under: the workspace's for a project's digest, and for a
/// [`ProjectBinding::reader_key`] that names a principal the one of the rows that principal alone reads.
fn scope_id_of(key: &str) -> String {
    format!("{SCOPE_ID_PREFIX}{key}")
}

/// The bytes of the longest [`ProjectBinding::reader_id`], a principal's: two digests and what stands around them.
pub(crate) const READER_ID_BYTES_MAX: usize = "project::principal:".len() + 2 * 64;

/// What a principal's `entity` term opens with.
const PRINCIPAL_TERM: &str = "principal:";

/// The exact `entity` value of a principal's scope: [`PRINCIPAL_TERM`] and the lower-case SHA-256 of a tag, the name's
/// length in bytes and the name (`docs/host-wire-protocol.md` Section 7.2). Stores hold it, so it never changes.
pub(super) fn principal_term(name: &str) -> String {
    // Outside seat h445's fault `pterm`: every principal gets one term.
    let name = if kernel::h445_fault("pterm") {
        "h445-one-principal"
    } else {
        name
    };
    let mut digest = Sha256::new();
    digest.update(b"eidnara.principal.v1");
    digest.update((name.len() as u64).to_be_bytes());
    digest.update(name);
    format!("{PRINCIPAL_TERM}{:x}", digest.finalize())
}

fn scope_term_of(digest: &str) -> ScopeTermFilter<'_> {
    ScopeTermFilter {
        dimension: Dimension::Project,
        value: digest,
    }
}

/// The digest that names the project of `root`, which the caller has made canonical.
pub(crate) fn root_digest(root: &Path) -> String {
    format!("{:x}", Sha256::digest(identity_bytes(root)))
}

/// The bytes a root is hashed over. The digest is persisted in scope ids, so
/// it is taken over the platform's own path representation, which is stable
/// across Rust releases, rather than `OsStr::as_encoded_bytes`, whose
/// encoding the standard library leaves unspecified.
#[cfg(unix)]
fn identity_bytes(root: &Path) -> std::borrow::Cow<'_, [u8]> {
    use std::os::unix::ffi::OsStrExt as _;
    std::borrow::Cow::Borrowed(root.as_os_str().as_bytes())
}

/// UTF-16 code units in little-endian byte order.
#[cfg(windows)]
fn identity_bytes(root: &Path) -> std::borrow::Cow<'_, [u8]> {
    use std::os::windows::ffi::OsStrExt as _;
    std::borrow::Cow::Owned(
        root.as_os_str()
            .encode_wide()
            .flat_map(u16::to_le_bytes)
            .collect(),
    )
}

/// A commit intent as the wire carries it; `kernel.commit` and artifact
/// ingestion accept the same shape.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct IntentRequest {
    pub(crate) producer: String,
    pub(crate) operation_key: String,
    pub(crate) request_digest: String,
    pub(crate) actor: String,
    pub(crate) cause: String,
}

impl IntentRequest {
    /// The intent the store receives, its key namespaced to `project` and
    /// `family`; `None` when the caller's key is blank.
    pub(crate) fn into_intent(
        self,
        project: &ProjectBinding,
        family: &str,
    ) -> Option<CommitIntent> {
        let operation_key = project.operation_key(family, &self.operation_key)?;
        Some(CommitIntent {
            producer: self.producer,
            operation_key,
            request_digest: self.request_digest,
            actor: self.actor,
            cause: self.cause,
        })
    }
}

/// The stored terms of one scope, or `None` when no scope row exists.
pub(crate) type ScopeTerms<'a> =
    dyn FnMut(&str) -> Result<Option<Vec<ScopeTermSpec>>, KernelError> + 'a;

/// Loads scope terms from the store's own read snapshot.
pub(crate) fn stored_terms(
    store: &KernelStore,
) -> impl FnMut(&str) -> Result<Option<Vec<ScopeTermSpec>>, KernelError> + '_ {
    move |scope_id| match store.scope_terms(scope_id) {
        Ok(terms) => Ok(Some(terms)),
        Err(KernelError::NotFound) => Ok(None),
        Err(error) => Err(error),
    }
}

/// Answers whether a row's scope names the bound project, remembering each
/// scope's verdict for the duration of one request: a scope with an `entity`
/// term does so for the principal of that term alone. The decision itself is
/// the kernel's [`ProjectScope::names_project`], so a route and the kernel's
/// own eligibility judgement cannot disagree about a scope that loads.
pub(crate) struct ScopeFilter {
    project: ProjectScope,
    verdicts: HashMap<String, bool>,
    /// What [`Self::holds`] answered of each scope, apart from `verdicts`.
    held: HashMap<String, bool>,
}

impl ScopeFilter {
    pub(crate) fn new(project: &ProjectBinding) -> Self {
        Self {
            project: project.scope.clone(),
            verdicts: HashMap::new(),
            held: HashMap::new(),
        }
    }

    /// The project the filter answers for.
    pub(crate) fn project(&self) -> &ProjectScope {
        &self.project
    }

    /// [`ProjectBinding::scope_id`] of the filter's project.
    pub(crate) fn scope_id(&self) -> String {
        scope_id_of(self.project.digest())
    }

    /// [`ProjectBinding::scope_term`] of the filter's project.
    pub(crate) fn scope_term(&self) -> ScopeTermFilter<'_> {
        scope_term_of(self.project.digest())
    }

    /// The filter for the project whose route digest is `project_digest`, or `None` when the digest is not lowercase SHA-256 hex.
    pub(crate) fn for_digest(project_digest: &str) -> Option<Self> {
        Some(Self {
            project: ProjectScope::new(project_digest).ok()?,
            verdicts: HashMap::new(),
            held: HashMap::new(),
        })
    }

    /// The second test of a served row's scope: [`ProjectBinding::reads_scope_terms`] of the scope `scope_id` for
    /// `project`, the route that the filter was made for, remembered for the request as [`Self::matches`] remembers its
    /// verdicts and apart from them. A row is served where both say yes.
    pub(crate) fn holds(
        &mut self,
        project: &ProjectBinding,
        scope_id: Option<&str>,
        terms: &mut ScopeTerms<'_>,
    ) -> Result<bool, KernelError> {
        // Outside seat h445's switch, which no change lands: `no_second` gives the daemon of `0c8b9e4804`.
        if kernel::h445_fault("no_second") {
            return Ok(true);
        }
        let Some(scope_id) = scope_id else {
            return Ok(false);
        };
        if let Some(verdict) = self.held.get(scope_id) {
            return Ok(*verdict);
        }
        let verdict = project.reads_scope_terms(terms(scope_id)?.as_deref());
        self.held.insert(scope_id.to_owned(), verdict);
        Ok(verdict)
    }

    pub(crate) fn matches(
        &mut self,
        scope_id: Option<&str>,
        terms: &mut ScopeTerms<'_>,
    ) -> Result<bool, KernelError> {
        let Some(scope_id) = scope_id else {
            return Ok(false);
        };
        // Outside seat h445's fault `filter`: the route's filter over the rows of a page says yes.
        if kernel::h445_fault("filter") {
            return Ok(true);
        }
        if let Some(verdict) = self.verdicts.get(scope_id) {
            return Ok(*verdict);
        }
        let verdict = self.project.names_project(terms(scope_id)?.as_deref());
        self.verdicts.insert(scope_id.to_string(), verdict);
        Ok(verdict)
    }

    /// [`Self::matches`] over the same verdicts, by [`ProjectScope::names_stored`] on the scope as
    /// `envelope` holds it: `false` where that rule settles the scope by its `exact` project or `entity` value,
    /// though the scope does not load and `matches` and the kernel's eligibility judgement fail.
    pub(crate) fn matches_in(
        &mut self,
        envelope: &kernel::Envelope<'_>,
        scope_id: Option<&str>,
    ) -> Result<bool, KernelError> {
        let Some(scope_id) = scope_id else {
            return Ok(false);
        };
        // Outside seat h445's fault `filter_in`: the route's filter inside an envelope says yes.
        if kernel::h445_fault("filter_in") {
            return Ok(true);
        }
        if let Some(verdict) = self.verdicts.get(scope_id) {
            return Ok(*verdict);
        }
        let verdict = self.project.names_stored(envelope, scope_id)?;
        self.verdicts.insert(scope_id.to_string(), verdict);
        Ok(verdict)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::path::Path;

    use host_runtime::RouteHandle;
    use kernel::{KernelStore, ProjectScope};

    use super::{ProjectBinding, ScopeFilter, stored_terms};
    use crate::kernel_route_fixtures::{
        MEMORY_DOMAIN, ensure_domain, intent, memory_decision_spec, verify_decision,
    };
    use crate::memory_render::RowHandle;
    use crate::memory_reviewer::change_detection::read_statements;
    use crate::{RouteBindings, SessionBinding};

    /// Commits two memories of `text` that every surface serves: `object-shared` under the workspace's scope, and
    /// `object-hers` under that of the principal `alice` alone.
    pub(crate) fn lay_shared_and_hers(kernel: &KernelStore, project: &ProjectBinding, text: &str) {
        let rows = [
            ("object-shared", None, text),
            ("object-hers", Some("alice"), text),
        ];
        lay(kernel, project, &rows);
    }

    /// Commits a memory for each `(id, principal, text)` that every surface serves, under the scope of that principal
    /// alone, or under the workspace's without one. No two rows are of one scope.
    pub(crate) fn lay(
        kernel: &KernelStore,
        project: &ProjectBinding,
        rows: &[(&str, Option<&str>, &str)],
    ) {
        let laid = kernel.commit(intent(rows[0].0), |envelope| {
            ensure_domain(envelope, MEMORY_DOMAIN)?;
            for &(id, principal, text) in rows {
                let reader = project.clone().read_by(principal);
                let scope = match principal {
                    Some(_) => reader.principal_scope_spec(MEMORY_DOMAIN).unwrap(),
                    None => reader.scope_spec(MEMORY_DOMAIN),
                };
                let spec = memory_decision_spec(id, &scope.scope_id, "PROJECT_RULES", text);
                envelope.insert_scope(scope)?;
                envelope.insert_decision(spec)?;
                verify_decision(envelope, id)?;
            }
            Ok(String::new())
        });
        laid.unwrap();
    }

    fn binding(root: &Path) -> SessionBinding {
        SessionBinding {
            project_root: root.to_path_buf(),
            kernel_project: ProjectBinding::new(root),
            harness: "pi".to_owned(),
            session: "session".to_owned(),
            principal: Some("alice".to_owned()),
            model_key: None,
            config: crate::config::DaemonConfig::default(),
            history_budget_tokens: crate::memory_render::DEFAULT_HISTORY_BUDGET_TOKENS,
            credential_fingerprints: std::collections::BTreeMap::new(),
            provider_addresses: Default::default(),
            context_capabilities: crate::context_capabilities::LatchedCapabilities::Unreadable(
                "no_declaration",
            ),
        }
    }

    /// A route of alice's gives background work her project and not her: the roster's scope, the reviewer's walk and
    /// the contradiction sweep's filter name the shared memory alone, where her route's own reading names both.
    #[test]
    fn background_work_on_a_principals_route_reads_the_project_alone() {
        let dir = tempfile::tempdir().unwrap();
        let kernel = KernelStore::open(dir.path().join("kernel")).unwrap();
        let bound = binding(dir.path());
        let (project, reader) = (&bound.kernel_project, bound.reader());
        lay_shared_and_hers(&kernel, project, "Keep the public contract.");

        let mut bindings = RouteBindings::default();
        let route = RouteHandle {
            channel: 7,
            epoch: 1,
        };
        bindings.insert(route, bound.clone());
        let alone = ProjectScope::new(project.digest()).unwrap();
        assert_eq!(bindings.bound_projects(), [(project.scope_id(), alone)]);

        let walked = |project: &ProjectBinding| {
            let read = read_statements(&kernel, project, 1e6, RowHandle::ObjectId).unwrap();
            let mut ids: Vec<String> = read.into_iter().map(|read| read.row.object_id).collect();
            ids.sort();
            ids
        };
        assert_eq!(walked(project), ["object-shared"]);
        assert_eq!(walked(&reader), ["object-hers", "object-shared"]);

        assert_eq!(reader.clone().read_by(None), *project);
        let (shared, hers) = (reader.scope_id(), reader.reader_id());
        let names = |mut filter: ScopeFilter| {
            [&shared, &hers].map(|scope| {
                filter
                    .matches(Some(scope), &mut stored_terms(&kernel))
                    .unwrap()
            })
        };
        let swept = ScopeFilter::for_digest(project.digest()).unwrap();
        assert_eq!(names(swept), [true, false]);
        assert_eq!(names(ScopeFilter::new(&reader)), [true, true]);
        assert_eq!(project.reader_id(), project.scope_id());
    }

    /// The second test of a served row's scope reads the scope's stored terms one by one and holds them to the route's:
    /// the project's digest, and on a route that names a person that person's term. The expected values are worked apart
    /// from the code: the digest of the root by `printf '%s' "$ROOT" | sha256sum`, as the gateway's tests hold it for
    /// `ws-alpha`, alice's term from the worked example of Section 7.2 of `docs/host-wire-protocol.md`, and bob's by
    /// `sha256sum`. It fails a test that takes every scope with the project's term, whatever person's term stands
    /// beside it, and one that takes a person's own rows on a route that names nobody.
    #[test]
    fn a_served_row_is_held_to_the_terms_of_the_routes_two_scopes() {
        const ROOT: &str = "/proc/eidnara-workspace/./ebe1a80826c08b9c0decc776f37f77dc62eb68e204108d2b704c025fc6aae1b2";
        const DIGEST: &str = "d55540f8e1256d64246d7583dda11799ada71cf7fab2f2f221532646d1468a0e";
        const OTHER: &str = "a8fd1279298605d569883dd1b969d1af3d84e8c7510e4e13ccfb0386e6cdc825";
        const ALICE: &str =
            "principal:87e9eb5ef64cbb861e3b6fdc4ccbc203a68960f1c4335dc2bbbed534c7a63fc5";
        const BOB: &str =
            "principal:7ad01cc4f26b8562fec5952d4870a35c1480dc092762e5cfad59019fa360d78b";
        let term = |dimension: &str, operator: &str, value: &str| kernel::ScopeTermSpec {
            dimension: dimension.to_owned(),
            operator: operator.to_owned(),
            exact_value: Some(value.to_owned()),
            ..kernel::ScopeTermSpec::default()
        };
        let exact = |dimension: &str, value: &str| term(dimension, "exact", value);
        let project = ProjectBinding::new(Path::new(ROOT));
        let alice = project.clone().read_by(Some("alice"));
        let scopes = [
            vec![exact("project", DIGEST)],
            vec![exact("project", DIGEST), exact("entity", ALICE)],
            vec![exact("project", DIGEST), exact("entity", BOB)],
            vec![exact("project", OTHER)],
            vec![exact("project", OTHER), exact("entity", ALICE)],
            vec![exact("entity", ALICE)],
            vec![exact("project", DIGEST), exact("branch", "main")],
            vec![term("project", "prefix", DIGEST)],
            vec![],
        ];
        let read = |reader: &ProjectBinding| {
            let mut read: Vec<bool> = (scopes.iter())
                .map(|terms| reader.reads_scope_terms(Some(terms)))
                .collect();
            read.push(reader.reads_scope_terms(None));
            read
        };
        let no = [false; 8];
        assert_eq!(read(&alice), [&[true, true][..], &no[..]].concat());
        assert_eq!(read(&project), [&[true, false][..], &no[..]].concat());
    }
}
