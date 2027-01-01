//! The names of a project: which root reaches which project's memory, where an operator said so.
//!
//! A project's identity in the Kernel store is a digest, and a root that no operator has named reaches the identity that
//! is the digest of its own path ([`super::project::ProjectBinding::new`]). An operator's `name_project` says that the
//! root of its route is the project that another root was: the folder was renamed or moved, and its memory is to follow
//! it. Each such act is one commit of the daemon's own, as a change of a project's archive is (`archive.rs`): its key
//! holds the identity, the name that reaches it from then on and the name that it retires, and it changes no row. No
//! row of the project is rewritten, and no table, column or index is added: the log is the catalog.
//!
//! This is a prototype of an outside seat (h515); `docs/host-wire-protocol.md` does not state the operation.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Instant;

use kernel::source_identity::identity_digest;
use kernel::{CommitIntent, KernelError, KernelStore, LoggedCommit};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::project::{ProjectBinding, root_digest};
use crate::RouteBindings;
use crate::request_budget::SharedBudget;

const PRODUCER: &str = "eidnara-daemon/kernel-names";
/// Stands in a key where a caller's names the family of its request, so no caller makes such a key.
const FAMILY: &str = "project_name";
/// Stands in a key where an act retires no name.
const NONE: &str = "-";
/// The domain tag of the identity that a retired name reaches.
const RETIRED_TAG: &[u8] = b"eidnara.project.retired.v1";

/// The identity that each named root reaches, by the digest of the root's path. A root that is no key here reaches the
/// identity that is its own digest.
pub(crate) type Names = HashMap<String, String>;

/// The identity that the root with the digest `name` reaches.
pub(crate) fn identity_of<'a>(names: &'a Names, name: &'a str) -> &'a str {
    names.get(name).map_or(name, String::as_str)
}

/// The identity of whatever stands at a name that the commit `commit_seq` retired: the lower-case SHA-256 of a tag, the
/// name and the commit's sequence as eight big-endian bytes. No path's own digest is one but by a collision of the hash,
/// and a name that is retired twice gets two.
fn retired_identity(name: &str, commit_seq: i64) -> String {
    let mut digest = Sha256::new();
    digest.update(RETIRED_TAG);
    digest.update(name.as_bytes());
    digest.update(commit_seq.to_be_bytes());
    format!("{:x}", digest.finalize())
}

fn is_digest(text: &str) -> bool {
    text.len() == 64
        && text
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

/// The key of the commit that names `name` for `identity` and retires `retired`, less its nonce.
fn key(identity: &str, name: &str, retired: Option<&str>) -> String {
    format!("{identity}:{FAMILY}:{name}:{}:", retired.unwrap_or(NONE))
}

/// Reads every name that stands.
pub(super) fn load(store: &KernelStore) -> Result<Names, KernelError> {
    let deadline = Instant::now() + super::erase::READ_WAIT;
    let (_, commits) = store.preview(deadline, |preview| preview.commits_of(PRODUCER, ""))?;
    Ok(read(&commits))
}

/// What the commits say, oldest first: each names one root for an identity and can retire another root's name, and a
/// later commit on a root replaces an earlier one.
fn read(commits: &[LoggedCommit]) -> Names {
    let mut names = Names::new();
    for commit in commits {
        let Some((identity, name, retired)) = act_of(&commit.operation_key) else {
            continue;
        };
        names.insert(name.to_owned(), identity.to_owned());
        if let Some(retired) = retired {
            let fresh = retired_identity(retired, commit.commit_seq);
            names.insert(retired.to_owned(), fresh);
        }
    }
    names
}

/// The identity, the name that reaches it and the name that is retired, of a commit's key that is one of this family.
fn act_of(operation_key: &str) -> Option<(&str, &str, Option<&str>)> {
    // A caller can name this producer, and its key has another word in the family's place.
    let mut parts = operation_key.splitn(5, ':');
    let (Some(identity), Some(FAMILY), Some(name), Some(retired), Some(_)) = (
        parts.next(),
        parts.next(),
        parts.next(),
        parts.next(),
        parts.next(),
    ) else {
        return None;
    };
    let named = is_digest(identity) && is_digest(name);
    named.then(|| {
        (
            identity,
            name,
            Some(retired).filter(|retired| is_digest(retired)),
        )
    })
}

/// Whether the newest act that touches `name` is the rename that named it and retired `known_as`, and no act has
/// touched `known_as` since: the act that a caller repeats. An act that retired `name` or named `known_as` since is
/// newer, and then the same words are another act.
fn repeats(commits: &[LoggedCommit], name: &str, known_as: &str) -> bool {
    let touches = |commit: &&LoggedCommit, root: &str| {
        act_of(&commit.operation_key)
            .is_some_and(|(_, named, retired)| named == root || retired == Some(root))
    };
    let newest = |root: &str| commits.iter().rev().find(|commit| touches(commit, root));
    match (newest(name), newest(known_as)) {
        (Some(on_name), Some(on_old)) if on_name.commit_seq == on_old.commit_seq => {
            act_of(&on_name.operation_key)
                .is_some_and(|(_, named, retired)| named == name && retired == Some(known_as))
        }
        _ => false,
    }
}

/// The identity that an act names `name` for, by the names that stand, and the name that it retires: `known_as`, unless
/// the act is a link or names a root for itself.
fn act_on<'a>(
    names: &'a Names,
    name: &str,
    known_as: &'a str,
    link: bool,
) -> (&'a str, Option<&'a str>) {
    let retired = (!link && known_as != name).then_some(known_as);
    (identity_of(names, known_as), retired)
}

