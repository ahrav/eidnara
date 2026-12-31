# store-key.sh: seat h463's measurement "a key of the words in the store", by SQL on a copy of a real kernel store.
# A timing of single statements: it stays with the seat's records.
#
#   store-key.sh <copy of kernel.sqlite> <the word of an erased memory>
#
# The copy is of a store that the product's own road filled (rig/tool.ts `fill`, 100,000 creates of one project) and
# that the daemon closed. Nothing here changes the product: the statements show what a lookup of a create's words
# inside the store costs as the store stands, and with an index of the live rows, kept as the store's own partial
# indexes are (`WHERE invalidated_commit_seq IS NULL`).
DB=$1
ERASED=$2
q() { sqlite3 "$DB" "$@"; }
echo "sqlite3 $(sqlite3 --version | cut -d' ' -f1); page size $(q 'pragma page_size'); pages $(q 'pragma page_count'); file bytes $(stat -c %s "$DB")"
echo "decisions: $(q 'select count(*) from decisions') rows, $(q 'select count(*) from decisions where invalidated_commit_seq is null') live; scopes: $(q 'select count(distinct scope_id) from decisions')"
echo "operation_receipts: $(q 'select count(*) from operation_receipts') rows; bytes of its table and its unique index: $(q "select group_concat(name || '=' || bytes, ' ') from (select name, sum(pgsize) as bytes from dbstat where name in ('operation_receipts','sqlite_autoindex_operation_receipts_1','sqlite_autoindex_operation_receipts_2','idx_receipts_commit_fk') group by name)")"
echo "decisions table bytes: $(q "select sum(pgsize) from dbstat where name='decisions'")"
echo
echo "## 1. the lookup of a create's words as the store stands (no index of the words)"
q "EXPLAIN QUERY PLAN SELECT object_id FROM decisions WHERE scope_id = (select scope_id from decisions limit 1) AND decision_kind = 'PROJECT_RULES' AND decision_payload = x'00' AND invalidated_commit_seq IS NULL LIMIT 1;"
sqlite3 "$DB" <<'EOF'
.timer on
-- 20 lookups of payloads that live rows hold (taken evenly over the store), then 20 of payloads that none holds
CREATE TEMP TABLE probe AS SELECT scope_id s, decision_kind k, decision_payload p FROM decisions WHERE invalidated_commit_seq IS NULL AND rowid % 5000 = 1 LIMIT 20;
SELECT 'hits found: ' || count(*) FROM probe x WHERE EXISTS (SELECT 1 FROM decisions d WHERE d.scope_id = x.s AND d.decision_kind = x.k AND d.decision_payload = x.p AND d.invalidated_commit_seq IS NULL);
SELECT 'misses found: ' || count(*) FROM probe x WHERE EXISTS (SELECT 1 FROM decisions d WHERE d.scope_id = x.s AND d.decision_kind = x.k AND d.decision_payload = x.p || x'20' AND d.invalidated_commit_seq IS NULL);
EOF
echo
echo "## 2. an index of the live rows' words, as the store's own partial indexes are made"
sqlite3 "$DB" <<'EOF'
.timer on
CREATE INDEX h463_live_words ON decisions(scope_id, decision_kind, decision_payload) WHERE invalidated_commit_seq IS NULL;
EOF
echo "index bytes: $(q "select sum(pgsize) from dbstat where name='h463_live_words'"); per live row: $(q "select (select sum(pgsize) from dbstat where name='h463_live_words') / (select count(*) from decisions where invalidated_commit_seq is null)")"
q "EXPLAIN QUERY PLAN SELECT object_id FROM decisions WHERE scope_id = (select scope_id from decisions limit 1) AND decision_kind = 'PROJECT_RULES' AND decision_payload = x'00' AND invalidated_commit_seq IS NULL LIMIT 1;"
sqlite3 "$DB" <<'EOF'
.timer on
-- 10,000 lookups of payloads that live rows hold, then 10,000 of payloads that none holds
CREATE TEMP TABLE probe AS SELECT scope_id s, decision_kind k, decision_payload p FROM decisions WHERE invalidated_commit_seq IS NULL AND rowid % 10 = 1 LIMIT 10000;
SELECT 'hits found: ' || count(*) FROM probe x WHERE EXISTS (SELECT 1 FROM decisions d WHERE d.scope_id = x.s AND d.decision_kind = x.k AND d.decision_payload = x.p AND d.invalidated_commit_seq IS NULL);
SELECT 'misses found: ' || count(*) FROM probe x WHERE EXISTS (SELECT 1 FROM decisions d WHERE d.scope_id = x.s AND d.decision_kind = x.k AND d.decision_payload = x.p || x'20' AND d.invalidated_commit_seq IS NULL);
EOF
echo
echo "## 3. the same key as a digest of 32 bytes in a side table of the live rows (SHA3-256 by the shell's own function)"
sqlite3 "$DB" <<'EOF'
.timer on
CREATE TABLE h463_words(scope_id TEXT NOT NULL, decision_kind TEXT NOT NULL, digest BLOB NOT NULL, object_id TEXT NOT NULL, PRIMARY KEY(scope_id, decision_kind, digest)) WITHOUT ROWID;
INSERT OR IGNORE INTO h463_words SELECT scope_id, decision_kind, sha3(decision_payload, 256), object_id FROM decisions WHERE invalidated_commit_seq IS NULL AND scope_id IS NOT NULL;
CREATE TEMP TABLE probe AS SELECT scope_id s, decision_kind k, sha3(decision_payload, 256) g FROM decisions WHERE invalidated_commit_seq IS NULL AND rowid % 10 = 1 LIMIT 10000;
SELECT 'hits found: ' || count(*) FROM probe x WHERE EXISTS (SELECT 1 FROM h463_words w WHERE w.scope_id = x.s AND w.decision_kind = x.k AND w.digest = x.g);
EOF
echo "side table rows: $(q 'select count(*) from h463_words'); bytes: $(q "select sum(pgsize) from dbstat where name='h463_words'"); per row: $(q "select (select sum(pgsize) from dbstat where name='h463_words') / (select count(*) from h463_words)")"
echo "live rows that share scope, category and payload with another live row (what a unique key would refuse): $(q "select coalesce(sum(n-1),0) from (select count(*) n from decisions where invalidated_commit_seq is null group by scope_id, decision_kind, decision_payload having n > 1)")"
echo
echo "## 4. what the index keeps of an erased memory"
echo "rows whose payload holds the erased word: $(q "select count(*) from decisions where cast(decision_payload as text) like '%$ERASED%'")"
echo "the erased row: $(q "select 'invalidated_commit_seq=' || invalidated_commit_seq || ' payload=' || cast(decision_payload as text) from decisions where cast(decision_payload as text) like '%redacted:operator%' limit 1")"
echo "entries of the index of live words for a redacted payload: $(q "select count(*) from decisions indexed by h463_live_words where invalidated_commit_seq is null and cast(decision_payload as text) like '%redacted:operator%'")"
echo "side table rows whose object is not live: $(q "select count(*) from h463_words w join decisions d on d.object_id = w.object_id where d.invalidated_commit_seq is not null")"
echo
echo "## 5. what one more index costs a write, without the commit's sync: 10,000 rows into a copy of the table's three columns"
sqlite3 "$DB" <<'EOF'
CREATE TABLE h463_plain AS SELECT scope_id, decision_kind, decision_payload, invalidated_commit_seq FROM decisions;
CREATE TABLE h463_keyed AS SELECT scope_id, decision_kind, decision_payload, invalidated_commit_seq FROM decisions;
CREATE INDEX h463_keyed_words ON h463_keyed(scope_id, decision_kind, decision_payload) WHERE invalidated_commit_seq IS NULL;
.timer on
INSERT INTO h463_plain SELECT scope_id, decision_kind, decision_payload || x'21', NULL FROM decisions WHERE rowid % 10 = 3 LIMIT 10000;
INSERT INTO h463_keyed SELECT scope_id, decision_kind, decision_payload || x'21', NULL FROM decisions WHERE rowid % 10 = 3 LIMIT 10000;
INSERT INTO h463_plain SELECT scope_id, decision_kind, decision_payload || x'22', NULL FROM decisions WHERE rowid % 10 = 4 LIMIT 10000;
INSERT INTO h463_keyed SELECT scope_id, decision_kind, decision_payload || x'22', NULL FROM decisions WHERE rowid % 10 = 4 LIMIT 10000;
EOF
