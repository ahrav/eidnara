# A census of the statements that the isolation target runs

An outside seat's prototype (h364, explore, fields; statement O2.7). It is no gate of the repository and no lane runs it.

The idea is a multi-tenant database's: the scope belongs to the table, and a statement that reaches a tenant's rows
without a scope is an exception that somebody has written down. This directory holds the three parts of a check that
keeps that list for the two stores under a data root.

1. `storage::statement_census` (`crates/storage/src/statement_census.rs`) writes the first start of each distinct
   statement text of every SQLite connection of a process, where `EIDNARA_STATEMENT_CENSUS_DIR` names a directory.
   `eidnara-host` and the direct-host fixture install it; unset, nothing is installed.
2. `census.sh` classes the statements of one or more finished runs: `classify.mjs` prepares each against a fresh
   copy of its store and takes the tables it opens from `EXPLAIN`; `scope.mjs` says whether it binds a scope column
   of those tables, a name alone, or nothing; `keys.mjs` and `report.mjs` print the census of the keys and the tables
   of the finding.
3. `check.mjs` holds the result against `registry.tsv`: each statement that touches a tenant table and binds
   nothing (`none`), and each that touches a table with a scope column and binds no scope column (`name`), has a row
   there with its reason. A statement outside the registry ends the check at 1.

Run, from the repository's root, with the Node of line 24 first on the path (`node:sqlite`):

    mkdir /path/to/census
    EIDNARA_STATEMENT_CENSUS_DIR=/path/to/census cargo +1.98 nextest run --profile ci -p daemon --all-features \
      --locked --test portable_isolation
    crates/daemon/tests/portable_isolation/census/census.sh /path/to/census

The last line of the check counts its rows: `census-check registered=<n> owed=<n> unregistered=<n> not_run=<n>`.
A run on the fixture daemon alone shows fewer statements than the registry holds, which a real build's daemon
(`PORTABLE_ISOLATION_DAEMON=build`) adds; `--strict` fails for a row that no run shows.

What the rule reads is text: a column is bound where the statement compares it for equality with a parameter or a
column, outside an aggregate's argument, or names it in an INSERT's column list. The scope columns are listed at the
head of `scope.mjs`. A name whose value Rust derived from the scope counts as a name.