/// Names the root of `project` for the identity that the root with the digest `known_as` reaches, and answers the
/// reply's `name`. Unless `link` is set, `known_as` is retired: whatever stands at that root later is a project of its
/// own. A root that reaches that identity already gets no commit. The routes that are bound keep what they were bound
/// to; each route that is opened behind the answer is bound by the names that then stand.
pub(super) fn set(
    store: &KernelStore,
    project: &ProjectBinding,
    (operator_id, known_as, link): (&str, &str, bool),
    bindings: &Mutex<RouteBindings>,
    budget: &SharedBudget,
) -> Result<Value, KernelError> {
    if !is_digest(known_as) {
        return Err(KernelError::InvalidInput);
    }
    // The route's own binding holds the identity that its root reached at the bind; the name is the root's own digest.
    let name = root_digest(project.root());
    let deadline = Instant::now() + super::erase::READ_WAIT;
    let (_, commits) = store.preview(deadline, |preview| preview.commits_of(PRODUCER, ""))?;
    let before = read(&commits);
    // The same rename sent again: the name that it retired reaches nothing by now, and the root keeps what it was given.
    if !link && repeats(&commits, &name, known_as) {
        let reaches = identity_of(&before, &name).to_owned();
        bindings.lock().expect("bindings mutex").set_names(before);
        return Ok(json!({"state": "named", "identity": reaches, "retired": false}));
    }
    let (identity, retired) = act_on(&before, &name, known_as, link);
    let identity = identity.to_owned();
    let mut naming = None;
    // The route reads what its root reached at the bind. Rows under another identity than the one it is named for would
    // stand under no name behind the act, so the act is refused while the root holds memories of its own.
    if project.digest() != identity {
        let deadline = Instant::now() + super::erase::READ_WAIT;
        let (_, held) = store.preview(deadline, |preview| {
            preview
                .count_project_decisions(project.scope(), crate::canonical_memory::MEMORY_DOMAIN_ID)
        })?;
        if held.live > 0 {
            return Ok(json!({"state": "holds_memories", "memories": held.live}));
        }
        // A path that was mistyped, or that the product knew by another spelling, reaches an identity with no memory. Naming
        // a root for it would answer as a rename that worked, and a host's own id would then write where no folder reads.
        let source = kernel::ProjectScope::new(&identity)?;
        let deadline = Instant::now() + super::erase::READ_WAIT;
        let (_, kept) = store.preview(deadline, |preview| {
            preview.count_project_decisions(&source, crate::canonical_memory::MEMORY_DOMAIN_ID)
        })?;
        if kept.live == 0 {
            return Ok(json!({"state": "holds_nothing"}));
        }
        // A route that is bound at the root keeps the project that it was bound to, so what it wrote behind the act would
        // stand under no name. The asking route is one of those that are bound there. From this look until the act's end
        // no other route binds at the root: each waits for the names that the act leaves.
        match (bindings.lock().expect("bindings mutex")).begin_naming(project.root(), &name) {
            Ok(()) => naming = Some(Naming(bindings)),
            Err(Some(others)) => return Ok(json!({"state": "bound", "routes": others})),
            Err(None) => return Err(KernelError::Busy),
        }
    }
    // Under a key of a call alone, so that no receipt answers for another call's change.
    let mut nonce = [0u8; 16];
    getrandom::getrandom(&mut nonce).map_err(|_| KernelError::Io)?;
    let operation_key = format!(
        "{}{:032x}",
        key(&identity, &name, retired),
        u128::from_ne_bytes(nonce)
    );
    let intent = CommitIntent {
        producer: PRODUCER.to_owned(),
        request_digest: identity_digest(operation_key.as_bytes()),
        operation_key: operation_key.clone(),
        actor: operator_id.to_owned(),
        cause: "operator's naming of a project's root".to_owned(),
    };
    let mut stood = false;
    let stopped = || budget.is_exhausted();
    let committed =
        store.commit_with_cancellable_wait(budget.eval(), stopped, intent, false, |envelope| {
            // The log holds this commit too by now, so what stood is what the others say.
            let mut commits = envelope.commits_of(PRODUCER, "")?;
            commits.retain(|commit| commit.operation_key != operation_key);
            let stand = read(&commits);
            // Another act moved the old name between the read above and this commit: the key would name a stale identity.
            if identity_of(&stand, known_as) != identity {
                return Err(KernelError::Busy);
            }
            stood = identity_of(&stand, &name) == identity;
            if stood {
                return Err(KernelError::NotFound);
            }
            Ok(String::new())
        });
    let names = load(store)?;
    let reaches = identity_of(&names, &name).to_owned();
    // One step under the lock: a bind that waited for the act finds the new names where it finds the mark gone.
    (bindings.lock().expect("bindings mutex")).end_naming(Some(names));
    drop(naming);
    if !stood {
        committed?;
    }
    Ok(json!({"state": "named", "identity": reaches, "retired": retired.is_some() && !stood}))
}

