//! The frozen field inventory in docs/properties/search-projection/projection-schema.md
//! is read independently of the baseline SQL and compared with what a freshly
//! opened store actually contains.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use storage::{Isolation, SqliteStore, StorageBackend, StorageDescriptor, open_sqlite};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Column {
    name: String,
    kind: String,
    not_null: bool,
    primary_key: bool,
    /// Column-level constraints other than NOT NULL and PRIMARY KEY,
    /// whitespace-normalized.
    constraint: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Table {
    strict: bool,
    /// The primary-key b-tree stores the rows, as a section's `Storage` line states.
    without_rowid: bool,
    columns: Vec<Column>,
    /// Table-level constraints and index definitions, whitespace-normalized.
    constraints: Vec<String>,
    indexes: Vec<(String, String)>,
}

fn normalize(sql: &str) -> String {
    sql.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn inventory_text() -> String {
    std::fs::read_to_string(
        repo_root().join("docs/properties/search-projection/projection-schema.md"),
    )
    .unwrap()
}

/// The inventory the document freezes.
fn documented() -> BTreeMap<String, Table> {
    documented_in(&inventory_text())
}

fn documented_in(text: &str) -> BTreeMap<String, Table> {
    assert!(text.contains("Every table below is `STRICT` except the virtual tables `lexical` and"));
    let mut tables: BTreeMap<String, Table> = BTreeMap::new();
    let mut current: Option<String> = None;
    let mut section = "";
    for line in text.lines() {
        if let Some(name) = line.strip_prefix("## `") {
            let name = name.trim_end_matches('`').to_string();
            tables.insert(
                name.clone(),
                Table {
                    strict: true,
                    ..Table::default()
                },
            );
            current = Some(name);
            section = "";
            continue;
        }
        let Some(table) = current.as_ref().and_then(|name| tables.get_mut(name)) else {
            continue;
        };
        if let Some(definition) = line.strip_prefix("Virtual table: `") {
            table.strict = false;
            table
                .constraints
                .push(normalize(definition.trim_end_matches('`')));
            continue;
        }
        if line.starts_with("Storage: `WITHOUT ROWID`") {
            table.without_rowid = true;
            continue;
        }
        if line.starts_with("Table constraints:") {
            section = "constraints";
            continue;
        }
        if line.starts_with("Indexes:") {
            section = "indexes";
            continue;
        }
        if line.starts_with("| `") {
            let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
            assert_eq!(cells.len(), 5, "{line}");
            table.columns.push(Column {
                name: cells[0].trim_matches('`').to_string(),
                kind: cells[1].to_string(),
                not_null: cells[2] == "yes",
                primary_key: cells[3] == "yes",
                constraint: normalize(cells[4].trim_matches('`')),
            });
        } else if let Some(item) = line.strip_prefix("- `") {
            let item = item.trim_end_matches('`');
            match section {
                "constraints" => table.constraints.push(normalize(item)),
                "indexes" => {
                    let (name, definition) = item.split_once("` on `").unwrap();
                    let (definition, trailer) =
                        definition.split_once('`').unwrap_or((definition, ""));
                    let unique = trailer.contains("(unique");
                    table.indexes.push((
                        name.to_string(),
                        format!(
                            "{}{}",
                            if unique { "UNIQUE " } else { "" },
                            normalize(definition)
                        ),
                    ));
                }
                _ => panic!("list item outside a section: {line}"),
            }
        }
    }
    tables
}

fn open(dir: &Path, baseline: &str) -> SqliteStore {
    open_sqlite(
        &StorageDescriptor {
            module_id: "eidnara-test".to_string(),
            storage_namespace: "search-projection".to_string(),
            isolation: Isolation::Module,
            backend: StorageBackend::Sqlite {
                path: dir
                    .join("search")
                    .join("search.sqlite")
                    .to_string_lossy()
                    .into_owned(),
            },
        },
        baseline,
    )
    .unwrap()
}

/// Reads the store inventory through SQLite's table metadata and schema SQL.
/// Storage infrastructure tables are outside the projection inventory.
fn stored(baseline: &str) -> BTreeMap<String, Table> {
    let dir = tempfile::tempdir().unwrap();
    let store = open(dir.path(), baseline);
    store
        .with_conn_unfenced(|conn| {
            let mut tables: BTreeMap<String, Table> = BTreeMap::new();
            let mut names = conn.prepare(
                "SELECT name,sql FROM sqlite_schema WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name",
            )?;
            let rows = names
                .query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            let virtual_tables: Vec<String> = rows
                .iter()
                .filter(|(_, sql)| sql.starts_with("CREATE VIRTUAL TABLE"))
                .map(|(name, _)| name.clone())
                .collect();
            for (name, sql) in rows {
                if storage::INFRASTRUCTURE_TABLES.contains(&name.as_str()) {
                    continue;
                }
                // A virtual table's module arguments are its whole definition; the shadow tables the module creates are engine-owned.
                if let Some(definition) = sql.split_once(" USING ").filter(|_| sql.starts_with("CREATE VIRTUAL TABLE")).map(|(_, definition)| definition) {
                    tables.insert(
                        name,
                        Table {
                            strict: false,
                            constraints: vec![normalize(definition)],
                            ..Table::default()
                        },
                    );
                    continue;
                }
                if virtual_tables.iter().any(|vtab| {
                    ["config", "content", "data", "docsize", "idx"]
                        .iter()
                        .any(|shadow| name == format!("{vtab}_{shadow}"))
                }) {
                    continue;
                }
                // Table-level constraints are the body items that name no column.
                let body = sql[sql.find('(').unwrap() + 1..sql.rfind(')').unwrap()].to_string();
                let mut parts = Vec::new();
                let mut depth = 0;
                let mut current = String::new();
                for ch in body.chars() {
                    match ch {
                        '(' => depth += 1,
                        ')' => depth -= 1,
                        ',' if depth == 0 => {
                            parts.push(std::mem::take(&mut current));
                            continue;
                        }
                        _ => {}
                    }
                    current.push(ch);
                }
                parts.push(current);
                let parts: Vec<String> = parts.iter().map(|part| normalize(part)).collect();
                let is_table_constraint = |part: &str| {
                    part.starts_with("CHECK(")
                        || part.starts_with("PRIMARY KEY(")
                        || part.starts_with("UNIQUE(")
                };
                let constraints = parts
                    .iter()
                    .filter(|part| is_table_constraint(part))
                    .cloned()
                    .collect();
                let declared_constraints: BTreeMap<String, String> = parts
                    .iter()
                    .filter(|part| !is_table_constraint(part))
                    .map(|part| {
                        let mut words = part.splitn(3, ' ');
                        let column = words.next().unwrap().to_string();
                        let _kind = words.next();
                        let rest = words.next().unwrap_or("");
                        let rest = rest
                            .replace("NOT NULL", "")
                            .replace("PRIMARY KEY", "");
                        (column, normalize(&rest))
                    })
                    .collect();
                let mut info = conn.prepare(&format!("PRAGMA table_info({name})"))?;
                let columns = info
                    .query_map([], |row| {
                        let column: String = row.get(1)?;
                        Ok(Column {
                            constraint: declared_constraints
                                .get(&column)
                                .cloned()
                                .unwrap_or_default(),
                            name: column,
                            kind: row.get(2)?,
                            not_null: row.get::<_, i64>(3)? != 0,
                            primary_key: row.get::<_, i64>(5)? != 0,
                        })
                    })?
                    .collect::<rusqlite::Result<Vec<_>>>()?;
                let mut index_rows = conn.prepare(
                    "SELECT name,sql FROM sqlite_schema WHERE type='index' AND tbl_name=?1 AND sql IS NOT NULL ORDER BY name",
                )?;
                let indexes = index_rows
                    .query_map([&name], |row| {
                        let sql: String = row.get(1)?;
                        // Everything after the table name: the column list and,
                        // for a partial index, the WHERE clause.
                        let unique = sql.starts_with("CREATE UNIQUE INDEX");
                        let definition = sql[sql.find(" ON ").unwrap() + 4..]
                            .split_once('(')
                            .map(|(_, rest)| format!("({rest}"))
                            .unwrap();
                        Ok((
                            row.get::<_, String>(0)?,
                            format!(
                                "{}{}",
                                if unique { "UNIQUE " } else { "" },
                                normalize(&definition)
                            ),
                        ))
                    })?
                    .collect::<rusqlite::Result<Vec<_>>>()?;
                let (strict, without_rowid) = conn.query_row(
                    "SELECT strict,wr FROM pragma_table_list WHERE schema='main' AND name=?1",
                    [&name],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )?;
                tables.insert(
                    name,
                    Table {
                        strict,
                        without_rowid,
                        columns,
                        constraints,
                        indexes,
                    },
                );
            }
            Ok(tables)
        })
        .unwrap()
}

/// SQLite reports the declared flag; a STRICT table's primary key is NOT NULL
/// whether or not the declaration spells it, so the document says "yes" there.
fn with_implied_not_null(mut tables: BTreeMap<String, Table>) -> BTreeMap<String, Table> {
    for table in tables.values_mut() {
        for column in &mut table.columns {
            if column.primary_key {
                column.not_null = true;
            }
        }
        table.indexes.sort();
    }
    tables
}

fn compare(documented: &BTreeMap<String, Table>, stored: &BTreeMap<String, Table>) -> Vec<String> {
    let mut differences = Vec::new();
    for name in documented.keys().chain(stored.keys()) {
        match (documented.get(name), stored.get(name)) {
            (Some(doc), Some(db)) => {
                if doc != db && !differences.iter().any(|d: &String| d.starts_with(name)) {
                    differences.push(format!("{name}: documented {doc:?} != stored {db:?}"));
                }
            }
            (Some(_), None) => differences.push(format!("{name}: documented but not stored")),
            (None, Some(_)) => differences.push(format!("{name}: stored but not documented")),
            (None, None) => unreachable!(),
        }
    }
    differences.sort();
    differences.dedup();
    differences
}

#[test]
fn the_baseline_matches_the_frozen_inventory_field_for_field() {
    let inventory = std::fs::read_to_string(
        repo_root().join("docs/properties/search-projection/projection-schema.md"),
    )
    .unwrap();
    let documented_version: u32 = inventory
        .split_once("The schema version is ")
        .and_then(|(_, suffix)| suffix.split('.').next())
        .unwrap()
        .parse()
        .unwrap();
    assert_eq!(documented_version, retrieval::SCHEMA_VERSION);
    let documented_extraction: u32 = inventory
        .split_once("The exact\nextraction version is ")
        .and_then(|(_, suffix)| suffix.split(';').next())
        .unwrap()
        .parse()
        .unwrap();
    assert_eq!(documented_extraction, retrieval::exact::EXTRACTION_VERSION);
    let documented = with_implied_not_null(documented());
    assert_eq!(documented.len(), 14, "every baseline table is documented");
    for lexical in ["lexical", "lexical_others"] {
        assert_eq!(
            documented[lexical].constraints,
            [format!("fts5({})", retrieval::lexical::fts5_table_args())],
            "the frozen {lexical} definition is the analysis contract's"
        );
    }
    let stored = with_implied_not_null(stored(retrieval::BASELINE));
    assert_eq!(compare(&documented, &stored), Vec::<String>::new());
    // The inventory gives every persistence field of the contract a home.
    for (table, column) in [
        ("projection_identity", "kernel_incarnation_id"),
        ("projection_identity", "tokenizer_fingerprint"),
        ("projection_identity", "analysis_identity"),
        ("projection_identity", "vector_dimension"),
        ("projection_identity", "generation_epoch"),
        ("occurrences", "tuple"),
        ("occurrences", "payload_id"),
        ("occurrence_tombstones", "invalidated_commit_seq"),
        ("exact_associations", "key"),
        ("exact_associations", "occurrence_id"),
        ("projection_checkpoint", "checkpoint_commit_seq"),
        ("embedding_jobs", "attempts"),
        ("embedding_jobs", "state"),
        ("occurrence_vectors", "vector"),
        ("retirement_receipts", "generation_id"),
    ] {
        assert!(
            documented[table].columns.iter().any(|c| c.name == column),
            "{table}.{column}"
        );
    }
    let state = documented["embedding_jobs"]
        .columns
        .iter()
        .find(|c| c.name == "state")
        .unwrap();
    for disposition in [
        "pending",
        "admitted",
        "embedded",
        "published",
        "obsolete",
        "failed",
    ] {
        assert!(
            state.constraint.contains(&format!("'{disposition}'")),
            "the {disposition} disposition is spelled in the schema"
        );
    }
}

/// The `CHECK` lists are exactly the Rust vocabularies, so a variant added or
/// respelled on one side fails here rather than at write time.
#[test]
fn the_check_vocabularies_equal_the_rust_enums() {
    let stored = stored(retrieval::BASELINE);
    let check = |table: &str, column: &str| {
        stored[table]
            .columns
            .iter()
            .find(|c| c.name == column)
            .unwrap()
            .constraint
            .clone()
    };
    let list = |values: &[&str]| {
        values
            .iter()
            .map(|value| format!("'{value}'"))
            .collect::<Vec<_>>()
            .join(",")
    };
    let sensitivities: Vec<&str> = kernel::Sensitivity::ALL
        .iter()
        .map(|s| s.as_str())
        .collect();
    assert_eq!(
        check("occurrences", "sensitivity"),
        format!("CHECK(sensitivity IN ({}))", list(&sensitivities))
    );
    let classes: Vec<&str> = kernel::source_identity::OccurrenceClass::ALL
        .iter()
        .map(|c| c.code())
        .collect();
    assert_eq!(
        check("occurrences", "class"),
        format!("CHECK(class IN ({}))", list(&classes))
    );
    let reasons: Vec<&str> = retrieval::TombstoneReason::ALL
        .iter()
        .map(|r| r.as_str())
        .collect();
    assert_eq!(
        check("occurrence_tombstones", "reason"),
        format!("CHECK(reason IN ({}))", list(&reasons))
    );
    let families: Vec<&str> = retrieval::exact::Family::ALL
        .iter()
        .map(|f| f.keyword())
        .collect();
    assert_eq!(
        check("exact_associations", "family"),
        format!("CHECK(family IN ({}))", list(&families))
    );
}

#[test]
fn an_omitted_field_or_constraint_fails_the_inventory() {
    let documented = with_implied_not_null(documented());
    let missing_strict = retrieval::BASELINE.replacen(") STRICT", ")", 1);
    assert_ne!(missing_strict, retrieval::BASELINE);
    let differences = compare(&documented, &with_implied_not_null(stored(&missing_strict)));
    assert_eq!(
        differences.len(),
        1,
        "removing STRICT must fail the inventory: {differences:?}"
    );
    assert!(differences[0].starts_with("projection_identity:"));

    let undocumented = inventory_text().replacen("Storage: `WITHOUT ROWID`.", "", 1);
    assert_ne!(undocumented, inventory_text());
    let differences = compare(
        &with_implied_not_null(documented_in(&undocumented)),
        &with_implied_not_null(stored(retrieval::BASELINE)),
    );
    assert_eq!(differences.len(), 1, "{differences:?}");
    assert!(
        differences[0].starts_with("exact_associations:"),
        "an undocumented WITHOUT ROWID table must fail the inventory: {differences:?}"
    );

    let rowid_associations =
        retrieval::BASELINE.replacen(") STRICT, WITHOUT ROWID;", ") STRICT;", 1);
    assert_ne!(rowid_associations, retrieval::BASELINE);
    let differences = compare(
        &documented,
        &with_implied_not_null(stored(&rowid_associations)),
    );
    assert_eq!(differences.len(), 1, "{differences:?}");
    assert!(
        differences[0].starts_with("exact_associations:"),
        "a rowid association table must fail the inventory: {differences:?}"
    );

    let other_tokenizer =
        retrieval::BASELINE.replacen("remove_diacritics 2", "remove_diacritics 1", 1);
    assert_ne!(other_tokenizer, retrieval::BASELINE);
    let differences = compare(
        &documented,
        &with_implied_not_null(stored(&other_tokenizer)),
    );
    assert_eq!(differences.len(), 1, "{differences:?}");
    assert!(differences[0].starts_with("lexical:"), "{differences:?}");

    let missing_column = retrieval::BASELINE.replace("    persisted_at INTEGER NOT NULL,\n", "");
    assert_ne!(missing_column, retrieval::BASELINE);
    let differences = compare(&documented, &with_implied_not_null(stored(&missing_column)));
    assert_eq!(differences.len(), 1);
    assert!(
        differences[0].starts_with("occurrences:"),
        "{differences:?}"
    );

    let missing_constraint =
        retrieval::BASELINE.replace("    CHECK((span_start IS NULL)=(span_end IS NULL)),\n", "");
    assert_ne!(missing_constraint, retrieval::BASELINE);
    let differences = compare(
        &documented,
        &with_implied_not_null(stored(&missing_constraint)),
    );
    assert_eq!(differences.len(), 1, "{differences:?}");
    assert!(differences[0].starts_with("occurrences:"));
    assert!(differences[0].contains("(span_start IS NULL)=(span_end IS NULL)"));

    let not_unique = retrieval::BASELINE.replace(
        "CREATE UNIQUE INDEX idx_vector_generations_selected",
        "CREATE INDEX idx_vector_generations_selected",
    );
    assert_ne!(not_unique, retrieval::BASELINE);
    let differences = compare(&documented, &with_implied_not_null(stored(&not_unique)));
    assert_eq!(differences.len(), 1, "{differences:?}");
    assert!(differences[0].starts_with("vector_generations:"));

    let missing_table = retrieval::BASELINE
        .replace(
            "CREATE TABLE retirement_receipts(",
            "CREATE TABLE retirement_receipts_renamed(",
        )
        .replace(
            "ON retirement_receipts(generation_id,receipt_id)",
            "ON retirement_receipts_renamed(generation_id,receipt_id)",
        );
    let differences = compare(&documented, &with_implied_not_null(stored(&missing_table)));
    assert_eq!(differences.len(), 2, "{differences:?}");
}

#[test]
fn a_store_opened_from_the_baseline_reports_the_pinned_connection_state() {
    let dir = tempfile::tempdir().unwrap();
    let store = open(dir.path(), retrieval::BASELINE);
    let (journal, synchronous, foreign_keys): (String, i64, bool) = store
        .with_conn_unfenced(|conn| {
            Ok((
                conn.query_row("PRAGMA journal_mode", [], |row| row.get(0))?,
                conn.query_row("PRAGMA synchronous", [], |row| row.get(0))?,
                conn.query_row("PRAGMA foreign_keys", [], |row| row.get(0))?,
            ))
        })
        .unwrap();
    assert_eq!(journal.to_ascii_lowercase(), "wal");
    assert_eq!(synchronous, 2, "FULL");
    assert!(foreign_keys);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let parent = std::fs::metadata(dir.path().join("search"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(parent, 0o700, "owner-only directory");
    }
}
