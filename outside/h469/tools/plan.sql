CREATE TABLE decisions(decision_id TEXT PRIMARY KEY,object_id TEXT NOT NULL UNIQUE,scope_id TEXT,decision_payload BLOB NOT NULL,created_commit_seq INTEGER NOT NULL,invalidated_commit_seq INTEGER);
CREATE INDEX idx_decisions_scope_fk ON decisions(scope_id);
CREATE INDEX idx_decisions_scope_live ON decisions(scope_id) WHERE invalidated_commit_seq IS NULL;
CREATE INDEX idx_decisions_scope_ended ON decisions(scope_id,invalidated_commit_seq) WHERE invalidated_commit_seq IS NOT NULL;
EXPLAIN QUERY PLAN SELECT created_commit_seq,object_id,rowid,length(decision_payload),
                CASE WHEN length(decision_payload)<=4096 THEN decision_payload END
         FROM decisions INDEXED BY idx_decisions_scope_live
         WHERE scope_id='s' AND rowid<=100 AND invalidated_commit_seq IS NULL
         UNION ALL
         SELECT created_commit_seq,object_id,rowid,length(decision_payload),
                CASE WHEN length(decision_payload)<=4096 THEN decision_payload END
         FROM decisions INDEXED BY idx_decisions_scope_ended
         WHERE scope_id='s' AND invalidated_commit_seq>5 AND rowid<=100
         ORDER BY 3 DESC;
EXPLAIN QUERY PLAN SELECT created_commit_seq,object_id,rowid,length(decision_payload)
         FROM decisions INDEXED BY idx_decisions_scope_fk
         WHERE scope_id='s' AND rowid<=100
           AND (invalidated_commit_seq IS NULL OR invalidated_commit_seq>5)
         ORDER BY rowid DESC;