/// The mark that an act is naming a root, taken off at the act's every end.
struct Naming<'a>(&'a Mutex<RouteBindings>);

impl Drop for Naming<'_> {
    fn drop(&mut self) {
        (self.0.lock().expect("bindings mutex")).end_naming(None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn digit(digit: char) -> String {
        digit.to_string().repeat(64)
    }

    fn commit(commit_seq: i64, operation_key: String) -> LoggedCommit {
        LoggedCommit {
            commit_seq,
            operation_key,
            actor: "operator".to_owned(),
            recorded_at: 0,
        }
    }

    /// The expected identity of a retired name is worked here from the rule's words, not from the function: the SHA-256
    /// of the 26 bytes of the tag, the 64 bytes of the name and eight big-endian bytes of the sequence.
    #[test]
    fn a_retired_name_reaches_an_identity_of_its_own() {
        let name = digit('a');
        let mut bytes = b"eidnara.project.retired.v1".to_vec();
        bytes.extend_from_slice(name.as_bytes());
        bytes.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 7]);
        let by_hand = format!("{:x}", Sha256::digest(&bytes));
        assert_eq!(retired_identity(&name, 7), by_hand);
        assert_ne!(retired_identity(&name, 8), by_hand);
        assert_ne!(by_hand, name);
    }

    /// A rename from A to B, then from B to C, then a folder named back from C to A: the memory follows the last name, and
    /// each name that was left reaches an identity that is neither the project's nor its own digest.
    #[test]
    fn the_newest_commit_on_a_root_decides_and_a_left_name_is_a_project_of_its_own() {
        let (a, b, c) = (digit('a'), digit('b'), digit('c'));
        let to_b = commit(5, format!("{a}:project_name:{b}:{a}:01"));
        let names = read(std::slice::from_ref(&to_b));
        assert_eq!(identity_of(&names, &b), a);
        assert_eq!(identity_of(&names, &a), retired_identity(&a, 5));
        assert_eq!(identity_of(&names, &c), c);

        let to_c = commit(9, format!("{a}:project_name:{c}:{b}:02"));
        let names = read(&[to_b.clone(), to_c.clone()]);
        assert_eq!(identity_of(&names, &c), a);
        assert_eq!(identity_of(&names, &b), retired_identity(&b, 9));
        assert_eq!(identity_of(&names, &a), retired_identity(&a, 5));

        let back = commit(12, format!("{a}:project_name:{a}:{c}:03"));
        let acts = [to_b, to_c, back];
        let names = read(&acts);
        assert_eq!(identity_of(&names, &a), a);
        assert_eq!(identity_of(&names, &c), retired_identity(&c, 12));

        // The act that named A from C is the newest on A, so its repeat is one; the first act's is none by now, and a
        // repeat of it would give A the empty project that B's retired name reaches.
        assert!(repeats(&acts, &a, &c));
        assert!(!repeats(&acts, &b, &a));
        assert!(!repeats(&acts[..2], &b, &a));
        assert!(repeats(&acts[..1], &b, &a));
    }

    /// A link retires nothing: both roots reach the one identity.
    #[test]
    fn a_link_leaves_the_old_name_standing() {
        let (a, b) = (digit('a'), digit('b'));
        let names = read(&[commit(3, format!("{a}:project_name:{b}:-:01"))]);
        assert_eq!(identity_of(&names, &b), a);
        assert_eq!(identity_of(&names, &a), a);
    }

    /// A caller's commit under this producer has its own family word in the second place, and a key whose parts are no
    /// digests names nothing.
    #[test]
    fn a_key_of_another_family_or_of_no_digests_names_nothing() {
        let (a, b) = (digit('a'), digit('b'));
        let keys = [
            format!("{a}:commit:{b}:-:01"),
            format!("{a}:project_name:not-a-digest:-:01"),
            format!("short:project_name:{b}:-:01"),
            format!("{a}:project_name:{b}"),
        ];
        let commits = keys.into_iter().enumerate();
        let commits: Vec<_> = commits.map(|(seq, key)| commit(seq as i64, key)).collect();
        let names = read(&commits);
        assert!(names.is_empty());
    }

    /// The reader and the act's plan against a model of their own, a directory: each name holds an inode, a rename gives
    /// the new name the old name's inode and the old name a fresh one, and a link gives the new name the old name's
    /// inode and leaves the old name. A rename sent again while no act has touched either name since changes nothing.
    /// Every sequence of one to four acts over three names is played through both (22,620 sequences). Behind each act
    /// two names reach one identity exactly where they hold one inode, the name that was given reaches what the other
    /// reached before, and a name that a rename left reaches an identity that no name reached before.
    #[test]
    fn every_short_sequence_of_acts_reads_as_a_directory_of_inodes() {
        let roots = [digit('a'), digit('b'), digit('c')];
        let mut acts = Vec::new();
        for to in 0..3 {
            for from in (0..3).filter(|from| *from != to) {
                acts.extend([(to, from, false), (to, from, true)]);
            }
        }
        let mut played = 0;
        for length in 1..=4u32 {
            for code in 0..acts.len().pow(length) {
                let sequence = (0..length).map(|at| acts[code / acts.len().pow(at) % acts.len()]);
                // The model: the inode of each name, the acts that were applied, and the last of them to touch each name.
                let (mut inodes, mut next) = ([0, 1, 2], 3);
                let mut applied: Vec<(usize, usize, bool)> = Vec::new();
                let mut touched: [Option<usize>; 3] = [None; 3];
                // The log, as `set` writes it.
                let mut commits: Vec<LoggedCommit> = Vec::new();
                let mut reached: std::collections::HashSet<String> =
                    roots.iter().cloned().collect();
                for (to, from, link) in sequence {
                    let before = read(&commits);
                    let (name, known_as) = (&roots[to], &roots[from]);
                    let (identity, retired) = act_on(&before, name, known_as, link);
                    let identity = identity.to_owned();
                    let repeated = !link && repeats(&commits, name, known_as);
                    let writes = !repeated && identity_of(&before, name) != identity;

                    let is_again = touched[to].is_some()
                        && touched[to] == touched[from]
                        && touched[to].map(|at| applied[at]) == Some((to, from, false));
                    let moves = !(is_again && !link) && inodes[to] != inodes[from];
                    assert_eq!(writes, moves, "{applied:?} then {:?}", (to, from, link));
                    if moves {
                        let seq = 10 + commits.len() as i64;
                        let operation_key = format!("{}{seq:02}", key(&identity, name, retired));
                        commits.push(commit(seq, operation_key));
                        inodes[to] = inodes[from];
                        touched[to] = Some(applied.len());
                        if !link {
                            inodes[from] = next;
                            next += 1;
                            touched[from] = Some(applied.len());
                        }
                        applied.push((to, from, link));
                    }
                    let after = read(&commits);
                    for (x, left) in roots.iter().enumerate() {
                        for (y, right) in roots.iter().enumerate() {
                            let is_one = identity_of(&after, left) == identity_of(&after, right);
                            assert_eq!(is_one, inodes[x] == inodes[y], "{applied:?}: {x} and {y}");
                        }
                    }
                    if moves {
                        assert_eq!(identity_of(&after, name), identity, "{applied:?}");
                        let left = identity_of(&after, known_as).to_owned();
                        assert_eq!(reached.insert(left), !link, "{applied:?}");
                    }
                }
                played += 1;
            }
        }
        assert_eq!(played, 12 + 144 + 1_728 + 20_736);
    }
}
