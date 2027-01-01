use kernel::source_identity::OccurrenceClass;
use rusqlite::params;
use storage::GuardedConn;

use crate::exact::selector::Family;
use crate::{OccurrenceRecord, ProjectionError};

/// Changing a mapping changes derived rows, so increment this and rebuild the projection.
pub const EXTRACTION_VERSION: u32 = 1;

pub const CANONICAL_OBJECT_NAMESPACE: &str = "canonical_object";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Coverage {
    Extracted(&'static [OccurrenceClass]),
    Missing,
}

pub fn coverage(family: Family) -> Coverage {
    match family {
        Family::Id => Coverage::Extracted(&[
            OccurrenceClass::CanonicalClaims,
            OccurrenceClass::PromotedMemory,
        ]),
        Family::Sha => Coverage::Extracted(&[OccurrenceClass::GitCommits]),
        Family::Path | Family::Symbol | Family::Command | Family::Config | Family::Error => {
            Coverage::Missing
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssociationKey {
    pub family: Family,
    pub namespace: String,
    pub key: Vec<u8>,
}

pub fn sha_namespace(object_format: &str, repository_id: &str) -> String {
    format!("{object_format}:{repository_id}")
}

pub fn extract(record: &OccurrenceRecord<'_>) -> Vec<AssociationKey> {
    let field = |name: &str| {
        record
            .occurrence
            .identity
            .iter()
            .find(|(field, _)| *field == name)
            .map(|(_, value)| *value)
    };
    match OccurrenceClass::from_code(record.occurrence.class) {
        Some(OccurrenceClass::GitCommits) => {
            match (field("repository_id"), field("object_format"), field("oid")) {
                (Some(repository), Some(format), Some(oid)) => vec![AssociationKey {
                    family: Family::Sha,
                    namespace: sha_namespace(format, repository),
                    key: oid.as_bytes().to_vec(),
                }],
                _ => Vec::new(),
            }
        }
        Some(OccurrenceClass::CanonicalClaims) => canonical_object(field("object_id")),
        Some(OccurrenceClass::PromotedMemory) => canonical_object(field("decision_object_id")),
        Some(
            OccurrenceClass::Messages
            | OccurrenceClass::RawToolSpans
            | OccurrenceClass::RepositoryDocuments,
        )
        | None => Vec::new(),
    }
}

/// The logical target a stored key is evidence for: the key itself for `id`
/// rows, so a claim and its promoted memory share one target, the occurrence
/// lineage for `sha` rows, and `None` for unmapped families. Readers derive
/// the target from the key and the occurrence row.
pub(crate) fn derived_target<'a>(
    family: Family,
    key: &'a str,
    lineage_id: &'a str,
) -> Option<&'a str> {
    match family {
        Family::Id => Some(key),
        Family::Sha => Some(lineage_id),
        Family::Path | Family::Symbol | Family::Command | Family::Config | Family::Error => None,
    }
}

fn canonical_object(object_id: Option<&str>) -> Vec<AssociationKey> {
    object_id
        .map(|object_id| AssociationKey {
            family: Family::Id,
            namespace: CANONICAL_OBJECT_NAMESPACE.to_string(),
            key: object_id.as_bytes().to_vec(),
        })
        .into_iter()
        .collect()
}

pub(crate) fn persist(
    conn: &GuardedConn<'_>,
    occurrence_id: &str,
    keys: &[AssociationKey],
    created_commit_seq: i64,
) -> Result<usize, ProjectionError> {
    let mut lookup = conn.prepare_cached(
        "SELECT extraction_version,created_commit_seq FROM exact_associations
         WHERE family=?1 AND namespace=?2 AND key=?3 AND occurrence_id=?4",
    )?;
    let mut insert = conn.prepare_cached(
        "INSERT INTO exact_associations(
             family,namespace,key,occurrence_id,extraction_version,created_commit_seq
         ) VALUES (?1,?2,?3,?4,?5,?6)
         ON CONFLICT(family,namespace,key,occurrence_id) DO NOTHING",
    )?;
    let mut inserted = 0;
    for key in keys {
        // A conflict-free insert is a new key. After a conflict, one read
        // classifies the stored row as a replay, a collision, or another version.
        if insert.execute(params![
            key.family.keyword(),
            key.namespace,
            key.key,
            occurrence_id,
            EXTRACTION_VERSION,
            created_commit_seq,
        ])? == 1
        {
            inserted += 1;
            continue;
        }
        let (version, created): (u32, i64) = lookup.query_row(
            params![key.family.keyword(), key.namespace, key.key, occurrence_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        if version != EXTRACTION_VERSION {
            return Err(ProjectionError::ExtractionVersionMismatch {
                stored: version,
                expected: EXTRACTION_VERSION,
            });
        }
        if created != created_commit_seq {
            return Err(ProjectionError::AssociationCollision {
                occurrence_id: occurrence_id.to_string(),
            });
        }
    }
    Ok(inserted)
}

pub(crate) fn stored(
    conn: &GuardedConn<'_>,
    occurrence_id: &str,
    keys: &[AssociationKey],
    created_commit_seq: i64,
) -> Result<bool, ProjectionError> {
    let mut lookup = conn.prepare_cached(
        "SELECT EXISTS(SELECT 1 FROM exact_associations
         WHERE family=?1 AND namespace=?2 AND key=?3 AND occurrence_id=?4
           AND extraction_version=?5 AND created_commit_seq=?6)",
    )?;
    for key in keys {
        let present: bool = lookup.query_row(
            params![
                key.family.keyword(),
                key.namespace,
                key.key,
                occurrence_id,
                EXTRACTION_VERSION,
                created_commit_seq
            ],
            |row| row.get(0),
        )?;
        if !present {
            return Ok(false);
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Payload;
    use kernel::Sensitivity;
    use kernel::source_identity::Occurrence;

    fn record<'a>(class: &'a str, identity: &'a [(&'a str, &'a str)]) -> OccurrenceRecord<'a> {
        OccurrenceRecord {
            occurrence: Occurrence {
                class,
                identity,
                revision: "1",
                representation: "x",
                span: None,
            },
            payload: Payload::Whole("text"),
            domain_id: "d",
            project_digest: None,
            sensitivity: Sensitivity::Normal,
            source_object_id: "s",
            source_evidence_id: "e",
            source_artifact_digest: "a",
            created_commit_seq: 1,
        }
    }

    #[test]
    fn git_commits_map_to_repository_scoped_sha_keys_targeting_the_lineage() {
        let oid = "a".repeat(40);
        let identity = [
            ("repository_id", "repo-1"),
            ("object_format", "sha1"),
            ("oid", oid.as_str()),
        ];
        let keys = extract(&record("git_commits", &identity));
        assert_eq!(
            keys,
            vec![AssociationKey {
                family: Family::Sha,
                namespace: "sha1:repo-1".into(),
                key: oid.as_bytes().to_vec(),
            }]
        );
        assert_eq!(
            derived_target(keys[0].family, &oid, "lineage-1"),
            Some("lineage-1")
        );
    }

    #[test]
    fn claims_and_promoted_memory_of_one_object_share_a_target() {
        let claim = extract(&record("canonical_claims", &[("object_id", "obj-1")]));
        let memory = extract(&record(
            "promoted_memory",
            &[("decision_object_id", "obj-1")],
        ));
        assert_eq!(claim.len(), 1);
        assert_eq!(claim[0].family, Family::Id);
        assert_eq!(claim[0].namespace, CANONICAL_OBJECT_NAMESPACE);
        assert_eq!(claim[0].key, b"obj-1");
        assert_eq!(claim, memory);
        assert_eq!(
            derived_target(claim[0].family, "obj-1", "l1"),
            derived_target(memory[0].family, "obj-1", "l2"),
        );
    }

    #[test]
    fn classes_without_a_mapping_yield_no_keys_and_families_report_missing_coverage() {
        assert!(extract(&record("messages", &[("message_id", "m")])).is_empty());
        assert!(extract(&record("raw_tool_spans", &[])).is_empty());
        assert!(extract(&record("unknown", &[])).is_empty());
        for family in [
            Family::Path,
            Family::Symbol,
            Family::Command,
            Family::Config,
            Family::Error,
        ] {
            assert_eq!(coverage(family), Coverage::Missing, "{family:?}");
        }
        assert!(matches!(coverage(Family::Id), Coverage::Extracted(_)));
        assert!(matches!(coverage(Family::Sha), Coverage::Extracted(_)));
    }

    #[test]
    fn coverage_lists_exactly_the_classes_whose_mapping_emits_the_family() {
        let oid = "b".repeat(64);
        let identities: Vec<(OccurrenceClass, Vec<(&str, &str)>)> = vec![
            (OccurrenceClass::Messages, vec![("message_id", "m")]),
            (OccurrenceClass::CanonicalClaims, vec![("object_id", "o")]),
            (
                OccurrenceClass::PromotedMemory,
                vec![("decision_object_id", "o")],
            ),
            (
                OccurrenceClass::GitCommits,
                vec![
                    ("repository_id", "r"),
                    ("object_format", "sha256"),
                    ("oid", oid.as_str()),
                ],
            ),
            (OccurrenceClass::RawToolSpans, vec![]),
        ];
        for family in Family::ALL {
            let covered: Vec<OccurrenceClass> = identities
                .iter()
                .filter(|(class, identity)| {
                    extract(&record(class.code(), identity))
                        .iter()
                        .any(|key| key.family == family)
                })
                .map(|(class, _)| *class)
                .collect();
            match coverage(family) {
                Coverage::Extracted(classes) => {
                    assert_eq!(classes, covered.as_slice(), "{family:?}")
                }
                Coverage::Missing => assert!(covered.is_empty(), "{family:?}"),
            }
        }
    }
}
